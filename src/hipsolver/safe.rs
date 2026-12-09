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
        let this = Self { handle, stream };
        let set = unsafe { sys::hipsolverSetStream(handle, this.stream.hip_stream()) };
        if set != sys::hipsolverStatus_t::HIPSOLVER_STATUS_SUCCESS {
            let destroy = unsafe { sys::hipsolverDestroy(handle) };
            if destroy != sys::hipsolverStatus_t::HIPSOLVER_STATUS_SUCCESS {
                this.defer_destroy_error();
            }
            return Err(HipsolverError(set));
        }
        Ok(this)
    }

    /// The raw handle.
    #[must_use]
    pub fn cu_handle(&self) -> sys::hipsolverHandle_t {
        self.handle
    }

    /// The bound stream.
    #[must_use]
    pub fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }

    /// Moves the handle to another stream's device context.
    pub fn set_stream(&mut self, stream: Arc<HipStream>) -> HipsolverResult<()> {
        let error = unsafe { sys::hipsolverSetStream(self.handle, stream.hip_stream()) };
        if error == sys::hipsolverStatus_t::HIPSOLVER_STATUS_SUCCESS {
            self.stream = stream;
            Ok(())
        } else {
            Err(HipsolverError(error))
        }
    }

    fn defer_destroy_error(&self) {
        let ctx = self.stream.context();
        ctx.record_err(ctx.bind_to_thread());
        ctx.record_err::<()>(Err(HipError(crate::hip::sys::hipError_t::hipErrorUnknown)));
    }
}

impl Drop for HipsolverHandle {
    fn drop(&mut self) {
        let ctx = self.stream.context();
        ctx.record_err(ctx.bind_to_thread());
        let result = unsafe { sys::hipsolverDestroy(self.handle) };
        if result != sys::hipsolverStatus_t::HIPSOLVER_STATUS_SUCCESS {
            ctx.record_err::<()>(Err(HipError(crate::hip::sys::hipError_t::hipErrorUnknown)));
        }
    }
}
