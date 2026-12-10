//! Unified (managed) memory.
//!
//! AMD managed memory is NUMA-based: `hipMemPrefetchAsync` and the
//! `hipMemAdvise` family are the levers that matter. The types here mirror
//! the slice/memory model of [`super::HipSlice`] but expose those controls.

use crate::hip::{
    result::{self, HipError},
    sys,
};
use crate::types::DeviceRepr;
use std::{
    marker::PhantomData,
    ops::{Bound, RangeBounds},
    sync::Arc,
};

use super::{
    DevicePtr, DevicePtrMut, DeviceSlice, HipContext, HipEvent, HipStream, HostSlice, LaunchArgs,
    PushKernelArg, SyncOnDrop,
};

/// Managed memory accessible from both host and device.
#[derive(Debug)]
pub struct UnifiedSlice<T> {
    pub(crate) ctx: Arc<HipContext>,
    pub(crate) stream: Arc<HipStream>,
    pub(crate) ptr: *mut std::ffi::c_void,
    pub(crate) len: usize,
    pub(crate) attach_mode: u32,
    pub(crate) event: HipEvent,
    pub(crate) marker: PhantomData<*const T>,
}

unsafe impl<T> Send for UnifiedSlice<T> {}
unsafe impl<T> Sync for UnifiedSlice<T> {}

impl<T> Drop for UnifiedSlice<T> {
    fn drop(&mut self) {
        self.ctx.record_err(self.event.synchronize());
        self.ctx.record_err(unsafe { result::free(self.ptr) });
    }
}

impl HipContext {
    /// Allocates managed memory.
    ///
    /// `attach_global` selects `hipMemAttachGlobal` (true) or
    /// `hipMemAttachHost` (false).
    ///
    /// # Safety
    ///
    /// The returned memory is uninitialized.
    pub unsafe fn alloc_unified<T: DeviceRepr>(
        self: &Arc<Self>,
        len: usize,
        attach_global: bool,
    ) -> Result<UnifiedSlice<T>, HipError> {
        let managed = result::device::get_attribute(
            self.ordinal as i32,
            sys::hipDeviceAttribute_t::hipDeviceAttributeManagedMemory,
        )?;
        if managed == 0 {
            return Err(HipError(sys::hipError_t::hipErrorNotSupported));
        }
        let attach_mode = if attach_global {
            sys::hipMemAttachGlobal
        } else {
            sys::hipMemAttachHost
        };
        self.bind_to_thread()?;
        let bytes = len
            .checked_mul(std::mem::size_of::<T>())
            .ok_or(HipError(sys::hipError_t::hipErrorInvalidValue))?;
        let stream = self.default_stream();
        let event = self.new_event(Some(sys::hipEventBlockingSync))?;
        let ptr = unsafe { result::malloc_managed(bytes, attach_mode) }?;
        Ok(UnifiedSlice {
            ctx: self.clone(),
            stream,
            ptr,
            len,
            attach_mode,
            event,
            marker: PhantomData,
        })
    }
}

impl<T> UnifiedSlice<T> {
    /// Number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the slice is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Number of bytes.
    pub fn num_bytes(&self) -> usize {
        self.len * std::mem::size_of::<T>()
    }

    /// The current attach mode (`hipMemAttachGlobal` or `hipMemAttachHost`).
    pub fn attach_mode(&self) -> u32 {
        self.attach_mode
    }

    /// The owning context.
    pub fn context(&self) -> &Arc<HipContext> {
        &self.ctx
    }

    /// The raw pointer.
    pub fn ptr(&self) -> *mut std::ffi::c_void {
        self.ptr
    }

    /// Re-attaches this range to `stream`.
    ///
    /// HIP documents `hipStreamAttachMemAsync` as a no-op on AMD, and some
    /// ROCm releases reject `hipMemAttachSingle` with `hipErrorInvalidValue`.
    /// On failure, the previous stream and mode are retained.
    pub fn attach(&mut self, stream: &Arc<HipStream>, flags: u32) -> Result<(), HipError> {
        self.event.synchronize()?;
        unsafe {
            result::stream_attach_mem_async(stream.hip_stream(), self.ptr, self.num_bytes(), flags)
        }?;
        self.stream = stream.clone();
        self.attach_mode = flags;
        Ok(())
    }

    /// Prefetches the range to the owning device.
    ///
    /// HIP has no host-NUMA prefetch target; `hipMemPrefetchAsync` always
    /// takes a device ordinal, including for `hipMemAttachHost` ranges.
    pub fn prefetch(&self) -> Result<(), HipError> {
        unsafe {
            result::mem_prefetch_async(
                self.ptr,
                self.num_bytes(),
                self.ctx.ordinal as i32,
                self.stream.hip_stream(),
            )
        }
    }

    /// Applies an access advice to the range.
    pub fn advise(&self, advice: sys::hipMemoryAdvise) -> Result<(), HipError> {
        unsafe { result::mem_advise(self.ptr, self.num_bytes(), advice, self.ctx.ordinal as i32) }
    }

    /// Queries a range attribute.
    pub fn attribute<K: Copy>(&self, attribute: sys::hipMemRangeAttribute) -> Result<K, HipError> {
        unsafe { result::mem_range_get_attribute(self.ptr, self.num_bytes(), attribute) }
    }

    /// Synchronizes access for the host when the range is single-stream.
    pub fn check_host_access(&self) -> Result<(), HipError> {
        if self.attach_mode == sys::hipMemAttachSingle {
            self.event.synchronize()?;
            self.stream.synchronize()?;
        }
        Ok(())
    }

    /// Checks that `stream` may access this range under the current attach mode.
    pub fn check_device_access(&self, stream: &HipStream) -> Result<(), HipError> {
        check_device_access(self.attach_mode, &self.stream, stream)
    }

    /// A view of the whole range.
    pub fn as_view(&self) -> UnifiedView<'_, T> {
        UnifiedView {
            ptr: self.ptr,
            len: self.len,
            event: &self.event,
            stream: &self.stream,
            attach_mode: self.attach_mode,
            marker: PhantomData,
        }
    }

    /// A mutable view of the whole range.
    pub fn as_view_mut(&mut self) -> UnifiedViewMut<'_, T> {
        UnifiedViewMut {
            ptr: self.ptr,
            len: self.len,
            event: &self.event,
            stream: &self.stream,
            attach_mode: self.attach_mode,
            marker: PhantomData,
        }
    }

    /// A view of `range`.
    pub fn try_slice<R: RangeBounds<usize>>(&self, range: R) -> Option<UnifiedView<'_, T>> {
        let (start, end) = bounds_to_range(range, self.len)?;
        Some(UnifiedView {
            ptr: unsafe { self.ptr.cast::<u8>().add(start * std::mem::size_of::<T>()) }.cast(),
            len: end - start,
            event: &self.event,
            stream: &self.stream,
            attach_mode: self.attach_mode,
            marker: PhantomData,
        })
    }

    /// A mutable view of `range`.
    pub fn try_slice_mut<R: RangeBounds<usize>>(
        &mut self,
        range: R,
    ) -> Option<UnifiedViewMut<'_, T>> {
        let (start, end) = bounds_to_range(range, self.len)?;
        Some(UnifiedViewMut {
            ptr: unsafe { self.ptr.cast::<u8>().add(start * std::mem::size_of::<T>()) }.cast(),
            len: end - start,
            event: &self.event,
            stream: &self.stream,
            attach_mode: self.attach_mode,
            marker: PhantomData,
        })
    }

    /// A view of `range`.
    ///
    /// # Panics
    ///
    /// Panics if `range` is out of bounds.
    pub fn slice<R: RangeBounds<usize>>(&self, range: R) -> UnifiedView<'_, T> {
        self.try_slice(range).expect("range out of bounds")
    }

    /// A mutable view of `range`.
    ///
    /// # Panics
    ///
    /// Panics if `range` is out of bounds.
    pub fn slice_mut<R: RangeBounds<usize>>(&mut self, range: R) -> UnifiedViewMut<'_, T> {
        self.try_slice_mut(range).expect("range out of bounds")
    }

    /// Splits the range into two read-only views.
    ///
    /// # Panics
    ///
    /// Panics if `mid > self.len`.
    pub fn split_at(&self, mid: usize) -> (UnifiedView<'_, T>, UnifiedView<'_, T>) {
        self.try_split_at(mid).expect("split index out of bounds")
    }

    /// Fallible version of [`UnifiedSlice::split_at`].
    pub fn try_split_at(&self, mid: usize) -> Option<(UnifiedView<'_, T>, UnifiedView<'_, T>)> {
        (mid <= self.len).then(|| {
            let a = UnifiedView {
                ptr: self.ptr,
                len: mid,
                event: &self.event,
                stream: &self.stream,
                attach_mode: self.attach_mode,
                marker: PhantomData,
            };
            let b = UnifiedView {
                ptr: unsafe { self.ptr.cast::<u8>().add(mid * std::mem::size_of::<T>()) }.cast(),
                len: self.len - mid,
                event: &self.event,
                stream: &self.stream,
                attach_mode: self.attach_mode,
                marker: PhantomData,
            };
            (a, b)
        })
    }

    /// Splits the range into two non-overlapping mutable views.
    ///
    /// # Panics
    ///
    /// Panics if `mid > self.len`.
    pub fn split_at_mut(&mut self, mid: usize) -> (UnifiedViewMut<'_, T>, UnifiedViewMut<'_, T>) {
        self.try_split_at_mut(mid)
            .expect("split index out of bounds")
    }

    /// Fallible version of [`UnifiedSlice::split_at_mut`].
    pub fn try_split_at_mut(
        &mut self,
        mid: usize,
    ) -> Option<(UnifiedViewMut<'_, T>, UnifiedViewMut<'_, T>)> {
        (mid <= self.len).then(|| {
            let a = UnifiedViewMut {
                ptr: self.ptr,
                len: mid,
                event: &self.event,
                stream: &self.stream,
                attach_mode: self.attach_mode,
                marker: PhantomData,
            };
            let b = UnifiedViewMut {
                ptr: unsafe { self.ptr.cast::<u8>().add(mid * std::mem::size_of::<T>()) }.cast(),
                len: self.len - mid,
                event: &self.event,
                stream: &self.stream,
                attach_mode: self.attach_mode,
                marker: PhantomData,
            };
            (a, b)
        })
    }
}

impl<T: DeviceRepr> UnifiedSlice<T> {
    /// Synchronizes a single-stream range, then returns the host slice.
    ///
    /// For `hipMemAttachGlobal`/`hipMemAttachHost` ranges this does not wait;
    /// synchronize the stream first if device work may be outstanding.
    pub fn as_slice(&self) -> Result<&[T], HipError> {
        self.check_host_access()?;
        Ok(unsafe { std::slice::from_raw_parts(self.ptr.cast(), self.len) })
    }

    /// Synchronizes a single-stream range, then returns the mutable host slice.
    ///
    /// For `hipMemAttachGlobal`/`hipMemAttachHost` ranges this does not wait;
    /// synchronize the stream first if device work may be outstanding.
    pub fn as_mut_slice(&mut self) -> Result<&mut [T], HipError> {
        self.check_host_access()?;
        Ok(unsafe { std::slice::from_raw_parts_mut(self.ptr.cast(), self.len) })
    }
}

/// A read-only unified-memory view.
#[derive(Debug)]
#[allow(dead_code)]
pub struct UnifiedView<'a, T> {
    pub(crate) ptr: *mut std::ffi::c_void,
    pub(crate) len: usize,
    pub(crate) event: &'a HipEvent,
    pub(crate) stream: &'a Arc<HipStream>,
    pub(crate) attach_mode: u32,
    pub(crate) marker: PhantomData<&'a [T]>,
}

impl<'a, T> UnifiedView<'a, T> {
    /// Number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the view is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The raw pointer.
    pub fn ptr(&self) -> *mut std::ffi::c_void {
        self.ptr
    }

    /// Checks that `stream` may access this range under the current attach mode.
    pub fn check_device_access(&self, stream: &HipStream) -> Result<(), HipError> {
        check_device_access(self.attach_mode, self.stream, stream)
    }

    /// A sub-view into `range`.
    ///
    /// # Panics
    ///
    /// Panics if `range` is out of bounds.
    pub fn slice<R: RangeBounds<usize>>(&self, range: R) -> Self {
        self.try_slice(range).expect("range out of bounds")
    }

    /// Fallible version of [`UnifiedView::slice`].
    pub fn try_slice<R: RangeBounds<usize>>(&self, range: R) -> Option<Self> {
        let (start, end) = bounds_to_range(range, self.len)?;
        Some(UnifiedView {
            ptr: unsafe { self.ptr.cast::<u8>().add(start * std::mem::size_of::<T>()) }.cast(),
            len: end - start,
            event: self.event,
            stream: self.stream,
            attach_mode: self.attach_mode,
            marker: PhantomData,
        })
    }

    /// Splits the view into two read-only views.
    ///
    /// # Panics
    ///
    /// Panics if `mid > self.len`.
    pub fn split_at(&self, mid: usize) -> (Self, Self) {
        self.try_split_at(mid).expect("split index out of bounds")
    }

    /// Fallible version of [`UnifiedView::split_at`].
    pub fn try_split_at(&self, mid: usize) -> Option<(Self, Self)> {
        (mid <= self.len).then(|| {
            let a = UnifiedView {
                ptr: self.ptr,
                len: mid,
                event: self.event,
                stream: self.stream,
                attach_mode: self.attach_mode,
                marker: PhantomData,
            };
            let b = UnifiedView {
                ptr: unsafe { self.ptr.cast::<u8>().add(mid * std::mem::size_of::<T>()) }.cast(),
                len: self.len - mid,
                event: self.event,
                stream: self.stream,
                attach_mode: self.attach_mode,
                marker: PhantomData,
            };
            (a, b)
        })
    }
}

/// A mutable unified-memory view.
#[derive(Debug)]
#[allow(dead_code)]
pub struct UnifiedViewMut<'a, T> {
    pub(crate) ptr: *mut std::ffi::c_void,
    pub(crate) len: usize,
    pub(crate) event: &'a HipEvent,
    pub(crate) stream: &'a Arc<HipStream>,
    pub(crate) attach_mode: u32,
    pub(crate) marker: PhantomData<&'a mut [T]>,
}

impl<'a, T> UnifiedViewMut<'a, T> {
    /// Number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the view is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The raw pointer.
    pub fn ptr(&self) -> *mut std::ffi::c_void {
        self.ptr
    }

    /// Checks that `stream` may access this range under the current attach mode.
    pub fn check_device_access(&self, stream: &HipStream) -> Result<(), HipError> {
        check_device_access(self.attach_mode, self.stream, stream)
    }

    /// Downgrades to a read-only view.
    pub fn as_view(&self) -> UnifiedView<'_, T> {
        UnifiedView {
            ptr: self.ptr,
            len: self.len,
            event: self.event,
            stream: self.stream,
            attach_mode: self.attach_mode,
            marker: PhantomData,
        }
    }

    /// Downgrades to a read-only view with the original lifetime.
    pub fn into_view(self) -> UnifiedView<'a, T> {
        UnifiedView {
            ptr: self.ptr,
            len: self.len,
            event: self.event,
            stream: self.stream,
            attach_mode: self.attach_mode,
            marker: PhantomData,
        }
    }

    /// A read-only sub-view into `range`.
    ///
    /// # Panics
    ///
    /// Panics if `range` is out of bounds.
    pub fn slice<R: RangeBounds<usize>>(&self, range: R) -> UnifiedView<'_, T> {
        self.try_slice(range).expect("range out of bounds")
    }

    /// Fallible version of [`UnifiedViewMut::slice`].
    pub fn try_slice<R: RangeBounds<usize>>(&self, range: R) -> Option<UnifiedView<'_, T>> {
        let (start, end) = bounds_to_range(range, self.len)?;
        Some(UnifiedView {
            ptr: unsafe { self.ptr.cast::<u8>().add(start * std::mem::size_of::<T>()) }.cast(),
            len: end - start,
            event: self.event,
            stream: self.stream,
            attach_mode: self.attach_mode,
            marker: PhantomData,
        })
    }

    /// A mutable sub-view into `range`.
    ///
    /// # Panics
    ///
    /// Panics if `range` is out of bounds.
    pub fn slice_mut<R: RangeBounds<usize>>(&mut self, range: R) -> UnifiedViewMut<'_, T> {
        self.try_slice_mut(range).expect("range out of bounds")
    }

    /// Fallible version of [`UnifiedViewMut::slice_mut`].
    pub fn try_slice_mut<R: RangeBounds<usize>>(
        &mut self,
        range: R,
    ) -> Option<UnifiedViewMut<'_, T>> {
        let (start, end) = bounds_to_range(range, self.len)?;
        Some(UnifiedViewMut {
            ptr: unsafe { self.ptr.cast::<u8>().add(start * std::mem::size_of::<T>()) }.cast(),
            len: end - start,
            event: self.event,
            stream: self.stream,
            attach_mode: self.attach_mode,
            marker: PhantomData,
        })
    }

    /// Splits the view into two non-overlapping mutable views.
    ///
    /// # Panics
    ///
    /// Panics if `mid > self.len`.
    pub fn split_at_mut(&mut self, mid: usize) -> (UnifiedViewMut<'_, T>, UnifiedViewMut<'_, T>) {
        self.try_split_at_mut(mid)
            .expect("split index out of bounds")
    }

    /// Fallible version of [`UnifiedViewMut::split_at_mut`].
    pub fn try_split_at_mut(
        &mut self,
        mid: usize,
    ) -> Option<(UnifiedViewMut<'_, T>, UnifiedViewMut<'_, T>)> {
        (mid <= self.len).then(|| {
            let a = UnifiedViewMut {
                ptr: self.ptr,
                len: mid,
                event: self.event,
                stream: self.stream,
                attach_mode: self.attach_mode,
                marker: PhantomData,
            };
            let b = UnifiedViewMut {
                ptr: unsafe { self.ptr.cast::<u8>().add(mid * std::mem::size_of::<T>()) }.cast(),
                len: self.len - mid,
                event: self.event,
                stream: self.stream,
                attach_mode: self.attach_mode,
                marker: PhantomData,
            };
            (a, b)
        })
    }
}

impl<T> DeviceSlice<T> for UnifiedSlice<T> {
    fn len(&self) -> usize {
        self.len
    }

    fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }
}

impl<T> DevicePtr<T> for UnifiedSlice<T> {
    fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(&self.event));
        (self.ptr, SyncOnDrop::Record(Some((&self.event, stream))))
    }
}

impl<T> DevicePtrMut<T> for UnifiedSlice<T> {
    fn device_ptr_mut<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(&self.event));
        (self.ptr, SyncOnDrop::Record(Some((&self.event, stream))))
    }
}

impl<T> HostSlice<T> for UnifiedSlice<T> {
    fn len(&self) -> usize {
        self.len
    }

    unsafe fn stream_synced_slice<'a>(
        &'a self,
        stream: &'a HipStream,
    ) -> (&'a [T], SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(&self.event));
        (
            unsafe { std::slice::from_raw_parts(self.ptr.cast(), self.len) },
            SyncOnDrop::Record(Some((&self.event, stream))),
        )
    }

    unsafe fn stream_synced_mut_slice<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (&'a mut [T], SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(&self.event));
        (
            unsafe { std::slice::from_raw_parts_mut(self.ptr.cast(), self.len) },
            SyncOnDrop::Record(Some((&self.event, stream))),
        )
    }
}

unsafe impl<'a, 'b: 'a, T> PushKernelArg<&'b UnifiedSlice<T>> for LaunchArgs<'a> {
    fn arg(&mut self, arg: &'b UnifiedSlice<T>) -> &mut Self {
        self.stream
            .ctx
            .record_err(arg.check_device_access(self.stream));
        self.waits.push(&arg.event);
        self.records.push(&arg.event);
        self.args.push((&arg.ptr) as *const _ as *mut _);
        self
    }
}

unsafe impl<'a, 'b: 'a, T> PushKernelArg<&'b mut UnifiedSlice<T>> for LaunchArgs<'a> {
    fn arg(&mut self, arg: &'b mut UnifiedSlice<T>) -> &mut Self {
        self.stream
            .ctx
            .record_err(arg.check_device_access(self.stream));
        self.waits.push(&arg.event);
        self.records.push(&arg.event);
        self.args.push((&arg.ptr) as *const _ as *mut _);
        self
    }
}

impl<T> DeviceSlice<T> for UnifiedView<'_, T> {
    fn len(&self) -> usize {
        self.len
    }

    fn stream(&self) -> &Arc<HipStream> {
        self.stream
    }
}

impl<T> DeviceSlice<T> for UnifiedViewMut<'_, T> {
    fn len(&self) -> usize {
        self.len
    }

    fn stream(&self) -> &Arc<HipStream> {
        self.stream
    }
}

impl<T> DevicePtr<T> for UnifiedView<'_, T> {
    fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(self.event));
        (self.ptr, SyncOnDrop::Record(Some((self.event, stream))))
    }
}

impl<T> DevicePtr<T> for UnifiedViewMut<'_, T> {
    fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(self.event));
        (self.ptr, SyncOnDrop::Record(Some((self.event, stream))))
    }
}

impl<T> DevicePtrMut<T> for UnifiedViewMut<'_, T> {
    fn device_ptr_mut<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(self.event));
        (self.ptr, SyncOnDrop::Record(Some((self.event, stream))))
    }
}

impl<T> HostSlice<T> for UnifiedView<'_, T> {
    fn len(&self) -> usize {
        self.len
    }

    unsafe fn stream_synced_slice<'a>(
        &'a self,
        stream: &'a HipStream,
    ) -> (&'a [T], SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(self.event));
        (
            unsafe { std::slice::from_raw_parts(self.ptr.cast(), self.len) },
            SyncOnDrop::Record(Some((self.event, stream))),
        )
    }

    unsafe fn stream_synced_mut_slice<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (&'a mut [T], SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(self.event));
        (
            unsafe { std::slice::from_raw_parts_mut(self.ptr.cast(), self.len) },
            SyncOnDrop::Record(Some((self.event, stream))),
        )
    }
}

impl<T> HostSlice<T> for UnifiedViewMut<'_, T> {
    fn len(&self) -> usize {
        self.len
    }

    unsafe fn stream_synced_slice<'a>(
        &'a self,
        stream: &'a HipStream,
    ) -> (&'a [T], SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(self.event));
        (
            unsafe { std::slice::from_raw_parts(self.ptr.cast(), self.len) },
            SyncOnDrop::Record(Some((self.event, stream))),
        )
    }

    unsafe fn stream_synced_mut_slice<'a>(
        &'a mut self,
        stream: &'a HipStream,
    ) -> (&'a mut [T], SyncOnDrop<'a>) {
        stream.ctx.record_err(self.check_device_access(stream));
        stream.ctx.record_err(stream.wait(self.event));
        (
            unsafe { std::slice::from_raw_parts_mut(self.ptr.cast(), self.len) },
            SyncOnDrop::Record(Some((self.event, stream))),
        )
    }
}

unsafe impl<'a, 'b: 'a, 'c: 'b, T> PushKernelArg<&'b UnifiedView<'c, T>> for LaunchArgs<'a> {
    fn arg(&mut self, arg: &'b UnifiedView<'c, T>) -> &mut Self {
        self.stream
            .ctx
            .record_err(arg.check_device_access(self.stream));
        self.waits.push(arg.event);
        self.records.push(arg.event);
        self.args.push((&arg.ptr) as *const _ as *mut _);
        self
    }
}

unsafe impl<'a, 'b: 'a, 'c: 'b, T> PushKernelArg<&'b UnifiedViewMut<'c, T>> for LaunchArgs<'a> {
    fn arg(&mut self, arg: &'b UnifiedViewMut<'c, T>) -> &mut Self {
        self.stream
            .ctx
            .record_err(arg.check_device_access(self.stream));
        self.waits.push(arg.event);
        self.records.push(arg.event);
        self.args.push((&arg.ptr) as *const _ as *mut _);
        self
    }
}

unsafe impl<'a, 'b: 'a, 'c: 'b, T> PushKernelArg<&'b mut UnifiedViewMut<'c, T>> for LaunchArgs<'a> {
    fn arg(&mut self, arg: &'b mut UnifiedViewMut<'c, T>) -> &mut Self {
        self.stream
            .ctx
            .record_err(arg.check_device_access(self.stream));
        self.waits.push(arg.event);
        self.records.push(arg.event);
        self.args.push((&arg.ptr) as *const _ as *mut _);
        self
    }
}

fn check_device_access(
    attach_mode: u32,
    owner: &Arc<HipStream>,
    stream: &HipStream,
) -> Result<(), HipError> {
    match attach_mode {
        sys::hipMemAttachHost if owner.context() != stream.context() => {
            let concurrent = result::device::get_attribute(
                stream.ordinal() as i32,
                sys::hipDeviceAttribute_t::hipDeviceAttributeConcurrentManagedAccess,
            )?;
            if concurrent == 0 {
                return Err(HipError(sys::hipError_t::hipErrorNotSupported));
            }
        }
        sys::hipMemAttachSingle if !std::ptr::eq(owner.as_ref(), stream) => {
            return Err(HipError(sys::hipError_t::hipErrorNotSupported));
        }
        _ => {}
    }
    Ok(())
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
