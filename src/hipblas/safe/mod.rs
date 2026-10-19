//! Safe abstractions around [`crate::hipblas::result`] for GEMM, GEMV, and
//! reductions.
//!
//! The operations accept [`DevicePtr`](crate::hip::DevicePtr) and
//! [`DevicePtrMut`](crate::hip::DevicePtrMut) arguments, so
//! [`HipSlice`](crate::hip::HipSlice), [`HipView`](crate::hip::HipView), and
//! [`HipViewMut`](crate::hip::HipViewMut) all work.
#![allow(clippy::too_many_arguments)]

use super::{result, result::HipblasError, sys};
use crate::hip::safe::HipStream;
use std::sync::Arc;

mod asum;
mod gemm;
mod gemv;
mod grouped_gemm;

pub use asum::*;
pub use gemm::*;
pub use gemv::*;
pub use grouped_gemm::*;

pub use sys::{hipblasAtomicsMode_t, hipblasFillMode_t, hipblasOperation_t, hipblasPointerMode_t};

/// Wrapper around [`sys::hipblasHandle_t`].
///
/// 1. Create with [`HipBlas::new`].
/// 2. Run operations through the [`Gemm`], [`Gemv`], [`Asum`], and
///    [`GroupedGemm`] traits.
///
/// f32 and f64 are always supported; f16 and bf16 are available for [`Gemm`]
/// and [`GroupedGemm`] with the `f16` feature.
///
/// The handle retains its [`Arc<HipStream>`], keeping the stream alive.
#[derive(Debug)]
pub struct HipBlas {
    pub(crate) handle: sys::hipblasHandle_t,
    pub(crate) stream: Arc<HipStream>,
}

unsafe impl Send for HipBlas {}
unsafe impl Sync for HipBlas {}

impl HipBlas {
    /// Creates a handle and binds it to `stream`.
    pub fn new(stream: Arc<HipStream>) -> Result<Self, HipblasError> {
        let ctx = stream.context();
        ctx.record_err(ctx.bind_to_thread());
        let handle = result::create_handle()?;
        if let Err(error) =
            unsafe { result::set_stream(handle, stream.hip_stream() as sys::hipStream_t) }
        {
            let _ = unsafe { result::destroy_handle(handle) };
            return Err(error);
        }
        Ok(Self { handle, stream })
    }

    /// A reference to the underlying hipBLAS handle.
    pub fn handle(&self) -> &sys::hipblasHandle_t {
        &self.handle
    }

    /// The stream this handle submits work to.
    pub fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }

    /// Binds the handle to another stream.
    ///
    /// # Safety
    ///
    /// Concurrent work on the old and new streams may write the same memory.
    pub unsafe fn set_stream(&mut self, stream: Arc<HipStream>) -> Result<(), HipblasError> {
        self.stream = stream;
        unsafe { result::set_stream(self.handle, self.stream.hip_stream() as sys::hipStream_t) }
    }

    /// Sets the handle's pointer mode.
    pub fn set_pointer_mode(
        &self,
        pointer_mode: sys::hipblasPointerMode_t,
    ) -> Result<(), HipblasError> {
        unsafe { result::set_pointer_mode(self.handle, pointer_mode) }
    }

    /// Gets the handle's pointer mode.
    pub fn get_pointer_mode(&self) -> Result<sys::hipblasPointerMode_t, HipblasError> {
        unsafe { result::get_pointer_mode(self.handle) }
    }

    /// Sets the handle's atomics mode.
    pub fn set_atomics_mode(
        &self,
        atomics_mode: sys::hipblasAtomicsMode_t,
    ) -> Result<(), HipblasError> {
        unsafe { result::set_atomics_mode(self.handle, atomics_mode) }
    }

    /// Gets the handle's atomics mode.
    pub fn get_atomics_mode(&self) -> Result<sys::hipblasAtomicsMode_t, HipblasError> {
        unsafe { result::get_atomics_mode(self.handle) }
    }
}

impl Drop for HipBlas {
    fn drop(&mut self) {
        let handle = std::mem::replace(&mut self.handle, std::ptr::null_mut());
        if !handle.is_null() {
            let ctx = self.stream.context();
            ctx.record_err(ctx.bind_to_thread());
            ctx.record_err(unsafe { result::destroy_handle(handle) }.map_err(HipblasError::into));
        }
    }
}
