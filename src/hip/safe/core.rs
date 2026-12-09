//! Device-bound ownership types: contexts, streams, events, and memory.

use crate::hip::{
    result::{self, HipError},
    sys,
};
use crate::types::DeviceRepr;
use std::{
    marker::PhantomData,
    ops::{Bound, RangeBounds},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicU32, AtomicUsize, Ordering},
    },
};

/// A handle to a HIP device.
///
/// All work is bound to `ordinal`; methods call `hipSetDevice` before touching
/// the runtime. HIP contexts are implicit, so no context object is retained.
#[derive(Debug)]
pub struct HipContext {
    pub(crate) ordinal: usize,
    pub(crate) has_async_alloc: bool,
    pub(crate) num_streams: AtomicUsize,
    pub(crate) error_state: AtomicU32,
    default_stream: Mutex<Option<Weak<HipStream>>>,
    per_thread_stream: Mutex<Option<Weak<HipStream>>>,
}

unsafe impl Send for HipContext {}
unsafe impl Sync for HipContext {}

impl PartialEq for HipContext {
    fn eq(&self, other: &Self) -> bool {
        self.ordinal == other.ordinal
    }
}

impl Eq for HipContext {}

impl HipContext {
    /// Creates a context bound to `ordinal`.
    pub fn new(ordinal: usize) -> Result<Arc<Self>, HipError> {
        result::init()?;
        let count = result::device::get_count()?;
        if ordinal >= count as usize {
            return Err(HipError(sys::hipError_t::hipErrorInvalidDevice));
        }
        result::device::set(ordinal as i32)?;
        let has_async_alloc = result::device::get_attribute(
            ordinal as i32,
            sys::hipDeviceAttribute_t::hipDeviceAttributeMemoryPoolsSupported,
        )
        .map(|value| value > 0)
        .unwrap_or(false);
        Ok(Arc::new(Self {
            ordinal,
            has_async_alloc,
            num_streams: AtomicUsize::new(0),
            error_state: AtomicU32::new(0),
            default_stream: Mutex::new(None),
            per_thread_stream: Mutex::new(None),
        }))
    }

    /// The device ordinal.
    pub fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Makes this context's device current on the calling thread.
    pub fn bind_to_thread(&self) -> Result<(), HipError> {
        result::device::set(self.ordinal as i32)
    }

    /// The device name reported by the runtime.
    pub fn device_name(&self) -> Result<String, HipError> {
        result::device::get_name(self.ordinal as i32)
    }

    /// The HIP runtime version of the installed runtime.
    pub fn runtime_version(&self) -> Result<i32, HipError> {
        result::runtime_version()
    }

    /// Device properties (`hipDeviceProp_tR0600`).
    pub fn device_properties(&self) -> Result<sys::hipDeviceProp_tR0600, HipError> {
        self.bind_to_thread()?;
        result::device::get_properties(self.ordinal as i32)
    }

    /// Whether the device supports stream-ordered memory pools.
    pub fn has_async_alloc(&self) -> bool {
        self.has_async_alloc
    }

    /// Free and total device memory in bytes.
    pub fn mem_get_info(&self) -> Result<(usize, usize), HipError> {
        self.bind_to_thread()?;
        result::mem_get_info()
    }

    /// Blocks until all work on the device completes.
    pub fn synchronize(&self) -> Result<(), HipError> {
        self.bind_to_thread()?;
        result::device::synchronize()
    }

    /// Whether multiple owned streams have been created.
    pub fn is_in_multi_stream_mode(&self) -> bool {
        self.num_streams.load(Ordering::Relaxed) > 0
    }

    /// Whether slices participate in cross-stream event tracking.
    pub fn is_managing_stream_synchronization(&self) -> bool {
        self.is_in_multi_stream_mode()
    }

    /// Returns and clears any error deferred from a `Drop` implementation.
    pub fn check_err(&self) -> Result<(), HipError> {
        let error = self.error_state.swap(0, Ordering::Relaxed);
        if error == 0 {
            Ok(())
        } else {
            Err(HipError(unsafe {
                std::mem::transmute::<u32, sys::hipError_t>(error)
            }))
        }
    }

    /// Stores an error for later inspection by [`HipContext::check_err`].
    pub fn record_err<T>(&self, result: Result<T, HipError>) {
        if let Err(error) = result {
            self.error_state.store(error.0 as u32, Ordering::Relaxed);
        }
    }

    /// The null (default) stream.
    pub fn default_stream(self: &Arc<Self>) -> Arc<HipStream> {
        self.cached_stream(&self.default_stream, std::ptr::null_mut())
    }

    /// The per-thread stream (`hipStreamPerThread`).
    pub fn per_thread_stream(self: &Arc<Self>) -> Arc<HipStream> {
        let per_thread = std::ptr::without_provenance_mut(2);
        self.cached_stream(&self.per_thread_stream, per_thread)
    }

    fn cached_stream(
        self: &Arc<Self>,
        slot: &Mutex<Option<Weak<HipStream>>>,
        stream: sys::hipStream_t,
    ) -> Arc<HipStream> {
        let mut slot = slot.lock().expect("stream cache poisoned");
        if let Some(existing) = slot.as_ref().and_then(Weak::upgrade) {
            return existing;
        }
        let created = Arc::new(HipStream {
            stream,
            ctx: self.clone(),
            owned: false,
        });
        *slot = Some(Arc::downgrade(&created));
        created
    }

    /// Creates a non-blocking stream.
    ///
    /// The first owned stream synchronizes the device, so slices allocated
    /// before multi-stream mode are safe without event tracking.
    pub fn new_stream(self: &Arc<Self>) -> Result<Arc<HipStream>, HipError> {
        self.new_stream_with_flags(sys::hipStreamNonBlocking)
    }

    /// Creates a stream with the given `hipStreamCreateWithFlags` flags.
    pub fn new_stream_with_flags(self: &Arc<Self>, flags: u32) -> Result<Arc<HipStream>, HipError> {
        self.bind_to_thread()?;
        let stream = result::stream::create_with_flags(flags)?;
        if self.num_streams.fetch_add(1, Ordering::Relaxed) == 0 {
            result::device::synchronize()?;
        }
        Ok(Arc::new(HipStream {
            stream,
            ctx: self.clone(),
            owned: true,
        }))
    }

    /// Creates a stream with the given flags and priority.
    pub fn new_stream_with_priority(
        self: &Arc<Self>,
        flags: u32,
        priority: i32,
    ) -> Result<Arc<HipStream>, HipError> {
        self.bind_to_thread()?;
        let stream = result::stream::create_with_priority(flags, priority)?;
        if self.num_streams.fetch_add(1, Ordering::Relaxed) == 0 {
            result::device::synchronize()?;
        }
        Ok(Arc::new(HipStream {
            stream,
            ctx: self.clone(),
            owned: true,
        }))
    }

    /// Wraps a stream owned by another library without taking ownership.
    ///
    /// # Safety
    ///
    /// `stream` must belong to this device and stay alive while the wrapper
    /// or anything retaining it is used.
    pub unsafe fn wrap_borrowed_stream(
        self: &Arc<Self>,
        stream: sys::hipStream_t,
    ) -> Arc<HipStream> {
        Arc::new(HipStream {
            stream,
            ctx: self.clone(),
            owned: false,
        })
    }

    /// Creates an event. `None` uses `hipEventDisableTiming`.
    pub fn new_event(self: &Arc<Self>, flags: Option<u32>) -> Result<HipEvent, HipError> {
        self.bind_to_thread()?;
        let flags = flags.unwrap_or(sys::hipEventDisableTiming);
        let event = result::event::create_with_flags(flags)?;
        Ok(HipEvent {
            event,
            ctx: self.clone(),
        })
    }

    /// Allocates page-locked host memory with write-combined flags.
    ///
    /// # Safety
    ///
    /// The returned memory is uninitialized.
    pub unsafe fn alloc_pinned<T: DeviceRepr>(
        self: &Arc<Self>,
        len: usize,
    ) -> Result<PinnedHostSlice<T>, HipError> {
        unsafe { self.alloc_pinned_with_flags(len, sys::hipHostMallocWriteCombined) }
    }

    /// Allocates page-locked host memory with explicit `hipHostMalloc` flags.
    ///
    /// # Safety
    ///
    /// The returned memory is uninitialized.
    pub unsafe fn alloc_pinned_with_flags<T: DeviceRepr>(
        self: &Arc<Self>,
        len: usize,
        flags: u32,
    ) -> Result<PinnedHostSlice<T>, HipError> {
        self.bind_to_thread()?;
        let bytes = len
            .checked_mul(std::mem::size_of::<T>())
            .ok_or(HipError(sys::hipError_t::hipErrorInvalidValue))?;
        let event = self.new_event(Some(sys::hipEventBlockingSync))?;
        let ptr = unsafe { result::malloc_host(bytes, flags) }? as *mut T;
        Ok(PinnedHostSlice { ptr, len, event })
    }

    /// Loads a code object as a module.
    pub fn load_module(
        self: &Arc<Self>,
        code: impl Into<CodeObject>,
    ) -> Result<Arc<HipModule>, HipError> {
        self.bind_to_thread()?;
        match code.into() {
            CodeObject::Bytes(bytes) => {
                #[cfg(any(
                    feature = "rocm-07200",
                    feature = "rocm-07140",
                    feature = "rocm-10000",
                    feature = "rocm-10100",
                    feature = "rocm-10200"
                ))]
                {
                    let library = unsafe { result::library::load_data(bytes.as_ptr().cast()) }?;
                    Ok(Arc::new(HipModule {
                        ctx: self.clone(),
                        kind: ModuleKind::Library(library),
                        image: Some(bytes),
                    }))
                }
                #[cfg(not(any(
                    feature = "rocm-07200",
                    feature = "rocm-07140",
                    feature = "rocm-10000",
                    feature = "rocm-10100",
                    feature = "rocm-10200"
                )))]
                {
                    let module = unsafe { result::module::load_data(bytes.as_ptr().cast()) }?;
                    Ok(Arc::new(HipModule {
                        ctx: self.clone(),
                        kind: ModuleKind::Module(module),
                        image: Some(bytes),
                    }))
                }
            }
            CodeObject::File(path) => {
                let path = path
                    .to_str()
                    .ok_or(HipError(sys::hipError_t::hipErrorInvalidValue))?;
                #[cfg(any(
                    feature = "rocm-07200",
                    feature = "rocm-07140",
                    feature = "rocm-10000",
                    feature = "rocm-10100",
                    feature = "rocm-10200"
                ))]
                {
                    let library = result::library::load_from_file(path)?;
                    Ok(Arc::new(HipModule {
                        ctx: self.clone(),
                        kind: ModuleKind::Library(library),
                        image: None,
                    }))
                }
                #[cfg(not(any(
                    feature = "rocm-07200",
                    feature = "rocm-07140",
                    feature = "rocm-10000",
                    feature = "rocm-10100",
                    feature = "rocm-10200"
                )))]
                {
                    let module = result::module::load(path)?;
                    Ok(Arc::new(HipModule {
                        ctx: self.clone(),
                        kind: ModuleKind::Module(module),
                        image: None,
                    }))
                }
            }
            CodeObject::Src(src) => self.load_module_from_src(src),
        }
    }

    fn load_module_from_src(self: &Arc<Self>, src: String) -> Result<Arc<HipModule>, HipError> {
        #[cfg(feature = "hiprtc")]
        {
            let object = crate::hiprtc::safe::compile_for_device(self, src.as_str(), &[])
                .map_err(|_| HipError(sys::hipError_t::hipErrorInvalidValue))?;
            self.load_module(object)
        }
        #[cfg(not(feature = "hiprtc"))]
        {
            let _ = src;
            Err(HipError(sys::hipError_t::hipErrorInvalidValue))
        }
    }
}

/// A code object accepted by [`HipContext::load_module`].
#[derive(Debug, Clone)]
pub enum CodeObject {
    /// Precompiled AMDGPU code-object bytes.
    Bytes(Vec<u8>),
    /// HIP C++ source, compiled with hipRTC when that feature is enabled.
    Src(String),
    /// Path to a code object or fat binary.
    File(PathBuf),
}

impl From<Vec<u8>> for CodeObject {
    fn from(value: Vec<u8>) -> Self {
        Self::Bytes(value)
    }
}

impl From<&[u8]> for CodeObject {
    fn from(value: &[u8]) -> Self {
        Self::Bytes(value.to_vec())
    }
}

impl From<PathBuf> for CodeObject {
    fn from(value: PathBuf) -> Self {
        Self::File(value)
    }
}

impl From<&Path> for CodeObject {
    fn from(value: &Path) -> Self {
        Self::File(value.to_path_buf())
    }
}

/// Work submission handle. Work is asynchronous with respect to the host.
#[derive(Debug)]
pub struct HipStream {
    pub(crate) stream: sys::hipStream_t,
    pub(crate) ctx: Arc<HipContext>,
    pub(crate) owned: bool,
}

unsafe impl Send for HipStream {}
unsafe impl Sync for HipStream {}

impl PartialEq for HipStream {
    fn eq(&self, other: &Self) -> bool {
        self.stream == other.stream && self.ctx == other.ctx
    }
}

impl Eq for HipStream {}

impl Drop for HipStream {
    fn drop(&mut self) {
        if !self.owned {
            return;
        }
        self.ctx.record_err(self.ctx.bind_to_thread());
        self.ctx.num_streams.fetch_sub(1, Ordering::Relaxed);
        let stream = std::mem::replace(&mut self.stream, std::ptr::null_mut());
        if !stream.is_null() {
            self.ctx
                .record_err(unsafe { result::stream::destroy(stream) });
        }
    }
}

impl HipStream {
    /// The raw stream handle.
    pub fn hip_stream(&self) -> sys::hipStream_t {
        self.stream
    }

    /// The owning context.
    pub fn context(&self) -> &Arc<HipContext> {
        &self.ctx
    }

    /// The device ordinal.
    pub fn ordinal(&self) -> usize {
        self.ctx.ordinal
    }

    /// Blocks until all work on this stream completes.
    pub fn synchronize(&self) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::stream::synchronize(self.stream) }
    }

    /// Returns `Ok(())` when all work has completed.
    pub fn query(&self) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::stream::query(self.stream) }
    }

    /// Makes this stream wait for `event`.
    pub fn wait(&self, event: &HipEvent) -> Result<(), HipError> {
        if self.ctx != event.ctx {
            return Err(HipError(sys::hipError_t::hipErrorInvalidHandle));
        }
        self.ctx.bind_to_thread()?;
        unsafe { result::stream::wait_event(self.stream, event.event, 0) }
    }

    /// Records an event on this stream.
    pub fn record_event(&self, flags: Option<u32>) -> Result<HipEvent, HipError> {
        let event = self.ctx.new_event(flags)?;
        event.record(self)?;
        Ok(event)
    }

    /// Allocates `len` uninitialized elements of `T`.
    ///
    /// # Safety
    ///
    /// The returned memory is uninitialized.
    pub unsafe fn alloc<T: DeviceRepr>(
        self: &Arc<Self>,
        len: usize,
    ) -> Result<HipSlice<T>, HipError> {
        self.ctx.bind_to_thread()?;
        let bytes = len
            .checked_mul(std::mem::size_of::<T>())
            .ok_or(HipError(sys::hipError_t::hipErrorInvalidValue))?;
        let ptr = if self.ctx.has_async_alloc {
            unsafe { result::malloc_async(self.stream, bytes) }?
        } else {
            unsafe { result::malloc(bytes) }?
        };
        let (read, write) = if self.ctx.is_managing_stream_synchronization() {
            (
                Some(self.ctx.new_event(None)?),
                Some(self.ctx.new_event(None)?),
            )
        } else {
            (None, None)
        };
        Ok(HipSlice {
            ptr,
            len,
            read,
            write,
            stream: self.clone(),
            marker: PhantomData,
        })
    }

    /// Allocates a zero-length slice.
    pub fn null<T: DeviceRepr>(self: &Arc<Self>) -> Result<HipSlice<T>, HipError> {
        unsafe { self.alloc(0) }
    }

    /// Allocates and zeroes `len` elements of `T`.
    pub fn alloc_zeros<T: DeviceRepr + ValidAsZeroBits>(
        self: &Arc<Self>,
        len: usize,
    ) -> Result<HipSlice<T>, HipError> {
        let mut slice = unsafe { self.alloc(len) }?;
        self.memset_zeros(&mut slice)?;
        Ok(slice)
    }

    /// Zeroes an existing device buffer.
    pub fn memset_zeros<T: DeviceRepr + ValidAsZeroBits, Dst: DevicePtrMut<T>>(
        self: &Arc<Self>,
        dst: &mut Dst,
    ) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        let bytes = dst.num_bytes();
        let (ptr, _record) = dst.device_ptr_mut(self);
        unsafe { result::memset_async(ptr, 0, bytes, self.stream) }
    }

    /// Copies host data into a newly allocated device slice.
    pub fn clone_htod<T: DeviceRepr, Src: HostSlice<T> + ?Sized>(
        self: &Arc<Self>,
        src: &Src,
    ) -> Result<HipSlice<T>, HipError> {
        let mut dst = unsafe { self.alloc(src.len()) }?;
        self.memcpy_htod(src, &mut dst)?;
        Ok(dst)
    }

    /// Copies host data into an existing device buffer.
    pub fn memcpy_htod<T: DeviceRepr, Src: HostSlice<T> + ?Sized, Dst: DevicePtrMut<T>>(
        self: &Arc<Self>,
        src: &Src,
        dst: &mut Dst,
    ) -> Result<(), HipError> {
        assert!(dst.len() >= src.len());
        self.ctx.bind_to_thread()?;
        let (src, _record_src) = unsafe { src.stream_synced_slice(self) };
        let (dst, _record_dst) = dst.device_ptr_mut(self);
        unsafe {
            result::memcpy_htod_async(
                dst,
                src.as_ptr().cast(),
                std::mem::size_of_val(src),
                self.stream,
            )
        }
    }

    /// Copies device data into a new `Vec`.
    pub fn clone_dtoh<T: DeviceRepr, Src: DevicePtr<T>>(
        self: &Arc<Self>,
        src: &Src,
    ) -> Result<Vec<T>, HipError> {
        let mut dst = Vec::with_capacity(src.len());
        // SAFETY: `memcpy_dtoh` fills every element before the vector is read.
        #[allow(clippy::uninit_vec)]
        unsafe {
            dst.set_len(src.len())
        };
        self.memcpy_dtoh(src, &mut dst)?;
        Ok(dst)
    }

    /// Copies device data into an existing host buffer.
    pub fn memcpy_dtoh<T: DeviceRepr, Src: DevicePtr<T>, Dst: HostSlice<T> + ?Sized>(
        self: &Arc<Self>,
        src: &Src,
        dst: &mut Dst,
    ) -> Result<(), HipError> {
        assert!(dst.len() >= src.len());
        self.ctx.bind_to_thread()?;
        let num_bytes = src.num_bytes();
        let (src, _record_src) = src.device_ptr(self);
        let (dst, _record_dst) = unsafe { dst.stream_synced_mut_slice(self) };
        unsafe { result::memcpy_dtoh_async(dst.as_mut_ptr().cast(), src, num_bytes, self.stream) }
    }

    /// Copies between device buffers.
    pub fn memcpy_dtod<T, Src: DevicePtr<T>, Dst: DevicePtrMut<T>>(
        self: &Arc<Self>,
        src: &Src,
        dst: &mut Dst,
    ) -> Result<(), HipError> {
        assert!(dst.len() >= src.len());
        self.ctx.bind_to_thread()?;
        let bytes = src.num_bytes();
        let (src_ptr, _record_src) = src.device_ptr(self);
        let (dst_ptr, _record_dst) = dst.device_ptr_mut(self);
        unsafe { result::memcpy_dtod_async(dst_ptr, src_ptr, bytes, self.stream) }
    }

    /// Copies a device buffer into a newly allocated device buffer.
    pub fn clone_dtod<T: DeviceRepr, Src: DevicePtr<T>>(
        self: &Arc<Self>,
        src: &Src,
    ) -> Result<HipSlice<T>, HipError> {
        let mut dst = unsafe { self.alloc(src.len()) }?;
        self.memcpy_dtod(src, &mut dst)?;
        Ok(dst)
    }
}

/// A recorded point in a stream.
#[derive(Debug)]
pub struct HipEvent {
    pub(crate) event: sys::hipEvent_t,
    pub(crate) ctx: Arc<HipContext>,
}

unsafe impl Send for HipEvent {}
unsafe impl Sync for HipEvent {}

impl Drop for HipEvent {
    fn drop(&mut self) {
        self.ctx.record_err(self.ctx.bind_to_thread());
        self.ctx
            .record_err(unsafe { result::event::destroy(self.event) });
    }
}

impl HipEvent {
    /// The raw event handle.
    pub fn hip_event(&self) -> sys::hipEvent_t {
        self.event
    }

    /// The owning context.
    pub fn context(&self) -> &Arc<HipContext> {
        &self.ctx
    }

    /// Records this event on `stream`.
    pub fn record(&self, stream: &HipStream) -> Result<(), HipError> {
        if self.ctx != stream.ctx {
            return Err(HipError(sys::hipError_t::hipErrorInvalidHandle));
        }
        self.ctx.bind_to_thread()?;
        unsafe { result::event::record(self.event, stream.stream) }
    }

    /// Blocks until the event completes.
    pub fn synchronize(&self) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::event::synchronize(self.event) }
    }

    /// Milliseconds elapsed between `self` and `end`.
    pub fn elapsed_ms(&self, end: &Self) -> Result<f32, HipError> {
        if self.ctx != end.ctx {
            return Err(HipError(sys::hipError_t::hipErrorInvalidHandle));
        }
        self.ctx.bind_to_thread()?;
        self.synchronize()?;
        end.synchronize()?;
        unsafe { result::event::elapsed_time(self.event, end.event) }
    }

    /// Whether all recorded work has completed.
    pub fn is_complete(&self) -> bool {
        unsafe { result::event::query(self.event) }.is_ok()
    }

    /// Like [`HipEvent::is_complete`], but surfaces non-`NotReady` errors.
    pub fn try_is_complete(&self) -> Result<bool, HipError> {
        match unsafe { result::event::query(self.event) } {
            Ok(()) => Ok(true),
            Err(HipError(sys::hipError_t::hipErrorNotReady)) => Ok(false),
            Err(error) => Err(error),
        }
    }
}

/// Device memory owned by a [`HipStream`].
#[derive(Debug)]
pub struct HipSlice<T> {
    pub(crate) ptr: *mut std::ffi::c_void,
    pub(crate) len: usize,
    pub(crate) read: Option<HipEvent>,
    pub(crate) write: Option<HipEvent>,
    pub(crate) stream: Arc<HipStream>,
    pub(crate) marker: PhantomData<*const T>,
}

unsafe impl<T> Send for HipSlice<T> {}
unsafe impl<T> Sync for HipSlice<T> {}

impl<T> Drop for HipSlice<T> {
    fn drop(&mut self) {
        let ctx = &self.stream.ctx;
        if ctx.is_managing_stream_synchronization() {
            if let Some(read) = self.read.as_ref() {
                ctx.record_err(self.stream.wait(read));
            }
            if let Some(write) = self.write.as_ref() {
                ctx.record_err(self.stream.wait(write));
            }
        }
        if ctx.has_async_alloc {
            ctx.record_err(unsafe { result::free_async(self.ptr, self.stream.stream) });
        } else {
            ctx.record_err(self.stream.synchronize());
            ctx.record_err(unsafe { result::free(self.ptr) });
        }
    }
}

impl<T> HipSlice<T> {
    /// Number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Number of bytes.
    pub fn num_bytes(&self) -> usize {
        self.len * std::mem::size_of::<T>()
    }

    /// Whether the slice is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Device ordinal.
    pub fn ordinal(&self) -> usize {
        self.stream.ctx.ordinal
    }

    /// Owning context.
    pub fn context(&self) -> &Arc<HipContext> {
        &self.stream.ctx
    }

    /// Allocating stream.
    pub fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }

    /// The raw device pointer.
    pub fn device_ptr_raw(&self) -> *mut std::ffi::c_void {
        self.ptr
    }

    /// A read-only view of the whole slice.
    pub fn as_view(&self) -> HipView<'_, T> {
        HipView {
            ptr: self.ptr,
            len: self.len,
            read: &self.read,
            write: &self.write,
            stream: &self.stream,
            marker: PhantomData,
        }
    }

    /// A mutable view of the whole slice.
    pub fn as_view_mut(&mut self) -> HipViewMut<'_, T> {
        HipViewMut {
            ptr: self.ptr,
            len: self.len,
            read: &self.read,
            write: &self.write,
            stream: &self.stream,
            marker: PhantomData,
        }
    }

    /// A view into `range`, if it lies within the slice.
    pub fn try_slice<R: RangeBounds<usize>>(&self, range: R) -> Option<HipView<'_, T>> {
        let (start, end) = bounds_to_range(range, self.len)?;
        Some(HipView {
            ptr: unsafe { self.ptr.cast::<u8>().add(start * std::mem::size_of::<T>()) }.cast(),
            len: end - start,
            read: &self.read,
            write: &self.write,
            stream: &self.stream,
            marker: PhantomData,
        })
    }

    /// A mutable view into `range`, if it lies within the slice.
    pub fn try_slice_mut<R: RangeBounds<usize>>(&mut self, range: R) -> Option<HipViewMut<'_, T>> {
        let (start, end) = bounds_to_range(range, self.len)?;
        Some(HipViewMut {
            ptr: unsafe { self.ptr.cast::<u8>().add(start * std::mem::size_of::<T>()) }.cast(),
            len: end - start,
            read: &self.read,
            write: &self.write,
            stream: &self.stream,
            marker: PhantomData,
        })
    }
}

impl<T: DeviceRepr> HipSlice<T> {
    /// Clones the device buffer.
    pub fn try_clone(&self) -> Result<Self, HipError> {
        self.stream.clone_dtod(self)
    }
}

impl<T: DeviceRepr> Clone for HipSlice<T> {
    fn clone(&self) -> Self {
        self.try_clone().expect("device-to-device clone failed")
    }
}

/// `&[T]` on the device.
#[derive(Debug)]
pub struct HipView<'a, T> {
    pub(crate) ptr: *mut std::ffi::c_void,
    pub(crate) len: usize,
    pub(crate) read: &'a Option<HipEvent>,
    pub(crate) write: &'a Option<HipEvent>,
    pub(crate) stream: &'a Arc<HipStream>,
    marker: PhantomData<&'a [T]>,
}

impl<'a, T> HipView<'a, T> {
    /// Number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the view is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// A sub-view into `range`.
    pub fn try_slice<R: RangeBounds<usize>>(&self, range: R) -> Option<HipView<'_, T>> {
        let (start, end) = bounds_to_range(range, self.len)?;
        Some(HipView {
            ptr: unsafe { self.ptr.cast::<u8>().add(start * std::mem::size_of::<T>()) }.cast(),
            len: end - start,
            read: self.read,
            write: self.write,
            stream: self.stream,
            marker: PhantomData,
        })
    }
}

/// `&mut [T]` on the device.
#[derive(Debug)]
pub struct HipViewMut<'a, T> {
    pub(crate) ptr: *mut std::ffi::c_void,
    pub(crate) len: usize,
    pub(crate) read: &'a Option<HipEvent>,
    pub(crate) write: &'a Option<HipEvent>,
    pub(crate) stream: &'a Arc<HipStream>,
    marker: PhantomData<&'a mut [T]>,
}

impl<'a, T> HipViewMut<'a, T> {
    /// Number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the view is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Downgrades to a read-only view.
    pub fn as_view(&self) -> HipView<'_, T> {
        HipView {
            ptr: self.ptr,
            len: self.len,
            read: self.read,
            write: self.write,
            stream: self.stream,
            marker: PhantomData,
        }
    }

    /// Downgrades to a read-only view with the original lifetime.
    pub fn into_view(self) -> HipView<'a, T> {
        HipView {
            ptr: self.ptr,
            len: self.len,
            read: self.read,
            write: self.write,
            stream: self.stream,
            marker: PhantomData,
        }
    }

    /// A mutable sub-view into `range`.
    pub fn try_slice_mut<R: RangeBounds<usize>>(&mut self, range: R) -> Option<HipViewMut<'_, T>> {
        let (start, end) = bounds_to_range(range, self.len)?;
        Some(HipViewMut {
            ptr: unsafe { self.ptr.cast::<u8>().add(start * std::mem::size_of::<T>()) }.cast(),
            len: end - start,
            read: self.read,
            write: self.write,
            stream: self.stream,
            marker: PhantomData,
        })
    }
}

fn bounds_to_range<R: RangeBounds<usize>>(range: R, len: usize) -> Option<(usize, usize)> {
    let start = match range.start_bound() {
        Bound::Included(&start) => start,
        Bound::Excluded(&start) => start.checked_add(1)?,
        Bound::Unbounded => 0,
    };
    let end = match range.end_bound() {
        Bound::Included(&end) => end.checked_add(1)?,
        Bound::Excluded(&end) => end,
        Bound::Unbounded => len,
    };
    (start <= end && end <= len).then_some((start, end))
}

/// A deferred synchronization action, taken when a raw pointer is handed out.
#[derive(Debug)]
#[must_use]
pub enum SyncOnDrop<'a> {
    /// Record the stream's work into the event on drop.
    Record(Option<(&'a HipEvent, &'a HipStream)>),
    /// Synchronize the stream on drop.
    Sync(Option<&'a HipStream>),
}

impl<'a> SyncOnDrop<'a> {
    /// Records `event` on `stream` when dropped.
    pub fn record_event(event: &'a Option<HipEvent>, stream: &'a HipStream) -> Self {
        SyncOnDrop::Record(event.as_ref().map(|event| (event, stream)))
    }

    /// Synchronizes `stream` when dropped.
    pub fn sync_stream(stream: &'a HipStream) -> Self {
        SyncOnDrop::Sync(Some(stream))
    }
}

impl Drop for SyncOnDrop<'_> {
    fn drop(&mut self) {
        match self {
            SyncOnDrop::Record(target) => {
                if let Some((event, stream)) = std::mem::take(target)
                    && stream.ctx.is_managing_stream_synchronization()
                {
                    stream.ctx.record_err(event.record(stream));
                }
            }
            SyncOnDrop::Sync(target) => {
                if let Some(stream) = std::mem::take(target) {
                    stream.ctx.record_err(stream.synchronize());
                }
            }
        }
    }
}

/// Common interface for [`HipSlice`], [`HipView`], and [`HipViewMut`].
pub trait DeviceSlice<T> {
    fn len(&self) -> usize;
    fn num_bytes(&self) -> usize {
        self.len() * std::mem::size_of::<T>()
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn stream(&self) -> &Arc<HipStream>;
}

impl<T> DeviceSlice<T> for HipSlice<T> {
    fn len(&self) -> usize {
        self.len
    }
    fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }
}

impl<T> DeviceSlice<T> for HipView<'_, T> {
    fn len(&self) -> usize {
        self.len
    }
    fn stream(&self) -> &Arc<HipStream> {
        self.stream
    }
}

impl<T> DeviceSlice<T> for HipViewMut<'_, T> {
    fn len(&self) -> usize {
        self.len
    }
    fn stream(&self) -> &Arc<HipStream> {
        self.stream
    }
}

/// Read access to device memory.
pub trait DevicePtr<T>: DeviceSlice<T> {
    /// Returns the pointer and a drop guard that records read access.
    fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut std::ffi::c_void, SyncOnDrop<'a>);
}

impl<T> DevicePtr<T> for HipSlice<T> {
    fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        if self.stream.context().is_managing_stream_synchronization()
            && let Some(write) = self.write.as_ref()
        {
            stream.ctx.record_err(stream.wait(write));
        }
        (self.ptr, SyncOnDrop::record_event(&self.read, stream))
    }
}

impl<T> DevicePtr<T> for HipView<'_, T> {
    fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        if self.stream.context().is_managing_stream_synchronization()
            && let Some(write) = self.write.as_ref()
        {
            stream.ctx.record_err(stream.wait(write));
        }
        (self.ptr, SyncOnDrop::record_event(self.read, stream))
    }
}

impl<T> DevicePtr<T> for HipViewMut<'_, T> {
    fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        if self.stream.context().is_managing_stream_synchronization()
            && let Some(write) = self.write.as_ref()
        {
            stream.ctx.record_err(stream.wait(write));
        }
        (self.ptr, SyncOnDrop::record_event(self.read, stream))
    }
}

/// Write access to device memory.
pub trait DevicePtrMut<T>: DeviceSlice<T> {
    /// Returns the pointer and a drop guard that records write access.
    fn device_ptr_mut<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (*mut std::ffi::c_void, SyncOnDrop<'a>);
}

impl<T> DevicePtrMut<T> for HipSlice<T> {
    fn device_ptr_mut<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        if self.stream.context().is_managing_stream_synchronization() {
            if let Some(read) = self.read.as_ref() {
                stream.ctx.record_err(stream.wait(read));
            }
            if let Some(write) = self.write.as_ref() {
                stream.ctx.record_err(stream.wait(write));
            }
        }
        (self.ptr, SyncOnDrop::record_event(&self.write, stream))
    }
}

impl<T> DevicePtrMut<T> for HipViewMut<'_, T> {
    fn device_ptr_mut<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        if self.stream.context().is_managing_stream_synchronization() {
            if let Some(read) = self.read.as_ref() {
                stream.ctx.record_err(stream.wait(read));
            }
            if let Some(write) = self.write.as_ref() {
                stream.ctx.record_err(stream.wait(write));
            }
        }
        (self.ptr, SyncOnDrop::record_event(self.write, stream))
    }
}

/// Host-side data accepted by copy operations.
pub trait HostSlice<T> {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// # Safety
    ///
    /// The returned slice must only be used with `stream`.
    unsafe fn stream_synced_slice<'a>(&'a self, stream: &'a HipStream)
    -> (&'a [T], SyncOnDrop<'a>);

    /// # Safety
    ///
    /// The returned slice must only be used with `stream`.
    unsafe fn stream_synced_mut_slice<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (&'a mut [T], SyncOnDrop<'a>);
}

impl<T, const N: usize> HostSlice<T> for [T; N] {
    fn len(&self) -> usize {
        N
    }
    unsafe fn stream_synced_slice<'a>(
        &'a self,
        _stream: &'a HipStream,
    ) -> (&'a [T], SyncOnDrop<'a>) {
        (self, SyncOnDrop::Sync(None))
    }
    unsafe fn stream_synced_mut_slice<'a>(
        &'a mut self,
        _stream: &'a HipStream,
    ) -> (&'a mut [T], SyncOnDrop<'a>) {
        (self, SyncOnDrop::Sync(None))
    }
}

impl<T> HostSlice<T> for [T] {
    fn len(&self) -> usize {
        self.len()
    }
    unsafe fn stream_synced_slice<'a>(
        &'a self,
        _stream: &'a HipStream,
    ) -> (&'a [T], SyncOnDrop<'a>) {
        (self, SyncOnDrop::Sync(None))
    }
    unsafe fn stream_synced_mut_slice<'a>(
        &'a mut self,
        _stream: &'a HipStream,
    ) -> (&'a mut [T], SyncOnDrop<'a>) {
        (self, SyncOnDrop::Sync(None))
    }
}

impl<T> HostSlice<T> for Vec<T> {
    fn len(&self) -> usize {
        self.len()
    }
    unsafe fn stream_synced_slice<'a>(
        &'a self,
        _stream: &'a HipStream,
    ) -> (&'a [T], SyncOnDrop<'a>) {
        (self, SyncOnDrop::Sync(None))
    }
    unsafe fn stream_synced_mut_slice<'a>(
        &'a mut self,
        _stream: &'a HipStream,
    ) -> (&'a mut [T], SyncOnDrop<'a>) {
        (self, SyncOnDrop::Sync(None))
    }
}

/// Page-locked host memory allocated by the HIP runtime.
#[derive(Debug)]
pub struct PinnedHostSlice<T> {
    pub(crate) ptr: *mut T,
    pub(crate) len: usize,
    pub(crate) event: HipEvent,
}

unsafe impl<T> Send for PinnedHostSlice<T> {}
unsafe impl<T> Sync for PinnedHostSlice<T> {}

impl<T> Drop for PinnedHostSlice<T> {
    fn drop(&mut self) {
        let ctx = &self.event.ctx;
        ctx.record_err(self.event.synchronize());
        ctx.record_err(unsafe { result::free_host(self.ptr.cast()) });
    }
}

impl<T> PinnedHostSlice<T> {
    /// The context this was allocated in.
    pub fn context(&self) -> &Arc<HipContext> {
        &self.event.ctx
    }

    /// Number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Number of bytes.
    pub fn num_bytes(&self) -> usize {
        self.len * std::mem::size_of::<T>()
    }

    /// Whether the slice is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T: ValidAsZeroBits> PinnedHostSlice<T> {
    /// Waits for scheduled work, then returns the host pointer.
    pub fn as_ptr(&self) -> Result<*const T, HipError> {
        self.event.synchronize()?;
        Ok(self.ptr)
    }

    /// Waits for scheduled work, then returns the mutable host pointer.
    pub fn as_mut_ptr(&mut self) -> Result<*mut T, HipError> {
        self.event.synchronize()?;
        Ok(self.ptr)
    }

    /// Waits for scheduled work, then returns the host slice.
    pub fn as_slice(&self) -> Result<&[T], HipError> {
        self.event.synchronize()?;
        Ok(unsafe { std::slice::from_raw_parts(self.ptr, self.len) })
    }

    /// Waits for scheduled work, then returns the mutable host slice.
    pub fn as_mut_slice(&mut self) -> Result<&mut [T], HipError> {
        self.event.synchronize()?;
        Ok(unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) })
    }
}

impl<T> HostSlice<T> for PinnedHostSlice<T> {
    fn len(&self) -> usize {
        self.len
    }

    unsafe fn stream_synced_slice<'a>(
        &'a self,
        stream: &'a HipStream,
    ) -> (&'a [T], SyncOnDrop<'a>) {
        stream.ctx.record_err(stream.wait(&self.event));
        (
            unsafe { std::slice::from_raw_parts(self.ptr, self.len) },
            SyncOnDrop::Record(Some((&self.event, stream))),
        )
    }

    unsafe fn stream_synced_mut_slice<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (&'a mut [T], SyncOnDrop<'a>) {
        stream.ctx.record_err(stream.wait(&self.event));
        (
            unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) },
            SyncOnDrop::Record(Some((&self.event, stream))),
        )
    }
}

/// Types for which all-zero bits form a valid value.
///
/// # Safety
///
/// Implementors must be valid when every bit is zero.
pub unsafe trait ValidAsZeroBits {}

macro_rules! valid_as_zero {
    ($($ty:ty),* $(,)?) => {
        $(unsafe impl ValidAsZeroBits for $ty {})*
    };
}

valid_as_zero!(
    bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64,
);
#[cfg(feature = "f16")]
valid_as_zero!(half::f16, half::bf16);
unsafe impl<T: ValidAsZeroBits, const N: usize> ValidAsZeroBits for [T; N] {}

/// A loaded code object.
#[derive(Debug)]
pub struct HipModule {
    pub(crate) ctx: Arc<HipContext>,
    pub(crate) kind: ModuleKind,
    /// Backing image; hipLibraryLoadData does not copy it.
    pub(crate) image: Option<Vec<u8>>,
}

unsafe impl Send for HipModule {}
unsafe impl Sync for HipModule {}

#[derive(Debug)]
pub(crate) enum ModuleKind {
    #[cfg(not(any(
        feature = "rocm-07200",
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10100",
        feature = "rocm-10200"
    )))]
    Module(sys::hipModule_t),
    #[cfg(any(
        feature = "rocm-07200",
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10100",
        feature = "rocm-10200"
    ))]
    Library(sys::hipLibrary_t),
}

impl Drop for HipModule {
    fn drop(&mut self) {
        self.ctx.record_err(self.ctx.bind_to_thread());
        match &self.kind {
            #[cfg(not(any(
                feature = "rocm-07200",
                feature = "rocm-07140",
                feature = "rocm-10000",
                feature = "rocm-10100",
                feature = "rocm-10200"
            )))]
            ModuleKind::Module(module) => {
                self.ctx
                    .record_err(unsafe { result::module::unload(*module) });
            }
            #[cfg(any(
                feature = "rocm-07200",
                feature = "rocm-07140",
                feature = "rocm-10000",
                feature = "rocm-10100",
                feature = "rocm-10200"
            ))]
            ModuleKind::Library(library) => {
                self.ctx
                    .record_err(unsafe { result::library::unload(*library) });
            }
        }
    }
}

impl HipModule {
    /// The context this module belongs to.
    pub fn context(&self) -> &Arc<HipContext> {
        &self.ctx
    }

    /// The code object image backing this module, when it was loaded from memory.
    pub fn image(&self) -> Option<&[u8]> {
        self.image.as_deref()
    }

    /// Loads a kernel by name.
    pub fn load_function(self: &Arc<Self>, name: &str) -> Result<HipFunction, HipError> {
        self.ctx.bind_to_thread()?;
        match &self.kind {
            #[cfg(not(any(
                feature = "rocm-07200",
                feature = "rocm-07140",
                feature = "rocm-10000",
                feature = "rocm-10100",
                feature = "rocm-10200"
            )))]
            ModuleKind::Module(module) => {
                let function = unsafe { result::module::get_function(*module, name) }?;
                Ok(HipFunction {
                    ctx: self.ctx.clone(),
                    module: self.clone(),
                    name: name.to_string(),
                    function,
                })
            }
            #[cfg(any(
                feature = "rocm-07140",
                feature = "rocm-10000",
                feature = "rocm-10100",
                feature = "rocm-10200"
            ))]
            ModuleKind::Library(library) => {
                let kernel = unsafe { result::library::get_kernel(*library, name) }?;
                let function = unsafe { result::kernel::get_function(kernel) }?;
                Ok(HipFunction {
                    ctx: self.ctx.clone(),
                    module: self.clone(),
                    name: name.to_string(),
                    kernel,
                    function,
                })
            }
            #[cfg(feature = "rocm-07200")]
            ModuleKind::Library(_) => {
                let _ = name;
                Err(HipError(sys::hipError_t::hipErrorNotSupported))
            }
        }
    }
}

/// A kernel loaded from a module.
#[derive(Debug)]
pub struct HipFunction {
    pub(crate) ctx: Arc<HipContext>,
    pub(crate) module: Arc<HipModule>,
    pub(crate) name: String,
    /// Present under both routing modes; used for attributes.
    pub(crate) function: sys::hipFunction_t,
    /// Present when the new `hipKernel*` family is compiled in.
    #[cfg(any(
        feature = "rocm-07200",
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10100",
        feature = "rocm-10200"
    ))]
    pub(crate) kernel: sys::hipKernel_t,
}

unsafe impl Send for HipFunction {}
unsafe impl Sync for HipFunction {}

impl HipFunction {
    /// The kernel name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The module this function was loaded from.
    pub fn module(&self) -> &Arc<HipModule> {
        &self.module
    }

    /// The owning context.
    pub fn context(&self) -> &Arc<HipContext> {
        &self.ctx
    }

    /// The raw function handle.
    pub fn hip_function(&self) -> sys::hipFunction_t {
        self.function
    }

    /// Read a function attribute.
    pub fn get_attribute(&self, attribute: sys::hipFunction_attribute) -> Result<i32, HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::function::get_attribute(self.function, attribute) }
    }

    /// Set a function attribute.
    pub fn set_attribute(
        &self,
        attribute: sys::hipFuncAttribute,
        value: i32,
    ) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::function::set_attribute(self.function, attribute, value) }
    }

    /// Read all function attributes.
    pub fn get_attributes(&self) -> Result<sys::hipFuncAttributes, HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::function::get_attributes(self.function) }
    }

    /// Set the preferred cache configuration.
    pub fn set_cache_config(&self, config: sys::hipFuncCache_t) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::function::set_cache_config(self.function, config) }
    }

    /// Set the shared-memory bank configuration.
    pub fn set_shared_mem_config(&self, config: sys::hipSharedMemConfig) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::function::set_shared_mem_config(self.function, config) }
    }
}
