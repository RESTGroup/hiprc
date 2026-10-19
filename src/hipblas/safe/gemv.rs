use super::{result, result::HipblasError, sys};
use crate::hip::{DevicePtr, DevicePtrMut};
use crate::hipblas::HipBlas;
use core::ffi::c_int;

/// Configuration for [`Gemv`].
#[derive(Debug, Copy, Clone)]
pub struct GemvConfig<T> {
    pub trans: sys::hipblasOperation_t,
    pub m: c_int,
    pub n: c_int,
    pub alpha: T,
    pub lda: c_int,
    pub incx: c_int,
    pub beta: T,
    pub incy: c_int,
}

/// Matrix-vector multiplication with elements of type `T`.
pub trait Gemv<T> {
    /// Matrix-vector multiplication.
    ///
    /// # Safety
    ///
    /// Improper arguments may lead to invalid memory accesses.
    unsafe fn gemv<A: DevicePtr<T>, X: DevicePtr<T>, Y: DevicePtrMut<T>>(
        &self,
        cfg: GemvConfig<T>,
        a: &A,
        x: &X,
        y: &mut Y,
    ) -> Result<(), HipblasError>;
}

impl Gemv<f32> for HipBlas {
    unsafe fn gemv<A: DevicePtr<f32>, X: DevicePtr<f32>, Y: DevicePtrMut<f32>>(
        &self,
        cfg: GemvConfig<f32>,
        a: &A,
        x: &X,
        y: &mut Y,
    ) -> Result<(), HipblasError> {
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (x, _record_x) = x.device_ptr(&self.stream);
        let (y, _record_y) = y.device_ptr_mut(&self.stream);
        unsafe {
            result::sgemv(
                self.handle,
                cfg.trans,
                cfg.m,
                cfg.n,
                (&cfg.alpha) as *const f32,
                a as *const f32,
                cfg.lda,
                x as *const f32,
                cfg.incx,
                (&cfg.beta) as *const f32,
                y as *mut f32,
                cfg.incy,
            )
        }
    }
}

impl Gemv<f64> for HipBlas {
    unsafe fn gemv<A: DevicePtr<f64>, X: DevicePtr<f64>, Y: DevicePtrMut<f64>>(
        &self,
        cfg: GemvConfig<f64>,
        a: &A,
        x: &X,
        y: &mut Y,
    ) -> Result<(), HipblasError> {
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (x, _record_x) = x.device_ptr(&self.stream);
        let (y, _record_y) = y.device_ptr_mut(&self.stream);
        unsafe {
            result::dgemv(
                self.handle,
                cfg.trans,
                cfg.m,
                cfg.n,
                (&cfg.alpha) as *const f64,
                a as *const f64,
                cfg.lda,
                x as *const f64,
                cfg.incx,
                (&cfg.beta) as *const f64,
                y as *mut f64,
                cfg.incy,
            )
        }
    }
}
