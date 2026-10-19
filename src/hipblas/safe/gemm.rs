use super::{result, result::HipblasError, sys};
use crate::hip::{DevicePtr, DevicePtrMut};
use crate::hipblas::HipBlas;
use core::ffi::c_int;

#[cfg(feature = "f16")]
use core::ffi::c_void;

/// Configuration for [`Gemm`].
#[derive(Debug, Copy, Clone)]
pub struct GemmConfig<T> {
    pub transa: sys::hipblasOperation_t,
    pub transb: sys::hipblasOperation_t,
    pub m: c_int,
    pub n: c_int,
    pub k: c_int,
    pub alpha: T,
    pub lda: c_int,
    pub ldb: c_int,
    pub beta: T,
    pub ldc: c_int,
}

/// Configuration for a strided batched [`Gemm`] call.
#[derive(Debug, Copy, Clone)]
pub struct StridedBatchedConfig<T> {
    pub gemm: GemmConfig<T>,
    pub batch_size: c_int,
    pub stride_a: sys::hipblasStride,
    pub stride_b: sys::hipblasStride,
    pub stride_c: sys::hipblasStride,
}

/// Matrix-matrix multiplication with elements of type `T`.
pub trait Gemm<T> {
    /// Matrix-matrix multiplication.
    ///
    /// # Safety
    ///
    /// Improper arguments may lead to invalid memory accesses.
    unsafe fn gemm<A: DevicePtr<T>, B: DevicePtr<T>, C: DevicePtrMut<T>>(
        &self,
        cfg: GemmConfig<T>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError>;

    /// Strided batched matrix-matrix multiplication.
    ///
    /// # Safety
    ///
    /// Improper arguments may lead to invalid memory accesses.
    unsafe fn gemm_strided_batched<A: DevicePtr<T>, B: DevicePtr<T>, C: DevicePtrMut<T>>(
        &self,
        cfg: StridedBatchedConfig<T>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError>;
}

#[cfg(feature = "f16")]
impl Gemm<half::f16> for HipBlas {
    unsafe fn gemm<A: DevicePtr<half::f16>, B: DevicePtr<half::f16>, C: DevicePtrMut<half::f16>>(
        &self,
        cfg: GemmConfig<half::f16>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError> {
        let alpha = cfg.alpha.to_f32();
        let beta = cfg.beta.to_f32();
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (b, _record_b) = b.device_ptr(&self.stream);
        let (c, _record_c) = c.device_ptr_mut(&self.stream);
        unsafe {
            result::gemm_ex(
                self.handle,
                cfg.transa,
                cfg.transb,
                cfg.m,
                cfg.n,
                cfg.k,
                (&alpha) as *const f32 as *const c_void,
                a as *const c_void,
                sys::hipDataType::HIP_R_16F,
                cfg.lda,
                b as *const c_void,
                sys::hipDataType::HIP_R_16F,
                cfg.ldb,
                (&beta) as *const f32 as *const c_void,
                c,
                sys::hipDataType::HIP_R_16F,
                cfg.ldc,
                sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F,
                sys::hipblasGemmAlgo_t::HIPBLAS_GEMM_DEFAULT,
            )
        }
    }

    unsafe fn gemm_strided_batched<
        A: DevicePtr<half::f16>,
        B: DevicePtr<half::f16>,
        C: DevicePtrMut<half::f16>,
    >(
        &self,
        cfg: StridedBatchedConfig<half::f16>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError> {
        let alpha = cfg.gemm.alpha.to_f32();
        let beta = cfg.gemm.beta.to_f32();
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (b, _record_b) = b.device_ptr(&self.stream);
        let (c, _record_c) = c.device_ptr_mut(&self.stream);
        unsafe {
            result::gemm_strided_batched_ex(
                self.handle,
                cfg.gemm.transa,
                cfg.gemm.transb,
                cfg.gemm.m,
                cfg.gemm.n,
                cfg.gemm.k,
                (&alpha) as *const f32 as *const c_void,
                a as *const c_void,
                sys::hipDataType::HIP_R_16F,
                cfg.gemm.lda,
                cfg.stride_a,
                b as *const c_void,
                sys::hipDataType::HIP_R_16F,
                cfg.gemm.ldb,
                cfg.stride_b,
                (&beta) as *const f32 as *const c_void,
                c,
                sys::hipDataType::HIP_R_16F,
                cfg.gemm.ldc,
                cfg.stride_c,
                cfg.batch_size,
                sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F,
                sys::hipblasGemmAlgo_t::HIPBLAS_GEMM_DEFAULT,
            )
        }
    }
}

#[cfg(feature = "f16")]
impl Gemm<half::bf16> for HipBlas {
    unsafe fn gemm<
        A: DevicePtr<half::bf16>,
        B: DevicePtr<half::bf16>,
        C: DevicePtrMut<half::bf16>,
    >(
        &self,
        cfg: GemmConfig<half::bf16>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError> {
        let alpha = cfg.alpha.to_f32();
        let beta = cfg.beta.to_f32();
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (b, _record_b) = b.device_ptr(&self.stream);
        let (c, _record_c) = c.device_ptr_mut(&self.stream);
        unsafe {
            result::gemm_ex(
                self.handle,
                cfg.transa,
                cfg.transb,
                cfg.m,
                cfg.n,
                cfg.k,
                (&alpha) as *const f32 as *const c_void,
                a as *const c_void,
                sys::hipDataType::HIP_R_16BF,
                cfg.lda,
                b as *const c_void,
                sys::hipDataType::HIP_R_16BF,
                cfg.ldb,
                (&beta) as *const f32 as *const c_void,
                c,
                sys::hipDataType::HIP_R_16BF,
                cfg.ldc,
                sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F,
                sys::hipblasGemmAlgo_t::HIPBLAS_GEMM_DEFAULT,
            )
        }
    }

    unsafe fn gemm_strided_batched<
        A: DevicePtr<half::bf16>,
        B: DevicePtr<half::bf16>,
        C: DevicePtrMut<half::bf16>,
    >(
        &self,
        cfg: StridedBatchedConfig<half::bf16>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError> {
        let alpha = cfg.gemm.alpha.to_f32();
        let beta = cfg.gemm.beta.to_f32();
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (b, _record_b) = b.device_ptr(&self.stream);
        let (c, _record_c) = c.device_ptr_mut(&self.stream);
        unsafe {
            result::gemm_strided_batched_ex(
                self.handle,
                cfg.gemm.transa,
                cfg.gemm.transb,
                cfg.gemm.m,
                cfg.gemm.n,
                cfg.gemm.k,
                (&alpha) as *const f32 as *const c_void,
                a as *const c_void,
                sys::hipDataType::HIP_R_16BF,
                cfg.gemm.lda,
                cfg.stride_a,
                b as *const c_void,
                sys::hipDataType::HIP_R_16BF,
                cfg.gemm.ldb,
                cfg.stride_b,
                (&beta) as *const f32 as *const c_void,
                c,
                sys::hipDataType::HIP_R_16BF,
                cfg.gemm.ldc,
                cfg.stride_c,
                cfg.batch_size,
                sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F,
                sys::hipblasGemmAlgo_t::HIPBLAS_GEMM_DEFAULT,
            )
        }
    }
}

impl Gemm<f32> for HipBlas {
    unsafe fn gemm<A: DevicePtr<f32>, B: DevicePtr<f32>, C: DevicePtrMut<f32>>(
        &self,
        cfg: GemmConfig<f32>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError> {
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (b, _record_b) = b.device_ptr(&self.stream);
        let (c, _record_c) = c.device_ptr_mut(&self.stream);
        unsafe {
            result::sgemm(
                self.handle,
                cfg.transa,
                cfg.transb,
                cfg.m,
                cfg.n,
                cfg.k,
                (&cfg.alpha) as *const f32,
                a as *const f32,
                cfg.lda,
                b as *const f32,
                cfg.ldb,
                (&cfg.beta) as *const f32,
                c as *mut f32,
                cfg.ldc,
            )
        }
    }

    unsafe fn gemm_strided_batched<A: DevicePtr<f32>, B: DevicePtr<f32>, C: DevicePtrMut<f32>>(
        &self,
        cfg: StridedBatchedConfig<f32>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError> {
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (b, _record_b) = b.device_ptr(&self.stream);
        let (c, _record_c) = c.device_ptr_mut(&self.stream);
        unsafe {
            result::sgemm_strided_batched(
                self.handle,
                cfg.gemm.transa,
                cfg.gemm.transb,
                cfg.gemm.m,
                cfg.gemm.n,
                cfg.gemm.k,
                (&cfg.gemm.alpha) as *const f32,
                a as *const f32,
                cfg.gemm.lda,
                cfg.stride_a,
                b as *const f32,
                cfg.gemm.ldb,
                cfg.stride_b,
                (&cfg.gemm.beta) as *const f32,
                c as *mut f32,
                cfg.gemm.ldc,
                cfg.stride_c,
                cfg.batch_size,
            )
        }
    }
}

impl Gemm<f64> for HipBlas {
    unsafe fn gemm<A: DevicePtr<f64>, B: DevicePtr<f64>, C: DevicePtrMut<f64>>(
        &self,
        cfg: GemmConfig<f64>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError> {
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (b, _record_b) = b.device_ptr(&self.stream);
        let (c, _record_c) = c.device_ptr_mut(&self.stream);
        unsafe {
            result::dgemm(
                self.handle,
                cfg.transa,
                cfg.transb,
                cfg.m,
                cfg.n,
                cfg.k,
                (&cfg.alpha) as *const f64,
                a as *const f64,
                cfg.lda,
                b as *const f64,
                cfg.ldb,
                (&cfg.beta) as *const f64,
                c as *mut f64,
                cfg.ldc,
            )
        }
    }

    unsafe fn gemm_strided_batched<A: DevicePtr<f64>, B: DevicePtr<f64>, C: DevicePtrMut<f64>>(
        &self,
        cfg: StridedBatchedConfig<f64>,
        a: &A,
        b: &B,
        c: &mut C,
    ) -> Result<(), HipblasError> {
        let (a, _record_a) = a.device_ptr(&self.stream);
        let (b, _record_b) = b.device_ptr(&self.stream);
        let (c, _record_c) = c.device_ptr_mut(&self.stream);
        unsafe {
            result::dgemm_strided_batched(
                self.handle,
                cfg.gemm.transa,
                cfg.gemm.transb,
                cfg.gemm.m,
                cfg.gemm.n,
                cfg.gemm.k,
                (&cfg.gemm.alpha) as *const f64,
                a as *const f64,
                cfg.gemm.lda,
                cfg.stride_a,
                b as *const f64,
                cfg.gemm.ldb,
                cfg.stride_b,
                (&cfg.gemm.beta) as *const f64,
                c as *mut f64,
                cfg.gemm.ldc,
                cfg.stride_c,
                cfg.batch_size,
            )
        }
    }
}
