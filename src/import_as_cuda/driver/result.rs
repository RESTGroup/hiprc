//! cudarc's `driver::result` signatures over `hip::result`.
//!
//! Aliases are generated in `result_gen.rs`; the functions below adapt
//! `CUdeviceptr`, slice transfers, and flag enums.
#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

include!("result_gen.rs");

use super::sys;
use core::ffi::{c_uchar, c_uint, c_void};

/// Error wrapper over `CUresult` (`hipError_t`).
pub use crate::hip::result::HipError as DriverError;

#[inline]
fn to_dev_ptr(p: sys::CUdeviceptr) -> *mut c_void {
    core::ptr::with_exposed_provenance_mut(p as usize)
}

/// Allocates `num_bytes` asynchronously on `stream`.
///
/// # Safety
///
/// `stream` must be a valid stream handle.
pub unsafe fn malloc_async(
    stream: sys::CUstream,
    num_bytes: usize,
) -> Result<sys::CUdeviceptr, DriverError> {
    unsafe { crate::hip::result::malloc_async(stream, num_bytes) }
        .map(|p| p.expose_provenance() as sys::CUdeviceptr)
}

/// Frees `dptr` asynchronously on `stream`.
///
/// # Safety
///
/// `dptr` must be an active allocation and `stream` must be a valid handle.
pub unsafe fn free_async(dptr: sys::CUdeviceptr, stream: sys::CUstream) -> Result<(), DriverError> {
    unsafe { crate::hip::result::free_async(to_dev_ptr(dptr), stream) }
}

/// Sets `num_bytes` starting at `dptr` to `uc` asynchronously on `stream`.
///
/// # Safety
///
/// `dptr` must point to at least `num_bytes` valid device bytes and `stream` must be valid.
pub unsafe fn memset_d8_async(
    dptr: sys::CUdeviceptr,
    uc: c_uchar,
    num_bytes: usize,
    stream: sys::CUstream,
) -> Result<(), DriverError> {
    unsafe { crate::hip::result::memset_async(to_dev_ptr(dptr), uc as i32, num_bytes, stream) }
}

/// Sets `num_bytes` starting at `dptr` to `uc` synchronously.
///
/// # Safety
///
/// `dptr` must point to at least `num_bytes` valid device bytes.
pub unsafe fn memset_d8_sync(
    dptr: sys::CUdeviceptr,
    uc: c_uchar,
    num_bytes: usize,
) -> Result<(), DriverError> {
    unsafe { crate::hip::result::memset(to_dev_ptr(dptr), uc as i32, num_bytes) }
}

/// Copies host slice `src` to device pointer `dst` asynchronously on `stream`.
///
/// # Safety
///
/// `dst` must hold at least `size_of_val(src)` device bytes and `src` must outlive the copy.
pub unsafe fn memcpy_htod_async<T>(
    dst: sys::CUdeviceptr,
    src: &[T],
    stream: sys::CUstream,
) -> Result<(), DriverError> {
    unsafe {
        crate::hip::result::memcpy_htod_async(
            to_dev_ptr(dst),
            src.as_ptr().cast(),
            core::mem::size_of_val(src),
            stream,
        )
    }
}

/// Copies device memory `src` to host slice `dst` asynchronously on `stream`.
///
/// # Safety
///
/// `src` must hold at least `size_of_val(dst)` device bytes and `dst` must outlive the copy.
pub unsafe fn memcpy_dtoh_async<T>(
    dst: &mut [T],
    src: sys::CUdeviceptr,
    stream: sys::CUstream,
) -> Result<(), DriverError> {
    unsafe {
        crate::hip::result::memcpy_dtoh_async(
            dst.as_mut_ptr().cast(),
            to_dev_ptr(src),
            core::mem::size_of_val(dst),
            stream,
        )
    }
}

/// Copies `num_bytes` between device pointers asynchronously on `stream`.
///
/// # Safety
///
/// `dst` and `src` must each point to at least `num_bytes` valid device bytes.
pub unsafe fn memcpy_dtod_async(
    dst: sys::CUdeviceptr,
    src: sys::CUdeviceptr,
    num_bytes: usize,
    stream: sys::CUstream,
) -> Result<(), DriverError> {
    unsafe {
        crate::hip::result::memcpy_dtod_async(to_dev_ptr(dst), to_dev_ptr(src), num_bytes, stream)
    }
}

/// Event operations matching cudarc's `driver::result::event`.
pub mod event {
    use super::*;

    pub use crate::hip::result::event::{query, synchronize};

    /// Creates an event with cudarc's `CUevent_flags`.
    pub fn create(flags: sys::CUevent_flags) -> Result<sys::CUevent, DriverError> {
        crate::hip::result::event::create_with_flags(flags as c_uint)
    }

    /// Records `event` on `stream`.
    ///
    /// # Safety
    ///
    /// `event` and `stream` must be valid handles.
    pub unsafe fn record(event: sys::CUevent, stream: sys::CUstream) -> Result<(), DriverError> {
        unsafe { crate::hip::result::event::record(event, stream) }
    }

    /// Destroys `event`.
    ///
    /// # Safety
    ///
    /// `event` must be a valid handle not destroyed previously.
    pub unsafe fn destroy(event: sys::CUevent) -> Result<(), DriverError> {
        unsafe { crate::hip::result::event::destroy(event) }
    }
}

/// Stream operations matching cudarc's `driver::result::stream`.
pub mod stream {
    use super::*;

    pub use crate::hip::result::stream::synchronize;

    /// Returns the HIP default (null) stream handle.
    ///
    /// Named for cudarc compatibility; HIP defines this stream's ordering,
    /// not CUDA's legacy-stream semantics.
    pub fn null() -> sys::CUstream {
        crate::hip::result::stream::null()
    }

    /// Makes `stream` wait on `event` with cudarc's `CUevent_wait_flags`.
    ///
    /// # Safety
    ///
    /// `stream` and `event` must be valid handles.
    pub unsafe fn wait_event(
        stream: sys::CUstream,
        event: sys::CUevent,
        flags: sys::CUevent_wait_flags,
    ) -> Result<(), DriverError> {
        unsafe { crate::hip::result::stream::wait_event(stream, event, flags as c_uint) }
    }

    /// Destroys `stream`.
    ///
    /// # Safety
    ///
    /// `stream` must be a valid handle not destroyed previously.
    pub unsafe fn destroy(stream: sys::CUstream) -> Result<(), DriverError> {
        unsafe { crate::hip::result::stream::destroy(stream) }
    }
}
