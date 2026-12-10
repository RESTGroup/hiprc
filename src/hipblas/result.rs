//! Thin `Result` wrappers over [`crate::hipblas::sys`].
//!
//! Functions that accept raw handles or device pointers are `unsafe`: the
//! caller must uphold the assumptions of the corresponding hipBLAS routine.
#![allow(clippy::missing_safety_doc)]

use super::sys;
use crate::hip::result::HipError;
use core::ffi::{CStr, c_int, c_void};
use core::mem::MaybeUninit;

/// ROCm 6.4 and DTK 25.04/26.04 declared `hipblasGemmEx` with the legacy
/// data-type enum.
#[cfg(any(feature = "rocm-06040", feature = "dtk-25040", feature = "dtk-26040"))]
fn legacy_data_type(value: sys::hipDataType) -> sys::hipblasDatatype_t {
    use sys::hipDataType as Data;
    use sys::hipblasDatatype_t as Legacy;
    match value {
        Data::HIP_R_16F => Legacy::HIPBLAS_R_16F,
        Data::HIP_R_32F => Legacy::HIPBLAS_R_32F,
        Data::HIP_R_64F => Legacy::HIPBLAS_R_64F,
        Data::HIP_C_16F => Legacy::HIPBLAS_C_16F,
        Data::HIP_C_32F => Legacy::HIPBLAS_C_32F,
        Data::HIP_C_64F => Legacy::HIPBLAS_C_64F,
        Data::HIP_R_8I => Legacy::HIPBLAS_R_8I,
        Data::HIP_R_8U => Legacy::HIPBLAS_R_8U,
        Data::HIP_R_32I => Legacy::HIPBLAS_R_32I,
        Data::HIP_R_32U => Legacy::HIPBLAS_R_32U,
        Data::HIP_C_8I => Legacy::HIPBLAS_C_8I,
        Data::HIP_C_8U => Legacy::HIPBLAS_C_8U,
        Data::HIP_C_32I => Legacy::HIPBLAS_C_32I,
        Data::HIP_C_32U => Legacy::HIPBLAS_C_32U,
        Data::HIP_R_16BF => Legacy::HIPBLAS_R_16B,
        Data::HIP_C_16BF => Legacy::HIPBLAS_C_16B,
        _ => Legacy::HIPBLAS_DATATYPE_INVALID,
    }
}

#[cfg(any(feature = "rocm-06040", feature = "dtk-25040", feature = "dtk-26040"))]
fn legacy_compute_type(value: sys::hipblasComputeType_t) -> sys::hipblasDatatype_t {
    use sys::hipblasComputeType_t as Compute;
    use sys::hipblasDatatype_t as Legacy;
    match value {
        Compute::HIPBLAS_COMPUTE_16F | Compute::HIPBLAS_COMPUTE_16F_PEDANTIC => {
            Legacy::HIPBLAS_R_16F
        }
        Compute::HIPBLAS_COMPUTE_32F
        | Compute::HIPBLAS_COMPUTE_32F_PEDANTIC
        | Compute::HIPBLAS_COMPUTE_32F_FAST_16F
        | Compute::HIPBLAS_COMPUTE_32F_FAST_16BF
        | Compute::HIPBLAS_COMPUTE_32F_FAST_TF32 => Legacy::HIPBLAS_R_32F,
        Compute::HIPBLAS_COMPUTE_64F | Compute::HIPBLAS_COMPUTE_64F_PEDANTIC => {
            Legacy::HIPBLAS_R_64F
        }
        Compute::HIPBLAS_COMPUTE_32I | Compute::HIPBLAS_COMPUTE_32I_PEDANTIC => {
            Legacy::HIPBLAS_R_32I
        }
    }
}

#[cfg(not(any(feature = "rocm-06040", feature = "dtk-25040", feature = "dtk-26040")))]
fn legacy_data_type(value: sys::hipDataType) -> sys::hipDataType {
    value
}

#[cfg(not(any(feature = "rocm-06040", feature = "dtk-25040", feature = "dtk-26040")))]
fn legacy_compute_type(value: sys::hipblasComputeType_t) -> sys::hipblasComputeType_t {
    value
}

/// Result type for hipBLAS calls.
pub type HipblasResult<T> = Result<T, HipblasError>;

/// A hipBLAS status code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HipblasError(pub sys::hipblasStatus_t);

impl HipblasError {
    /// Converts a raw status code into a result, treating success as `Ok(())`.
    pub fn result(self) -> HipblasResult<()> {
        if self.0 == sys::hipblasStatus_t::HIPBLAS_STATUS_SUCCESS {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// The raw status code.
    pub fn code(&self) -> sys::hipblasStatus_t {
        self.0
    }

    /// The hipBLAS description of this status.
    pub fn description(&self) -> String {
        let raw = unsafe { sys::hipblasStatusToString(self.0) };
        if raw.is_null() {
            return format!("{:?}", self.0);
        }
        unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .into_owned()
    }
}

impl core::fmt::Debug for HipblasError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "HipblasError({:?}: {})", self.0, self.description())
    }
}

impl core::fmt::Display for HipblasError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} ({:?})", self.description(), self.0)
    }
}

impl std::error::Error for HipblasError {}

impl From<HipblasError> for HipError {
    fn from(error: HipblasError) -> Self {
        use crate::hip::sys as hipsys;
        use sys::hipblasStatus_t as Status;
        let code = match error.0 {
            Status::HIPBLAS_STATUS_NOT_INITIALIZED => hipsys::hipError_t::hipErrorNotInitialized,
            Status::HIPBLAS_STATUS_ALLOC_FAILED => hipsys::hipError_t::hipErrorOutOfMemory,
            Status::HIPBLAS_STATUS_INVALID_VALUE => hipsys::hipError_t::hipErrorInvalidValue,
            Status::HIPBLAS_STATUS_MAPPING_ERROR => hipsys::hipError_t::hipErrorMapFailed,
            Status::HIPBLAS_STATUS_EXECUTION_FAILED => hipsys::hipError_t::hipErrorLaunchFailure,
            Status::HIPBLAS_STATUS_INTERNAL_ERROR => hipsys::hipError_t::hipErrorUnknown,
            Status::HIPBLAS_STATUS_ARCH_MISMATCH => hipsys::hipError_t::hipErrorNoBinaryForGpu,
            Status::HIPBLAS_STATUS_HANDLE_IS_NULLPTR => hipsys::hipError_t::hipErrorInvalidHandle,
            Status::HIPBLAS_STATUS_NOT_SUPPORTED => hipsys::hipError_t::hipErrorNotSupported,
            Status::HIPBLAS_STATUS_INVALID_ENUM => hipsys::hipError_t::hipErrorInvalidValue,
            Status::HIPBLAS_STATUS_SUCCESS => hipsys::hipError_t::hipSuccess,
            Status::HIPBLAS_STATUS_UNKNOWN => hipsys::hipError_t::hipErrorUnknown,
        };
        HipError(code)
    }
}

/// Converts a raw `hipblasStatus_t` into a hipBLAS result.
pub(crate) trait HipblasStatusExt {
    /// Converts a raw status code into a result, treating success as `Ok(())`.
    fn result(self) -> HipblasResult<()>;
}

impl HipblasStatusExt for sys::hipblasStatus_t {
    fn result(self) -> HipblasResult<()> {
        HipblasError(self).result()
    }
}

/// Creates a hipBLAS handle.
pub fn create_handle() -> HipblasResult<sys::hipblasHandle_t> {
    let mut handle = MaybeUninit::uninit();
    unsafe {
        sys::hipblasCreate(handle.as_mut_ptr()).result()?;
        Ok(handle.assume_init())
    }
}

/// Destroys a handle previously created with [`create_handle`].
///
/// # Safety
///
/// `handle` must not have been destroyed already.
pub unsafe fn destroy_handle(handle: sys::hipblasHandle_t) -> HipblasResult<()> {
    unsafe { sys::hipblasDestroy(handle) }.result()
}

/// Sets the stream hipBLAS will use.
///
/// # Safety
///
/// `handle` and `stream` must be valid.
pub unsafe fn set_stream(
    handle: sys::hipblasHandle_t,
    stream: sys::hipStream_t,
) -> HipblasResult<()> {
    unsafe { sys::hipblasSetStream(handle, stream) }.result()
}

/// Sets the handle's pointer mode.
///
/// # Safety
///
/// `handle` must be valid.
pub unsafe fn set_pointer_mode(
    handle: sys::hipblasHandle_t,
    mode: sys::hipblasPointerMode_t,
) -> HipblasResult<()> {
    unsafe { sys::hipblasSetPointerMode(handle, mode) }.result()
}

/// Gets the handle's pointer mode.
///
/// # Safety
///
/// `handle` must be valid.
pub unsafe fn get_pointer_mode(
    handle: sys::hipblasHandle_t,
) -> HipblasResult<sys::hipblasPointerMode_t> {
    let mut mode = MaybeUninit::uninit();
    unsafe {
        sys::hipblasGetPointerMode(handle, mode.as_mut_ptr()).result()?;
        Ok(mode.assume_init())
    }
}

/// Sets the handle's atomics mode.
///
/// # Safety
///
/// `handle` must be valid.
pub unsafe fn set_atomics_mode(
    handle: sys::hipblasHandle_t,
    mode: sys::hipblasAtomicsMode_t,
) -> HipblasResult<()> {
    unsafe { sys::hipblasSetAtomicsMode(handle, mode) }.result()
}

/// Gets the handle's atomics mode.
///
/// # Safety
///
/// `handle` must be valid.
pub unsafe fn get_atomics_mode(
    handle: sys::hipblasHandle_t,
) -> HipblasResult<sys::hipblasAtomicsMode_t> {
    let mut mode = MaybeUninit::uninit();
    unsafe {
        sys::hipblasGetAtomicsMode(handle, mode.as_mut_ptr()).result()?;
        Ok(mode.assume_init())
    }
}

/// Single precision matrix-vector multiplication.
///
/// # Safety
///
/// `a`, `x`, and `y` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; sizes and strides must be valid.
#[allow(clippy::too_many_arguments)]
pub unsafe fn sgemv(
    handle: sys::hipblasHandle_t,
    trans: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    alpha: *const f32,
    a: *const f32,
    lda: c_int,
    x: *const f32,
    incx: c_int,
    beta: *const f32,
    y: *mut f32,
    incy: c_int,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasSgemv(handle, trans, m, n, alpha, a, lda, x, incx, beta, y, incy).result()
    }
}

/// Double precision matrix-vector multiplication.
///
/// # Safety
///
/// `a`, `x`, and `y` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; sizes and strides must be valid.
#[allow(clippy::too_many_arguments)]
pub unsafe fn dgemv(
    handle: sys::hipblasHandle_t,
    trans: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    alpha: *const f64,
    a: *const f64,
    lda: c_int,
    x: *const f64,
    incx: c_int,
    beta: *const f64,
    y: *mut f64,
    incy: c_int,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasDgemv(handle, trans, m, n, alpha, a, lda, x, incx, beta, y, incy).result()
    }
}

/// Single precision matrix multiplication.
///
/// # Safety
///
/// `a`, `b`, and `c` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; sizes and strides must be valid.
#[allow(clippy::too_many_arguments)]
pub unsafe fn sgemm(
    handle: sys::hipblasHandle_t,
    transa: sys::hipblasOperation_t,
    transb: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const f32,
    a: *const f32,
    lda: c_int,
    b: *const f32,
    ldb: c_int,
    beta: *const f32,
    c: *mut f32,
    ldc: c_int,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasSgemm(
            handle, transa, transb, m, n, k, alpha, a, lda, b, ldb, beta, c, ldc,
        )
        .result()
    }
}

/// Double precision matrix multiplication.
///
/// # Safety
///
/// `a`, `b`, and `c` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; sizes and strides must be valid.
#[allow(clippy::too_many_arguments)]
pub unsafe fn dgemm(
    handle: sys::hipblasHandle_t,
    transa: sys::hipblasOperation_t,
    transb: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const f64,
    a: *const f64,
    lda: c_int,
    b: *const f64,
    ldb: c_int,
    beta: *const f64,
    c: *mut f64,
    ldc: c_int,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasDgemm(
            handle, transa, transb, m, n, k, alpha, a, lda, b, ldb, beta, c, ldc,
        )
        .result()
    }
}

/// Half precision matrix multiplication.
///
/// # Safety
///
/// `a`, `b`, and `c` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; sizes and strides must be valid.
#[allow(clippy::too_many_arguments)]
pub unsafe fn hgemm(
    handle: sys::hipblasHandle_t,
    transa: sys::hipblasOperation_t,
    transb: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const sys::hipblasHalf,
    a: *const sys::hipblasHalf,
    lda: c_int,
    b: *const sys::hipblasHalf,
    ldb: c_int,
    beta: *const sys::hipblasHalf,
    c: *mut sys::hipblasHalf,
    ldc: c_int,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasHgemm(
            handle, transa, transb, m, n, k, alpha, a, lda, b, ldb, beta, c, ldc,
        )
        .result()
    }
}

/// Single precision strided batched matrix multiplication.
///
/// # Safety
///
/// `a`, `b`, and `c` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; sizes and strides must be valid.
#[allow(clippy::too_many_arguments)]
pub unsafe fn sgemm_strided_batched(
    handle: sys::hipblasHandle_t,
    transa: sys::hipblasOperation_t,
    transb: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const f32,
    a: *const f32,
    lda: c_int,
    stride_a: sys::hipblasStride,
    b: *const f32,
    ldb: c_int,
    stride_b: sys::hipblasStride,
    beta: *const f32,
    c: *mut f32,
    ldc: c_int,
    stride_c: sys::hipblasStride,
    batch_size: c_int,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasSgemmStridedBatched(
            handle, transa, transb, m, n, k, alpha, a, lda, stride_a, b, ldb, stride_b, beta, c,
            ldc, stride_c, batch_size,
        )
        .result()
    }
}

/// Double precision strided batched matrix multiplication.
///
/// # Safety
///
/// `a`, `b`, and `c` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; sizes and strides must be valid.
#[allow(clippy::too_many_arguments)]
pub unsafe fn dgemm_strided_batched(
    handle: sys::hipblasHandle_t,
    transa: sys::hipblasOperation_t,
    transb: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const f64,
    a: *const f64,
    lda: c_int,
    stride_a: sys::hipblasStride,
    b: *const f64,
    ldb: c_int,
    stride_b: sys::hipblasStride,
    beta: *const f64,
    c: *mut f64,
    ldc: c_int,
    stride_c: sys::hipblasStride,
    batch_size: c_int,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasDgemmStridedBatched(
            handle, transa, transb, m, n, k, alpha, a, lda, stride_a, b, ldb, stride_b, beta, c,
            ldc, stride_c, batch_size,
        )
        .result()
    }
}

/// Half precision strided batched matrix multiplication.
///
/// # Safety
///
/// `a`, `b`, and `c` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; sizes and strides must be valid.
#[allow(clippy::too_many_arguments)]
pub unsafe fn hgemm_strided_batched(
    handle: sys::hipblasHandle_t,
    transa: sys::hipblasOperation_t,
    transb: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const sys::hipblasHalf,
    a: *const sys::hipblasHalf,
    lda: c_int,
    stride_a: sys::hipblasStride,
    b: *const sys::hipblasHalf,
    ldb: c_int,
    stride_b: sys::hipblasStride,
    beta: *const sys::hipblasHalf,
    c: *mut sys::hipblasHalf,
    ldc: c_int,
    stride_c: sys::hipblasStride,
    batch_size: c_int,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasHgemmStridedBatched(
            handle, transa, transb, m, n, k, alpha, a, lda, stride_a, b, ldb, stride_b, beta, c,
            ldc, stride_c, batch_size,
        )
        .result()
    }
}

/// Matrix multiplication with explicit data and compute types.
///
/// # Safety
///
/// `a`, `b`, and `c` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; types, sizes, and strides must be
/// consistent.
#[allow(clippy::too_many_arguments)]
pub unsafe fn gemm_ex(
    handle: sys::hipblasHandle_t,
    transa: sys::hipblasOperation_t,
    transb: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const c_void,
    a: *const c_void,
    a_type: sys::hipDataType,
    lda: c_int,
    b: *const c_void,
    b_type: sys::hipDataType,
    ldb: c_int,
    beta: *const c_void,
    c: *mut c_void,
    c_type: sys::hipDataType,
    ldc: c_int,
    compute_type: sys::hipblasComputeType_t,
    algo: sys::hipblasGemmAlgo_t,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasGemmEx(
            handle,
            transa,
            transb,
            m,
            n,
            k,
            alpha,
            a,
            legacy_data_type(a_type),
            lda,
            b,
            legacy_data_type(b_type),
            ldb,
            beta,
            c,
            legacy_data_type(c_type),
            ldc,
            legacy_compute_type(compute_type),
            algo,
        )
        .result()
    }
}

/// Strided batched matrix multiplication with explicit data and compute types.
///
/// # Safety
///
/// `a`, `b`, and `c` must be valid device pointers; `alpha` and `beta` must
/// point to readable host or device scalars; types, sizes, and strides must be
/// consistent.
#[allow(clippy::too_many_arguments)]
pub unsafe fn gemm_strided_batched_ex(
    handle: sys::hipblasHandle_t,
    transa: sys::hipblasOperation_t,
    transb: sys::hipblasOperation_t,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const c_void,
    a: *const c_void,
    a_type: sys::hipDataType,
    lda: c_int,
    stride_a: sys::hipblasStride,
    b: *const c_void,
    b_type: sys::hipDataType,
    ldb: c_int,
    stride_b: sys::hipblasStride,
    beta: *const c_void,
    c: *mut c_void,
    c_type: sys::hipDataType,
    ldc: c_int,
    stride_c: sys::hipblasStride,
    batch_size: c_int,
    compute_type: sys::hipblasComputeType_t,
    algo: sys::hipblasGemmAlgo_t,
) -> HipblasResult<()> {
    unsafe {
        sys::hipblasGemmStridedBatchedEx(
            handle,
            transa,
            transb,
            m,
            n,
            k,
            alpha,
            a,
            legacy_data_type(a_type),
            lda,
            stride_a,
            b,
            legacy_data_type(b_type),
            ldb,
            stride_b,
            beta,
            c,
            legacy_data_type(c_type),
            ldc,
            stride_c,
            batch_size,
            legacy_compute_type(compute_type),
            algo,
        )
        .result()
    }
}

/// Single precision sum of absolute values.
///
/// # Safety
///
/// `x` must be a valid device pointer; `result` must point to writable memory
/// consistent with the handle's pointer mode; `n * incx` must fit in `x`.
pub unsafe fn sasum(
    handle: sys::hipblasHandle_t,
    n: c_int,
    x: *const f32,
    incx: c_int,
    result: *mut f32,
) -> HipblasResult<()> {
    unsafe { sys::hipblasSasum(handle, n, x, incx, result) }.result()
}

/// Double precision sum of absolute values.
///
/// # Safety
///
/// `x` must be a valid device pointer; `result` must point to writable memory
/// consistent with the handle's pointer mode; `n * incx` must fit in `x`.
pub unsafe fn dasum(
    handle: sys::hipblasHandle_t,
    n: c_int,
    x: *const f64,
    incx: c_int,
    result: *mut f64,
) -> HipblasResult<()> {
    unsafe { sys::hipblasDasum(handle, n, x, incx, result) }.result()
}

/// Single precision Euclidean norm.
///
/// # Safety
///
/// `x` must be a valid device pointer; `result` must point to writable memory
/// consistent with the handle's pointer mode; `n * incx` must fit in `x`.
pub unsafe fn snrm2(
    handle: sys::hipblasHandle_t,
    n: c_int,
    x: *const f32,
    incx: c_int,
    result: *mut f32,
) -> HipblasResult<()> {
    unsafe { sys::hipblasSnrm2(handle, n, x, incx, result) }.result()
}

/// Double precision Euclidean norm.
///
/// # Safety
///
/// `x` must be a valid device pointer; `result` must point to writable memory
/// consistent with the handle's pointer mode; `n * incx` must fit in `x`.
pub unsafe fn dnrm2(
    handle: sys::hipblasHandle_t,
    n: c_int,
    x: *const f64,
    incx: c_int,
    result: *mut f64,
) -> HipblasResult<()> {
    unsafe { sys::hipblasDnrm2(handle, n, x, incx, result) }.result()
}

/// Single precision vector scaling.
///
/// # Safety
///
/// `x` must be a valid device pointer; `alpha` must point to a readable host
/// or device scalar; `n * incx` must fit in `x`.
pub unsafe fn sscal(
    handle: sys::hipblasHandle_t,
    n: c_int,
    alpha: *const f32,
    x: *mut f32,
    incx: c_int,
) -> HipblasResult<()> {
    unsafe { sys::hipblasSscal(handle, n, alpha, x, incx) }.result()
}

/// Double precision vector scaling.
///
/// # Safety
///
/// `x` must be a valid device pointer; `alpha` must point to a readable host
/// or device scalar; `n * incx` must fit in `x`.
pub unsafe fn dscal(
    handle: sys::hipblasHandle_t,
    n: c_int,
    alpha: *const f64,
    x: *mut f64,
    incx: c_int,
) -> HipblasResult<()> {
    unsafe { sys::hipblasDscal(handle, n, alpha, x, incx) }.result()
}

/// Single precision vector copy.
///
/// # Safety
///
/// `x` and `y` must be valid device pointers; `n * incx` and `n * incy` must
/// fit in the respective buffers.
pub unsafe fn scopy(
    handle: sys::hipblasHandle_t,
    n: c_int,
    x: *const f32,
    incx: c_int,
    y: *mut f32,
    incy: c_int,
) -> HipblasResult<()> {
    unsafe { sys::hipblasScopy(handle, n, x, incx, y, incy) }.result()
}

/// Double precision vector copy.
///
/// # Safety
///
/// `x` and `y` must be valid device pointers; `n * incx` and `n * incy` must
/// fit in the respective buffers.
pub unsafe fn dcopy(
    handle: sys::hipblasHandle_t,
    n: c_int,
    x: *const f64,
    incx: c_int,
    y: *mut f64,
    incy: c_int,
) -> HipblasResult<()> {
    unsafe { sys::hipblasDcopy(handle, n, x, incx, y, incy) }.result()
}

/// Single precision dot product.
///
/// # Safety
///
/// `x` and `y` must be valid device pointers; `result` must point to writable
/// memory consistent with the handle's pointer mode.
pub unsafe fn sdot(
    handle: sys::hipblasHandle_t,
    n: c_int,
    x: *const f32,
    incx: c_int,
    y: *const f32,
    incy: c_int,
    result: *mut f32,
) -> HipblasResult<()> {
    unsafe { sys::hipblasSdot(handle, n, x, incx, y, incy, result) }.result()
}

/// Double precision dot product.
///
/// # Safety
///
/// `x` and `y` must be valid device pointers; `result` must point to writable
/// memory consistent with the handle's pointer mode.
pub unsafe fn ddot(
    handle: sys::hipblasHandle_t,
    n: c_int,
    x: *const f64,
    incx: c_int,
    y: *const f64,
    incy: c_int,
    result: *mut f64,
) -> HipblasResult<()> {
    unsafe { sys::hipblasDdot(handle, n, x, incx, y, incy, result) }.result()
}

/// Single precision scaled vector addition.
///
/// # Safety
///
/// `x` and `y` must be valid device pointers; `alpha` must point to a readable
/// host or device scalar; `n * incx` and `n * incy` must fit in the respective
/// buffers.
pub unsafe fn saxpy(
    handle: sys::hipblasHandle_t,
    n: c_int,
    alpha: *const f32,
    x: *const f32,
    incx: c_int,
    y: *mut f32,
    incy: c_int,
) -> HipblasResult<()> {
    unsafe { sys::hipblasSaxpy(handle, n, alpha, x, incx, y, incy) }.result()
}

/// Double precision scaled vector addition.
///
/// # Safety
///
/// `x` and `y` must be valid device pointers; `alpha` must point to a readable
/// host or device scalar; `n * incx` and `n * incy` must fit in the respective
/// buffers.
pub unsafe fn daxpy(
    handle: sys::hipblasHandle_t,
    n: c_int,
    alpha: *const f64,
    x: *const f64,
    incx: c_int,
    y: *mut f64,
    incy: c_int,
) -> HipblasResult<()> {
    unsafe { sys::hipblasDaxpy(handle, n, alpha, x, incx, y, incy) }.result()
}

/// Half precision scaled vector addition.
///
/// # Safety
///
/// `x` and `y` must be valid device pointers; `alpha` must point to a readable
/// host or device scalar; `n * incx` and `n * incy` must fit in the respective
/// buffers.
pub unsafe fn haxpy(
    handle: sys::hipblasHandle_t,
    n: c_int,
    alpha: *const sys::hipblasHalf,
    x: *const sys::hipblasHalf,
    incx: c_int,
    y: *mut sys::hipblasHalf,
    incy: c_int,
) -> HipblasResult<()> {
    unsafe { sys::hipblasHaxpy(handle, n, alpha, x, incx, y, incy) }.result()
}

/// Half precision dot product.
///
/// # Safety
///
/// `x` and `y` must be valid device pointers; `result` must point to writable
/// memory consistent with the handle's pointer mode.
pub unsafe fn hdot(
    handle: sys::hipblasHandle_t,
    n: c_int,
    x: *const sys::hipblasHalf,
    incx: c_int,
    y: *const sys::hipblasHalf,
    incy: c_int,
    result: *mut sys::hipblasHalf,
) -> HipblasResult<()> {
    unsafe { sys::hipblasHdot(handle, n, x, incx, y, incy, result) }.result()
}
