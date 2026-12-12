//! Thin safe handle over [`crate::hipsolver::sys`].
//!
//! Mirrors cudarc's `cusolver` safe tier: the routine surface stays at the
//! [`result`](crate::hipsolver::result) level, where workspace sizes are
//! queried and supplied by the caller.

use super::result::{HipsolverError, HipsolverResult, StatusExt};
use super::sys;
use crate::hip::result::HipError;
use crate::hip::safe::HipStream;
use std::sync::Arc;

/// A hipSOLVER handle bound to a stream's device.
#[derive(Debug)]
pub struct HipsolverHandle {
    handle: sys::hipsolverHandle_t,
    stream: Arc<HipStream>,
}

unsafe impl Send for HipsolverHandle {}
unsafe impl Sync for HipsolverHandle {}

impl HipsolverHandle {
    /// Creates a handle on `stream`'s device.
    pub fn new(stream: Arc<HipStream>) -> HipsolverResult<Self> {
        let ctx = stream.context();
        ctx.record_err(ctx.bind_to_thread());
        let mut handle = core::mem::MaybeUninit::uninit();
        unsafe { sys::hipsolverCreate(handle.as_mut_ptr()) }.result()?;
        let handle = unsafe { handle.assume_init() };
        let set = unsafe { sys::hipsolverSetStream(handle, stream.hip_stream()) };
        if set != sys::hipsolverStatus_t::HIPSOLVER_STATUS_SUCCESS {
            let destroy = unsafe { sys::hipsolverDestroy(handle) };
            if destroy != sys::hipsolverStatus_t::HIPSOLVER_STATUS_SUCCESS {
                eprintln!(
                    "hiprc: hipsolverDestroy failed after hipsolverSetStream: {}",
                    HipsolverError(destroy)
                );
                ctx.record_err::<()>(Err(solver_error_to_hip(HipsolverError(destroy))));
            }
            return Err(HipsolverError(set));
        }
        Ok(Self { handle, stream })
    }

    /// The raw handle.
    #[must_use]
    pub fn raw_handle(&self) -> sys::hipsolverHandle_t {
        self.handle
    }

    /// The raw handle.
    #[deprecated(note = "use raw_handle")]
    #[must_use]
    pub fn cu_handle(&self) -> sys::hipsolverHandle_t {
        self.raw_handle()
    }

    /// The bound stream.
    #[must_use]
    pub fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }

    /// Associates a different stream with the handle.
    ///
    /// # Safety
    ///
    /// `stream` must belong to the handle's device and have no outstanding
    /// work using the handle; the caller must synchronize before rebinding.
    pub unsafe fn set_stream(&mut self, stream: Arc<HipStream>) -> HipsolverResult<()> {
        unsafe { sys::hipsolverSetStream(self.handle, stream.hip_stream()) }.result()?;
        self.stream = stream;
        Ok(())
    }
}

fn solver_error_to_hip(error: HipsolverError) -> HipError {
    use crate::hip::sys::hipError_t;
    use sys::hipsolverStatus_t::*;
    let code = match error.0 {
        HIPSOLVER_STATUS_NOT_INITIALIZED => hipError_t::hipErrorNotInitialized,
        HIPSOLVER_STATUS_ALLOC_FAILED => hipError_t::hipErrorOutOfMemory,
        HIPSOLVER_STATUS_INVALID_VALUE
        | HIPSOLVER_STATUS_INVALID_ENUM
        | HIPSOLVER_STATUS_MATRIX_TYPE_NOT_SUPPORTED
        | HIPSOLVER_STATUS_ZERO_PIVOT => hipError_t::hipErrorInvalidValue,
        HIPSOLVER_STATUS_MAPPING_ERROR => hipError_t::hipErrorInvalidDevicePointer,
        HIPSOLVER_STATUS_EXECUTION_FAILED => hipError_t::hipErrorLaunchFailure,
        HIPSOLVER_STATUS_NOT_SUPPORTED => hipError_t::hipErrorNotSupported,
        HIPSOLVER_STATUS_ARCH_MISMATCH => hipError_t::hipErrorNoBinaryForGpu,
        HIPSOLVER_STATUS_HANDLE_IS_NULLPTR => hipError_t::hipErrorInvalidHandle,
        _ => hipError_t::hipErrorUnknown,
    };
    HipError(code)
}

impl Drop for HipsolverHandle {
    fn drop(&mut self) {
        let handle = core::mem::replace(&mut self.handle, std::ptr::null_mut());
        if handle.is_null() {
            return;
        }
        let ctx = self.stream.context();
        ctx.record_err(ctx.bind_to_thread());
        let result = unsafe { sys::hipsolverDestroy(handle) };
        if result != sys::hipsolverStatus_t::HIPSOLVER_STATUS_SUCCESS {
            ctx.record_err::<()>(Err(solver_error_to_hip(HipsolverError(result))));
        }
    }
}
