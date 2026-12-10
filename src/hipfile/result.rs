//! Thin `Result` wrappers over [`crate::hipfile::sys`].
//!
//! The tier stops at `result` like cudarc's `cufile`: handle, buffer, and
//! batch lifetimes stay with the caller. The sync `hipFileRead`/`hipFileWrite`
//! entry points return `ssize_t` rather than a status, so their wrappers
//! surface the byte count (or the OS error code) directly.
#![allow(clippy::missing_safety_doc)]

use super::sys;
use core::ffi::{CStr, c_char, c_int, c_uint, c_void};
use core::mem::MaybeUninit;

pub type HipfileResult<T> = Result<T, HipfileError>;

/// A hipFile failure: the library status plus the embedded driver error.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HipfileError {
    /// The library status code.
    pub err: sys::hipFileOpError_t,
    /// The embedded `hipError_t`, meaningful when `err` is
    /// [`sys::hipFileOpError_t::hipFileHipDriverError`].
    pub hip_drv_err: crate::hip::sys::hipError_t,
}

impl HipfileError {
    /// Treats `hipFileSuccess` as `Ok(())` for a returned `hipFileError_t`.
    pub fn result(self) -> HipfileResult<()> {
        if self.err == sys::hipFileOpError_t::hipFileSuccess {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// Builds an error from a bare status; the driver error is `hipSuccess`.
    #[must_use]
    pub fn from_status(err: sys::hipFileOpError_t) -> Self {
        Self {
            err,
            hip_drv_err: crate::hip::sys::hipError_t::hipSuccess,
        }
    }

    /// The library's own error string.
    #[must_use]
    pub fn description(&self) -> String {
        let text = unsafe { sys::hipFileGetOpErrorString(self.err) };
        if text.is_null() {
            return format!("{:?}", self.err);
        }
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }
}

impl std::fmt::Debug for HipfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "HipfileError({:?}: {}, hip: {:?})",
            self.err,
            self.description(),
            self.hip_drv_err
        )
    }
}

impl std::fmt::Display for HipfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.description())
    }
}

impl std::error::Error for HipfileError {}

/// Checks a returned `hipFileError_t` struct.
pub trait HipfileErrorCheck {
    /// Converts to `Result<(), HipfileError>`.
    fn result(self) -> HipfileResult<()>;
}

impl HipfileErrorCheck for sys::hipFileError_t {
    fn result(self) -> HipfileResult<()> {
        HipfileError {
            err: self.err,
            hip_drv_err: self.hip_drv_err,
        }
        .result()
    }
}

/// The library version as `(major, minor, patch)`.
pub fn version() -> HipfileResult<(u32, u32, u32)> {
    let mut major = MaybeUninit::uninit();
    let mut minor = MaybeUninit::uninit();
    let mut patch = MaybeUninit::uninit();
    unsafe { sys::hipFileGetVersion(major.as_mut_ptr(), minor.as_mut_ptr(), patch.as_mut_ptr()) }
        .result()?;
    Ok((
        unsafe { major.assume_init() },
        unsafe { minor.assume_init() },
        unsafe { patch.assume_init() },
    ))
}

/// Opens the GPU IO driver.
pub fn driver_open() -> HipfileResult<()> {
    unsafe { sys::hipFileDriverOpen() }.result()
}

/// Closes the GPU IO driver.
pub fn driver_close() -> HipfileResult<()> {
    unsafe { sys::hipFileDriverClose() }.result()
}

/// Reads the driver properties into `props`.
///
/// # Safety
///
/// `props` must point to initialized memory.
pub unsafe fn driver_get_properties(props: *mut sys::hipFileDriverProps_t) -> HipfileResult<()> {
    unsafe { sys::hipFileDriverGetProperties(props) }.result()
}

/// Switches the driver between polling and interrupt modes.
pub fn driver_set_poll_mode(poll: bool, poll_threshold_size: usize) -> HipfileResult<()> {
    unsafe { sys::hipFileDriverSetPollMode(poll, poll_threshold_size) }.result()
}

/// Sets the maximum direct-IO size.
pub fn driver_set_max_direct_io_size(max_direct_io_size: usize) -> HipfileResult<()> {
    unsafe { sys::hipFileDriverSetMaxDirectIOSize(max_direct_io_size) }.result()
}

/// Sets the maximum page-cache size.
pub fn driver_set_max_cache_size(max_cache_size: usize) -> HipfileResult<()> {
    unsafe { sys::hipFileDriverSetMaxCacheSize(max_cache_size) }.result()
}

/// Sets the maximum pinned-memory size.
pub fn driver_set_max_pinned_mem_size(max_pinned_size: usize) -> HipfileResult<()> {
    unsafe { sys::hipFileDriverSetMaxPinnedMemSize(max_pinned_size) }.result()
}

/// Registers a file descriptor for GPU IO.
///
/// # Safety
///
/// `descr` must be a fully initialized descriptor.
pub unsafe fn handle_register(
    descr: *mut sys::hipFileDescr_t,
) -> HipfileResult<sys::hipFileHandle_t> {
    let mut handle = MaybeUninit::uninit();
    unsafe { sys::hipFileHandleRegister(handle.as_mut_ptr(), descr) }.result()?;
    Ok(unsafe { handle.assume_init() })
}

/// Deregisters a file handle.
///
/// # Safety
///
/// `handle` must not have been deregistered already, and no IO may be in
/// flight.
pub unsafe fn handle_deregister(handle: sys::hipFileHandle_t) {
    unsafe { sys::hipFileHandleDeregister(handle) }
}

/// Registers a GPU memory range for direct IO.
///
/// # Safety
///
/// `buffer_base` must be a live GPU allocation of at least `length` bytes.
pub unsafe fn buf_register(
    buffer_base: *const c_void,
    length: usize,
    flags: c_int,
) -> HipfileResult<()> {
    unsafe { sys::hipFileBufRegister(buffer_base, length, flags) }.result()
}

/// Deregisters a GPU memory range.
///
/// # Safety
///
/// `buffer_base` must be registered and free of in-flight IO.
pub unsafe fn buf_deregister(buffer_base: *const c_void) -> HipfileResult<()> {
    unsafe { sys::hipFileBufDeregister(buffer_base) }.result()
}

/// Registers a stream for async GPU IO.
///
/// # Safety
///
/// `stream` must be a valid stream handle.
pub unsafe fn stream_register(stream: sys::hipStream_t, flags: c_uint) -> HipfileResult<()> {
    unsafe { sys::hipFileStreamRegister(stream, flags) }.result()
}

/// Deregisters a stream.
///
/// # Safety
///
/// `stream` must be registered and free of in-flight IO.
pub unsafe fn stream_deregister(stream: sys::hipStream_t) -> HipfileResult<()> {
    unsafe { sys::hipFileStreamDeregister(stream) }.result()
}

/// Synchronous read; returns the bytes read or the (negative) OS error code,
/// exactly as the C entry point does.
///
/// # Safety
///
/// `handle` must be registered and `buffer_base` must hold `size` writable
/// bytes.
pub unsafe fn read(
    handle: sys::hipFileHandle_t,
    buffer_base: *mut c_void,
    size: usize,
    file_offset: sys::hoff_t,
    buffer_offset: sys::hoff_t,
) -> isize {
    unsafe { sys::hipFileRead(handle, buffer_base, size, file_offset, buffer_offset) }
}

/// Synchronous write; returns the bytes written or the (negative) OS error
/// code.
///
/// # Safety
///
/// `handle` must be registered and `buffer_base` must hold `size` readable
/// bytes.
pub unsafe fn write(
    handle: sys::hipFileHandle_t,
    buffer_base: *const c_void,
    size: usize,
    file_offset: sys::hoff_t,
    buffer_offset: sys::hoff_t,
) -> isize {
    unsafe { sys::hipFileWrite(handle, buffer_base, size, file_offset, buffer_offset) }
}

/// Asynchronous read on a registered stream; updates `size`, `file_offset`,
/// and `buffer_offset` in place and reports bytes read through `bytes_read`.
///
/// # Safety
///
/// The in/out pointers must reference writable values and the buffer must be
/// registered on the handle's device.
pub unsafe fn read_async(
    handle: sys::hipFileHandle_t,
    buffer_base: *mut c_void,
    size: &mut usize,
    file_offset: &mut sys::hoff_t,
    buffer_offset: &mut sys::hoff_t,
    bytes_read: &mut isize,
    stream: sys::hipStream_t,
) -> HipfileResult<()> {
    unsafe {
        sys::hipFileReadAsync(
            handle,
            buffer_base,
            size,
            file_offset,
            buffer_offset,
            bytes_read,
            stream,
        )
    }
    .result()
}

/// Asynchronous write on a registered stream.
///
/// # Safety
///
/// Same contract as [`read_async`], reporting bytes written.
pub unsafe fn write_async(
    handle: sys::hipFileHandle_t,
    buffer_base: *mut c_void,
    size: &mut usize,
    file_offset: &mut sys::hoff_t,
    buffer_offset: &mut sys::hoff_t,
    bytes_written: &mut isize,
    stream: sys::hipStream_t,
) -> HipfileResult<()> {
    unsafe {
        sys::hipFileWriteAsync(
            handle,
            buffer_base,
            size,
            file_offset,
            buffer_offset,
            bytes_written,
            stream,
        )
    }
    .result()
}

/// Sets up a batch-IO queue holding up to `max_nr` operations.
pub fn batch_io_set_up(max_nr: c_uint) -> HipfileResult<sys::hipFileBatchHandle_t> {
    let mut batch = MaybeUninit::uninit();
    unsafe { sys::hipFileBatchIOSetUp(batch.as_mut_ptr(), max_nr) }.result()?;
    Ok(unsafe { batch.assume_init() })
}

/// Submits `nr` IO control blocks from a batch queue.
///
/// # Safety
///
/// `iocbp` must point to `nr` initialized parameter blocks.
pub unsafe fn batch_io_submit(
    batch: sys::hipFileBatchHandle_t,
    nr: c_uint,
    iocbp: *mut sys::hipFileIOParams_t,
    flags: c_uint,
) -> HipfileResult<()> {
    unsafe { sys::hipFileBatchIOSubmit(batch, nr, iocbp, flags) }.result()
}

/// Waits for at least `min_nr` completions within `timeout`.
///
/// # Safety
///
/// `nr` and `iocbp` must be writable; `iocbp` holds space for `min_nr` events.
pub unsafe fn batch_io_get_status(
    batch: sys::hipFileBatchHandle_t,
    min_nr: c_uint,
    nr: *mut c_uint,
    iocbp: *mut sys::hipFileIOEvents_t,
    timeout: *mut sys::timespec,
) -> HipfileResult<()> {
    unsafe { sys::hipFileBatchIOGetStatus(batch, min_nr, nr, iocbp, timeout) }.result()
}

/// Cancels all outstanding operations of a batch queue.
///
/// # Safety
///
/// `batch` must be a live queue.
pub unsafe fn batch_io_cancel(batch: sys::hipFileBatchHandle_t) -> HipfileResult<()> {
    unsafe { sys::hipFileBatchIOCancel(batch) }.result()
}

/// Destroys a batch queue.
///
/// # Safety
///
/// `batch` must be a live queue with no in-flight operations.
pub unsafe fn batch_io_destroy(batch: sys::hipFileBatchHandle_t) {
    unsafe { sys::hipFileBatchIODestroy(batch) }
}

/// Reads a `size_t` configuration parameter.
pub fn get_parameter_size_t(param: sys::hipFileSizeTConfigParameter_t) -> HipfileResult<usize> {
    let mut value = MaybeUninit::uninit();
    unsafe { sys::hipFileGetParameterSizeT(param, value.as_mut_ptr()) }.result()?;
    Ok(unsafe { value.assume_init() })
}

/// Reads a boolean configuration parameter.
pub fn get_parameter_bool(param: sys::hipFileBoolConfigParameter_t) -> HipfileResult<bool> {
    let mut value = MaybeUninit::uninit();
    unsafe { sys::hipFileGetParameterBool(param, value.as_mut_ptr()) }.result()?;
    Ok(unsafe { value.assume_init() })
}

/// Reads a string configuration parameter into `desc_str`.
///
/// # Safety
///
/// `desc_str` must hold `len` writable bytes.
pub unsafe fn get_parameter_string(
    param: sys::hipFileStringConfigParameter_t,
    desc_str: *mut c_char,
    len: c_int,
) -> HipfileResult<()> {
    unsafe { sys::hipFileGetParameterString(param, desc_str, len) }.result()
}

/// Writes a `size_t` configuration parameter.
pub fn set_parameter_size_t(
    param: sys::hipFileSizeTConfigParameter_t,
    value: usize,
) -> HipfileResult<()> {
    unsafe { sys::hipFileSetParameterSizeT(param, value) }.result()
}

/// Writes a boolean configuration parameter.
pub fn set_parameter_bool(
    param: sys::hipFileBoolConfigParameter_t,
    value: bool,
) -> HipfileResult<()> {
    unsafe { sys::hipFileSetParameterBool(param, value) }.result()
}

/// Writes a string configuration parameter.
pub fn set_parameter_string(
    param: sys::hipFileStringConfigParameter_t,
    desc_str: &CStr,
) -> HipfileResult<()> {
    unsafe { sys::hipFileSetParameterString(param, desc_str.as_ptr()) }.result()
}

/// Reads level-1 driver statistics into `stats`.
///
/// Available from ROCm 10.1 only.
///
/// # Safety
///
/// `stats` must point to initialized memory.
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub unsafe fn get_stats_l1(stats: *mut sys::hipFileStatsLevel1_t) -> HipfileResult<()> {
    unsafe { sys::hipFileGetStatsL1(stats) }.result()
}

/// Reads level-2 driver statistics into `stats`.
///
/// Available from ROCm 10.1 only.
///
/// # Safety
///
/// `stats` must point to initialized memory.
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub unsafe fn get_stats_l2(stats: *mut sys::hipFileStatsLevel2_t) -> HipfileResult<()> {
    unsafe { sys::hipFileGetStatsL2(stats) }.result()
}

/// Reads level-3 driver statistics into `stats`.
///
/// Available from ROCm 10.1 only.
///
/// # Safety
///
/// `stats` must point to initialized memory.
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub unsafe fn get_stats_l3(stats: *mut sys::hipFileStatsLevel3_t) -> HipfileResult<()> {
    unsafe { sys::hipFileGetStatsL3(stats) }.result()
}

/// The number of live hipFile users in this process.
#[must_use]
pub fn use_count() -> i64 {
    unsafe { sys::hipFileUseCount() }
}
