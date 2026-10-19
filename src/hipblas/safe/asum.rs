use super::{result, result::HipblasError};
use crate::hip::DevicePtr;
use crate::hipblas::HipBlas;
use core::ffi::c_int;

/// Configuration for [`Asum`].
#[derive(Debug, Copy, Clone)]
pub struct AsumConfig {
    pub n: c_int,
    pub incx: c_int,
}

/// Sum of absolute values with elements of type `T`.
pub trait Asum<T> {
    /// Sum of absolute values.
    ///
    /// `result` is host memory, so the handle must use host pointer mode.
    ///
    /// # Safety
    ///
    /// Improper arguments may lead to invalid memory accesses.
    unsafe fn asum<X: DevicePtr<T>>(
        &self,
        cfg: AsumConfig,
        x: &X,
        result: &mut T,
    ) -> Result<(), HipblasError>;
}

impl Asum<f32> for HipBlas {
    unsafe fn asum<X: DevicePtr<f32>>(
        &self,
        cfg: AsumConfig,
        x: &X,
        result: &mut f32,
    ) -> Result<(), HipblasError> {
        let (x, _record_x) = x.device_ptr(&self.stream);
        unsafe { result::sasum(self.handle, cfg.n, x as *const f32, cfg.incx, result) }
    }
}

impl Asum<f64> for HipBlas {
    unsafe fn asum<X: DevicePtr<f64>>(
        &self,
        cfg: AsumConfig,
        x: &X,
        result: &mut f64,
    ) -> Result<(), HipblasError> {
        let (x, _record_x) = x.device_ptr(&self.stream);
        unsafe { result::dasum(self.handle, cfg.n, x as *const f64, cfg.incx, result) }
    }
}
