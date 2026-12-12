//! Generated result wrappers over [`sys`].
//!
//! One wrapper per `sys` entry point: same name, same signature, the
//! status return mapped to [`Result`]. Regenerate with
//! `cargo run --manifest-path bindings_generator/Cargo.toml`; do not hand-edit.
#![allow(clippy::missing_safety_doc)]
#![allow(clippy::too_many_arguments)]
#![allow(non_snake_case)]
#![allow(unexpected_cfgs)]
#![allow(clippy::non_minimal_cfg)]
#![allow(unreachable_patterns)]
use super::sys;
use super::sys::*;
pub type RocblasResult<T> = core::result::Result<T, RocblasError>;
/// A status code from the library.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RocblasError(pub sys::rocblas_status_);
impl RocblasError {
    /// Treats the success variant as `Ok(())`.
    pub fn result(self) -> RocblasResult<()> {
        if self.0 == sys::rocblas_status_::rocblas_status_success {
            core::result::Result::Ok(())
        } else {
            core::result::Result::Err(self)
        }
    }
    /// The raw status code.
    #[must_use]
    pub fn code(&self) -> sys::rocblas_status_ {
        self.0
    }
    /// The status variant name, in words.
    #[must_use]
    pub fn description(&self) -> &'static str {
        match self.0 {
            sys::rocblas_status_::rocblas_status_success => "rocblas status success",
            sys::rocblas_status_::rocblas_status_invalid_handle => "rocblas status invalid handle",
            sys::rocblas_status_::rocblas_status_not_implemented => {
                "rocblas status not implemented"
            }
            sys::rocblas_status_::rocblas_status_invalid_pointer => {
                "rocblas status invalid pointer"
            }
            sys::rocblas_status_::rocblas_status_invalid_size => "rocblas status invalid size",
            sys::rocblas_status_::rocblas_status_memory_error => "rocblas status memory error",
            sys::rocblas_status_::rocblas_status_internal_error => "rocblas status internal error",
            sys::rocblas_status_::rocblas_status_perf_degraded => "rocblas status perf degraded",
            sys::rocblas_status_::rocblas_status_size_query_mismatch => {
                "rocblas status size query mismatch"
            }
            sys::rocblas_status_::rocblas_status_size_increased => "rocblas status size increased",
            sys::rocblas_status_::rocblas_status_size_unchanged => "rocblas status size unchanged",
            sys::rocblas_status_::rocblas_status_invalid_value => "rocblas status invalid value",
            sys::rocblas_status_::rocblas_status_continue => "rocblas status continue",
            sys::rocblas_status_::rocblas_status_check_numerics_fail => {
                "rocblas status check numerics fail"
            }
            sys::rocblas_status_::rocblas_status_excluded_from_build => {
                "rocblas status excluded from build"
            }
            sys::rocblas_status_::rocblas_status_arch_mismatch => "rocblas status arch mismatch",
            _ => "unknown status",
        }
    }
}
impl std::fmt::Debug for RocblasError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}({:?}: {})",
            stringify!(RocblasError),
            self.0,
            self.description()
        )
    }
}
impl std::fmt::Display for RocblasError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.description())
    }
}
impl std::error::Error for RocblasError {}
pub(crate) trait StatusExt {
    fn result(self) -> RocblasResult<()>;
}
impl StatusExt for sys::rocblas_status_ {
    fn result(self) -> RocblasResult<()> {
        RocblasError(self).result()
    }
}
/// Thin wrapper over [`sys::rocblas_abort`].
pub unsafe fn rocblas_abort() -> ! {
    unsafe { sys::rocblas_abort() }
}
/// Thin wrapper over [`sys::rocblas_axpy_batched_ex`].
pub unsafe fn rocblas_axpy_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    batch_count: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_axpy_batched_ex(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_axpy_batched_ex_64`].
pub unsafe fn rocblas_axpy_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    batch_count: i64,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_axpy_batched_ex_64(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_axpy_ex`].
pub unsafe fn rocblas_axpy_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_axpy_ex(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_axpy_ex_64`].
pub unsafe fn rocblas_axpy_ex_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_axpy_ex_64(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_axpy_strided_batched_ex`].
pub unsafe fn rocblas_axpy_strided_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_axpy_strided_batched_ex(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            stridex,
            y,
            y_type,
            incy,
            stridey,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_axpy_strided_batched_ex_64`].
pub unsafe fn rocblas_axpy_strided_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_axpy_strided_batched_ex_64(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            stridex,
            y,
            y_type,
            incy,
            stridey,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_bfdot`].
pub unsafe fn rocblas_bfdot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_bfloat16,
    incx: rocblas_int,
    y: *const rocblas_bfloat16,
    incy: rocblas_int,
    result: *mut rocblas_bfloat16,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_bfdot(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_bfdot_64`].
pub unsafe fn rocblas_bfdot_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_bfloat16,
    incx: i64,
    y: *const rocblas_bfloat16,
    incy: i64,
    result: *mut rocblas_bfloat16,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_bfdot_64(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_bfdot_batched`].
pub unsafe fn rocblas_bfdot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_bfloat16,
    incx: rocblas_int,
    y: *const *const rocblas_bfloat16,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_bfloat16,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_bfdot_batched(handle, n, x, incx, y, incy, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_bfdot_batched_64`].
pub unsafe fn rocblas_bfdot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_bfloat16,
    incx: i64,
    y: *const *const rocblas_bfloat16,
    incy: i64,
    batch_count: i64,
    result: *mut rocblas_bfloat16,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_bfdot_batched_64(handle, n, x, incx, y, incy, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_bfdot_strided_batched`].
pub unsafe fn rocblas_bfdot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_bfloat16,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_bfloat16,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_bfloat16,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_bfdot_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_bfdot_strided_batched_64`].
pub unsafe fn rocblas_bfdot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_bfloat16,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_bfloat16,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
    result: *mut rocblas_bfloat16,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_bfdot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_caxpy`].
pub unsafe fn rocblas_caxpy(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_caxpy(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_caxpy_64`].
pub unsafe fn rocblas_caxpy_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    y: *mut rocblas_float_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_caxpy_64(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_caxpy_batched`].
pub unsafe fn rocblas_caxpy_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_caxpy_batched(handle, n, alpha, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_caxpy_batched_64`].
pub unsafe fn rocblas_caxpy_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: i64,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_caxpy_batched_64(handle, n, alpha, x, incx, y, incy, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_caxpy_strided_batched`].
pub unsafe fn rocblas_caxpy_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_caxpy_strided_batched(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_caxpy_strided_batched_64`].
pub unsafe fn rocblas_caxpy_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_caxpy_strided_batched_64(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ccopy`].
pub unsafe fn rocblas_ccopy(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ccopy(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_ccopy_64`].
pub unsafe fn rocblas_ccopy_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    y: *mut rocblas_float_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ccopy_64(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_ccopy_batched`].
pub unsafe fn rocblas_ccopy_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ccopy_batched(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_ccopy_batched_64`].
pub unsafe fn rocblas_ccopy_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ccopy_batched_64(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_ccopy_strided_batched`].
pub unsafe fn rocblas_ccopy_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ccopy_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ccopy_strided_batched_64`].
pub unsafe fn rocblas_ccopy_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ccopy_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cdgmm`].
pub unsafe fn rocblas_cdgmm(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdgmm(handle, side, m, n, A, lda, x, incx, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_cdgmm_64`].
pub unsafe fn rocblas_cdgmm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdgmm_64(handle, side, m, n, A, lda, x, incx, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_cdgmm_batched`].
pub unsafe fn rocblas_cdgmm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdgmm_batched(handle, side, m, n, A, lda, x, incx, C, ldc, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cdgmm_batched_64`].
pub unsafe fn rocblas_cdgmm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cdgmm_batched_64(handle, side, m, n, A, lda, x, incx, C, ldc, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cdgmm_strided_batched`].
pub unsafe fn rocblas_cdgmm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cdgmm_strided_batched(
            handle,
            side,
            m,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cdgmm_strided_batched_64`].
pub unsafe fn rocblas_cdgmm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cdgmm_strided_batched_64(
            handle,
            side,
            m,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cdotc`].
pub unsafe fn rocblas_cdotc(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdotc(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_cdotc_64`].
pub unsafe fn rocblas_cdotc_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    y: *const rocblas_float_complex,
    incy: i64,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdotc_64(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_cdotc_batched`].
pub unsafe fn rocblas_cdotc_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const *const rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdotc_batched(handle, n, x, incx, y, incy, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_cdotc_batched_64`].
pub unsafe fn rocblas_cdotc_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    y: *const *const rocblas_float_complex,
    incy: i64,
    batch_count: i64,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdotc_batched_64(handle, n, x, incx, y, incy, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_cdotc_strided_batched`].
pub unsafe fn rocblas_cdotc_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cdotc_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cdotc_strided_batched_64`].
pub unsafe fn rocblas_cdotc_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cdotc_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cdotu`].
pub unsafe fn rocblas_cdotu(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdotu(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_cdotu_64`].
pub unsafe fn rocblas_cdotu_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    y: *const rocblas_float_complex,
    incy: i64,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdotu_64(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_cdotu_batched`].
pub unsafe fn rocblas_cdotu_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const *const rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdotu_batched(handle, n, x, incx, y, incy, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_cdotu_batched_64`].
pub unsafe fn rocblas_cdotu_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    y: *const *const rocblas_float_complex,
    incy: i64,
    batch_count: i64,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cdotu_batched_64(handle, n, x, incx, y, incy, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_cdotu_strided_batched`].
pub unsafe fn rocblas_cdotu_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cdotu_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cdotu_strided_batched_64`].
pub unsafe fn rocblas_cdotu_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
    result: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cdotu_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgbmv`].
pub unsafe fn rocblas_cgbmv(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgbmv(
            handle, trans, m, n, kl, ku, alpha, A, lda, x, incx, beta, y, incy,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgbmv_64`].
pub unsafe fn rocblas_cgbmv_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgbmv_64(
            handle, trans, m, n, kl, ku, alpha, A, lda, x, incx, beta, y, incy,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgbmv_batched`].
pub unsafe fn rocblas_cgbmv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgbmv_batched(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgbmv_batched_64`].
pub unsafe fn rocblas_cgbmv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgbmv_batched_64(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgbmv_strided_batched`].
pub unsafe fn rocblas_cgbmv_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgbmv_strided_batched(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgbmv_strided_batched_64`].
pub unsafe fn rocblas_cgbmv_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgbmv_strided_batched_64(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgeam`].
pub unsafe fn rocblas_cgeam(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    beta: *const rocblas_float_complex,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeam(
            handle, transA, transB, m, n, alpha, A, lda, beta, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgeam_64`].
pub unsafe fn rocblas_cgeam_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    beta: *const rocblas_float_complex,
    B: *const rocblas_float_complex,
    ldb: i64,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeam_64(
            handle, transA, transB, m, n, alpha, A, lda, beta, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgeam_batched`].
pub unsafe fn rocblas_cgeam_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    beta: *const rocblas_float_complex,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeam_batched(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            beta,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgeam_batched_64`].
pub unsafe fn rocblas_cgeam_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    beta: *const rocblas_float_complex,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeam_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            beta,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgeam_strided_batched`].
pub unsafe fn rocblas_cgeam_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const rocblas_float_complex,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeam_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgeam_strided_batched_64`].
pub unsafe fn rocblas_cgeam_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const rocblas_float_complex,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeam_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemm`].
pub unsafe fn rocblas_cgemm(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cgemm_3m`].
pub unsafe fn rocblas_cgemm_3m(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_3m(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cgemm_3m_64`].
pub unsafe fn rocblas_cgemm_3m_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_3m_64(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cgemm_3m_strided_batched`].
pub unsafe fn rocblas_cgemm_3m_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_3m_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cgemm_3m_strided_batched_64`].
pub unsafe fn rocblas_cgemm_3m_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_3m_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemm_64`].
pub unsafe fn rocblas_cgemm_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_64(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemm_batched`].
pub unsafe fn rocblas_cgemm_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemm_batched_64`].
pub unsafe fn rocblas_cgemm_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cgemm_ex`].
pub unsafe fn rocblas_cgemm_ex(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_ex(
            handle, transA, transB, m, n, k, alpha, a, a_type, lda, b, b_type, ldb, beta, c,
            c_type, ldc, d, d_type, ldd,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cgemm_ex_64`].
pub unsafe fn rocblas_cgemm_ex_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: i64,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: i64,
    beta: *const rocblas_float_complex,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: i64,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_ex_64(
            handle, transA, transB, m, n, k, alpha, a, a_type, lda, b, b_type, ldb, beta, c,
            c_type, ldc, d, d_type, ldd,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemm_strided_batched`].
pub unsafe fn rocblas_cgemm_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemm_strided_batched_64`].
pub unsafe fn rocblas_cgemm_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemm_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemmt`].
pub unsafe fn rocblas_cgemmt(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemmt(
            handle, uplo, transA, transB, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgemmt_64`].
pub unsafe fn rocblas_cgemmt_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemmt_64(
            handle, uplo, transA, transB, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemmt_batched`].
pub unsafe fn rocblas_cgemmt_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemmt_batched(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgemmt_batched_64`].
pub unsafe fn rocblas_cgemmt_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemmt_batched_64(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemmt_strided_batched`].
pub unsafe fn rocblas_cgemmt_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemmt_strided_batched(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgemmt_strided_batched_64`].
pub unsafe fn rocblas_cgemmt_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemmt_strided_batched_64(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemv`].
pub unsafe fn rocblas_cgemv(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cgemv(handle, trans, m, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_cgemv_64`].
pub unsafe fn rocblas_cgemv_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cgemv_64(handle, trans, m, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_cgemv_batched`].
pub unsafe fn rocblas_cgemv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemv_batched(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemv_batched_64`].
pub unsafe fn rocblas_cgemv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemv_batched_64(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemv_strided_batched`].
pub unsafe fn rocblas_cgemv_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemv_strided_batched(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgemv_strided_batched_64`].
pub unsafe fn rocblas_cgemv_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgemv_strided_batched_64(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgerc`].
pub unsafe fn rocblas_cgerc(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cgerc(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_cgerc_64`].
pub unsafe fn rocblas_cgerc_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    y: *const rocblas_float_complex,
    incy: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cgerc_64(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_cgerc_batched`].
pub unsafe fn rocblas_cgerc_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const *const rocblas_float_complex,
    incy: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgerc_batched(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgerc_batched_64`].
pub unsafe fn rocblas_cgerc_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: i64,
    y: *const *const rocblas_float_complex,
    incy: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgerc_batched_64(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgerc_strided_batched`].
pub unsafe fn rocblas_cgerc_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgerc_strided_batched(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgerc_strided_batched_64`].
pub unsafe fn rocblas_cgerc_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgerc_strided_batched_64(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgeru`].
pub unsafe fn rocblas_cgeru(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cgeru(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_cgeru_64`].
pub unsafe fn rocblas_cgeru_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    y: *const rocblas_float_complex,
    incy: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cgeru_64(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_cgeru_batched`].
pub unsafe fn rocblas_cgeru_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const *const rocblas_float_complex,
    incy: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeru_batched(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgeru_batched_64`].
pub unsafe fn rocblas_cgeru_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: i64,
    y: *const *const rocblas_float_complex,
    incy: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeru_batched_64(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cgeru_strided_batched`].
pub unsafe fn rocblas_cgeru_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeru_strided_batched(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cgeru_strided_batched_64`].
pub unsafe fn rocblas_cgeru_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cgeru_strided_batched_64(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chbmv`].
pub unsafe fn rocblas_chbmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chbmv(handle, uplo, n, k, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_chbmv_64`].
pub unsafe fn rocblas_chbmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chbmv_64(handle, uplo, n, k, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_chbmv_batched`].
pub unsafe fn rocblas_chbmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chbmv_batched(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chbmv_batched_64`].
pub unsafe fn rocblas_chbmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chbmv_batched_64(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chbmv_strided_batched`].
pub unsafe fn rocblas_chbmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chbmv_strided_batched(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chbmv_strided_batched_64`].
pub unsafe fn rocblas_chbmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chbmv_strided_batched_64(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chemm`].
pub unsafe fn rocblas_chemm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemm(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chemm_64`].
pub unsafe fn rocblas_chemm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemm_64(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chemm_batched`].
pub unsafe fn rocblas_chemm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemm_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chemm_batched_64`].
pub unsafe fn rocblas_chemm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemm_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chemm_strided_batched`].
pub unsafe fn rocblas_chemm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemm_strided_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chemm_strided_batched_64`].
pub unsafe fn rocblas_chemm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemm_strided_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chemv`].
pub unsafe fn rocblas_chemv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chemv(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_chemv_64`].
pub unsafe fn rocblas_chemv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chemv_64(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_chemv_batched`].
pub unsafe fn rocblas_chemv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemv_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chemv_batched_64`].
pub unsafe fn rocblas_chemv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chemv_strided_batched`].
pub unsafe fn rocblas_chemv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chemv_strided_batched_64`].
pub unsafe fn rocblas_chemv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chemv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cher`].
pub unsafe fn rocblas_cher(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cher(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_cher2`].
pub unsafe fn rocblas_cher2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cher2(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_cher2_64`].
pub unsafe fn rocblas_cher2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    y: *const rocblas_float_complex,
    incy: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cher2_64(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_cher2_batched`].
pub unsafe fn rocblas_cher2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const *const rocblas_float_complex,
    incy: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cher2_batched_64`].
pub unsafe fn rocblas_cher2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: i64,
    y: *const *const rocblas_float_complex,
    incy: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cher2_strided_batched`].
pub unsafe fn rocblas_cher2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            A,
            lda,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cher2_strided_batched_64`].
pub unsafe fn rocblas_cher2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: i64,
    stride_y: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            A,
            lda,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cher2k`].
pub unsafe fn rocblas_cher2k(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2k(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cher2k_64`].
pub unsafe fn rocblas_cher2k_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2k_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cher2k_batched`].
pub unsafe fn rocblas_cher2k_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const f32,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2k_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cher2k_batched_64`].
pub unsafe fn rocblas_cher2k_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    beta: *const f32,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2k_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cher2k_strided_batched`].
pub unsafe fn rocblas_cher2k_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2k_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cher2k_strided_batched_64`].
pub unsafe fn rocblas_cher2k_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher2k_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cher_64`].
pub unsafe fn rocblas_cher_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const rocblas_float_complex,
    incx: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cher_64(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_cher_batched`].
pub unsafe fn rocblas_cher_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cher_batched(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cher_batched_64`].
pub unsafe fn rocblas_cher_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const *const rocblas_float_complex,
    incx: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cher_batched_64(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_cher_strided_batched`].
pub unsafe fn rocblas_cher_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            A,
            lda,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cher_strided_batched_64`].
pub unsafe fn rocblas_cher_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cher_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            A,
            lda,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cherk`].
pub unsafe fn rocblas_cherk(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cherk(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cherk_3m_ex`].
pub unsafe fn rocblas_cherk_3m_ex(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherk_3m_ex(
            handle, uplo, transA, n, k, alpha, A, a_type, lda, beta, C, c_type, ldc,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cherk_3m_ex_64`].
pub unsafe fn rocblas_cherk_3m_ex_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: i64,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    c_type: rocblas_datatype,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherk_3m_ex_64(
            handle, uplo, transA, n, k, alpha, A, a_type, lda, beta, C, c_type, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cherk_64`].
pub unsafe fn rocblas_cherk_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const rocblas_float_complex,
    lda: i64,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cherk_64(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_cherk_batched`].
pub unsafe fn rocblas_cherk_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    beta: *const f32,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherk_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cherk_batched_64`].
pub unsafe fn rocblas_cherk_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const *const rocblas_float_complex,
    lda: i64,
    beta: *const f32,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherk_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cherk_ex`].
pub unsafe fn rocblas_cherk_ex(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherk_ex(
            handle, uplo, transA, n, k, alpha, A, a_type, lda, beta, C, c_type, ldc,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_cherk_ex_64`].
pub unsafe fn rocblas_cherk_ex_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: i64,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    c_type: rocblas_datatype,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherk_ex_64(
            handle, uplo, transA, n, k, alpha, A, a_type, lda, beta, C, c_type, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cherk_strided_batched`].
pub unsafe fn rocblas_cherk_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherk_strided_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cherk_strided_batched_64`].
pub unsafe fn rocblas_cherk_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherk_strided_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cherkx`].
pub unsafe fn rocblas_cherkx(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherkx(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cherkx_64`].
pub unsafe fn rocblas_cherkx_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherkx_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cherkx_batched`].
pub unsafe fn rocblas_cherkx_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const f32,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherkx_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cherkx_batched_64`].
pub unsafe fn rocblas_cherkx_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    beta: *const f32,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherkx_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cherkx_strided_batched`].
pub unsafe fn rocblas_cherkx_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherkx_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cherkx_strided_batched_64`].
pub unsafe fn rocblas_cherkx_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cherkx_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chpmv`].
pub unsafe fn rocblas_chpmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    AP: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chpmv(handle, uplo, n, alpha, AP, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_chpmv_64`].
pub unsafe fn rocblas_chpmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    AP: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chpmv_64(handle, uplo, n, alpha, AP, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_chpmv_batched`].
pub unsafe fn rocblas_chpmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    AP: *const *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chpmv_batched(
            handle,
            uplo,
            n,
            alpha,
            AP,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chpmv_batched_64`].
pub unsafe fn rocblas_chpmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    AP: *const *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chpmv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            AP,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chpmv_strided_batched`].
pub unsafe fn rocblas_chpmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    AP: *const rocblas_float_complex,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chpmv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chpmv_strided_batched_64`].
pub unsafe fn rocblas_chpmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    AP: *const rocblas_float_complex,
    stride_A: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chpmv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chpr`].
pub unsafe fn rocblas_chpr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    AP: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chpr(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_chpr2`].
pub unsafe fn rocblas_chpr2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    AP: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chpr2(handle, uplo, n, alpha, x, incx, y, incy, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_chpr2_64`].
pub unsafe fn rocblas_chpr2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    y: *const rocblas_float_complex,
    incy: i64,
    AP: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chpr2_64(handle, uplo, n, alpha, x, incx, y, incy, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_chpr2_batched`].
pub unsafe fn rocblas_chpr2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const *const rocblas_float_complex,
    incy: rocblas_int,
    AP: *const *mut rocblas_float_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chpr2_batched(handle, uplo, n, alpha, x, incx, y, incy, AP, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chpr2_batched_64`].
pub unsafe fn rocblas_chpr2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: i64,
    y: *const *const rocblas_float_complex,
    incy: i64,
    AP: *const *mut rocblas_float_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chpr2_batched_64(handle, uplo, n, alpha, x, incx, y, incy, AP, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chpr2_strided_batched`].
pub unsafe fn rocblas_chpr2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    AP: *mut rocblas_float_complex,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chpr2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chpr2_strided_batched_64`].
pub unsafe fn rocblas_chpr2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: i64,
    stride_y: rocblas_stride,
    AP: *mut rocblas_float_complex,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chpr2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_chpr_64`].
pub unsafe fn rocblas_chpr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const rocblas_float_complex,
    incx: i64,
    AP: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chpr_64(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_chpr_batched`].
pub unsafe fn rocblas_chpr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    AP: *const *mut rocblas_float_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chpr_batched(handle, uplo, n, alpha, x, incx, AP, batch_count) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chpr_batched_64`].
pub unsafe fn rocblas_chpr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const *const rocblas_float_complex,
    incx: i64,
    AP: *const *mut rocblas_float_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_chpr_batched_64(handle, uplo, n, alpha, x, incx, AP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_chpr_strided_batched`].
pub unsafe fn rocblas_chpr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    AP: *mut rocblas_float_complex,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chpr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_chpr_strided_batched_64`].
pub unsafe fn rocblas_chpr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    AP: *mut rocblas_float_complex,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_chpr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_create_handle`].
pub unsafe fn rocblas_create_handle(handle: *mut rocblas_handle) -> RocblasResult<()> {
    unsafe { sys::rocblas_create_handle(handle) }.result()
}
/// Thin wrapper over [`sys::rocblas_crot`].
pub unsafe fn rocblas_crot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    c: *const f32,
    s: *const rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_crot(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_crot_64`].
pub unsafe fn rocblas_crot_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
    y: *mut rocblas_float_complex,
    incy: i64,
    c: *const f32,
    s: *const rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_crot_64(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_crot_batched`].
pub unsafe fn rocblas_crot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    c: *const f32,
    s: *const rocblas_float_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_crot_batched(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_crot_batched_64`].
pub unsafe fn rocblas_crot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    c: *const f32,
    s: *const rocblas_float_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_crot_batched_64(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_crot_strided_batched`].
pub unsafe fn rocblas_crot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    c: *const f32,
    s: *const rocblas_float_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_crot_strided_batched(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_crot_strided_batched_64`].
pub unsafe fn rocblas_crot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: i64,
    stride_y: rocblas_stride,
    c: *const f32,
    s: *const rocblas_float_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_crot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_crotg`].
pub unsafe fn rocblas_crotg(
    handle: rocblas_handle,
    a: *mut rocblas_float_complex,
    b: *mut rocblas_float_complex,
    c: *mut f32,
    s: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_crotg(handle, a, b, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_crotg_64`].
pub unsafe fn rocblas_crotg_64(
    handle: rocblas_handle,
    a: *mut rocblas_float_complex,
    b: *mut rocblas_float_complex,
    c: *mut f32,
    s: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_crotg_64(handle, a, b, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_crotg_batched`].
pub unsafe fn rocblas_crotg_batched(
    handle: rocblas_handle,
    a: *const *mut rocblas_float_complex,
    b: *const *mut rocblas_float_complex,
    c: *const *mut f32,
    s: *const *mut rocblas_float_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_crotg_batched(handle, a, b, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_crotg_batched_64`].
pub unsafe fn rocblas_crotg_batched_64(
    handle: rocblas_handle,
    a: *const *mut rocblas_float_complex,
    b: *const *mut rocblas_float_complex,
    c: *const *mut f32,
    s: *const *mut rocblas_float_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_crotg_batched_64(handle, a, b, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_crotg_strided_batched`].
pub unsafe fn rocblas_crotg_strided_batched(
    handle: rocblas_handle,
    a: *mut rocblas_float_complex,
    stride_a: rocblas_stride,
    b: *mut rocblas_float_complex,
    stride_b: rocblas_stride,
    c: *mut f32,
    stride_c: rocblas_stride,
    s: *mut rocblas_float_complex,
    stride_s: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_crotg_strided_batched(
            handle,
            a,
            stride_a,
            b,
            stride_b,
            c,
            stride_c,
            s,
            stride_s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_crotg_strided_batched_64`].
pub unsafe fn rocblas_crotg_strided_batched_64(
    handle: rocblas_handle,
    a: *mut rocblas_float_complex,
    stride_a: rocblas_stride,
    b: *mut rocblas_float_complex,
    stride_b: rocblas_stride,
    c: *mut f32,
    stride_c: rocblas_stride,
    s: *mut rocblas_float_complex,
    stride_s: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_crotg_strided_batched_64(
            handle,
            a,
            stride_a,
            b,
            stride_b,
            c,
            stride_c,
            s,
            stride_s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cscal`].
pub unsafe fn rocblas_cscal(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cscal(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_cscal_64`].
pub unsafe fn rocblas_cscal_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cscal_64(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_cscal_batched`].
pub unsafe fn rocblas_cscal_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cscal_batched(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_cscal_batched_64`].
pub unsafe fn rocblas_cscal_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cscal_batched_64(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_cscal_strided_batched`].
pub unsafe fn rocblas_cscal_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cscal_strided_batched(handle, n, alpha, x, incx, stride_x, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_cscal_strided_batched_64`].
pub unsafe fn rocblas_cscal_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cscal_strided_batched_64(handle, n, alpha, x, incx, stride_x, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cspr`].
pub unsafe fn rocblas_cspr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    AP: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cspr(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_cspr_64`].
pub unsafe fn rocblas_cspr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    AP: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cspr_64(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_cspr_batched`].
pub unsafe fn rocblas_cspr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    AP: *const *mut rocblas_float_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cspr_batched(handle, uplo, n, alpha, x, incx, AP, batch_count) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cspr_batched_64`].
pub unsafe fn rocblas_cspr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: i64,
    AP: *const *mut rocblas_float_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cspr_batched_64(handle, uplo, n, alpha, x, incx, AP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_cspr_strided_batched`].
pub unsafe fn rocblas_cspr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    AP: *mut rocblas_float_complex,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cspr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_cspr_strided_batched_64`].
pub unsafe fn rocblas_cspr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    AP: *mut rocblas_float_complex,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cspr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csrot`].
pub unsafe fn rocblas_csrot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    c: *const f32,
    s: *const f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csrot(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_csrot_64`].
pub unsafe fn rocblas_csrot_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
    y: *mut rocblas_float_complex,
    incy: i64,
    c: *const f32,
    s: *const f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csrot_64(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_csrot_batched`].
pub unsafe fn rocblas_csrot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    c: *const f32,
    s: *const f32,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csrot_batched(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_csrot_batched_64`].
pub unsafe fn rocblas_csrot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    c: *const f32,
    s: *const f32,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csrot_batched_64(handle, n, x, incx, y, incy, c, s, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_csrot_strided_batched`].
pub unsafe fn rocblas_csrot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    c: *const f32,
    s: *const f32,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csrot_strided_batched(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csrot_strided_batched_64`].
pub unsafe fn rocblas_csrot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: i64,
    stride_y: rocblas_stride,
    c: *const f32,
    s: *const f32,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csrot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csscal`].
pub unsafe fn rocblas_csscal(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f32,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csscal(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_csscal_64`].
pub unsafe fn rocblas_csscal_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f32,
    x: *mut rocblas_float_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csscal_64(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_csscal_batched`].
pub unsafe fn rocblas_csscal_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csscal_batched(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_csscal_batched_64`].
pub unsafe fn rocblas_csscal_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f32,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csscal_batched_64(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_csscal_strided_batched`].
pub unsafe fn rocblas_csscal_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f32,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csscal_strided_batched(handle, n, alpha, x, incx, stride_x, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_csscal_strided_batched_64`].
pub unsafe fn rocblas_csscal_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f32,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csscal_strided_batched_64(handle, n, alpha, x, incx, stride_x, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cswap`].
pub unsafe fn rocblas_cswap(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cswap(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_cswap_64`].
pub unsafe fn rocblas_cswap_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
    y: *mut rocblas_float_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cswap_64(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_cswap_batched`].
pub unsafe fn rocblas_cswap_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cswap_batched(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_cswap_batched_64`].
pub unsafe fn rocblas_cswap_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_cswap_batched_64(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_cswap_strided_batched`].
pub unsafe fn rocblas_cswap_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cswap_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_cswap_strided_batched_64`].
pub unsafe fn rocblas_cswap_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_cswap_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csymm`].
pub unsafe fn rocblas_csymm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymm(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csymm_64`].
pub unsafe fn rocblas_csymm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymm_64(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csymm_batched`].
pub unsafe fn rocblas_csymm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymm_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csymm_batched_64`].
pub unsafe fn rocblas_csymm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymm_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csymm_strided_batched`].
pub unsafe fn rocblas_csymm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymm_strided_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csymm_strided_batched_64`].
pub unsafe fn rocblas_csymm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymm_strided_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csymv`].
pub unsafe fn rocblas_csymv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csymv(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_csymv_64`].
pub unsafe fn rocblas_csymv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csymv_64(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_csymv_batched`].
pub unsafe fn rocblas_csymv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymv_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csymv_batched_64`].
pub unsafe fn rocblas_csymv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    beta: *const rocblas_float_complex,
    y: *const *mut rocblas_float_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csymv_strided_batched`].
pub unsafe fn rocblas_csymv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csymv_strided_batched_64`].
pub unsafe fn rocblas_csymv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const rocblas_float_complex,
    y: *mut rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csymv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyr`].
pub unsafe fn rocblas_csyr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csyr(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_csyr2`].
pub unsafe fn rocblas_csyr2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csyr2(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_csyr2_64`].
pub unsafe fn rocblas_csyr2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    y: *const rocblas_float_complex,
    incy: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csyr2_64(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_csyr2_batched`].
pub unsafe fn rocblas_csyr2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    y: *const *const rocblas_float_complex,
    incy: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyr2_batched_64`].
pub unsafe fn rocblas_csyr2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: i64,
    y: *const *const rocblas_float_complex,
    incy: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyr2_strided_batched`].
pub unsafe fn rocblas_csyr2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyr2_strided_batched_64`].
pub unsafe fn rocblas_csyr2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_float_complex,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyr2k`].
pub unsafe fn rocblas_csyr2k(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2k(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyr2k_64`].
pub unsafe fn rocblas_csyr2k_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2k_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyr2k_batched`].
pub unsafe fn rocblas_csyr2k_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2k_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyr2k_batched_64`].
pub unsafe fn rocblas_csyr2k_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2k_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyr2k_strided_batched`].
pub unsafe fn rocblas_csyr2k_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2k_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyr2k_strided_batched_64`].
pub unsafe fn rocblas_csyr2k_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr2k_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyr_64`].
pub unsafe fn rocblas_csyr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csyr_64(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_csyr_batched`].
pub unsafe fn rocblas_csyr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csyr_batched(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyr_batched_64`].
pub unsafe fn rocblas_csyr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const *const rocblas_float_complex,
    incx: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csyr_batched_64(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_csyr_strided_batched`].
pub unsafe fn rocblas_csyr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyr_strided_batched_64`].
pub unsafe fn rocblas_csyr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_float_complex,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyrk`].
pub unsafe fn rocblas_csyrk(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csyrk(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_csyrk_3m_ex`].
pub unsafe fn rocblas_csyrk_3m_ex(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrk_3m_ex(
            handle, uplo, transA, n, k, alpha, A, a_type, lda, beta, C, c_type, ldc,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_csyrk_3m_ex_64`].
pub unsafe fn rocblas_csyrk_3m_ex_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    c_type: rocblas_datatype,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrk_3m_ex_64(
            handle, uplo, transA, n, k, alpha, A, a_type, lda, beta, C, c_type, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyrk_64`].
pub unsafe fn rocblas_csyrk_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_csyrk_64(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_csyrk_batched`].
pub unsafe fn rocblas_csyrk_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrk_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyrk_batched_64`].
pub unsafe fn rocblas_csyrk_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrk_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_csyrk_ex`].
pub unsafe fn rocblas_csyrk_ex(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrk_ex(
            handle, uplo, transA, n, k, alpha, A, a_type, lda, beta, C, c_type, ldc,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_csyrk_ex_64`].
pub unsafe fn rocblas_csyrk_ex_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    c_type: rocblas_datatype,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrk_ex_64(
            handle, uplo, transA, n, k, alpha, A, a_type, lda, beta, C, c_type, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyrk_strided_batched`].
pub unsafe fn rocblas_csyrk_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrk_strided_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyrk_strided_batched_64`].
pub unsafe fn rocblas_csyrk_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrk_strided_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyrkx`].
pub unsafe fn rocblas_csyrkx(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrkx(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyrkx_64`].
pub unsafe fn rocblas_csyrkx_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrkx_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyrkx_batched`].
pub unsafe fn rocblas_csyrkx_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrkx_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyrkx_batched_64`].
pub unsafe fn rocblas_csyrkx_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    beta: *const rocblas_float_complex,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrkx_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_csyrkx_strided_batched`].
pub unsafe fn rocblas_csyrkx_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrkx_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_csyrkx_strided_batched_64`].
pub unsafe fn rocblas_csyrkx_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_csyrkx_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctbmv`].
pub unsafe fn rocblas_ctbmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctbmv(handle, uplo, trans, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctbmv_64`].
pub unsafe fn rocblas_ctbmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctbmv_64(handle, uplo, trans, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctbmv_batched`].
pub unsafe fn rocblas_ctbmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctbmv_batched(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctbmv_batched_64`].
pub unsafe fn rocblas_ctbmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctbmv_batched_64(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctbmv_strided_batched`].
pub unsafe fn rocblas_ctbmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctbmv_strided_batched(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctbmv_strided_batched_64`].
pub unsafe fn rocblas_ctbmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctbmv_strided_batched_64(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctbsv`].
pub unsafe fn rocblas_ctbsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctbsv(handle, uplo, transA, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctbsv_64`].
pub unsafe fn rocblas_ctbsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctbsv_64(handle, uplo, transA, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctbsv_batched`].
pub unsafe fn rocblas_ctbsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctbsv_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctbsv_batched_64`].
pub unsafe fn rocblas_ctbsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctbsv_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctbsv_strided_batched`].
pub unsafe fn rocblas_ctbsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctbsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctbsv_strided_batched_64`].
pub unsafe fn rocblas_ctbsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctbsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctpmv`].
pub unsafe fn rocblas_ctpmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctpmv(handle, uplo, transA, diag, n, A, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctpmv_64`].
pub unsafe fn rocblas_ctpmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctpmv_64(handle, uplo, transA, diag, n, A, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctpmv_batched`].
pub unsafe fn rocblas_ctpmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const rocblas_float_complex,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctpmv_batched(handle, uplo, transA, diag, n, A, x, incx, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctpmv_batched_64`].
pub unsafe fn rocblas_ctpmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const rocblas_float_complex,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctpmv_batched_64(handle, uplo, transA, diag, n, A, x, incx, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ctpmv_strided_batched`].
pub unsafe fn rocblas_ctpmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctpmv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctpmv_strided_batched_64`].
pub unsafe fn rocblas_ctpmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_float_complex,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctpmv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctpsv`].
pub unsafe fn rocblas_ctpsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctpsv(handle, uplo, transA, diag, n, AP, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctpsv_64`].
pub unsafe fn rocblas_ctpsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctpsv_64(handle, uplo, transA, diag, n, AP, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctpsv_batched`].
pub unsafe fn rocblas_ctpsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const *const rocblas_float_complex,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctpsv_batched(handle, uplo, transA, diag, n, AP, x, incx, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctpsv_batched_64`].
pub unsafe fn rocblas_ctpsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const *const rocblas_float_complex,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctpsv_batched_64(handle, uplo, transA, diag, n, AP, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctpsv_strided_batched`].
pub unsafe fn rocblas_ctpsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const rocblas_float_complex,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctpsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctpsv_strided_batched_64`].
pub unsafe fn rocblas_ctpsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const rocblas_float_complex,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctpsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_ctpttr`].
pub unsafe fn rocblas_ctpttr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    AP: *const rocblas_float_complex,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctpttr(handle, uplo, n, AP, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctrmm`].
pub unsafe fn rocblas_ctrmm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmm(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrmm_64`].
pub unsafe fn rocblas_ctrmm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *const rocblas_float_complex,
    ldb: i64,
    C: *mut rocblas_float_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmm_64(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrmm_batched`].
pub unsafe fn rocblas_ctrmm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *const rocblas_float_complex,
    ldb: rocblas_int,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmm_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctrmm_batched_64`].
pub unsafe fn rocblas_ctrmm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *const rocblas_float_complex,
    ldb: i64,
    C: *const *mut rocblas_float_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmm_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrmm_strided_batched`].
pub unsafe fn rocblas_ctrmm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmm_strided_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctrmm_strided_batched_64`].
pub unsafe fn rocblas_ctrmm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_float_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmm_strided_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrmv`].
pub unsafe fn rocblas_ctrmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctrmv(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctrmv_64`].
pub unsafe fn rocblas_ctrmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctrmv_64(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctrmv_batched`].
pub unsafe fn rocblas_ctrmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmv_batched(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctrmv_batched_64`].
pub unsafe fn rocblas_ctrmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmv_batched_64(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrmv_strided_batched`].
pub unsafe fn rocblas_ctrmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctrmv_strided_batched_64`].
pub unsafe fn rocblas_ctrmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrmv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrsm`].
pub unsafe fn rocblas_ctrsm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsm(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrsm_64`].
pub unsafe fn rocblas_ctrsm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    B: *mut rocblas_float_complex,
    ldb: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsm_64(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrsm_batched`].
pub unsafe fn rocblas_ctrsm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsm_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrsm_batched_64`].
pub unsafe fn rocblas_ctrsm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const *const rocblas_float_complex,
    lda: i64,
    B: *const *mut rocblas_float_complex,
    ldb: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsm_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrsm_strided_batched`].
pub unsafe fn rocblas_ctrsm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsm_strided_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctrsm_strided_batched_64`].
pub unsafe fn rocblas_ctrsm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_float_complex,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_a: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: i64,
    stride_b: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsm_strided_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrsv`].
pub unsafe fn rocblas_ctrsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctrsv(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctrsv_64`].
pub unsafe fn rocblas_ctrsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctrsv_64(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctrsv_batched`].
pub unsafe fn rocblas_ctrsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    x: *const *mut rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsv_batched(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctrsv_batched_64`].
pub unsafe fn rocblas_ctrsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const rocblas_float_complex,
    lda: i64,
    x: *const *mut rocblas_float_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsv_batched_64(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrsv_strided_batched`].
pub unsafe fn rocblas_ctrsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ctrsv_strided_batched_64`].
pub unsafe fn rocblas_ctrsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_float_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut rocblas_float_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ctrtri`].
pub unsafe fn rocblas_ctrtri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    invA: *mut rocblas_float_complex,
    ldinvA: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctrtri(handle, uplo, diag, n, A, lda, invA, ldinvA) }.result()
}
/// Thin wrapper over [`sys::rocblas_ctrtri_batched`].
pub unsafe fn rocblas_ctrtri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const rocblas_float_complex,
    lda: rocblas_int,
    invA: *const *mut rocblas_float_complex,
    ldinvA: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctrtri_batched(handle, uplo, diag, n, A, lda, invA, ldinvA, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ctrtri_strided_batched`].
pub unsafe fn rocblas_ctrtri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    invA: *mut rocblas_float_complex,
    ldinvA: rocblas_int,
    stride_invA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ctrtri_strided_batched(
            handle,
            uplo,
            diag,
            n,
            A,
            lda,
            stride_a,
            invA,
            ldinvA,
            stride_invA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_ctrttp`].
pub unsafe fn rocblas_ctrttp(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const rocblas_float_complex,
    lda: rocblas_int,
    AP: *mut rocblas_float_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ctrttp(handle, uplo, n, A, lda, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_dasum`].
pub unsafe fn rocblas_dasum(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dasum(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_dasum_64`].
pub unsafe fn rocblas_dasum_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dasum_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_dasum_batched`].
pub unsafe fn rocblas_dasum_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dasum_batched(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_dasum_batched_64`].
pub unsafe fn rocblas_dasum_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f64,
    incx: i64,
    batch_count: i64,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dasum_batched_64(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_dasum_strided_batched`].
pub unsafe fn rocblas_dasum_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dasum_strided_batched(handle, n, x, incx, stridex, batch_count, results) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dasum_strided_batched_64`].
pub unsafe fn rocblas_dasum_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dasum_strided_batched_64(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_daxpy`].
pub unsafe fn rocblas_daxpy(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    y: *mut f64,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_daxpy(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_daxpy_64`].
pub unsafe fn rocblas_daxpy_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    y: *mut f64,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_daxpy_64(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_daxpy_batched`].
pub unsafe fn rocblas_daxpy_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *const f64,
    incx: rocblas_int,
    y: *const *mut f64,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_daxpy_batched(handle, n, alpha, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_daxpy_batched_64`].
pub unsafe fn rocblas_daxpy_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f64,
    x: *const *const f64,
    incx: i64,
    y: *const *mut f64,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_daxpy_batched_64(handle, n, alpha, x, incx, y, incy, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_daxpy_strided_batched`].
pub unsafe fn rocblas_daxpy_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_daxpy_strided_batched(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_daxpy_strided_batched_64`].
pub unsafe fn rocblas_daxpy_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut f64,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_daxpy_strided_batched_64(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dcopy`].
pub unsafe fn rocblas_dcopy(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    y: *mut f64,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dcopy(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_dcopy_64`].
pub unsafe fn rocblas_dcopy_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    y: *mut f64,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dcopy_64(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_dcopy_batched`].
pub unsafe fn rocblas_dcopy_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    y: *const *mut f64,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dcopy_batched(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_dcopy_batched_64`].
pub unsafe fn rocblas_dcopy_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f64,
    incx: i64,
    y: *const *mut f64,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dcopy_batched_64(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_dcopy_strided_batched`].
pub unsafe fn rocblas_dcopy_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dcopy_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dcopy_strided_batched_64`].
pub unsafe fn rocblas_dcopy_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut f64,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dcopy_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ddgmm`].
pub unsafe fn rocblas_ddgmm(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ddgmm(handle, side, m, n, A, lda, x, incx, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_ddgmm_64`].
pub unsafe fn rocblas_ddgmm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const f64,
    lda: i64,
    x: *const f64,
    incx: i64,
    C: *mut f64,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ddgmm_64(handle, side, m, n, A, lda, x, incx, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_ddgmm_batched`].
pub unsafe fn rocblas_ddgmm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *const f64,
    lda: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    C: *const *mut f64,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ddgmm_batched(handle, side, m, n, A, lda, x, incx, C, ldc, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ddgmm_batched_64`].
pub unsafe fn rocblas_ddgmm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const *const f64,
    lda: i64,
    x: *const *const f64,
    incx: i64,
    C: *const *mut f64,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ddgmm_batched_64(handle, side, m, n, A, lda, x, incx, C, ldc, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ddgmm_strided_batched`].
pub unsafe fn rocblas_ddgmm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    C: *mut f64,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ddgmm_strided_batched(
            handle,
            side,
            m,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ddgmm_strided_batched_64`].
pub unsafe fn rocblas_ddgmm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const f64,
    incx: i64,
    stride_x: rocblas_stride,
    C: *mut f64,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ddgmm_strided_batched_64(
            handle,
            side,
            m,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ddot`].
pub unsafe fn rocblas_ddot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    y: *const f64,
    incy: rocblas_int,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ddot(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_ddot_64`].
pub unsafe fn rocblas_ddot_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    y: *const f64,
    incy: i64,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ddot_64(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_ddot_batched`].
pub unsafe fn rocblas_ddot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    y: *const *const f64,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ddot_batched(handle, n, x, incx, y, incy, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_ddot_batched_64`].
pub unsafe fn rocblas_ddot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f64,
    incx: i64,
    y: *const *const f64,
    incy: i64,
    batch_count: i64,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ddot_batched_64(handle, n, x, incx, y, incy, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ddot_strided_batched`].
pub unsafe fn rocblas_ddot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ddot_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ddot_strided_batched_64`].
pub unsafe fn rocblas_ddot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    y: *const f64,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ddot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_destroy_handle`].
pub unsafe fn rocblas_destroy_handle(handle: rocblas_handle) -> RocblasResult<()> {
    unsafe { sys::rocblas_destroy_handle(handle) }.result()
}
/// Thin wrapper over [`sys::rocblas_device_malloc_free`].
pub unsafe fn rocblas_device_malloc_free(
    ptr: *mut rocblas_device_malloc_base,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_device_malloc_free(ptr) }.result()
}
/// Thin wrapper over [`sys::rocblas_device_malloc_get`].
pub unsafe fn rocblas_device_malloc_get(
    ptr: *mut rocblas_device_malloc_base,
    index: usize,
    res: *mut *mut ::std::os::raw::c_void,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_device_malloc_get(ptr, index, res) }.result()
}
/// Thin wrapper over [`sys::rocblas_device_malloc_ptr`].
pub unsafe fn rocblas_device_malloc_ptr(
    ptr: *mut rocblas_device_malloc_base,
    res: *mut *mut ::std::os::raw::c_void,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_device_malloc_ptr(ptr, res) }.result()
}
/// Thin wrapper over [`sys::rocblas_device_malloc_set_default_memory_size`].
pub unsafe fn rocblas_device_malloc_set_default_memory_size(size: usize) {
    unsafe { sys::rocblas_device_malloc_set_default_memory_size(size) }
}
/// Thin wrapper over [`sys::rocblas_device_malloc_success`].
pub unsafe fn rocblas_device_malloc_success(ptr: *mut rocblas_device_malloc_base) -> bool {
    unsafe { sys::rocblas_device_malloc_success(ptr) }
}
/// Thin wrapper over [`sys::rocblas_dgbmv`].
pub unsafe fn rocblas_dgbmv(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgbmv(
            handle, trans, m, n, kl, ku, alpha, A, lda, x, incx, beta, y, incy,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgbmv_64`].
pub unsafe fn rocblas_dgbmv_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    x: *const f64,
    incx: i64,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgbmv_64(
            handle, trans, m, n, kl, ku, alpha, A, lda, x, incx, beta, y, incy,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgbmv_batched`].
pub unsafe fn rocblas_dgbmv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *const *mut f64,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgbmv_batched(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dgbmv_batched_64`].
pub unsafe fn rocblas_dgbmv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    x: *const *const f64,
    incx: i64,
    beta: *const f64,
    y: *const *mut f64,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgbmv_batched_64(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgbmv_strided_batched`].
pub unsafe fn rocblas_dgbmv_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgbmv_strided_batched(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dgbmv_strided_batched_64`].
pub unsafe fn rocblas_dgbmv_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const f64,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgbmv_strided_batched_64(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgeam`].
pub unsafe fn rocblas_dgeam(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    beta: *const f64,
    B: *const f64,
    ldb: rocblas_int,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgeam(
            handle, transA, transB, m, n, alpha, A, lda, beta, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgeam_64`].
pub unsafe fn rocblas_dgeam_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    beta: *const f64,
    B: *const f64,
    ldb: i64,
    C: *mut f64,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgeam_64(
            handle, transA, transB, m, n, alpha, A, lda, beta, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgeam_batched`].
pub unsafe fn rocblas_dgeam_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    beta: *const f64,
    B: *const *const f64,
    ldb: rocblas_int,
    C: *const *mut f64,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgeam_batched(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            beta,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dgeam_batched_64`].
pub unsafe fn rocblas_dgeam_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    beta: *const f64,
    B: *const *const f64,
    ldb: i64,
    C: *const *mut f64,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgeam_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            beta,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgeam_strided_batched`].
pub unsafe fn rocblas_dgeam_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const f64,
    B: *const f64,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    C: *mut f64,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgeam_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dgeam_strided_batched_64`].
pub unsafe fn rocblas_dgeam_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const f64,
    B: *const f64,
    ldb: i64,
    stride_B: rocblas_stride,
    C: *mut f64,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgeam_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemm`].
pub unsafe fn rocblas_dgemm(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    B: *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemm(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemm_64`].
pub unsafe fn rocblas_dgemm_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    B: *const f64,
    ldb: i64,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemm_64(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemm_batched`].
pub unsafe fn rocblas_dgemm_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    B: *const *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *const *mut f64,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemm_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemm_batched_64`].
pub unsafe fn rocblas_dgemm_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    B: *const *const f64,
    ldb: i64,
    beta: *const f64,
    C: *const *mut f64,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemm_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocblas_dgemm_grouped_batched`].
pub unsafe fn rocblas_dgemm_grouped_batched(
    handle: rocblas_handle,
    transa_array: *const rocblas_operation,
    transb_array: *const rocblas_operation,
    m_array: *const rocblas_int,
    n_array: *const rocblas_int,
    k_array: *const rocblas_int,
    alpha_array: *const f64,
    Aarray: *const *const f64,
    lda_array: *const rocblas_int,
    Barray: *const *const f64,
    ldb_array: *const rocblas_int,
    beta_array: *const f64,
    Carray: *const *mut f64,
    ldc_array: *const rocblas_int,
    group_count: rocblas_int,
    group_size: *const rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemm_grouped_batched(
            handle,
            transa_array,
            transb_array,
            m_array,
            n_array,
            k_array,
            alpha_array,
            Aarray,
            lda_array,
            Barray,
            ldb_array,
            beta_array,
            Carray,
            ldc_array,
            group_count,
            group_size,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocblas_dgemm_grouped_batched_64`].
pub unsafe fn rocblas_dgemm_grouped_batched_64(
    handle: rocblas_handle,
    transa_array: *const rocblas_operation,
    transb_array: *const rocblas_operation,
    m_array: *const i64,
    n_array: *const i64,
    k_array: *const i64,
    alpha_array: *const f64,
    Aarray: *const *const f64,
    lda_array: *const i64,
    Barray: *const *const f64,
    ldb_array: *const i64,
    beta_array: *const f64,
    Carray: *const *mut f64,
    ldc_array: *const i64,
    group_count: i64,
    group_size: *const i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemm_grouped_batched_64(
            handle,
            transa_array,
            transb_array,
            m_array,
            n_array,
            k_array,
            alpha_array,
            Aarray,
            lda_array,
            Barray,
            ldb_array,
            beta_array,
            Carray,
            ldc_array,
            group_count,
            group_size,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "dtk-25040",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dgemm_kernel_name`].
pub unsafe fn rocblas_dgemm_kernel_name(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const f64,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemm_kernel_name(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemm_strided_batched`].
pub unsafe fn rocblas_dgemm_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const f64,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemm_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemm_strided_batched_64`].
pub unsafe fn rocblas_dgemm_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const f64,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemm_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemmt`].
pub unsafe fn rocblas_dgemmt(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    B: *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemmt(
            handle, uplo, transA, transB, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dgemmt_64`].
pub unsafe fn rocblas_dgemmt_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    B: *const f64,
    ldb: i64,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemmt_64(
            handle, uplo, transA, transB, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemmt_batched`].
pub unsafe fn rocblas_dgemmt_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    B: *const *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *const *mut f64,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemmt_batched(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dgemmt_batched_64`].
pub unsafe fn rocblas_dgemmt_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    B: *const *const f64,
    ldb: i64,
    beta: *const f64,
    C: *const *mut f64,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemmt_batched_64(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemmt_strided_batched`].
pub unsafe fn rocblas_dgemmt_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const f64,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemmt_strided_batched(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dgemmt_strided_batched_64`].
pub unsafe fn rocblas_dgemmt_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const f64,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemmt_strided_batched_64(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemv`].
pub unsafe fn rocblas_dgemv(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dgemv(handle, trans, m, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dgemv_64`].
pub unsafe fn rocblas_dgemv_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    x: *const f64,
    incx: i64,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dgemv_64(handle, trans, m, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dgemv_batched`].
pub unsafe fn rocblas_dgemv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *const *mut f64,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemv_batched(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemv_batched_64`].
pub unsafe fn rocblas_dgemv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    x: *const *const f64,
    incx: i64,
    beta: *const f64,
    y: *const *mut f64,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemv_batched_64(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemv_strided_batched`].
pub unsafe fn rocblas_dgemv_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemv_strided_batched(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dgemv_strided_batched_64`].
pub unsafe fn rocblas_dgemv_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    strideA: rocblas_stride,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dgemv_strided_batched_64(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dger`].
pub unsafe fn rocblas_dger(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    y: *const f64,
    incy: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dger(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_dger_64`].
pub unsafe fn rocblas_dger_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    y: *const f64,
    incy: i64,
    A: *mut f64,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dger_64(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_dger_batched`].
pub unsafe fn rocblas_dger_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *const f64,
    incx: rocblas_int,
    y: *const *const f64,
    incy: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dger_batched(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dger_batched_64`].
pub unsafe fn rocblas_dger_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const f64,
    x: *const *const f64,
    incx: i64,
    y: *const *const f64,
    incy: i64,
    A: *const *mut f64,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dger_batched_64(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dger_strided_batched`].
pub unsafe fn rocblas_dger_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dger_strided_batched(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dger_strided_batched_64`].
pub unsafe fn rocblas_dger_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    y: *const f64,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dger_strided_batched_64(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dnrm2`].
pub unsafe fn rocblas_dnrm2(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dnrm2(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_dnrm2_64`].
pub unsafe fn rocblas_dnrm2_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dnrm2_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_dnrm2_batched`].
pub unsafe fn rocblas_dnrm2_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dnrm2_batched(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_dnrm2_batched_64`].
pub unsafe fn rocblas_dnrm2_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f64,
    incx: i64,
    batch_count: i64,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dnrm2_batched_64(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_dnrm2_strided_batched`].
pub unsafe fn rocblas_dnrm2_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dnrm2_strided_batched(handle, n, x, incx, stridex, batch_count, results) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dnrm2_strided_batched_64`].
pub unsafe fn rocblas_dnrm2_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dnrm2_strided_batched_64(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dot_batched_ex`].
pub unsafe fn rocblas_dot_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dot_batched_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            batch_count,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dot_batched_ex_64`].
pub unsafe fn rocblas_dot_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    batch_count: i64,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dot_batched_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            batch_count,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dot_ex`].
pub unsafe fn rocblas_dot_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dot_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dot_ex_64`].
pub unsafe fn rocblas_dot_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dot_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dot_strided_batched_ex`].
pub unsafe fn rocblas_dot_strided_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dot_strided_batched_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            stride_x,
            y,
            y_type,
            incy,
            stride_y,
            batch_count,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dot_strided_batched_ex_64`].
pub unsafe fn rocblas_dot_strided_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    stride_x: rocblas_stride,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dot_strided_batched_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            stride_x,
            y,
            y_type,
            incy,
            stride_y,
            batch_count,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dotc_batched_ex`].
pub unsafe fn rocblas_dotc_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dotc_batched_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            batch_count,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dotc_batched_ex_64`].
pub unsafe fn rocblas_dotc_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    batch_count: i64,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dotc_batched_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            batch_count,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dotc_ex`].
pub unsafe fn rocblas_dotc_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dotc_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dotc_ex_64`].
pub unsafe fn rocblas_dotc_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dotc_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dotc_strided_batched_ex`].
pub unsafe fn rocblas_dotc_strided_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dotc_strided_batched_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            stride_x,
            y,
            y_type,
            incy,
            stride_y,
            batch_count,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dotc_strided_batched_ex_64`].
pub unsafe fn rocblas_dotc_strided_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    stride_x: rocblas_stride,
    y: *const ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
    result: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dotc_strided_batched_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            stride_x,
            y,
            y_type,
            incy,
            stride_y,
            batch_count,
            result,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_drot`].
pub unsafe fn rocblas_drot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
    y: *mut f64,
    incy: rocblas_int,
    c: *const f64,
    s: *const f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drot(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_drot_64`].
pub unsafe fn rocblas_drot_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f64,
    incx: i64,
    y: *mut f64,
    incy: i64,
    c: *const f64,
    s: *const f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drot_64(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_drot_batched`].
pub unsafe fn rocblas_drot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut f64,
    incx: rocblas_int,
    y: *const *mut f64,
    incy: rocblas_int,
    c: *const f64,
    s: *const f64,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drot_batched(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_drot_batched_64`].
pub unsafe fn rocblas_drot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut f64,
    incx: i64,
    y: *const *mut f64,
    incy: i64,
    c: *const f64,
    s: *const f64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drot_batched_64(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_drot_strided_batched`].
pub unsafe fn rocblas_drot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *mut f64,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    c: *const f64,
    s: *const f64,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_drot_strided_batched(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_drot_strided_batched_64`].
pub unsafe fn rocblas_drot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f64,
    incx: i64,
    stride_x: rocblas_stride,
    y: *mut f64,
    incy: i64,
    stride_y: rocblas_stride,
    c: *const f64,
    s: *const f64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_drot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_drotg`].
pub unsafe fn rocblas_drotg(
    handle: rocblas_handle,
    a: *mut f64,
    b: *mut f64,
    c: *mut f64,
    s: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotg(handle, a, b, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotg_64`].
pub unsafe fn rocblas_drotg_64(
    handle: rocblas_handle,
    a: *mut f64,
    b: *mut f64,
    c: *mut f64,
    s: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotg_64(handle, a, b, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotg_batched`].
pub unsafe fn rocblas_drotg_batched(
    handle: rocblas_handle,
    a: *const *mut f64,
    b: *const *mut f64,
    c: *const *mut f64,
    s: *const *mut f64,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotg_batched(handle, a, b, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotg_batched_64`].
pub unsafe fn rocblas_drotg_batched_64(
    handle: rocblas_handle,
    a: *const *mut f64,
    b: *const *mut f64,
    c: *const *mut f64,
    s: *const *mut f64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotg_batched_64(handle, a, b, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotg_strided_batched`].
pub unsafe fn rocblas_drotg_strided_batched(
    handle: rocblas_handle,
    a: *mut f64,
    stride_a: rocblas_stride,
    b: *mut f64,
    stride_b: rocblas_stride,
    c: *mut f64,
    stride_c: rocblas_stride,
    s: *mut f64,
    stride_s: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_drotg_strided_batched(
            handle,
            a,
            stride_a,
            b,
            stride_b,
            c,
            stride_c,
            s,
            stride_s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_drotg_strided_batched_64`].
pub unsafe fn rocblas_drotg_strided_batched_64(
    handle: rocblas_handle,
    a: *mut f64,
    stride_a: rocblas_stride,
    b: *mut f64,
    stride_b: rocblas_stride,
    c: *mut f64,
    stride_c: rocblas_stride,
    s: *mut f64,
    stride_s: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_drotg_strided_batched_64(
            handle,
            a,
            stride_a,
            b,
            stride_b,
            c,
            stride_c,
            s,
            stride_s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_drotm`].
pub unsafe fn rocblas_drotm(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
    y: *mut f64,
    incy: rocblas_int,
    param: *const f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotm(handle, n, x, incx, y, incy, param) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotm_64`].
pub unsafe fn rocblas_drotm_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f64,
    incx: i64,
    y: *mut f64,
    incy: i64,
    param: *const f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotm_64(handle, n, x, incx, y, incy, param) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotm_batched`].
pub unsafe fn rocblas_drotm_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut f64,
    incx: rocblas_int,
    y: *const *mut f64,
    incy: rocblas_int,
    param: *const *const f64,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotm_batched(handle, n, x, incx, y, incy, param, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotm_batched_64`].
pub unsafe fn rocblas_drotm_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut f64,
    incx: i64,
    y: *const *mut f64,
    incy: i64,
    param: *const *const f64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotm_batched_64(handle, n, x, incx, y, incy, param, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_drotm_strided_batched`].
pub unsafe fn rocblas_drotm_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *mut f64,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    param: *const f64,
    stride_param: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_drotm_strided_batched(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            param,
            stride_param,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_drotm_strided_batched_64`].
pub unsafe fn rocblas_drotm_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f64,
    incx: i64,
    stride_x: rocblas_stride,
    y: *mut f64,
    incy: i64,
    stride_y: rocblas_stride,
    param: *const f64,
    stride_param: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_drotm_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            param,
            stride_param,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_drotmg`].
pub unsafe fn rocblas_drotmg(
    handle: rocblas_handle,
    d1: *mut f64,
    d2: *mut f64,
    x1: *mut f64,
    y1: *const f64,
    param: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotmg(handle, d1, d2, x1, y1, param) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotmg_64`].
pub unsafe fn rocblas_drotmg_64(
    handle: rocblas_handle,
    d1: *mut f64,
    d2: *mut f64,
    x1: *mut f64,
    y1: *const f64,
    param: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotmg_64(handle, d1, d2, x1, y1, param) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotmg_batched`].
pub unsafe fn rocblas_drotmg_batched(
    handle: rocblas_handle,
    d1: *const *mut f64,
    d2: *const *mut f64,
    x1: *const *mut f64,
    y1: *const *const f64,
    param: *const *mut f64,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotmg_batched(handle, d1, d2, x1, y1, param, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotmg_batched_64`].
pub unsafe fn rocblas_drotmg_batched_64(
    handle: rocblas_handle,
    d1: *const *mut f64,
    d2: *const *mut f64,
    x1: *const *mut f64,
    y1: *const *const f64,
    param: *const *mut f64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_drotmg_batched_64(handle, d1, d2, x1, y1, param, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_drotmg_strided_batched`].
pub unsafe fn rocblas_drotmg_strided_batched(
    handle: rocblas_handle,
    d1: *mut f64,
    stride_d1: rocblas_stride,
    d2: *mut f64,
    stride_d2: rocblas_stride,
    x1: *mut f64,
    stride_x1: rocblas_stride,
    y1: *const f64,
    stride_y1: rocblas_stride,
    param: *mut f64,
    stride_param: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_drotmg_strided_batched(
            handle,
            d1,
            stride_d1,
            d2,
            stride_d2,
            x1,
            stride_x1,
            y1,
            stride_y1,
            param,
            stride_param,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_drotmg_strided_batched_64`].
pub unsafe fn rocblas_drotmg_strided_batched_64(
    handle: rocblas_handle,
    d1: *mut f64,
    stride_d1: rocblas_stride,
    d2: *mut f64,
    stride_d2: rocblas_stride,
    x1: *mut f64,
    stride_x1: rocblas_stride,
    y1: *const f64,
    stride_y1: rocblas_stride,
    param: *mut f64,
    stride_param: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_drotmg_strided_batched_64(
            handle,
            d1,
            stride_d1,
            d2,
            stride_d2,
            x1,
            stride_x1,
            y1,
            stride_y1,
            param,
            stride_param,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsbmv`].
pub unsafe fn rocblas_dsbmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsbmv(handle, uplo, n, k, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dsbmv_64`].
pub unsafe fn rocblas_dsbmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    x: *const f64,
    incx: i64,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsbmv_64(handle, uplo, n, k, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dsbmv_batched`].
pub unsafe fn rocblas_dsbmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *const *mut f64,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsbmv_batched(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsbmv_batched_64`].
pub unsafe fn rocblas_dsbmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    x: *const *const f64,
    incx: i64,
    beta: *const f64,
    y: *const *mut f64,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsbmv_batched_64(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsbmv_strided_batched`].
pub unsafe fn rocblas_dsbmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsbmv_strided_batched(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsbmv_strided_batched_64`].
pub unsafe fn rocblas_dsbmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    strideA: rocblas_stride,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsbmv_strided_batched_64(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dscal`].
pub unsafe fn rocblas_dscal(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f64,
    x: *mut f64,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dscal(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dscal_64`].
pub unsafe fn rocblas_dscal_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f64,
    x: *mut f64,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dscal_64(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dscal_batched`].
pub unsafe fn rocblas_dscal_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *mut f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dscal_batched(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_dscal_batched_64`].
pub unsafe fn rocblas_dscal_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f64,
    x: *const *mut f64,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dscal_batched_64(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_dscal_strided_batched`].
pub unsafe fn rocblas_dscal_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f64,
    x: *mut f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dscal_strided_batched(handle, n, alpha, x, incx, stride_x, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dscal_strided_batched_64`].
pub unsafe fn rocblas_dscal_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f64,
    x: *mut f64,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dscal_strided_batched_64(handle, n, alpha, x, incx, stride_x, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dspmv`].
pub unsafe fn rocblas_dspmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    x: *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dspmv(handle, uplo, n, alpha, A, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_dspmv_64`].
pub unsafe fn rocblas_dspmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    x: *const f64,
    incx: i64,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dspmv_64(handle, uplo, n, alpha, A, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_dspmv_batched`].
pub unsafe fn rocblas_dspmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    x: *const *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *const *mut f64,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dspmv_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dspmv_batched_64`].
pub unsafe fn rocblas_dspmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    A: *const *const f64,
    x: *const *const f64,
    incx: i64,
    beta: *const f64,
    y: *const *mut f64,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dspmv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dspmv_strided_batched`].
pub unsafe fn rocblas_dspmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    strideA: rocblas_stride,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dspmv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dspmv_strided_batched_64`].
pub unsafe fn rocblas_dspmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    strideA: rocblas_stride,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dspmv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dspr`].
pub unsafe fn rocblas_dspr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    AP: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dspr(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_dspr2`].
pub unsafe fn rocblas_dspr2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    y: *const f64,
    incy: rocblas_int,
    AP: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dspr2(handle, uplo, n, alpha, x, incx, y, incy, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_dspr2_64`].
pub unsafe fn rocblas_dspr2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    y: *const f64,
    incy: i64,
    AP: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dspr2_64(handle, uplo, n, alpha, x, incx, y, incy, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_dspr2_batched`].
pub unsafe fn rocblas_dspr2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *const f64,
    incx: rocblas_int,
    y: *const *const f64,
    incy: rocblas_int,
    AP: *const *mut f64,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dspr2_batched(handle, uplo, n, alpha, x, incx, y, incy, AP, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dspr2_batched_64`].
pub unsafe fn rocblas_dspr2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const *const f64,
    incx: i64,
    y: *const *const f64,
    incy: i64,
    AP: *const *mut f64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dspr2_batched_64(handle, uplo, n, alpha, x, incx, y, incy, AP, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dspr2_strided_batched`].
pub unsafe fn rocblas_dspr2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *const f64,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    AP: *mut f64,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dspr2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dspr2_strided_batched_64`].
pub unsafe fn rocblas_dspr2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    stride_x: rocblas_stride,
    y: *const f64,
    incy: i64,
    stride_y: rocblas_stride,
    AP: *mut f64,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dspr2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dspr_64`].
pub unsafe fn rocblas_dspr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    AP: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dspr_64(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_dspr_batched`].
pub unsafe fn rocblas_dspr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *const f64,
    incx: rocblas_int,
    AP: *const *mut f64,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dspr_batched(handle, uplo, n, alpha, x, incx, AP, batch_count) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dspr_batched_64`].
pub unsafe fn rocblas_dspr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const *const f64,
    incx: i64,
    AP: *const *mut f64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dspr_batched_64(handle, uplo, n, alpha, x, incx, AP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dspr_strided_batched`].
pub unsafe fn rocblas_dspr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    AP: *mut f64,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dspr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dspr_strided_batched_64`].
pub unsafe fn rocblas_dspr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    stride_x: rocblas_stride,
    AP: *mut f64,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dspr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dswap`].
pub unsafe fn rocblas_dswap(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
    y: *mut f64,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dswap(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_dswap_64`].
pub unsafe fn rocblas_dswap_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f64,
    incx: i64,
    y: *mut f64,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dswap_64(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_dswap_batched`].
pub unsafe fn rocblas_dswap_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut f64,
    incx: rocblas_int,
    y: *const *mut f64,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dswap_batched(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_dswap_batched_64`].
pub unsafe fn rocblas_dswap_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut f64,
    incx: i64,
    y: *const *mut f64,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dswap_batched_64(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_dswap_strided_batched`].
pub unsafe fn rocblas_dswap_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dswap_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dswap_strided_batched_64`].
pub unsafe fn rocblas_dswap_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f64,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut f64,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dswap_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsymm`].
pub unsafe fn rocblas_dsymm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    B: *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymm(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsymm_64`].
pub unsafe fn rocblas_dsymm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    B: *const f64,
    ldb: i64,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymm_64(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsymm_batched`].
pub unsafe fn rocblas_dsymm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    B: *const *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *const *mut f64,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymm_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsymm_batched_64`].
pub unsafe fn rocblas_dsymm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    B: *const *const f64,
    ldb: i64,
    beta: *const f64,
    C: *const *mut f64,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymm_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsymm_strided_batched`].
pub unsafe fn rocblas_dsymm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const f64,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymm_strided_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsymm_strided_batched_64`].
pub unsafe fn rocblas_dsymm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const f64,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymm_strided_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsymv`].
pub unsafe fn rocblas_dsymv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsymv(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_dsymv_64`].
pub unsafe fn rocblas_dsymv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    x: *const f64,
    incx: i64,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsymv_64(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dsymv_batched`].
pub unsafe fn rocblas_dsymv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    beta: *const f64,
    y: *const *mut f64,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymv_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsymv_batched_64`].
pub unsafe fn rocblas_dsymv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    x: *const *const f64,
    incx: i64,
    beta: *const f64,
    y: *const *mut f64,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsymv_strided_batched`].
pub unsafe fn rocblas_dsymv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsymv_strided_batched_64`].
pub unsafe fn rocblas_dsymv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    strideA: rocblas_stride,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f64,
    y: *mut f64,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsymv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyr`].
pub unsafe fn rocblas_dsyr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsyr(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_dsyr2`].
pub unsafe fn rocblas_dsyr2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    y: *const f64,
    incy: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsyr2(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_dsyr2_64`].
pub unsafe fn rocblas_dsyr2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    y: *const f64,
    incy: i64,
    A: *mut f64,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsyr2_64(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_dsyr2_batched`].
pub unsafe fn rocblas_dsyr2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *const f64,
    incx: rocblas_int,
    y: *const *const f64,
    incy: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyr2_batched_64`].
pub unsafe fn rocblas_dsyr2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const *const f64,
    incx: i64,
    y: *const *const f64,
    incy: i64,
    A: *const *mut f64,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyr2_strided_batched`].
pub unsafe fn rocblas_dsyr2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const f64,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyr2_strided_batched_64`].
pub unsafe fn rocblas_dsyr2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    y: *const f64,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyr2k`].
pub unsafe fn rocblas_dsyr2k(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    B: *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2k(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyr2k_64`].
pub unsafe fn rocblas_dsyr2k_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    B: *const f64,
    ldb: i64,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2k_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyr2k_batched`].
pub unsafe fn rocblas_dsyr2k_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    B: *const *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *const *mut f64,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2k_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyr2k_batched_64`].
pub unsafe fn rocblas_dsyr2k_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    B: *const *const f64,
    ldb: i64,
    beta: *const f64,
    C: *const *mut f64,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2k_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyr2k_strided_batched`].
pub unsafe fn rocblas_dsyr2k_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const f64,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2k_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyr2k_strided_batched_64`].
pub unsafe fn rocblas_dsyr2k_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const f64,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr2k_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyr_64`].
pub unsafe fn rocblas_dsyr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    A: *mut f64,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsyr_64(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_dsyr_batched`].
pub unsafe fn rocblas_dsyr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *const f64,
    incx: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsyr_batched(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyr_batched_64`].
pub unsafe fn rocblas_dsyr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const *const f64,
    incx: i64,
    A: *const *mut f64,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsyr_batched_64(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dsyr_strided_batched`].
pub unsafe fn rocblas_dsyr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyr_strided_batched_64`].
pub unsafe fn rocblas_dsyr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyrk`].
pub unsafe fn rocblas_dsyrk(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsyrk(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_dsyrk_64`].
pub unsafe fn rocblas_dsyrk_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dsyrk_64(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dsyrk_batched`].
pub unsafe fn rocblas_dsyrk_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    beta: *const f64,
    C: *const *mut f64,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrk_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyrk_batched_64`].
pub unsafe fn rocblas_dsyrk_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    beta: *const f64,
    C: *const *mut f64,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrk_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyrk_strided_batched`].
pub unsafe fn rocblas_dsyrk_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrk_strided_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyrk_strided_batched_64`].
pub unsafe fn rocblas_dsyrk_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrk_strided_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyrkx`].
pub unsafe fn rocblas_dsyrkx(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    B: *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrkx(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyrkx_64`].
pub unsafe fn rocblas_dsyrkx_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    B: *const f64,
    ldb: i64,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrkx_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyrkx_batched`].
pub unsafe fn rocblas_dsyrkx_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    B: *const *const f64,
    ldb: rocblas_int,
    beta: *const f64,
    C: *const *mut f64,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrkx_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyrkx_batched_64`].
pub unsafe fn rocblas_dsyrkx_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    B: *const *const f64,
    ldb: i64,
    beta: *const f64,
    C: *const *mut f64,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrkx_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dsyrkx_strided_batched`].
pub unsafe fn rocblas_dsyrkx_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const f64,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrkx_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dsyrkx_strided_batched_64`].
pub unsafe fn rocblas_dsyrkx_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const f64,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut f64,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dsyrkx_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtbmv`].
pub unsafe fn rocblas_dtbmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtbmv(handle, uplo, trans, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtbmv_64`].
pub unsafe fn rocblas_dtbmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const f64,
    lda: i64,
    x: *mut f64,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtbmv_64(handle, uplo, trans, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtbmv_batched`].
pub unsafe fn rocblas_dtbmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const *const f64,
    lda: rocblas_int,
    x: *const *mut f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtbmv_batched(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtbmv_batched_64`].
pub unsafe fn rocblas_dtbmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const *const f64,
    lda: i64,
    x: *const *mut f64,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtbmv_batched_64(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtbmv_strided_batched`].
pub unsafe fn rocblas_dtbmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtbmv_strided_batched(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtbmv_strided_batched_64`].
pub unsafe fn rocblas_dtbmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtbmv_strided_batched_64(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtbsv`].
pub unsafe fn rocblas_dtbsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtbsv(handle, uplo, transA, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtbsv_64`].
pub unsafe fn rocblas_dtbsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const f64,
    lda: i64,
    x: *mut f64,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtbsv_64(handle, uplo, transA, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtbsv_batched`].
pub unsafe fn rocblas_dtbsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const *const f64,
    lda: rocblas_int,
    x: *const *mut f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtbsv_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtbsv_batched_64`].
pub unsafe fn rocblas_dtbsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const *const f64,
    lda: i64,
    x: *const *mut f64,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtbsv_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtbsv_strided_batched`].
pub unsafe fn rocblas_dtbsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtbsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtbsv_strided_batched_64`].
pub unsafe fn rocblas_dtbsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtbsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtpmv`].
pub unsafe fn rocblas_dtpmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f64,
    x: *mut f64,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtpmv(handle, uplo, transA, diag, n, A, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtpmv_64`].
pub unsafe fn rocblas_dtpmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f64,
    x: *mut f64,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtpmv_64(handle, uplo, transA, diag, n, A, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtpmv_batched`].
pub unsafe fn rocblas_dtpmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const f64,
    x: *const *mut f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtpmv_batched(handle, uplo, transA, diag, n, A, x, incx, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtpmv_batched_64`].
pub unsafe fn rocblas_dtpmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const f64,
    x: *const *mut f64,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtpmv_batched_64(handle, uplo, transA, diag, n, A, x, incx, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dtpmv_strided_batched`].
pub unsafe fn rocblas_dtpmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f64,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtpmv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtpmv_strided_batched_64`].
pub unsafe fn rocblas_dtpmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f64,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtpmv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtpsv`].
pub unsafe fn rocblas_dtpsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const f64,
    x: *mut f64,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtpsv(handle, uplo, transA, diag, n, AP, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtpsv_64`].
pub unsafe fn rocblas_dtpsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const f64,
    x: *mut f64,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtpsv_64(handle, uplo, transA, diag, n, AP, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtpsv_batched`].
pub unsafe fn rocblas_dtpsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const *const f64,
    x: *const *mut f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtpsv_batched(handle, uplo, transA, diag, n, AP, x, incx, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtpsv_batched_64`].
pub unsafe fn rocblas_dtpsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const *const f64,
    x: *const *mut f64,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtpsv_batched_64(handle, uplo, transA, diag, n, AP, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtpsv_strided_batched`].
pub unsafe fn rocblas_dtpsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const f64,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtpsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtpsv_strided_batched_64`].
pub unsafe fn rocblas_dtpsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const f64,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtpsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_dtpttr`].
pub unsafe fn rocblas_dtpttr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    AP: *const f64,
    A: *mut f64,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtpttr(handle, uplo, n, AP, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtrmm`].
pub unsafe fn rocblas_dtrmm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    B: *const f64,
    ldb: rocblas_int,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmm(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrmm_64`].
pub unsafe fn rocblas_dtrmm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    B: *const f64,
    ldb: i64,
    C: *mut f64,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmm_64(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrmm_batched`].
pub unsafe fn rocblas_dtrmm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    B: *const *const f64,
    ldb: rocblas_int,
    C: *const *mut f64,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmm_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtrmm_batched_64`].
pub unsafe fn rocblas_dtrmm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    B: *const *const f64,
    ldb: i64,
    C: *const *mut f64,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmm_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrmm_strided_batched`].
pub unsafe fn rocblas_dtrmm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const f64,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    C: *mut f64,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmm_strided_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtrmm_strided_batched_64`].
pub unsafe fn rocblas_dtrmm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const f64,
    ldb: i64,
    stride_B: rocblas_stride,
    C: *mut f64,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmm_strided_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrmv`].
pub unsafe fn rocblas_dtrmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtrmv(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtrmv_64`].
pub unsafe fn rocblas_dtrmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f64,
    lda: i64,
    x: *mut f64,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtrmv_64(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtrmv_batched`].
pub unsafe fn rocblas_dtrmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const f64,
    lda: rocblas_int,
    x: *const *mut f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmv_batched(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtrmv_batched_64`].
pub unsafe fn rocblas_dtrmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const f64,
    lda: i64,
    x: *const *mut f64,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmv_batched_64(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrmv_strided_batched`].
pub unsafe fn rocblas_dtrmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtrmv_strided_batched_64`].
pub unsafe fn rocblas_dtrmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrmv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrsm`].
pub unsafe fn rocblas_dtrsm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsm(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrsm_64`].
pub unsafe fn rocblas_dtrsm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    B: *mut f64,
    ldb: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsm_64(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrsm_batched`].
pub unsafe fn rocblas_dtrsm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const *const f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsm_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrsm_batched_64`].
pub unsafe fn rocblas_dtrsm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const *const f64,
    lda: i64,
    B: *const *mut f64,
    ldb: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsm_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrsm_strided_batched`].
pub unsafe fn rocblas_dtrsm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f64,
    A: *const f64,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsm_strided_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtrsm_strided_batched_64`].
pub unsafe fn rocblas_dtrsm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f64,
    A: *const f64,
    lda: i64,
    stride_a: rocblas_stride,
    B: *mut f64,
    ldb: i64,
    stride_b: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsm_strided_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrsv`].
pub unsafe fn rocblas_dtrsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtrsv(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtrsv_64`].
pub unsafe fn rocblas_dtrsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f64,
    lda: i64,
    x: *mut f64,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtrsv_64(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtrsv_batched`].
pub unsafe fn rocblas_dtrsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const f64,
    lda: rocblas_int,
    x: *const *mut f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsv_batched(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtrsv_batched_64`].
pub unsafe fn rocblas_dtrsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const f64,
    lda: i64,
    x: *const *mut f64,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsv_batched_64(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrsv_strided_batched`].
pub unsafe fn rocblas_dtrsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_dtrsv_strided_batched_64`].
pub unsafe fn rocblas_dtrsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f64,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut f64,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dtrtri`].
pub unsafe fn rocblas_dtrtri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    invA: *mut f64,
    ldinvA: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtrtri(handle, uplo, diag, n, A, lda, invA, ldinvA) }.result()
}
/// Thin wrapper over [`sys::rocblas_dtrtri_batched`].
pub unsafe fn rocblas_dtrtri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const f64,
    lda: rocblas_int,
    invA: *const *mut f64,
    ldinvA: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtrtri_batched(handle, uplo, diag, n, A, lda, invA, ldinvA, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_dtrtri_strided_batched`].
pub unsafe fn rocblas_dtrtri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    invA: *mut f64,
    ldinvA: rocblas_int,
    stride_invA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dtrtri_strided_batched(
            handle,
            uplo,
            diag,
            n,
            A,
            lda,
            stride_a,
            invA,
            ldinvA,
            stride_invA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_dtrttp`].
pub unsafe fn rocblas_dtrttp(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const f64,
    lda: rocblas_int,
    AP: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dtrttp(handle, uplo, n, A, lda, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_dzasum`].
pub unsafe fn rocblas_dzasum(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dzasum(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_dzasum_64`].
pub unsafe fn rocblas_dzasum_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dzasum_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_dzasum_batched`].
pub unsafe fn rocblas_dzasum_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dzasum_batched(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_dzasum_batched_64`].
pub unsafe fn rocblas_dzasum_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    batch_count: i64,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dzasum_batched_64(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_dzasum_strided_batched`].
pub unsafe fn rocblas_dzasum_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dzasum_strided_batched(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dzasum_strided_batched_64`].
pub unsafe fn rocblas_dzasum_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dzasum_strided_batched_64(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dznrm2`].
pub unsafe fn rocblas_dznrm2(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dznrm2(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_dznrm2_64`].
pub unsafe fn rocblas_dznrm2_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    result: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dznrm2_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_dznrm2_batched`].
pub unsafe fn rocblas_dznrm2_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dznrm2_batched(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_dznrm2_batched_64`].
pub unsafe fn rocblas_dznrm2_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    batch_count: i64,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_dznrm2_batched_64(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_dznrm2_strided_batched`].
pub unsafe fn rocblas_dznrm2_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dznrm2_strided_batched(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_dznrm2_strided_batched_64`].
pub unsafe fn rocblas_dznrm2_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    results: *mut f64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_dznrm2_strided_batched_64(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_geam_ex`].
pub unsafe fn rocblas_geam_ex(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    B: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    beta: *const ::std::os::raw::c_void,
    C: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    D: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    compute_type: rocblas_datatype,
    geam_ex_op: rocblas_geam_ex_operation,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_geam_ex(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            a_type,
            lda,
            B,
            b_type,
            ldb,
            beta,
            C,
            c_type,
            ldc,
            D,
            d_type,
            ldd,
            compute_type,
            geam_ex_op,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_gemm_batched_ex`].
pub unsafe fn rocblas_gemm_batched_ex(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    batch_count: rocblas_int,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    solution_index: i32,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_batched_ex(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            b,
            b_type,
            ldb,
            beta,
            c,
            c_type,
            ldc,
            d,
            d_type,
            ldd,
            batch_count,
            compute_type,
            algo,
            solution_index,
            flags,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_gemm_batched_ex3`].
pub unsafe fn rocblas_gemm_batched_ex3(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    batch_count: rocblas_int,
    compute_type: rocblas_computetype,
    algo: rocblas_gemm_algo,
    solution_index: i32,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_batched_ex3(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            b,
            b_type,
            ldb,
            beta,
            c,
            c_type,
            ldc,
            d,
            d_type,
            ldd,
            batch_count,
            compute_type,
            algo,
            solution_index,
            flags,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_gemm_batched_ex_64`].
pub unsafe fn rocblas_gemm_batched_ex_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: i64,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: i64,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: i64,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: i64,
    batch_count: i64,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    solution_index: i32,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_batched_ex_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            b,
            b_type,
            ldb,
            beta,
            c,
            c_type,
            ldc,
            d,
            d_type,
            ldd,
            batch_count,
            compute_type,
            algo,
            solution_index,
            flags,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_gemm_batched_ex_get_solutions`].
pub unsafe fn rocblas_gemm_batched_ex_get_solutions(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    batch_count: rocblas_int,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    flags: u32,
    list_array: *mut rocblas_int,
    list_size: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_batched_ex_get_solutions(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            b,
            b_type,
            ldb,
            beta,
            c,
            c_type,
            ldc,
            d,
            d_type,
            ldd,
            batch_count,
            compute_type,
            algo,
            flags,
            list_array,
            list_size,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_gemm_batched_ex_get_solutions_by_type`].
pub unsafe fn rocblas_gemm_batched_ex_get_solutions_by_type(
    handle: rocblas_handle,
    input_type: rocblas_datatype,
    output_type: rocblas_datatype,
    compute_type: rocblas_datatype,
    flags: u32,
    list_array: *mut rocblas_int,
    list_size: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_batched_ex_get_solutions_by_type(
            handle,
            input_type,
            output_type,
            compute_type,
            flags,
            list_array,
            list_size,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_gemm_ex`].
pub unsafe fn rocblas_gemm_ex(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    solution_index: i32,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_ex(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            b,
            b_type,
            ldb,
            beta,
            c,
            c_type,
            ldc,
            d,
            d_type,
            ldd,
            compute_type,
            algo,
            solution_index,
            flags,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_gemm_ex3`].
pub unsafe fn rocblas_gemm_ex3(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    compute_type: rocblas_computetype,
    algo: rocblas_gemm_algo,
    solution_index: i32,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_ex3(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            b,
            b_type,
            ldb,
            beta,
            c,
            c_type,
            ldc,
            d,
            d_type,
            ldd,
            compute_type,
            algo,
            solution_index,
            flags,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_gemm_ex_64`].
pub unsafe fn rocblas_gemm_ex_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: i64,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: i64,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: i64,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: i64,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    solution_index: i32,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_ex_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            b,
            b_type,
            ldb,
            beta,
            c,
            c_type,
            ldc,
            d,
            d_type,
            ldd,
            compute_type,
            algo,
            solution_index,
            flags,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_gemm_ex_get_solutions`].
pub unsafe fn rocblas_gemm_ex_get_solutions(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    flags: u32,
    list_array: *mut rocblas_int,
    list_size: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_ex_get_solutions(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            b,
            b_type,
            ldb,
            beta,
            c,
            c_type,
            ldc,
            d,
            d_type,
            ldd,
            compute_type,
            algo,
            flags,
            list_array,
            list_size,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_gemm_ex_get_solutions_by_type`].
pub unsafe fn rocblas_gemm_ex_get_solutions_by_type(
    handle: rocblas_handle,
    input_type: rocblas_datatype,
    output_type: rocblas_datatype,
    compute_type: rocblas_datatype,
    flags: u32,
    list_array: *mut rocblas_int,
    list_size: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_ex_get_solutions_by_type(
            handle,
            input_type,
            output_type,
            compute_type,
            flags,
            list_array,
            list_size,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocblas_gemm_grouped_batched_ex`].
pub unsafe fn rocblas_gemm_grouped_batched_ex(
    handle: rocblas_handle,
    transa_array: *const rocblas_operation,
    transb_array: *const rocblas_operation,
    m_array: *const rocblas_int,
    n_array: *const rocblas_int,
    k_array: *const rocblas_int,
    alpha_array: *const ::std::os::raw::c_void,
    Aarray: *const *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda_array: *const rocblas_int,
    Barray: *const *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb_array: *const rocblas_int,
    beta_array: *const ::std::os::raw::c_void,
    Carray: *const *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc_array: *const rocblas_int,
    Darray: *const *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd_array: *const rocblas_int,
    group_count: rocblas_int,
    group_size: *const rocblas_int,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_grouped_batched_ex(
            handle,
            transa_array,
            transb_array,
            m_array,
            n_array,
            k_array,
            alpha_array,
            Aarray,
            a_type,
            lda_array,
            Barray,
            b_type,
            ldb_array,
            beta_array,
            Carray,
            c_type,
            ldc_array,
            Darray,
            d_type,
            ldd_array,
            group_count,
            group_size,
            compute_type,
            algo,
            flags,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocblas_gemm_grouped_batched_ex_64`].
pub unsafe fn rocblas_gemm_grouped_batched_ex_64(
    handle: rocblas_handle,
    transa_array: *const rocblas_operation,
    transb_array: *const rocblas_operation,
    m_array: *const i64,
    n_array: *const i64,
    k_array: *const i64,
    alpha_array: *const ::std::os::raw::c_void,
    Aarray: *const *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda_array: *const i64,
    Barray: *const *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb_array: *const i64,
    beta_array: *const ::std::os::raw::c_void,
    Carray: *const *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc_array: *const i64,
    Darray: *const *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd_array: *const i64,
    group_count: i64,
    group_size: *const i64,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_grouped_batched_ex_64(
            handle,
            transa_array,
            transb_array,
            m_array,
            n_array,
            k_array,
            alpha_array,
            Aarray,
            a_type,
            lda_array,
            Barray,
            b_type,
            ldb_array,
            beta_array,
            Carray,
            c_type,
            ldc_array,
            Darray,
            d_type,
            ldd_array,
            group_count,
            group_size,
            compute_type,
            algo,
            flags,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_gemm_strided_batched_ex`].
pub unsafe fn rocblas_gemm_strided_batched_ex(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    stride_d: rocblas_stride,
    batch_count: rocblas_int,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    solution_index: i32,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_strided_batched_ex(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            stride_a,
            b,
            b_type,
            ldb,
            stride_b,
            beta,
            c,
            c_type,
            ldc,
            stride_c,
            d,
            d_type,
            ldd,
            stride_d,
            batch_count,
            compute_type,
            algo,
            solution_index,
            flags,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_gemm_strided_batched_ex3`].
pub unsafe fn rocblas_gemm_strided_batched_ex3(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    stride_d: rocblas_stride,
    batch_count: rocblas_int,
    compute_type: rocblas_computetype,
    algo: rocblas_gemm_algo,
    solution_index: i32,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_strided_batched_ex3(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            stride_a,
            b,
            b_type,
            ldb,
            stride_b,
            beta,
            c,
            c_type,
            ldc,
            stride_c,
            d,
            d_type,
            ldd,
            stride_d,
            batch_count,
            compute_type,
            algo,
            solution_index,
            flags,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_gemm_strided_batched_ex_64`].
pub unsafe fn rocblas_gemm_strided_batched_ex_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: i64,
    stride_a: rocblas_stride,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: i64,
    stride_c: rocblas_stride,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: i64,
    stride_d: rocblas_stride,
    batch_count: i64,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    solution_index: i32,
    flags: u32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_strided_batched_ex_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            stride_a,
            b,
            b_type,
            ldb,
            stride_b,
            beta,
            c,
            c_type,
            ldc,
            stride_c,
            d,
            d_type,
            ldd,
            stride_d,
            batch_count,
            compute_type,
            algo,
            solution_index,
            flags,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_gemm_strided_batched_ex_get_solutions`].
pub unsafe fn rocblas_gemm_strided_batched_ex_get_solutions(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const ::std::os::raw::c_void,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
    stride_d: rocblas_stride,
    batch_count: rocblas_int,
    compute_type: rocblas_datatype,
    algo: rocblas_gemm_algo,
    flags: u32,
    list_array: *mut rocblas_int,
    list_size: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_gemm_strided_batched_ex_get_solutions(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            a,
            a_type,
            lda,
            stride_a,
            b,
            b_type,
            ldb,
            stride_b,
            beta,
            c,
            c_type,
            ldc,
            stride_c,
            d,
            d_type,
            ldd,
            stride_d,
            batch_count,
            compute_type,
            algo,
            flags,
            list_array,
            list_size,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_get_atomics_mode`].
pub unsafe fn rocblas_get_atomics_mode(
    handle: rocblas_handle,
    atomics_mode: *mut rocblas_atomics_mode,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_atomics_mode(handle, atomics_mode) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocblas_get_batch_alpha_stride`].
pub unsafe fn rocblas_get_batch_alpha_stride(
    handle: rocblas_handle,
    alpha_stride: *mut rocblas_stride,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_batch_alpha_stride(handle, alpha_stride) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocblas_get_batch_beta_stride`].
pub unsafe fn rocblas_get_batch_beta_stride(
    handle: rocblas_handle,
    beta_stride: *mut rocblas_stride,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_batch_beta_stride(handle, beta_stride) }.result()
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_get_commit_hash_string`].
pub unsafe fn rocblas_get_commit_hash_string(
    buf: *mut ::std::os::raw::c_char,
    len: usize,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_commit_hash_string(buf, len) }.result()
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_get_commit_hash_string_size`].
pub unsafe fn rocblas_get_commit_hash_string_size(len: *mut usize) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_commit_hash_string_size(len) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_device_memory_size`].
pub unsafe fn rocblas_get_device_memory_size(
    handle: rocblas_handle,
    size: *mut usize,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_device_memory_size(handle, size) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_math_mode`].
pub unsafe fn rocblas_get_math_mode(
    handle: rocblas_handle,
    math_mode: *mut rocblas_math_mode,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_math_mode(handle, math_mode) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_matrix`].
pub unsafe fn rocblas_get_matrix(
    rows: rocblas_int,
    cols: rocblas_int,
    elem_size: rocblas_int,
    a: *const ::std::os::raw::c_void,
    lda: rocblas_int,
    b: *mut ::std::os::raw::c_void,
    ldb: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_matrix(rows, cols, elem_size, a, lda, b, ldb) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_matrix_64`].
pub unsafe fn rocblas_get_matrix_64(
    rows: i64,
    cols: i64,
    elem_size: i64,
    a: *const ::std::os::raw::c_void,
    lda: i64,
    b: *mut ::std::os::raw::c_void,
    ldb: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_matrix_64(rows, cols, elem_size, a, lda, b, ldb) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_matrix_async`].
pub unsafe fn rocblas_get_matrix_async(
    rows: rocblas_int,
    cols: rocblas_int,
    elem_size: rocblas_int,
    a: *const ::std::os::raw::c_void,
    lda: rocblas_int,
    b: *mut ::std::os::raw::c_void,
    ldb: rocblas_int,
    stream: hipStream_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_matrix_async(rows, cols, elem_size, a, lda, b, ldb, stream) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_matrix_async_64`].
pub unsafe fn rocblas_get_matrix_async_64(
    rows: i64,
    cols: i64,
    elem_size: i64,
    a: *const ::std::os::raw::c_void,
    lda: i64,
    b: *mut ::std::os::raw::c_void,
    ldb: i64,
    stream: hipStream_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_matrix_async_64(rows, cols, elem_size, a, lda, b, ldb, stream) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_get_performance_metric`].
pub unsafe fn rocblas_get_performance_metric(
    handle: rocblas_handle,
    metric: *mut rocblas_performance_metric,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_performance_metric(handle, metric) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_pointer_mode`].
pub unsafe fn rocblas_get_pointer_mode(
    handle: rocblas_handle,
    pointer_mode: *mut rocblas_pointer_mode,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_pointer_mode(handle, pointer_mode) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_stream`].
pub unsafe fn rocblas_get_stream(
    handle: rocblas_handle,
    stream: *mut hipStream_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_stream(handle, stream) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_vector`].
pub unsafe fn rocblas_get_vector(
    n: rocblas_int,
    elem_size: rocblas_int,
    x: *const ::std::os::raw::c_void,
    incx: rocblas_int,
    y: *mut ::std::os::raw::c_void,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_vector(n, elem_size, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_vector_64`].
pub unsafe fn rocblas_get_vector_64(
    n: i64,
    elem_size: i64,
    x: *const ::std::os::raw::c_void,
    incx: i64,
    y: *mut ::std::os::raw::c_void,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_vector_64(n, elem_size, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_vector_async`].
pub unsafe fn rocblas_get_vector_async(
    n: rocblas_int,
    elem_size: rocblas_int,
    x: *const ::std::os::raw::c_void,
    incx: rocblas_int,
    y: *mut ::std::os::raw::c_void,
    incy: rocblas_int,
    stream: hipStream_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_vector_async(n, elem_size, x, incx, y, incy, stream) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_vector_async_64`].
pub unsafe fn rocblas_get_vector_async_64(
    n: i64,
    elem_size: i64,
    x: *const ::std::os::raw::c_void,
    incx: i64,
    y: *mut ::std::os::raw::c_void,
    incy: i64,
    stream: hipStream_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_vector_async_64(n, elem_size, x, incx, y, incy, stream) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_version_string`].
pub unsafe fn rocblas_get_version_string(
    buf: *mut ::std::os::raw::c_char,
    len: usize,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_version_string(buf, len) }.result()
}
/// Thin wrapper over [`sys::rocblas_get_version_string_size`].
pub unsafe fn rocblas_get_version_string_size(len: *mut usize) -> RocblasResult<()> {
    unsafe { sys::rocblas_get_version_string_size(len) }.result()
}
/// Thin wrapper over [`sys::rocblas_haxpy`].
pub unsafe fn rocblas_haxpy(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_half,
    x: *const rocblas_half,
    incx: rocblas_int,
    y: *mut rocblas_half,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_haxpy(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_haxpy_64`].
pub unsafe fn rocblas_haxpy_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_half,
    x: *const rocblas_half,
    incx: i64,
    y: *mut rocblas_half,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_haxpy_64(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_haxpy_batched`].
pub unsafe fn rocblas_haxpy_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_half,
    x: *const *const rocblas_half,
    incx: rocblas_int,
    y: *const *mut rocblas_half,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_haxpy_batched(handle, n, alpha, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_haxpy_batched_64`].
pub unsafe fn rocblas_haxpy_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_half,
    x: *const *const rocblas_half,
    incx: i64,
    y: *const *mut rocblas_half,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_haxpy_batched_64(handle, n, alpha, x, incx, y, incy, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_haxpy_strided_batched`].
pub unsafe fn rocblas_haxpy_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_half,
    x: *const rocblas_half,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut rocblas_half,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_haxpy_strided_batched(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_haxpy_strided_batched_64`].
pub unsafe fn rocblas_haxpy_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_half,
    x: *const rocblas_half,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut rocblas_half,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_haxpy_strided_batched_64(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hdot`].
pub unsafe fn rocblas_hdot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_half,
    incx: rocblas_int,
    y: *const rocblas_half,
    incy: rocblas_int,
    result: *mut rocblas_half,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_hdot(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_hdot_64`].
pub unsafe fn rocblas_hdot_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_half,
    incx: i64,
    y: *const rocblas_half,
    incy: i64,
    result: *mut rocblas_half,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_hdot_64(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_hdot_batched`].
pub unsafe fn rocblas_hdot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_half,
    incx: rocblas_int,
    y: *const *const rocblas_half,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_half,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_hdot_batched(handle, n, x, incx, y, incy, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_hdot_batched_64`].
pub unsafe fn rocblas_hdot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_half,
    incx: i64,
    y: *const *const rocblas_half,
    incy: i64,
    batch_count: i64,
    result: *mut rocblas_half,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_hdot_batched_64(handle, n, x, incx, y, incy, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_hdot_strided_batched`].
pub unsafe fn rocblas_hdot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_half,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_half,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_half,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hdot_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hdot_strided_batched_64`].
pub unsafe fn rocblas_hdot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_half,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_half,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
    result: *mut rocblas_half,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hdot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocblas_herk_ex`].
pub unsafe fn rocblas_herk_ex(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    beta: *const ::std::os::raw::c_void,
    C: *mut ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_herk_ex(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            a_type,
            lda,
            beta,
            C,
            c_type,
            ldc,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hgemm`].
pub unsafe fn rocblas_hgemm(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_half,
    A: *const rocblas_half,
    lda: rocblas_int,
    B: *const rocblas_half,
    ldb: rocblas_int,
    beta: *const rocblas_half,
    C: *mut rocblas_half,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hgemm(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hgemm_64`].
pub unsafe fn rocblas_hgemm_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_half,
    A: *const rocblas_half,
    lda: i64,
    B: *const rocblas_half,
    ldb: i64,
    beta: *const rocblas_half,
    C: *mut rocblas_half,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hgemm_64(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hgemm_batched`].
pub unsafe fn rocblas_hgemm_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_half,
    A: *const *const rocblas_half,
    lda: rocblas_int,
    B: *const *const rocblas_half,
    ldb: rocblas_int,
    beta: *const rocblas_half,
    C: *const *mut rocblas_half,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hgemm_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hgemm_batched_64`].
pub unsafe fn rocblas_hgemm_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_half,
    A: *const *const rocblas_half,
    lda: i64,
    B: *const *const rocblas_half,
    ldb: i64,
    beta: *const rocblas_half,
    C: *const *mut rocblas_half,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hgemm_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "dtk-25040",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_hgemm_kernel_name`].
pub unsafe fn rocblas_hgemm_kernel_name(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_half,
    A: *const rocblas_half,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const rocblas_half,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const rocblas_half,
    C: *mut rocblas_half,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hgemm_kernel_name(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hgemm_strided_batched`].
pub unsafe fn rocblas_hgemm_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_half,
    A: *const rocblas_half,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const rocblas_half,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const rocblas_half,
    C: *mut rocblas_half,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hgemm_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hgemm_strided_batched_64`].
pub unsafe fn rocblas_hgemm_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_half,
    A: *const rocblas_half,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const rocblas_half,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const rocblas_half,
    C: *mut rocblas_half,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hgemm_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hshgemv_batched`].
pub unsafe fn rocblas_hshgemv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const rocblas_half,
    lda: rocblas_int,
    x: *const *const rocblas_half,
    incx: rocblas_int,
    beta: *const f32,
    y: *const *mut rocblas_half,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hshgemv_batched(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hshgemv_batched_64`].
pub unsafe fn rocblas_hshgemv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const *const rocblas_half,
    lda: i64,
    x: *const *const rocblas_half,
    incx: i64,
    beta: *const f32,
    y: *const *mut rocblas_half,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hshgemv_batched_64(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hshgemv_strided_batched`].
pub unsafe fn rocblas_hshgemv_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const rocblas_half,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const rocblas_half,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut rocblas_half,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hshgemv_strided_batched(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hshgemv_strided_batched_64`].
pub unsafe fn rocblas_hshgemv_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const rocblas_half,
    lda: i64,
    strideA: rocblas_stride,
    x: *const rocblas_half,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut rocblas_half,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hshgemv_strided_batched_64(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hssgemv_batched`].
pub unsafe fn rocblas_hssgemv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const rocblas_half,
    lda: rocblas_int,
    x: *const *const rocblas_half,
    incx: rocblas_int,
    beta: *const f32,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hssgemv_batched(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hssgemv_batched_64`].
pub unsafe fn rocblas_hssgemv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const *const rocblas_half,
    lda: i64,
    x: *const *const rocblas_half,
    incx: i64,
    beta: *const f32,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hssgemv_batched_64(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hssgemv_strided_batched`].
pub unsafe fn rocblas_hssgemv_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const rocblas_half,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const rocblas_half,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hssgemv_strided_batched(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_hssgemv_strided_batched_64`].
pub unsafe fn rocblas_hssgemv_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const rocblas_half,
    lda: i64,
    strideA: rocblas_stride,
    x: *const rocblas_half,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_hssgemv_strided_batched_64(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_icamax`].
pub unsafe fn rocblas_icamax(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamax(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_icamax_64`].
pub unsafe fn rocblas_icamax_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamax_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_icamax_batched`].
pub unsafe fn rocblas_icamax_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamax_batched(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_icamax_batched_64`].
pub unsafe fn rocblas_icamax_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamax_batched_64(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_icamax_strided_batched`].
pub unsafe fn rocblas_icamax_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamax_strided_batched(handle, n, x, incx, stridex, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_icamax_strided_batched_64`].
pub unsafe fn rocblas_icamax_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_icamax_strided_batched_64(handle, n, x, incx, stridex, batch_count, result)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_icamin`].
pub unsafe fn rocblas_icamin(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamin(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_icamin_64`].
pub unsafe fn rocblas_icamin_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamin_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_icamin_batched`].
pub unsafe fn rocblas_icamin_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamin_batched(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_icamin_batched_64`].
pub unsafe fn rocblas_icamin_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamin_batched_64(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_icamin_strided_batched`].
pub unsafe fn rocblas_icamin_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_icamin_strided_batched(handle, n, x, incx, stridex, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_icamin_strided_batched_64`].
pub unsafe fn rocblas_icamin_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_icamin_strided_batched_64(handle, n, x, incx, stridex, batch_count, result)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_idamax`].
pub unsafe fn rocblas_idamax(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamax(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_idamax_64`].
pub unsafe fn rocblas_idamax_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamax_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_idamax_batched`].
pub unsafe fn rocblas_idamax_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamax_batched(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_idamax_batched_64`].
pub unsafe fn rocblas_idamax_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f64,
    incx: i64,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamax_batched_64(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_idamax_strided_batched`].
pub unsafe fn rocblas_idamax_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamax_strided_batched(handle, n, x, incx, stridex, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_idamax_strided_batched_64`].
pub unsafe fn rocblas_idamax_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_idamax_strided_batched_64(handle, n, x, incx, stridex, batch_count, result)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_idamin`].
pub unsafe fn rocblas_idamin(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamin(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_idamin_64`].
pub unsafe fn rocblas_idamin_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamin_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_idamin_batched`].
pub unsafe fn rocblas_idamin_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f64,
    incx: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamin_batched(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_idamin_batched_64`].
pub unsafe fn rocblas_idamin_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f64,
    incx: i64,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamin_batched_64(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_idamin_strided_batched`].
pub unsafe fn rocblas_idamin_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f64,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_idamin_strided_batched(handle, n, x, incx, stridex, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_idamin_strided_batched_64`].
pub unsafe fn rocblas_idamin_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f64,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_idamin_strided_batched_64(handle, n, x, incx, stridex, batch_count, result)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocblas_initialize`].
pub unsafe fn rocblas_initialize() {
    unsafe { sys::rocblas_initialize() }
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_initialize`].
pub unsafe fn rocblas_initialize() -> RocblasResult<()> {
    unsafe { sys::rocblas_initialize() }.result()
}
/// Thin wrapper over [`sys::rocblas_is_device_memory_size_query`].
pub unsafe fn rocblas_is_device_memory_size_query(handle: rocblas_handle) -> bool {
    unsafe { sys::rocblas_is_device_memory_size_query(handle) }
}
/// Thin wrapper over [`sys::rocblas_is_managing_device_memory`].
pub unsafe fn rocblas_is_managing_device_memory(handle: rocblas_handle) -> bool {
    unsafe { sys::rocblas_is_managing_device_memory(handle) }
}
/// Thin wrapper over [`sys::rocblas_is_user_managing_device_memory`].
pub unsafe fn rocblas_is_user_managing_device_memory(handle: rocblas_handle) -> bool {
    unsafe { sys::rocblas_is_user_managing_device_memory(handle) }
}
/// Thin wrapper over [`sys::rocblas_isamax`].
pub unsafe fn rocblas_isamax(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamax(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_isamax_64`].
pub unsafe fn rocblas_isamax_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamax_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_isamax_batched`].
pub unsafe fn rocblas_isamax_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamax_batched(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_isamax_batched_64`].
pub unsafe fn rocblas_isamax_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f32,
    incx: i64,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamax_batched_64(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_isamax_strided_batched`].
pub unsafe fn rocblas_isamax_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamax_strided_batched(handle, n, x, incx, stridex, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_isamax_strided_batched_64`].
pub unsafe fn rocblas_isamax_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_isamax_strided_batched_64(handle, n, x, incx, stridex, batch_count, result)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_isamin`].
pub unsafe fn rocblas_isamin(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamin(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_isamin_64`].
pub unsafe fn rocblas_isamin_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamin_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_isamin_batched`].
pub unsafe fn rocblas_isamin_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamin_batched(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_isamin_batched_64`].
pub unsafe fn rocblas_isamin_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f32,
    incx: i64,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamin_batched_64(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_isamin_strided_batched`].
pub unsafe fn rocblas_isamin_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_isamin_strided_batched(handle, n, x, incx, stridex, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_isamin_strided_batched_64`].
pub unsafe fn rocblas_isamin_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_isamin_strided_batched_64(handle, n, x, incx, stridex, batch_count, result)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_izamax`].
pub unsafe fn rocblas_izamax(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamax(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_izamax_64`].
pub unsafe fn rocblas_izamax_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamax_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_izamax_batched`].
pub unsafe fn rocblas_izamax_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamax_batched(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_izamax_batched_64`].
pub unsafe fn rocblas_izamax_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamax_batched_64(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_izamax_strided_batched`].
pub unsafe fn rocblas_izamax_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamax_strided_batched(handle, n, x, incx, stridex, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_izamax_strided_batched_64`].
pub unsafe fn rocblas_izamax_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_izamax_strided_batched_64(handle, n, x, incx, stridex, batch_count, result)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_izamin`].
pub unsafe fn rocblas_izamin(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamin(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_izamin_64`].
pub unsafe fn rocblas_izamin_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamin_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_izamin_batched`].
pub unsafe fn rocblas_izamin_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamin_batched(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_izamin_batched_64`].
pub unsafe fn rocblas_izamin_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamin_batched_64(handle, n, x, incx, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_izamin_strided_batched`].
pub unsafe fn rocblas_izamin_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_izamin_strided_batched(handle, n, x, incx, stridex, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_izamin_strided_batched_64`].
pub unsafe fn rocblas_izamin_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    result: *mut i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_izamin_strided_batched_64(handle, n, x, incx, stridex, batch_count, result)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_nrm2_batched_ex`].
pub unsafe fn rocblas_nrm2_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    batch_count: rocblas_int,
    results: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_nrm2_batched_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            batch_count,
            results,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_nrm2_batched_ex_64`].
pub unsafe fn rocblas_nrm2_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    batch_count: i64,
    results: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_nrm2_batched_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            batch_count,
            results,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_nrm2_ex`].
pub unsafe fn rocblas_nrm2_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    results: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_nrm2_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            results,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_nrm2_ex_64`].
pub unsafe fn rocblas_nrm2_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    results: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_nrm2_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            results,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_nrm2_strided_batched_ex`].
pub unsafe fn rocblas_nrm2_strided_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
    results: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_nrm2_strided_batched_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            stride_x,
            batch_count,
            results,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_nrm2_strided_batched_ex_64`].
pub unsafe fn rocblas_nrm2_strided_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *const ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
    results: *mut ::std::os::raw::c_void,
    result_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_nrm2_strided_batched_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            stride_x,
            batch_count,
            results,
            result_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_pointer_to_mode`].
pub unsafe fn rocblas_pointer_to_mode(ptr: *mut ::std::os::raw::c_void) -> rocblas_pointer_mode {
    unsafe { sys::rocblas_pointer_to_mode(ptr) }
}
/// Thin wrapper over [`sys::rocblas_rot_batched_ex`].
pub unsafe fn rocblas_rot_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    c: *const ::std::os::raw::c_void,
    s: *const ::std::os::raw::c_void,
    cs_type: rocblas_datatype,
    batch_count: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_rot_batched_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            c,
            s,
            cs_type,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_rot_batched_ex_64`].
pub unsafe fn rocblas_rot_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    c: *const ::std::os::raw::c_void,
    s: *const ::std::os::raw::c_void,
    cs_type: rocblas_datatype,
    batch_count: i64,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_rot_batched_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            c,
            s,
            cs_type,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_rot_ex`].
pub unsafe fn rocblas_rot_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    c: *const ::std::os::raw::c_void,
    s: *const ::std::os::raw::c_void,
    cs_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_rot_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            c,
            s,
            cs_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_rot_ex_64`].
pub unsafe fn rocblas_rot_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    c: *const ::std::os::raw::c_void,
    s: *const ::std::os::raw::c_void,
    cs_type: rocblas_datatype,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_rot_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            y,
            y_type,
            incy,
            c,
            s,
            cs_type,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_rot_strided_batched_ex`].
pub unsafe fn rocblas_rot_strided_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    c: *const ::std::os::raw::c_void,
    s: *const ::std::os::raw::c_void,
    cs_type: rocblas_datatype,
    batch_count: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_rot_strided_batched_ex(
            handle,
            n,
            x,
            x_type,
            incx,
            stride_x,
            y,
            y_type,
            incy,
            stride_y,
            c,
            s,
            cs_type,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_rot_strided_batched_ex_64`].
pub unsafe fn rocblas_rot_strided_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    stride_x: rocblas_stride,
    y: *mut ::std::os::raw::c_void,
    y_type: rocblas_datatype,
    incy: i64,
    stride_y: rocblas_stride,
    c: *const ::std::os::raw::c_void,
    s: *const ::std::os::raw::c_void,
    cs_type: rocblas_datatype,
    batch_count: i64,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_rot_strided_batched_ex_64(
            handle,
            n,
            x,
            x_type,
            incx,
            stride_x,
            y,
            y_type,
            incy,
            stride_y,
            c,
            s,
            cs_type,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sasum`].
pub unsafe fn rocblas_sasum(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sasum(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_sasum_64`].
pub unsafe fn rocblas_sasum_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sasum_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_sasum_batched`].
pub unsafe fn rocblas_sasum_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sasum_batched(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_sasum_batched_64`].
pub unsafe fn rocblas_sasum_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f32,
    incx: i64,
    batch_count: i64,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sasum_batched_64(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_sasum_strided_batched`].
pub unsafe fn rocblas_sasum_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sasum_strided_batched(handle, n, x, incx, stridex, batch_count, results) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_sasum_strided_batched_64`].
pub unsafe fn rocblas_sasum_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sasum_strided_batched_64(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_saxpy`].
pub unsafe fn rocblas_saxpy(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    y: *mut f32,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_saxpy(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_saxpy_64`].
pub unsafe fn rocblas_saxpy_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    y: *mut f32,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_saxpy_64(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_saxpy_batched`].
pub unsafe fn rocblas_saxpy_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *const f32,
    incx: rocblas_int,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_saxpy_batched(handle, n, alpha, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_saxpy_batched_64`].
pub unsafe fn rocblas_saxpy_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f32,
    x: *const *const f32,
    incx: i64,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_saxpy_batched_64(handle, n, alpha, x, incx, y, incy, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_saxpy_strided_batched`].
pub unsafe fn rocblas_saxpy_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_saxpy_strided_batched(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_saxpy_strided_batched_64`].
pub unsafe fn rocblas_saxpy_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_saxpy_strided_batched_64(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scal_batched_ex`].
pub unsafe fn rocblas_scal_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    batch_count: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scal_batched_ex(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scal_batched_ex_64`].
pub unsafe fn rocblas_scal_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    batch_count: i64,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scal_batched_ex_64(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scal_ex`].
pub unsafe fn rocblas_scal_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scal_ex(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scal_ex_64`].
pub unsafe fn rocblas_scal_ex_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scal_ex_64(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scal_strided_batched_ex`].
pub unsafe fn rocblas_scal_strided_batched_ex(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scal_strided_batched_ex(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            stridex,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scal_strided_batched_ex_64`].
pub unsafe fn rocblas_scal_strided_batched_ex_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const ::std::os::raw::c_void,
    alpha_type: rocblas_datatype,
    x: *mut ::std::os::raw::c_void,
    x_type: rocblas_datatype,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scal_strided_batched_ex_64(
            handle,
            n,
            alpha,
            alpha_type,
            x,
            x_type,
            incx,
            stridex,
            batch_count,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scasum`].
pub unsafe fn rocblas_scasum(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scasum(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_scasum_64`].
pub unsafe fn rocblas_scasum_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scasum_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_scasum_batched`].
pub unsafe fn rocblas_scasum_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scasum_batched(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_scasum_batched_64`].
pub unsafe fn rocblas_scasum_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    batch_count: i64,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scasum_batched_64(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_scasum_strided_batched`].
pub unsafe fn rocblas_scasum_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scasum_strided_batched(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scasum_strided_batched_64`].
pub unsafe fn rocblas_scasum_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scasum_strided_batched_64(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scnrm2`].
pub unsafe fn rocblas_scnrm2(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scnrm2(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_scnrm2_64`].
pub unsafe fn rocblas_scnrm2_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scnrm2_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_scnrm2_batched`].
pub unsafe fn rocblas_scnrm2_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_float_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scnrm2_batched(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_scnrm2_batched_64`].
pub unsafe fn rocblas_scnrm2_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_float_complex,
    incx: i64,
    batch_count: i64,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scnrm2_batched_64(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_scnrm2_strided_batched`].
pub unsafe fn rocblas_scnrm2_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_float_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scnrm2_strided_batched(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scnrm2_strided_batched_64`].
pub unsafe fn rocblas_scnrm2_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_float_complex,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scnrm2_strided_batched_64(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scopy`].
pub unsafe fn rocblas_scopy(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    y: *mut f32,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scopy(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_scopy_64`].
pub unsafe fn rocblas_scopy_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    y: *mut f32,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scopy_64(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_scopy_batched`].
pub unsafe fn rocblas_scopy_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scopy_batched(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_scopy_batched_64`].
pub unsafe fn rocblas_scopy_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f32,
    incx: i64,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_scopy_batched_64(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_scopy_strided_batched`].
pub unsafe fn rocblas_scopy_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scopy_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_scopy_strided_batched_64`].
pub unsafe fn rocblas_scopy_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_scopy_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sdgmm`].
pub unsafe fn rocblas_sdgmm(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sdgmm(handle, side, m, n, A, lda, x, incx, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_sdgmm_64`].
pub unsafe fn rocblas_sdgmm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const f32,
    lda: i64,
    x: *const f32,
    incx: i64,
    C: *mut f32,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sdgmm_64(handle, side, m, n, A, lda, x, incx, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_sdgmm_batched`].
pub unsafe fn rocblas_sdgmm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *const f32,
    lda: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    C: *const *mut f32,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sdgmm_batched(handle, side, m, n, A, lda, x, incx, C, ldc, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sdgmm_batched_64`].
pub unsafe fn rocblas_sdgmm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const *const f32,
    lda: i64,
    x: *const *const f32,
    incx: i64,
    C: *const *mut f32,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sdgmm_batched_64(handle, side, m, n, A, lda, x, incx, C, ldc, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sdgmm_strided_batched`].
pub unsafe fn rocblas_sdgmm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    C: *mut f32,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sdgmm_strided_batched(
            handle,
            side,
            m,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sdgmm_strided_batched_64`].
pub unsafe fn rocblas_sdgmm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const f32,
    incx: i64,
    stride_x: rocblas_stride,
    C: *mut f32,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sdgmm_strided_batched_64(
            handle,
            side,
            m,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sdot`].
pub unsafe fn rocblas_sdot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    y: *const f32,
    incy: rocblas_int,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sdot(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_sdot_64`].
pub unsafe fn rocblas_sdot_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    y: *const f32,
    incy: i64,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sdot_64(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_sdot_batched`].
pub unsafe fn rocblas_sdot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    y: *const *const f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sdot_batched(handle, n, x, incx, y, incy, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_sdot_batched_64`].
pub unsafe fn rocblas_sdot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f32,
    incx: i64,
    y: *const *const f32,
    incy: i64,
    batch_count: i64,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sdot_batched_64(handle, n, x, incx, y, incy, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_sdot_strided_batched`].
pub unsafe fn rocblas_sdot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sdot_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sdot_strided_batched_64`].
pub unsafe fn rocblas_sdot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    y: *const f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sdot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_set_atomics_mode`].
pub unsafe fn rocblas_set_atomics_mode(
    handle: rocblas_handle,
    atomics_mode: rocblas_atomics_mode,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_atomics_mode(handle, atomics_mode) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocblas_set_batch_alpha_stride`].
pub unsafe fn rocblas_set_batch_alpha_stride(
    handle: rocblas_handle,
    alpha_stride: rocblas_stride,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_batch_alpha_stride(handle, alpha_stride) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocblas_set_batch_beta_stride`].
pub unsafe fn rocblas_set_batch_beta_stride(
    handle: rocblas_handle,
    beta_stride: rocblas_stride,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_batch_beta_stride(handle, beta_stride) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_device_memory_size`].
pub unsafe fn rocblas_set_device_memory_size(
    handle: rocblas_handle,
    size: usize,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_device_memory_size(handle, size) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_math_mode`].
pub unsafe fn rocblas_set_math_mode(
    handle: rocblas_handle,
    math_mode: rocblas_math_mode,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_math_mode(handle, math_mode) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_matrix`].
pub unsafe fn rocblas_set_matrix(
    rows: rocblas_int,
    cols: rocblas_int,
    elem_size: rocblas_int,
    a: *const ::std::os::raw::c_void,
    lda: rocblas_int,
    b: *mut ::std::os::raw::c_void,
    ldb: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_matrix(rows, cols, elem_size, a, lda, b, ldb) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_matrix_64`].
pub unsafe fn rocblas_set_matrix_64(
    rows: i64,
    cols: i64,
    elem_size: i64,
    a: *const ::std::os::raw::c_void,
    lda: i64,
    b: *mut ::std::os::raw::c_void,
    ldb: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_matrix_64(rows, cols, elem_size, a, lda, b, ldb) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_matrix_async`].
pub unsafe fn rocblas_set_matrix_async(
    rows: rocblas_int,
    cols: rocblas_int,
    elem_size: rocblas_int,
    a: *const ::std::os::raw::c_void,
    lda: rocblas_int,
    b: *mut ::std::os::raw::c_void,
    ldb: rocblas_int,
    stream: hipStream_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_matrix_async(rows, cols, elem_size, a, lda, b, ldb, stream) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_matrix_async_64`].
pub unsafe fn rocblas_set_matrix_async_64(
    rows: i64,
    cols: i64,
    elem_size: i64,
    a: *const ::std::os::raw::c_void,
    lda: i64,
    b: *mut ::std::os::raw::c_void,
    ldb: i64,
    stream: hipStream_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_matrix_async_64(rows, cols, elem_size, a, lda, b, ldb, stream) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_set_performance_metric`].
pub unsafe fn rocblas_set_performance_metric(
    handle: rocblas_handle,
    metric: rocblas_performance_metric,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_performance_metric(handle, metric) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_pointer_mode`].
pub unsafe fn rocblas_set_pointer_mode(
    handle: rocblas_handle,
    pointer_mode: rocblas_pointer_mode,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_pointer_mode(handle, pointer_mode) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_solution_fitness_query`].
pub unsafe fn rocblas_set_solution_fitness_query(
    handle: rocblas_handle,
    fitness: *mut f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_solution_fitness_query(handle, fitness) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_start_stop_events`].
pub unsafe fn rocblas_set_start_stop_events(
    handle: rocblas_handle,
    startEvent: hipEvent_t,
    stopEvent: hipEvent_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_start_stop_events(handle, startEvent, stopEvent) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_stream`].
pub unsafe fn rocblas_set_stream(handle: rocblas_handle, stream: hipStream_t) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_stream(handle, stream) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_vector`].
pub unsafe fn rocblas_set_vector(
    n: rocblas_int,
    elem_size: rocblas_int,
    x: *const ::std::os::raw::c_void,
    incx: rocblas_int,
    y: *mut ::std::os::raw::c_void,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_vector(n, elem_size, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_vector_64`].
pub unsafe fn rocblas_set_vector_64(
    n: i64,
    elem_size: i64,
    x: *const ::std::os::raw::c_void,
    incx: i64,
    y: *mut ::std::os::raw::c_void,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_vector_64(n, elem_size, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_vector_async`].
pub unsafe fn rocblas_set_vector_async(
    n: rocblas_int,
    elem_size: rocblas_int,
    x: *const ::std::os::raw::c_void,
    incx: rocblas_int,
    y: *mut ::std::os::raw::c_void,
    incy: rocblas_int,
    stream: hipStream_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_vector_async(n, elem_size, x, incx, y, incy, stream) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_vector_async_64`].
pub unsafe fn rocblas_set_vector_async_64(
    n: i64,
    elem_size: i64,
    x: *const ::std::os::raw::c_void,
    incx: i64,
    y: *mut ::std::os::raw::c_void,
    incy: i64,
    stream: hipStream_t,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_vector_async_64(n, elem_size, x, incx, y, incy, stream) }.result()
}
/// Thin wrapper over [`sys::rocblas_set_workspace`].
pub unsafe fn rocblas_set_workspace(
    handle: rocblas_handle,
    addr: *mut ::std::os::raw::c_void,
    size: usize,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_set_workspace(handle, addr, size) }.result()
}
/// Thin wrapper over [`sys::rocblas_sgbmv`].
pub unsafe fn rocblas_sgbmv(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgbmv(
            handle, trans, m, n, kl, ku, alpha, A, lda, x, incx, beta, y, incy,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgbmv_64`].
pub unsafe fn rocblas_sgbmv_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    x: *const f32,
    incx: i64,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgbmv_64(
            handle, trans, m, n, kl, ku, alpha, A, lda, x, incx, beta, y, incy,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgbmv_batched`].
pub unsafe fn rocblas_sgbmv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgbmv_batched(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sgbmv_batched_64`].
pub unsafe fn rocblas_sgbmv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    x: *const *const f32,
    incx: i64,
    beta: *const f32,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgbmv_batched_64(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgbmv_strided_batched`].
pub unsafe fn rocblas_sgbmv_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgbmv_strided_batched(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sgbmv_strided_batched_64`].
pub unsafe fn rocblas_sgbmv_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const f32,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgbmv_strided_batched_64(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgeam`].
pub unsafe fn rocblas_sgeam(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    beta: *const f32,
    B: *const f32,
    ldb: rocblas_int,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgeam(
            handle, transA, transB, m, n, alpha, A, lda, beta, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgeam_64`].
pub unsafe fn rocblas_sgeam_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    beta: *const f32,
    B: *const f32,
    ldb: i64,
    C: *mut f32,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgeam_64(
            handle, transA, transB, m, n, alpha, A, lda, beta, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgeam_batched`].
pub unsafe fn rocblas_sgeam_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    beta: *const f32,
    B: *const *const f32,
    ldb: rocblas_int,
    C: *const *mut f32,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgeam_batched(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            beta,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sgeam_batched_64`].
pub unsafe fn rocblas_sgeam_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    beta: *const f32,
    B: *const *const f32,
    ldb: i64,
    C: *const *mut f32,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgeam_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            beta,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgeam_strided_batched`].
pub unsafe fn rocblas_sgeam_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const f32,
    B: *const f32,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    C: *mut f32,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgeam_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sgeam_strided_batched_64`].
pub unsafe fn rocblas_sgeam_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const f32,
    B: *const f32,
    ldb: i64,
    stride_B: rocblas_stride,
    C: *mut f32,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgeam_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemm`].
pub unsafe fn rocblas_sgemm(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    B: *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemm_64`].
pub unsafe fn rocblas_sgemm_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    B: *const f32,
    ldb: i64,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_64(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemm_batched`].
pub unsafe fn rocblas_sgemm_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    B: *const *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *const *mut f32,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemm_batched_64`].
pub unsafe fn rocblas_sgemm_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    B: *const *const f32,
    ldb: i64,
    beta: *const f32,
    C: *const *mut f32,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_sgemm_ex`].
pub unsafe fn rocblas_sgemm_ex(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: rocblas_int,
    beta: *const f32,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_ex(
            handle, transA, transB, m, n, k, alpha, a, a_type, lda, b, b_type, ldb, beta, c,
            c_type, ldc, d, d_type, ldd,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_sgemm_ex_64`].
pub unsafe fn rocblas_sgemm_ex_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const f32,
    a: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: i64,
    b: *const ::std::os::raw::c_void,
    b_type: rocblas_datatype,
    ldb: i64,
    beta: *const f32,
    c: *const ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: i64,
    d: *mut ::std::os::raw::c_void,
    d_type: rocblas_datatype,
    ldd: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_ex_64(
            handle, transA, transB, m, n, k, alpha, a, a_type, lda, b, b_type, ldb, beta, c,
            c_type, ldc, d, d_type, ldd,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocblas_sgemm_grouped_batched`].
pub unsafe fn rocblas_sgemm_grouped_batched(
    handle: rocblas_handle,
    transa_array: *const rocblas_operation,
    transb_array: *const rocblas_operation,
    m_array: *const rocblas_int,
    n_array: *const rocblas_int,
    k_array: *const rocblas_int,
    alpha_array: *const f32,
    Aarray: *const *const f32,
    lda_array: *const rocblas_int,
    Barray: *const *const f32,
    ldb_array: *const rocblas_int,
    beta_array: *const f32,
    Carray: *const *mut f32,
    ldc_array: *const rocblas_int,
    group_count: rocblas_int,
    group_size: *const rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_grouped_batched(
            handle,
            transa_array,
            transb_array,
            m_array,
            n_array,
            k_array,
            alpha_array,
            Aarray,
            lda_array,
            Barray,
            ldb_array,
            beta_array,
            Carray,
            ldc_array,
            group_count,
            group_size,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocblas_sgemm_grouped_batched_64`].
pub unsafe fn rocblas_sgemm_grouped_batched_64(
    handle: rocblas_handle,
    transa_array: *const rocblas_operation,
    transb_array: *const rocblas_operation,
    m_array: *const i64,
    n_array: *const i64,
    k_array: *const i64,
    alpha_array: *const f32,
    Aarray: *const *const f32,
    lda_array: *const i64,
    Barray: *const *const f32,
    ldb_array: *const i64,
    beta_array: *const f32,
    Carray: *const *mut f32,
    ldc_array: *const i64,
    group_count: i64,
    group_size: *const i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_grouped_batched_64(
            handle,
            transa_array,
            transb_array,
            m_array,
            n_array,
            k_array,
            alpha_array,
            Aarray,
            lda_array,
            Barray,
            ldb_array,
            beta_array,
            Carray,
            ldc_array,
            group_count,
            group_size,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "dtk-25040",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sgemm_kernel_name`].
pub unsafe fn rocblas_sgemm_kernel_name(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const f32,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_kernel_name(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemm_strided_batched`].
pub unsafe fn rocblas_sgemm_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const f32,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemm_strided_batched_64`].
pub unsafe fn rocblas_sgemm_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const f32,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemm_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemmt`].
pub unsafe fn rocblas_sgemmt(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    B: *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemmt(
            handle, uplo, transA, transB, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sgemmt_64`].
pub unsafe fn rocblas_sgemmt_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    B: *const f32,
    ldb: i64,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemmt_64(
            handle, uplo, transA, transB, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemmt_batched`].
pub unsafe fn rocblas_sgemmt_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    B: *const *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *const *mut f32,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemmt_batched(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sgemmt_batched_64`].
pub unsafe fn rocblas_sgemmt_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    B: *const *const f32,
    ldb: i64,
    beta: *const f32,
    C: *const *mut f32,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemmt_batched_64(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemmt_strided_batched`].
pub unsafe fn rocblas_sgemmt_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const f32,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemmt_strided_batched(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sgemmt_strided_batched_64`].
pub unsafe fn rocblas_sgemmt_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const f32,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemmt_strided_batched_64(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemv`].
pub unsafe fn rocblas_sgemv(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sgemv(handle, trans, m, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_sgemv_64`].
pub unsafe fn rocblas_sgemv_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    x: *const f32,
    incx: i64,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sgemv_64(handle, trans, m, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_sgemv_batched`].
pub unsafe fn rocblas_sgemv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemv_batched(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemv_batched_64`].
pub unsafe fn rocblas_sgemv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    x: *const *const f32,
    incx: i64,
    beta: *const f32,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemv_batched_64(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemv_strided_batched`].
pub unsafe fn rocblas_sgemv_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemv_strided_batched(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sgemv_strided_batched_64`].
pub unsafe fn rocblas_sgemv_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    strideA: rocblas_stride,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sgemv_strided_batched_64(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sger`].
pub unsafe fn rocblas_sger(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    y: *const f32,
    incy: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sger(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_sger_64`].
pub unsafe fn rocblas_sger_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    y: *const f32,
    incy: i64,
    A: *mut f32,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sger_64(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_sger_batched`].
pub unsafe fn rocblas_sger_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *const f32,
    incx: rocblas_int,
    y: *const *const f32,
    incy: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sger_batched(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sger_batched_64`].
pub unsafe fn rocblas_sger_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const f32,
    x: *const *const f32,
    incx: i64,
    y: *const *const f32,
    incy: i64,
    A: *const *mut f32,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sger_batched_64(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sger_strided_batched`].
pub unsafe fn rocblas_sger_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sger_strided_batched(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sger_strided_batched_64`].
pub unsafe fn rocblas_sger_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    y: *const f32,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sger_strided_batched_64(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_snrm2`].
pub unsafe fn rocblas_snrm2(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_snrm2(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_snrm2_64`].
pub unsafe fn rocblas_snrm2_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    result: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_snrm2_64(handle, n, x, incx, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_snrm2_batched`].
pub unsafe fn rocblas_snrm2_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_snrm2_batched(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_snrm2_batched_64`].
pub unsafe fn rocblas_snrm2_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const f32,
    incx: i64,
    batch_count: i64,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_snrm2_batched_64(handle, n, x, incx, batch_count, results) }.result()
}
/// Thin wrapper over [`sys::rocblas_snrm2_strided_batched`].
pub unsafe fn rocblas_snrm2_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    batch_count: rocblas_int,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_snrm2_strided_batched(handle, n, x, incx, stridex, batch_count, results) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_snrm2_strided_batched_64`].
pub unsafe fn rocblas_snrm2_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    batch_count: i64,
    results: *mut f32,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_snrm2_strided_batched_64(handle, n, x, incx, stridex, batch_count, results)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_srot`].
pub unsafe fn rocblas_srot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
    y: *mut f32,
    incy: rocblas_int,
    c: *const f32,
    s: *const f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srot(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_srot_64`].
pub unsafe fn rocblas_srot_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f32,
    incx: i64,
    y: *mut f32,
    incy: i64,
    c: *const f32,
    s: *const f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srot_64(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_srot_batched`].
pub unsafe fn rocblas_srot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut f32,
    incx: rocblas_int,
    y: *const *mut f32,
    incy: rocblas_int,
    c: *const f32,
    s: *const f32,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srot_batched(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_srot_batched_64`].
pub unsafe fn rocblas_srot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut f32,
    incx: i64,
    y: *const *mut f32,
    incy: i64,
    c: *const f32,
    s: *const f32,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srot_batched_64(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_srot_strided_batched`].
pub unsafe fn rocblas_srot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *mut f32,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    c: *const f32,
    s: *const f32,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_srot_strided_batched(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_srot_strided_batched_64`].
pub unsafe fn rocblas_srot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f32,
    incx: i64,
    stride_x: rocblas_stride,
    y: *mut f32,
    incy: i64,
    stride_y: rocblas_stride,
    c: *const f32,
    s: *const f32,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_srot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_srotg`].
pub unsafe fn rocblas_srotg(
    handle: rocblas_handle,
    a: *mut f32,
    b: *mut f32,
    c: *mut f32,
    s: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotg(handle, a, b, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotg_64`].
pub unsafe fn rocblas_srotg_64(
    handle: rocblas_handle,
    a: *mut f32,
    b: *mut f32,
    c: *mut f32,
    s: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotg_64(handle, a, b, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotg_batched`].
pub unsafe fn rocblas_srotg_batched(
    handle: rocblas_handle,
    a: *const *mut f32,
    b: *const *mut f32,
    c: *const *mut f32,
    s: *const *mut f32,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotg_batched(handle, a, b, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotg_batched_64`].
pub unsafe fn rocblas_srotg_batched_64(
    handle: rocblas_handle,
    a: *const *mut f32,
    b: *const *mut f32,
    c: *const *mut f32,
    s: *const *mut f32,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotg_batched_64(handle, a, b, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotg_strided_batched`].
pub unsafe fn rocblas_srotg_strided_batched(
    handle: rocblas_handle,
    a: *mut f32,
    stride_a: rocblas_stride,
    b: *mut f32,
    stride_b: rocblas_stride,
    c: *mut f32,
    stride_c: rocblas_stride,
    s: *mut f32,
    stride_s: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_srotg_strided_batched(
            handle,
            a,
            stride_a,
            b,
            stride_b,
            c,
            stride_c,
            s,
            stride_s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_srotg_strided_batched_64`].
pub unsafe fn rocblas_srotg_strided_batched_64(
    handle: rocblas_handle,
    a: *mut f32,
    stride_a: rocblas_stride,
    b: *mut f32,
    stride_b: rocblas_stride,
    c: *mut f32,
    stride_c: rocblas_stride,
    s: *mut f32,
    stride_s: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_srotg_strided_batched_64(
            handle,
            a,
            stride_a,
            b,
            stride_b,
            c,
            stride_c,
            s,
            stride_s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_srotm`].
pub unsafe fn rocblas_srotm(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
    y: *mut f32,
    incy: rocblas_int,
    param: *const f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotm(handle, n, x, incx, y, incy, param) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotm_64`].
pub unsafe fn rocblas_srotm_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f32,
    incx: i64,
    y: *mut f32,
    incy: i64,
    param: *const f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotm_64(handle, n, x, incx, y, incy, param) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotm_batched`].
pub unsafe fn rocblas_srotm_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut f32,
    incx: rocblas_int,
    y: *const *mut f32,
    incy: rocblas_int,
    param: *const *const f32,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotm_batched(handle, n, x, incx, y, incy, param, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotm_batched_64`].
pub unsafe fn rocblas_srotm_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut f32,
    incx: i64,
    y: *const *mut f32,
    incy: i64,
    param: *const *const f32,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotm_batched_64(handle, n, x, incx, y, incy, param, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_srotm_strided_batched`].
pub unsafe fn rocblas_srotm_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *mut f32,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    param: *const f32,
    stride_param: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_srotm_strided_batched(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            param,
            stride_param,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_srotm_strided_batched_64`].
pub unsafe fn rocblas_srotm_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f32,
    incx: i64,
    stride_x: rocblas_stride,
    y: *mut f32,
    incy: i64,
    stride_y: rocblas_stride,
    param: *const f32,
    stride_param: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_srotm_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            param,
            stride_param,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_srotmg`].
pub unsafe fn rocblas_srotmg(
    handle: rocblas_handle,
    d1: *mut f32,
    d2: *mut f32,
    x1: *mut f32,
    y1: *const f32,
    param: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotmg(handle, d1, d2, x1, y1, param) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotmg_64`].
pub unsafe fn rocblas_srotmg_64(
    handle: rocblas_handle,
    d1: *mut f32,
    d2: *mut f32,
    x1: *mut f32,
    y1: *const f32,
    param: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotmg_64(handle, d1, d2, x1, y1, param) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotmg_batched`].
pub unsafe fn rocblas_srotmg_batched(
    handle: rocblas_handle,
    d1: *const *mut f32,
    d2: *const *mut f32,
    x1: *const *mut f32,
    y1: *const *const f32,
    param: *const *mut f32,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotmg_batched(handle, d1, d2, x1, y1, param, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotmg_batched_64`].
pub unsafe fn rocblas_srotmg_batched_64(
    handle: rocblas_handle,
    d1: *const *mut f32,
    d2: *const *mut f32,
    x1: *const *mut f32,
    y1: *const *const f32,
    param: *const *mut f32,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_srotmg_batched_64(handle, d1, d2, x1, y1, param, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_srotmg_strided_batched`].
pub unsafe fn rocblas_srotmg_strided_batched(
    handle: rocblas_handle,
    d1: *mut f32,
    stride_d1: rocblas_stride,
    d2: *mut f32,
    stride_d2: rocblas_stride,
    x1: *mut f32,
    stride_x1: rocblas_stride,
    y1: *const f32,
    stride_y1: rocblas_stride,
    param: *mut f32,
    stride_param: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_srotmg_strided_batched(
            handle,
            d1,
            stride_d1,
            d2,
            stride_d2,
            x1,
            stride_x1,
            y1,
            stride_y1,
            param,
            stride_param,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_srotmg_strided_batched_64`].
pub unsafe fn rocblas_srotmg_strided_batched_64(
    handle: rocblas_handle,
    d1: *mut f32,
    stride_d1: rocblas_stride,
    d2: *mut f32,
    stride_d2: rocblas_stride,
    x1: *mut f32,
    stride_x1: rocblas_stride,
    y1: *const f32,
    stride_y1: rocblas_stride,
    param: *mut f32,
    stride_param: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_srotmg_strided_batched_64(
            handle,
            d1,
            stride_d1,
            d2,
            stride_d2,
            x1,
            stride_x1,
            y1,
            stride_y1,
            param,
            stride_param,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssbmv`].
pub unsafe fn rocblas_ssbmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssbmv(handle, uplo, n, k, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ssbmv_64`].
pub unsafe fn rocblas_ssbmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    x: *const f32,
    incx: i64,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssbmv_64(handle, uplo, n, k, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ssbmv_batched`].
pub unsafe fn rocblas_ssbmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssbmv_batched(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssbmv_batched_64`].
pub unsafe fn rocblas_ssbmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    x: *const *const f32,
    incx: i64,
    beta: *const f32,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssbmv_batched_64(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssbmv_strided_batched`].
pub unsafe fn rocblas_ssbmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssbmv_strided_batched(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssbmv_strided_batched_64`].
pub unsafe fn rocblas_ssbmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    strideA: rocblas_stride,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssbmv_strided_batched_64(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sscal`].
pub unsafe fn rocblas_sscal(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f32,
    x: *mut f32,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sscal(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_sscal_64`].
pub unsafe fn rocblas_sscal_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f32,
    x: *mut f32,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sscal_64(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_sscal_batched`].
pub unsafe fn rocblas_sscal_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *mut f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sscal_batched(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_sscal_batched_64`].
pub unsafe fn rocblas_sscal_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f32,
    x: *const *mut f32,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sscal_batched_64(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_sscal_strided_batched`].
pub unsafe fn rocblas_sscal_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f32,
    x: *mut f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sscal_strided_batched(handle, n, alpha, x, incx, stride_x, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_sscal_strided_batched_64`].
pub unsafe fn rocblas_sscal_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f32,
    x: *mut f32,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sscal_strided_batched_64(handle, n, alpha, x, incx, stride_x, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sspmv`].
pub unsafe fn rocblas_sspmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    x: *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sspmv(handle, uplo, n, alpha, A, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_sspmv_64`].
pub unsafe fn rocblas_sspmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    x: *const f32,
    incx: i64,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sspmv_64(handle, uplo, n, alpha, A, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_sspmv_batched`].
pub unsafe fn rocblas_sspmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    x: *const *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sspmv_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sspmv_batched_64`].
pub unsafe fn rocblas_sspmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    A: *const *const f32,
    x: *const *const f32,
    incx: i64,
    beta: *const f32,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sspmv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sspmv_strided_batched`].
pub unsafe fn rocblas_sspmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    strideA: rocblas_stride,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sspmv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sspmv_strided_batched_64`].
pub unsafe fn rocblas_sspmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    strideA: rocblas_stride,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sspmv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sspr`].
pub unsafe fn rocblas_sspr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    AP: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sspr(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_sspr2`].
pub unsafe fn rocblas_sspr2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    y: *const f32,
    incy: rocblas_int,
    AP: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sspr2(handle, uplo, n, alpha, x, incx, y, incy, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_sspr2_64`].
pub unsafe fn rocblas_sspr2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    y: *const f32,
    incy: i64,
    AP: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sspr2_64(handle, uplo, n, alpha, x, incx, y, incy, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_sspr2_batched`].
pub unsafe fn rocblas_sspr2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *const f32,
    incx: rocblas_int,
    y: *const *const f32,
    incy: rocblas_int,
    AP: *const *mut f32,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sspr2_batched(handle, uplo, n, alpha, x, incx, y, incy, AP, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sspr2_batched_64`].
pub unsafe fn rocblas_sspr2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const *const f32,
    incx: i64,
    y: *const *const f32,
    incy: i64,
    AP: *const *mut f32,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sspr2_batched_64(handle, uplo, n, alpha, x, incx, y, incy, AP, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sspr2_strided_batched`].
pub unsafe fn rocblas_sspr2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *const f32,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    AP: *mut f32,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sspr2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sspr2_strided_batched_64`].
pub unsafe fn rocblas_sspr2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    stride_x: rocblas_stride,
    y: *const f32,
    incy: i64,
    stride_y: rocblas_stride,
    AP: *mut f32,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sspr2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sspr_64`].
pub unsafe fn rocblas_sspr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    AP: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sspr_64(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_sspr_batched`].
pub unsafe fn rocblas_sspr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *const f32,
    incx: rocblas_int,
    AP: *const *mut f32,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sspr_batched(handle, uplo, n, alpha, x, incx, AP, batch_count) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sspr_batched_64`].
pub unsafe fn rocblas_sspr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const *const f32,
    incx: i64,
    AP: *const *mut f32,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sspr_batched_64(handle, uplo, n, alpha, x, incx, AP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_sspr_strided_batched`].
pub unsafe fn rocblas_sspr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    AP: *mut f32,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sspr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_sspr_strided_batched_64`].
pub unsafe fn rocblas_sspr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    stride_x: rocblas_stride,
    AP: *mut f32,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sspr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sswap`].
pub unsafe fn rocblas_sswap(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
    y: *mut f32,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sswap(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_sswap_64`].
pub unsafe fn rocblas_sswap_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f32,
    incx: i64,
    y: *mut f32,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sswap_64(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_sswap_batched`].
pub unsafe fn rocblas_sswap_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut f32,
    incx: rocblas_int,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sswap_batched(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_sswap_batched_64`].
pub unsafe fn rocblas_sswap_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut f32,
    incx: i64,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_sswap_batched_64(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_sswap_strided_batched`].
pub unsafe fn rocblas_sswap_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sswap_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_sswap_strided_batched_64`].
pub unsafe fn rocblas_sswap_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut f32,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_sswap_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssymm`].
pub unsafe fn rocblas_ssymm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    B: *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymm(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssymm_64`].
pub unsafe fn rocblas_ssymm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    B: *const f32,
    ldb: i64,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymm_64(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssymm_batched`].
pub unsafe fn rocblas_ssymm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    B: *const *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *const *mut f32,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymm_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssymm_batched_64`].
pub unsafe fn rocblas_ssymm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    B: *const *const f32,
    ldb: i64,
    beta: *const f32,
    C: *const *mut f32,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymm_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssymm_strided_batched`].
pub unsafe fn rocblas_ssymm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const f32,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymm_strided_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssymm_strided_batched_64`].
pub unsafe fn rocblas_ssymm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const f32,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymm_strided_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssymv`].
pub unsafe fn rocblas_ssymv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    x: *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssymv(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_ssymv_64`].
pub unsafe fn rocblas_ssymv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    x: *const f32,
    incx: i64,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssymv_64(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ssymv_batched`].
pub unsafe fn rocblas_ssymv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    x: *const *const f32,
    incx: rocblas_int,
    beta: *const f32,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymv_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssymv_batched_64`].
pub unsafe fn rocblas_ssymv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    x: *const *const f32,
    incx: i64,
    beta: *const f32,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssymv_strided_batched`].
pub unsafe fn rocblas_ssymv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssymv_strided_batched_64`].
pub unsafe fn rocblas_ssymv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    strideA: rocblas_stride,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssymv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyr`].
pub unsafe fn rocblas_ssyr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssyr(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_ssyr2`].
pub unsafe fn rocblas_ssyr2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    y: *const f32,
    incy: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssyr2(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_ssyr2_64`].
pub unsafe fn rocblas_ssyr2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    y: *const f32,
    incy: i64,
    A: *mut f32,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssyr2_64(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_ssyr2_batched`].
pub unsafe fn rocblas_ssyr2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *const f32,
    incx: rocblas_int,
    y: *const *const f32,
    incy: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyr2_batched_64`].
pub unsafe fn rocblas_ssyr2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const *const f32,
    incx: i64,
    y: *const *const f32,
    incy: i64,
    A: *const *mut f32,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyr2_strided_batched`].
pub unsafe fn rocblas_ssyr2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyr2_strided_batched_64`].
pub unsafe fn rocblas_ssyr2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    y: *const f32,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyr2k`].
pub unsafe fn rocblas_ssyr2k(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    B: *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2k(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyr2k_64`].
pub unsafe fn rocblas_ssyr2k_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    B: *const f32,
    ldb: i64,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2k_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyr2k_batched`].
pub unsafe fn rocblas_ssyr2k_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    B: *const *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *const *mut f32,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2k_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyr2k_batched_64`].
pub unsafe fn rocblas_ssyr2k_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    B: *const *const f32,
    ldb: i64,
    beta: *const f32,
    C: *const *mut f32,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2k_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyr2k_strided_batched`].
pub unsafe fn rocblas_ssyr2k_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const f32,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2k_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyr2k_strided_batched_64`].
pub unsafe fn rocblas_ssyr2k_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const f32,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr2k_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyr_64`].
pub unsafe fn rocblas_ssyr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    A: *mut f32,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssyr_64(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_ssyr_batched`].
pub unsafe fn rocblas_ssyr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const *const f32,
    incx: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssyr_batched(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyr_batched_64`].
pub unsafe fn rocblas_ssyr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const *const f32,
    incx: i64,
    A: *const *mut f32,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssyr_batched_64(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ssyr_strided_batched`].
pub unsafe fn rocblas_ssyr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f32,
    x: *const f32,
    incx: rocblas_int,
    stridex: rocblas_stride,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyr_strided_batched_64`].
pub unsafe fn rocblas_ssyr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f32,
    x: *const f32,
    incx: i64,
    stridex: rocblas_stride,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyrk`].
pub unsafe fn rocblas_ssyrk(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssyrk(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_ssyrk_64`].
pub unsafe fn rocblas_ssyrk_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ssyrk_64(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ssyrk_batched`].
pub unsafe fn rocblas_ssyrk_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    beta: *const f32,
    C: *const *mut f32,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrk_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyrk_batched_64`].
pub unsafe fn rocblas_ssyrk_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    beta: *const f32,
    C: *const *mut f32,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrk_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyrk_strided_batched`].
pub unsafe fn rocblas_ssyrk_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrk_strided_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyrk_strided_batched_64`].
pub unsafe fn rocblas_ssyrk_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrk_strided_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyrkx`].
pub unsafe fn rocblas_ssyrkx(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    B: *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrkx(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyrkx_64`].
pub unsafe fn rocblas_ssyrkx_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    B: *const f32,
    ldb: i64,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrkx_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyrkx_batched`].
pub unsafe fn rocblas_ssyrkx_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    B: *const *const f32,
    ldb: rocblas_int,
    beta: *const f32,
    C: *const *mut f32,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrkx_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyrkx_batched_64`].
pub unsafe fn rocblas_ssyrkx_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    B: *const *const f32,
    ldb: i64,
    beta: *const f32,
    C: *const *mut f32,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrkx_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ssyrkx_strided_batched`].
pub unsafe fn rocblas_ssyrkx_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const f32,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrkx_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ssyrkx_strided_batched_64`].
pub unsafe fn rocblas_ssyrkx_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const f32,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f32,
    C: *mut f32,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ssyrkx_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_start_device_memory_size_query`].
pub unsafe fn rocblas_start_device_memory_size_query(handle: rocblas_handle) -> RocblasResult<()> {
    unsafe { sys::rocblas_start_device_memory_size_query(handle) }.result()
}
/// Thin wrapper over [`sys::rocblas_status_to_string`].
pub unsafe fn rocblas_status_to_string(status: rocblas_status) -> *const ::std::os::raw::c_char {
    unsafe { sys::rocblas_status_to_string(status) }
}
/// Thin wrapper over [`sys::rocblas_stbmv`].
pub unsafe fn rocblas_stbmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stbmv(handle, uplo, trans, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_stbmv_64`].
pub unsafe fn rocblas_stbmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const f32,
    lda: i64,
    x: *mut f32,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stbmv_64(handle, uplo, trans, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_stbmv_batched`].
pub unsafe fn rocblas_stbmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const *const f32,
    lda: rocblas_int,
    x: *const *mut f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stbmv_batched(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_stbmv_batched_64`].
pub unsafe fn rocblas_stbmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const *const f32,
    lda: i64,
    x: *const *mut f32,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stbmv_batched_64(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_stbmv_strided_batched`].
pub unsafe fn rocblas_stbmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stbmv_strided_batched(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_stbmv_strided_batched_64`].
pub unsafe fn rocblas_stbmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stbmv_strided_batched_64(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_stbsv`].
pub unsafe fn rocblas_stbsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stbsv(handle, uplo, transA, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_stbsv_64`].
pub unsafe fn rocblas_stbsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const f32,
    lda: i64,
    x: *mut f32,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stbsv_64(handle, uplo, transA, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_stbsv_batched`].
pub unsafe fn rocblas_stbsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const *const f32,
    lda: rocblas_int,
    x: *const *mut f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stbsv_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_stbsv_batched_64`].
pub unsafe fn rocblas_stbsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const *const f32,
    lda: i64,
    x: *const *mut f32,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stbsv_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_stbsv_strided_batched`].
pub unsafe fn rocblas_stbsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stbsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_stbsv_strided_batched_64`].
pub unsafe fn rocblas_stbsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stbsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_stop_device_memory_size_query`].
pub unsafe fn rocblas_stop_device_memory_size_query(
    handle: rocblas_handle,
    size: *mut usize,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stop_device_memory_size_query(handle, size) }.result()
}
/// Thin wrapper over [`sys::rocblas_stpmv`].
pub unsafe fn rocblas_stpmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f32,
    x: *mut f32,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stpmv(handle, uplo, transA, diag, n, A, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_stpmv_64`].
pub unsafe fn rocblas_stpmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f32,
    x: *mut f32,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stpmv_64(handle, uplo, transA, diag, n, A, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_stpmv_batched`].
pub unsafe fn rocblas_stpmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const f32,
    x: *const *mut f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stpmv_batched(handle, uplo, transA, diag, n, A, x, incx, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_stpmv_batched_64`].
pub unsafe fn rocblas_stpmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const f32,
    x: *const *mut f32,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stpmv_batched_64(handle, uplo, transA, diag, n, A, x, incx, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_stpmv_strided_batched`].
pub unsafe fn rocblas_stpmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f32,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stpmv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_stpmv_strided_batched_64`].
pub unsafe fn rocblas_stpmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f32,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stpmv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_stpsv`].
pub unsafe fn rocblas_stpsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const f32,
    x: *mut f32,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stpsv(handle, uplo, transA, diag, n, AP, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_stpsv_64`].
pub unsafe fn rocblas_stpsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const f32,
    x: *mut f32,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stpsv_64(handle, uplo, transA, diag, n, AP, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_stpsv_batched`].
pub unsafe fn rocblas_stpsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const *const f32,
    x: *const *mut f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stpsv_batched(handle, uplo, transA, diag, n, AP, x, incx, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_stpsv_batched_64`].
pub unsafe fn rocblas_stpsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const *const f32,
    x: *const *mut f32,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stpsv_batched_64(handle, uplo, transA, diag, n, AP, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_stpsv_strided_batched`].
pub unsafe fn rocblas_stpsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const f32,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stpsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_stpsv_strided_batched_64`].
pub unsafe fn rocblas_stpsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const f32,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_stpsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_stpttr`].
pub unsafe fn rocblas_stpttr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    AP: *const f32,
    A: *mut f32,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_stpttr(handle, uplo, n, AP, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_strmm`].
pub unsafe fn rocblas_strmm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    B: *const f32,
    ldb: rocblas_int,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmm(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strmm_64`].
pub unsafe fn rocblas_strmm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    B: *const f32,
    ldb: i64,
    C: *mut f32,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmm_64(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strmm_batched`].
pub unsafe fn rocblas_strmm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    B: *const *const f32,
    ldb: rocblas_int,
    C: *const *mut f32,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmm_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_strmm_batched_64`].
pub unsafe fn rocblas_strmm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    B: *const *const f32,
    ldb: i64,
    C: *const *mut f32,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmm_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strmm_strided_batched`].
pub unsafe fn rocblas_strmm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const f32,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    C: *mut f32,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmm_strided_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_strmm_strided_batched_64`].
pub unsafe fn rocblas_strmm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const f32,
    ldb: i64,
    stride_B: rocblas_stride,
    C: *mut f32,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmm_strided_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strmv`].
pub unsafe fn rocblas_strmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_strmv(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_strmv_64`].
pub unsafe fn rocblas_strmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f32,
    lda: i64,
    x: *mut f32,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_strmv_64(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_strmv_batched`].
pub unsafe fn rocblas_strmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const f32,
    lda: rocblas_int,
    x: *const *mut f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmv_batched(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_strmv_batched_64`].
pub unsafe fn rocblas_strmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const f32,
    lda: i64,
    x: *const *mut f32,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmv_batched_64(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strmv_strided_batched`].
pub unsafe fn rocblas_strmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_strmv_strided_batched_64`].
pub unsafe fn rocblas_strmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strmv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strsm`].
pub unsafe fn rocblas_strsm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsm(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strsm_64`].
pub unsafe fn rocblas_strsm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    B: *mut f32,
    ldb: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsm_64(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strsm_batched`].
pub unsafe fn rocblas_strsm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsm_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strsm_batched_64`].
pub unsafe fn rocblas_strsm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const *const f32,
    lda: i64,
    B: *const *mut f32,
    ldb: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsm_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strsm_strided_batched`].
pub unsafe fn rocblas_strsm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const f32,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsm_strided_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_strsm_strided_batched_64`].
pub unsafe fn rocblas_strsm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const f32,
    lda: i64,
    stride_a: rocblas_stride,
    B: *mut f32,
    ldb: i64,
    stride_b: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsm_strided_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strsv`].
pub unsafe fn rocblas_strsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_strsv(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_strsv_64`].
pub unsafe fn rocblas_strsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f32,
    lda: i64,
    x: *mut f32,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_strsv_64(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_strsv_batched`].
pub unsafe fn rocblas_strsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const f32,
    lda: rocblas_int,
    x: *const *mut f32,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsv_batched(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_strsv_batched_64`].
pub unsafe fn rocblas_strsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const f32,
    lda: i64,
    x: *const *mut f32,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsv_batched_64(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strsv_strided_batched`].
pub unsafe fn rocblas_strsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_strsv_strided_batched_64`].
pub unsafe fn rocblas_strsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const f32,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut f32,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_strtri`].
pub unsafe fn rocblas_strtri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    invA: *mut f32,
    ldinvA: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_strtri(handle, uplo, diag, n, A, lda, invA, ldinvA) }.result()
}
/// Thin wrapper over [`sys::rocblas_strtri_batched`].
pub unsafe fn rocblas_strtri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const f32,
    lda: rocblas_int,
    invA: *const *mut f32,
    ldinvA: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_strtri_batched(handle, uplo, diag, n, A, lda, invA, ldinvA, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_strtri_strided_batched`].
pub unsafe fn rocblas_strtri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    invA: *mut f32,
    ldinvA: rocblas_int,
    stride_invA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_strtri_strided_batched(
            handle,
            uplo,
            diag,
            n,
            A,
            lda,
            stride_a,
            invA,
            ldinvA,
            stride_invA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_strttp`].
pub unsafe fn rocblas_strttp(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const f32,
    lda: rocblas_int,
    AP: *mut f32,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_strttp(handle, uplo, n, A, lda, AP) }.result()
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_syrk_ex`].
pub unsafe fn rocblas_syrk_ex(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    a_type: rocblas_datatype,
    lda: rocblas_int,
    beta: *const ::std::os::raw::c_void,
    C: *mut ::std::os::raw::c_void,
    c_type: rocblas_datatype,
    ldc: rocblas_int,
    execution_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_syrk_ex(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            a_type,
            lda,
            beta,
            C,
            c_type,
            ldc,
            execution_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_trsm_batched_ex`].
pub unsafe fn rocblas_trsm_batched_ex(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    lda: rocblas_int,
    B: *mut ::std::os::raw::c_void,
    ldb: rocblas_int,
    batch_count: rocblas_int,
    invA: *const ::std::os::raw::c_void,
    invA_size: rocblas_int,
    compute_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_trsm_batched_ex(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            batch_count,
            invA,
            invA_size,
            compute_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_trsm_ex`].
pub unsafe fn rocblas_trsm_ex(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    lda: rocblas_int,
    B: *mut ::std::os::raw::c_void,
    ldb: rocblas_int,
    invA: *const ::std::os::raw::c_void,
    invA_size: rocblas_int,
    compute_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_trsm_ex(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            invA,
            invA_size,
            compute_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_trsm_strided_batched_ex`].
pub unsafe fn rocblas_trsm_strided_batched_ex(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *mut ::std::os::raw::c_void,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    batch_count: rocblas_int,
    invA: *const ::std::os::raw::c_void,
    invA_size: rocblas_int,
    stride_invA: rocblas_stride,
    compute_type: rocblas_datatype,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_trsm_strided_batched_ex(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            batch_count,
            invA,
            invA_size,
            stride_invA,
            compute_type,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_tssgemv_batched`].
pub unsafe fn rocblas_tssgemv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const rocblas_bfloat16,
    lda: rocblas_int,
    x: *const *const rocblas_bfloat16,
    incx: rocblas_int,
    beta: *const f32,
    y: *const *mut f32,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_tssgemv_batched(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_tssgemv_batched_64`].
pub unsafe fn rocblas_tssgemv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const *const rocblas_bfloat16,
    lda: i64,
    x: *const *const rocblas_bfloat16,
    incx: i64,
    beta: *const f32,
    y: *const *mut f32,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_tssgemv_batched_64(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_tssgemv_strided_batched`].
pub unsafe fn rocblas_tssgemv_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const rocblas_bfloat16,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const rocblas_bfloat16,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_tssgemv_strided_batched(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_tssgemv_strided_batched_64`].
pub unsafe fn rocblas_tssgemv_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const rocblas_bfloat16,
    lda: i64,
    strideA: rocblas_stride,
    x: *const rocblas_bfloat16,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut f32,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_tssgemv_strided_batched_64(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_tstgemv_batched`].
pub unsafe fn rocblas_tstgemv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const *const rocblas_bfloat16,
    lda: rocblas_int,
    x: *const *const rocblas_bfloat16,
    incx: rocblas_int,
    beta: *const f32,
    y: *const *mut rocblas_bfloat16,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_tstgemv_batched(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_tstgemv_batched_64`].
pub unsafe fn rocblas_tstgemv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const *const rocblas_bfloat16,
    lda: i64,
    x: *const *const rocblas_bfloat16,
    incx: i64,
    beta: *const f32,
    y: *const *mut rocblas_bfloat16,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_tstgemv_batched_64(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_tstgemv_strided_batched`].
pub unsafe fn rocblas_tstgemv_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const f32,
    A: *const rocblas_bfloat16,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const rocblas_bfloat16,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut rocblas_bfloat16,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_tstgemv_strided_batched(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_tstgemv_strided_batched_64`].
pub unsafe fn rocblas_tstgemv_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const f32,
    A: *const rocblas_bfloat16,
    lda: i64,
    strideA: rocblas_stride,
    x: *const rocblas_bfloat16,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const f32,
    y: *mut rocblas_bfloat16,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_tstgemv_strided_batched_64(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zaxpy`].
pub unsafe fn rocblas_zaxpy(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zaxpy(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zaxpy_64`].
pub unsafe fn rocblas_zaxpy_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    y: *mut rocblas_double_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zaxpy_64(handle, n, alpha, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zaxpy_batched`].
pub unsafe fn rocblas_zaxpy_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zaxpy_batched(handle, n, alpha, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zaxpy_batched_64`].
pub unsafe fn rocblas_zaxpy_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: i64,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zaxpy_batched_64(handle, n, alpha, x, incx, y, incy, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zaxpy_strided_batched`].
pub unsafe fn rocblas_zaxpy_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zaxpy_strided_batched(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zaxpy_strided_batched_64`].
pub unsafe fn rocblas_zaxpy_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zaxpy_strided_batched_64(
            handle,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zcopy`].
pub unsafe fn rocblas_zcopy(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zcopy(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zcopy_64`].
pub unsafe fn rocblas_zcopy_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    y: *mut rocblas_double_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zcopy_64(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zcopy_batched`].
pub unsafe fn rocblas_zcopy_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zcopy_batched(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zcopy_batched_64`].
pub unsafe fn rocblas_zcopy_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zcopy_batched_64(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zcopy_strided_batched`].
pub unsafe fn rocblas_zcopy_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zcopy_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zcopy_strided_batched_64`].
pub unsafe fn rocblas_zcopy_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zcopy_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zdgmm`].
pub unsafe fn rocblas_zdgmm(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdgmm(handle, side, m, n, A, lda, x, incx, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdgmm_64`].
pub unsafe fn rocblas_zdgmm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdgmm_64(handle, side, m, n, A, lda, x, incx, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdgmm_batched`].
pub unsafe fn rocblas_zdgmm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdgmm_batched(handle, side, m, n, A, lda, x, incx, C, ldc, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zdgmm_batched_64`].
pub unsafe fn rocblas_zdgmm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdgmm_batched_64(handle, side, m, n, A, lda, x, incx, C, ldc, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zdgmm_strided_batched`].
pub unsafe fn rocblas_zdgmm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdgmm_strided_batched(
            handle,
            side,
            m,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zdgmm_strided_batched_64`].
pub unsafe fn rocblas_zdgmm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdgmm_strided_batched_64(
            handle,
            side,
            m,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zdotc`].
pub unsafe fn rocblas_zdotc(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdotc(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdotc_64`].
pub unsafe fn rocblas_zdotc_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    y: *const rocblas_double_complex,
    incy: i64,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdotc_64(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdotc_batched`].
pub unsafe fn rocblas_zdotc_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const *const rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdotc_batched(handle, n, x, incx, y, incy, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdotc_batched_64`].
pub unsafe fn rocblas_zdotc_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    y: *const *const rocblas_double_complex,
    incy: i64,
    batch_count: i64,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdotc_batched_64(handle, n, x, incx, y, incy, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zdotc_strided_batched`].
pub unsafe fn rocblas_zdotc_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdotc_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zdotc_strided_batched_64`].
pub unsafe fn rocblas_zdotc_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdotc_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zdotu`].
pub unsafe fn rocblas_zdotu(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdotu(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdotu_64`].
pub unsafe fn rocblas_zdotu_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    y: *const rocblas_double_complex,
    incy: i64,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdotu_64(handle, n, x, incx, y, incy, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdotu_batched`].
pub unsafe fn rocblas_zdotu_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const *const rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdotu_batched(handle, n, x, incx, y, incy, batch_count, result) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdotu_batched_64`].
pub unsafe fn rocblas_zdotu_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    y: *const *const rocblas_double_complex,
    incy: i64,
    batch_count: i64,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdotu_batched_64(handle, n, x, incx, y, incy, batch_count, result) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zdotu_strided_batched`].
pub unsafe fn rocblas_zdotu_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdotu_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zdotu_strided_batched_64`].
pub unsafe fn rocblas_zdotu_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
    result: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdotu_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
            result,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zdrot`].
pub unsafe fn rocblas_zdrot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    c: *const f64,
    s: *const f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdrot(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdrot_64`].
pub unsafe fn rocblas_zdrot_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
    y: *mut rocblas_double_complex,
    incy: i64,
    c: *const f64,
    s: *const f64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdrot_64(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdrot_batched`].
pub unsafe fn rocblas_zdrot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    c: *const f64,
    s: *const f64,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdrot_batched(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdrot_batched_64`].
pub unsafe fn rocblas_zdrot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    c: *const f64,
    s: *const f64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdrot_batched_64(handle, n, x, incx, y, incy, c, s, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zdrot_strided_batched`].
pub unsafe fn rocblas_zdrot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    c: *const f64,
    s: *const f64,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdrot_strided_batched(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zdrot_strided_batched_64`].
pub unsafe fn rocblas_zdrot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: i64,
    stride_y: rocblas_stride,
    c: *const f64,
    s: *const f64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdrot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zdscal`].
pub unsafe fn rocblas_zdscal(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f64,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdscal(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdscal_64`].
pub unsafe fn rocblas_zdscal_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f64,
    x: *mut rocblas_double_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdscal_64(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdscal_batched`].
pub unsafe fn rocblas_zdscal_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdscal_batched(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdscal_batched_64`].
pub unsafe fn rocblas_zdscal_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f64,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdscal_batched_64(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zdscal_strided_batched`].
pub unsafe fn rocblas_zdscal_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const f64,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zdscal_strided_batched(handle, n, alpha, x, incx, stride_x, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zdscal_strided_batched_64`].
pub unsafe fn rocblas_zdscal_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const f64,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zdscal_strided_batched_64(handle, n, alpha, x, incx, stride_x, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgbmv`].
pub unsafe fn rocblas_zgbmv(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgbmv(
            handle, trans, m, n, kl, ku, alpha, A, lda, x, incx, beta, y, incy,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgbmv_64`].
pub unsafe fn rocblas_zgbmv_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgbmv_64(
            handle, trans, m, n, kl, ku, alpha, A, lda, x, incx, beta, y, incy,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgbmv_batched`].
pub unsafe fn rocblas_zgbmv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgbmv_batched(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgbmv_batched_64`].
pub unsafe fn rocblas_zgbmv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgbmv_batched_64(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgbmv_strided_batched`].
pub unsafe fn rocblas_zgbmv_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    kl: rocblas_int,
    ku: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgbmv_strided_batched(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgbmv_strided_batched_64`].
pub unsafe fn rocblas_zgbmv_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    kl: i64,
    ku: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgbmv_strided_batched_64(
            handle,
            trans,
            m,
            n,
            kl,
            ku,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgeam`].
pub unsafe fn rocblas_zgeam(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    beta: *const rocblas_double_complex,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeam(
            handle, transA, transB, m, n, alpha, A, lda, beta, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgeam_64`].
pub unsafe fn rocblas_zgeam_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    beta: *const rocblas_double_complex,
    B: *const rocblas_double_complex,
    ldb: i64,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeam_64(
            handle, transA, transB, m, n, alpha, A, lda, beta, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgeam_batched`].
pub unsafe fn rocblas_zgeam_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    beta: *const rocblas_double_complex,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeam_batched(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            beta,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgeam_batched_64`].
pub unsafe fn rocblas_zgeam_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    beta: *const rocblas_double_complex,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeam_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            beta,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgeam_strided_batched`].
pub unsafe fn rocblas_zgeam_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const rocblas_double_complex,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeam_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgeam_strided_batched_64`].
pub unsafe fn rocblas_zgeam_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const rocblas_double_complex,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeam_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemm`].
pub unsafe fn rocblas_zgemm(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemm(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_zgemm_3m`].
pub unsafe fn rocblas_zgemm_3m(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemm_3m(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_zgemm_3m_64`].
pub unsafe fn rocblas_zgemm_3m_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemm_3m_64(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemm_64`].
pub unsafe fn rocblas_zgemm_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemm_64(
            handle, transA, transB, m, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemm_batched`].
pub unsafe fn rocblas_zgemm_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemm_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemm_batched_64`].
pub unsafe fn rocblas_zgemm_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemm_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemm_strided_batched`].
pub unsafe fn rocblas_zgemm_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemm_strided_batched(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemm_strided_batched_64`].
pub unsafe fn rocblas_zgemm_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    transB: rocblas_operation,
    m: i64,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemm_strided_batched_64(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemmt`].
pub unsafe fn rocblas_zgemmt(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemmt(
            handle, uplo, transA, transB, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgemmt_64`].
pub unsafe fn rocblas_zgemmt_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemmt_64(
            handle, uplo, transA, transB, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemmt_batched`].
pub unsafe fn rocblas_zgemmt_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemmt_batched(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgemmt_batched_64`].
pub unsafe fn rocblas_zgemmt_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemmt_batched_64(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemmt_strided_batched`].
pub unsafe fn rocblas_zgemmt_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_c: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemmt_strided_batched(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgemmt_strided_batched_64`].
pub unsafe fn rocblas_zgemmt_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    transB: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_a: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_b: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_c: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemmt_strided_batched_64(
            handle,
            uplo,
            transA,
            transB,
            n,
            k,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            beta,
            C,
            ldc,
            stride_c,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemv`].
pub unsafe fn rocblas_zgemv(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zgemv(handle, trans, m, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zgemv_64`].
pub unsafe fn rocblas_zgemv_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zgemv_64(handle, trans, m, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zgemv_batched`].
pub unsafe fn rocblas_zgemv_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemv_batched(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemv_batched_64`].
pub unsafe fn rocblas_zgemv_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemv_batched_64(
            handle,
            trans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemv_strided_batched`].
pub unsafe fn rocblas_zgemv_strided_batched(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemv_strided_batched(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgemv_strided_batched_64`].
pub unsafe fn rocblas_zgemv_strided_batched_64(
    handle: rocblas_handle,
    transA: rocblas_operation,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgemv_strided_batched_64(
            handle,
            transA,
            m,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgerc`].
pub unsafe fn rocblas_zgerc(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zgerc(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zgerc_64`].
pub unsafe fn rocblas_zgerc_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    y: *const rocblas_double_complex,
    incy: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zgerc_64(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zgerc_batched`].
pub unsafe fn rocblas_zgerc_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const *const rocblas_double_complex,
    incy: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgerc_batched(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgerc_batched_64`].
pub unsafe fn rocblas_zgerc_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: i64,
    y: *const *const rocblas_double_complex,
    incy: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgerc_batched_64(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgerc_strided_batched`].
pub unsafe fn rocblas_zgerc_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgerc_strided_batched(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgerc_strided_batched_64`].
pub unsafe fn rocblas_zgerc_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgerc_strided_batched_64(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgeru`].
pub unsafe fn rocblas_zgeru(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zgeru(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zgeru_64`].
pub unsafe fn rocblas_zgeru_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    y: *const rocblas_double_complex,
    incy: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zgeru_64(handle, m, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zgeru_batched`].
pub unsafe fn rocblas_zgeru_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const *const rocblas_double_complex,
    incy: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeru_batched(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgeru_batched_64`].
pub unsafe fn rocblas_zgeru_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: i64,
    y: *const *const rocblas_double_complex,
    incy: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeru_batched_64(handle, m, n, alpha, x, incx, y, incy, A, lda, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zgeru_strided_batched`].
pub unsafe fn rocblas_zgeru_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeru_strided_batched(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zgeru_strided_batched_64`].
pub unsafe fn rocblas_zgeru_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zgeru_strided_batched_64(
            handle,
            m,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhbmv`].
pub unsafe fn rocblas_zhbmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhbmv(handle, uplo, n, k, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zhbmv_64`].
pub unsafe fn rocblas_zhbmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhbmv_64(handle, uplo, n, k, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zhbmv_batched`].
pub unsafe fn rocblas_zhbmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhbmv_batched(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhbmv_batched_64`].
pub unsafe fn rocblas_zhbmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhbmv_batched_64(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhbmv_strided_batched`].
pub unsafe fn rocblas_zhbmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhbmv_strided_batched(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhbmv_strided_batched_64`].
pub unsafe fn rocblas_zhbmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhbmv_strided_batched_64(
            handle,
            uplo,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhemm`].
pub unsafe fn rocblas_zhemm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemm(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhemm_64`].
pub unsafe fn rocblas_zhemm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemm_64(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhemm_batched`].
pub unsafe fn rocblas_zhemm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemm_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhemm_batched_64`].
pub unsafe fn rocblas_zhemm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemm_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhemm_strided_batched`].
pub unsafe fn rocblas_zhemm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemm_strided_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhemm_strided_batched_64`].
pub unsafe fn rocblas_zhemm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemm_strided_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhemv`].
pub unsafe fn rocblas_zhemv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhemv(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zhemv_64`].
pub unsafe fn rocblas_zhemv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhemv_64(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zhemv_batched`].
pub unsafe fn rocblas_zhemv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemv_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhemv_batched_64`].
pub unsafe fn rocblas_zhemv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhemv_strided_batched`].
pub unsafe fn rocblas_zhemv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhemv_strided_batched_64`].
pub unsafe fn rocblas_zhemv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhemv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zher`].
pub unsafe fn rocblas_zher(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zher(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zher2`].
pub unsafe fn rocblas_zher2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zher2(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zher2_64`].
pub unsafe fn rocblas_zher2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    y: *const rocblas_double_complex,
    incy: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zher2_64(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zher2_batched`].
pub unsafe fn rocblas_zher2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const *const rocblas_double_complex,
    incy: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zher2_batched_64`].
pub unsafe fn rocblas_zher2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: i64,
    y: *const *const rocblas_double_complex,
    incy: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zher2_strided_batched`].
pub unsafe fn rocblas_zher2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            A,
            lda,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zher2_strided_batched_64`].
pub unsafe fn rocblas_zher2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: i64,
    stride_y: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            A,
            lda,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zher2k`].
pub unsafe fn rocblas_zher2k(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2k(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zher2k_64`].
pub unsafe fn rocblas_zher2k_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2k_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zher2k_batched`].
pub unsafe fn rocblas_zher2k_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const f64,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2k_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zher2k_batched_64`].
pub unsafe fn rocblas_zher2k_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    beta: *const f64,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2k_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zher2k_strided_batched`].
pub unsafe fn rocblas_zher2k_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2k_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zher2k_strided_batched_64`].
pub unsafe fn rocblas_zher2k_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher2k_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zher_64`].
pub unsafe fn rocblas_zher_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const rocblas_double_complex,
    incx: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zher_64(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zher_batched`].
pub unsafe fn rocblas_zher_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zher_batched(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zher_batched_64`].
pub unsafe fn rocblas_zher_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zher_batched_64(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zher_strided_batched`].
pub unsafe fn rocblas_zher_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            A,
            lda,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zher_strided_batched_64`].
pub unsafe fn rocblas_zher_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zher_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            A,
            lda,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zherk`].
pub unsafe fn rocblas_zherk(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zherk(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_zherk_64`].
pub unsafe fn rocblas_zherk_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const rocblas_double_complex,
    lda: i64,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zherk_64(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zherk_batched`].
pub unsafe fn rocblas_zherk_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    beta: *const f64,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherk_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zherk_batched_64`].
pub unsafe fn rocblas_zherk_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const *const rocblas_double_complex,
    lda: i64,
    beta: *const f64,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherk_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zherk_strided_batched`].
pub unsafe fn rocblas_zherk_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const f64,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherk_strided_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zherk_strided_batched_64`].
pub unsafe fn rocblas_zherk_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const f64,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherk_strided_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zherkx`].
pub unsafe fn rocblas_zherkx(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherkx(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zherkx_64`].
pub unsafe fn rocblas_zherkx_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherkx_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zherkx_batched`].
pub unsafe fn rocblas_zherkx_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const f64,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherkx_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zherkx_batched_64`].
pub unsafe fn rocblas_zherkx_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    beta: *const f64,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherkx_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zherkx_strided_batched`].
pub unsafe fn rocblas_zherkx_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherkx_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zherkx_strided_batched_64`].
pub unsafe fn rocblas_zherkx_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const f64,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zherkx_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhpmv`].
pub unsafe fn rocblas_zhpmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    AP: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhpmv(handle, uplo, n, alpha, AP, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zhpmv_64`].
pub unsafe fn rocblas_zhpmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    AP: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhpmv_64(handle, uplo, n, alpha, AP, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zhpmv_batched`].
pub unsafe fn rocblas_zhpmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    AP: *const *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhpmv_batched(
            handle,
            uplo,
            n,
            alpha,
            AP,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhpmv_batched_64`].
pub unsafe fn rocblas_zhpmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    AP: *const *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhpmv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            AP,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhpmv_strided_batched`].
pub unsafe fn rocblas_zhpmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    AP: *const rocblas_double_complex,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhpmv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhpmv_strided_batched_64`].
pub unsafe fn rocblas_zhpmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    AP: *const rocblas_double_complex,
    stride_A: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
    stride_y: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhpmv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            beta,
            y,
            incy,
            stride_y,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhpr`].
pub unsafe fn rocblas_zhpr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    AP: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhpr(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_zhpr2`].
pub unsafe fn rocblas_zhpr2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    AP: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhpr2(handle, uplo, n, alpha, x, incx, y, incy, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_zhpr2_64`].
pub unsafe fn rocblas_zhpr2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    y: *const rocblas_double_complex,
    incy: i64,
    AP: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhpr2_64(handle, uplo, n, alpha, x, incx, y, incy, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_zhpr2_batched`].
pub unsafe fn rocblas_zhpr2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const *const rocblas_double_complex,
    incy: rocblas_int,
    AP: *const *mut rocblas_double_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhpr2_batched(handle, uplo, n, alpha, x, incx, y, incy, AP, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhpr2_batched_64`].
pub unsafe fn rocblas_zhpr2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: i64,
    y: *const *const rocblas_double_complex,
    incy: i64,
    AP: *const *mut rocblas_double_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhpr2_batched_64(handle, uplo, n, alpha, x, incx, y, incy, AP, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhpr2_strided_batched`].
pub unsafe fn rocblas_zhpr2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    AP: *mut rocblas_double_complex,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhpr2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhpr2_strided_batched_64`].
pub unsafe fn rocblas_zhpr2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: i64,
    stride_y: rocblas_stride,
    AP: *mut rocblas_double_complex,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhpr2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zhpr_64`].
pub unsafe fn rocblas_zhpr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const rocblas_double_complex,
    incx: i64,
    AP: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhpr_64(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_zhpr_batched`].
pub unsafe fn rocblas_zhpr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    AP: *const *mut rocblas_double_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhpr_batched(handle, uplo, n, alpha, x, incx, AP, batch_count) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhpr_batched_64`].
pub unsafe fn rocblas_zhpr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    AP: *const *mut rocblas_double_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zhpr_batched_64(handle, uplo, n, alpha, x, incx, AP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zhpr_strided_batched`].
pub unsafe fn rocblas_zhpr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const f64,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    AP: *mut rocblas_double_complex,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhpr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zhpr_strided_batched_64`].
pub unsafe fn rocblas_zhpr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const f64,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    AP: *mut rocblas_double_complex,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zhpr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zrot`].
pub unsafe fn rocblas_zrot(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    c: *const f64,
    s: *const rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zrot(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_zrot_64`].
pub unsafe fn rocblas_zrot_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
    y: *mut rocblas_double_complex,
    incy: i64,
    c: *const f64,
    s: *const rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zrot_64(handle, n, x, incx, y, incy, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_zrot_batched`].
pub unsafe fn rocblas_zrot_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    c: *const f64,
    s: *const rocblas_double_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zrot_batched(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zrot_batched_64`].
pub unsafe fn rocblas_zrot_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    c: *const f64,
    s: *const rocblas_double_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zrot_batched_64(handle, n, x, incx, y, incy, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zrot_strided_batched`].
pub unsafe fn rocblas_zrot_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stride_y: rocblas_stride,
    c: *const f64,
    s: *const rocblas_double_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zrot_strided_batched(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zrot_strided_batched_64`].
pub unsafe fn rocblas_zrot_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: i64,
    stride_y: rocblas_stride,
    c: *const f64,
    s: *const rocblas_double_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zrot_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stride_x,
            y,
            incy,
            stride_y,
            c,
            s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zrotg`].
pub unsafe fn rocblas_zrotg(
    handle: rocblas_handle,
    a: *mut rocblas_double_complex,
    b: *mut rocblas_double_complex,
    c: *mut f64,
    s: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zrotg(handle, a, b, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_zrotg_64`].
pub unsafe fn rocblas_zrotg_64(
    handle: rocblas_handle,
    a: *mut rocblas_double_complex,
    b: *mut rocblas_double_complex,
    c: *mut f64,
    s: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zrotg_64(handle, a, b, c, s) }.result()
}
/// Thin wrapper over [`sys::rocblas_zrotg_batched`].
pub unsafe fn rocblas_zrotg_batched(
    handle: rocblas_handle,
    a: *const *mut rocblas_double_complex,
    b: *const *mut rocblas_double_complex,
    c: *const *mut f64,
    s: *const *mut rocblas_double_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zrotg_batched(handle, a, b, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zrotg_batched_64`].
pub unsafe fn rocblas_zrotg_batched_64(
    handle: rocblas_handle,
    a: *const *mut rocblas_double_complex,
    b: *const *mut rocblas_double_complex,
    c: *const *mut f64,
    s: *const *mut rocblas_double_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zrotg_batched_64(handle, a, b, c, s, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zrotg_strided_batched`].
pub unsafe fn rocblas_zrotg_strided_batched(
    handle: rocblas_handle,
    a: *mut rocblas_double_complex,
    stride_a: rocblas_stride,
    b: *mut rocblas_double_complex,
    stride_b: rocblas_stride,
    c: *mut f64,
    stride_c: rocblas_stride,
    s: *mut rocblas_double_complex,
    stride_s: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zrotg_strided_batched(
            handle,
            a,
            stride_a,
            b,
            stride_b,
            c,
            stride_c,
            s,
            stride_s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zrotg_strided_batched_64`].
pub unsafe fn rocblas_zrotg_strided_batched_64(
    handle: rocblas_handle,
    a: *mut rocblas_double_complex,
    stride_a: rocblas_stride,
    b: *mut rocblas_double_complex,
    stride_b: rocblas_stride,
    c: *mut f64,
    stride_c: rocblas_stride,
    s: *mut rocblas_double_complex,
    stride_s: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zrotg_strided_batched_64(
            handle,
            a,
            stride_a,
            b,
            stride_b,
            c,
            stride_c,
            s,
            stride_s,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zscal`].
pub unsafe fn rocblas_zscal(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zscal(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_zscal_64`].
pub unsafe fn rocblas_zscal_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zscal_64(handle, n, alpha, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_zscal_batched`].
pub unsafe fn rocblas_zscal_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zscal_batched(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zscal_batched_64`].
pub unsafe fn rocblas_zscal_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zscal_batched_64(handle, n, alpha, x, incx, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zscal_strided_batched`].
pub unsafe fn rocblas_zscal_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zscal_strided_batched(handle, n, alpha, x, incx, stride_x, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zscal_strided_batched_64`].
pub unsafe fn rocblas_zscal_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zscal_strided_batched_64(handle, n, alpha, x, incx, stride_x, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zspr`].
pub unsafe fn rocblas_zspr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    AP: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zspr(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_zspr_64`].
pub unsafe fn rocblas_zspr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    AP: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zspr_64(handle, uplo, n, alpha, x, incx, AP) }.result()
}
/// Thin wrapper over [`sys::rocblas_zspr_batched`].
pub unsafe fn rocblas_zspr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    AP: *const *mut rocblas_double_complex,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zspr_batched(handle, uplo, n, alpha, x, incx, AP, batch_count) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zspr_batched_64`].
pub unsafe fn rocblas_zspr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: i64,
    AP: *const *mut rocblas_double_complex,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zspr_batched_64(handle, uplo, n, alpha, x, incx, AP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zspr_strided_batched`].
pub unsafe fn rocblas_zspr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    AP: *mut rocblas_double_complex,
    stride_A: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zspr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zspr_strided_batched_64`].
pub unsafe fn rocblas_zspr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    AP: *mut rocblas_double_complex,
    stride_A: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zspr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stride_x,
            AP,
            stride_A,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zswap`].
pub unsafe fn rocblas_zswap(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zswap(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zswap_64`].
pub unsafe fn rocblas_zswap_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
    y: *mut rocblas_double_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zswap_64(handle, n, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zswap_batched`].
pub unsafe fn rocblas_zswap_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zswap_batched(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zswap_batched_64`].
pub unsafe fn rocblas_zswap_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zswap_batched_64(handle, n, x, incx, y, incy, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocblas_zswap_strided_batched`].
pub unsafe fn rocblas_zswap_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zswap_strided_batched(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zswap_strided_batched_64`].
pub unsafe fn rocblas_zswap_strided_batched_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *mut rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zswap_strided_batched_64(
            handle,
            n,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsymm`].
pub unsafe fn rocblas_zsymm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymm(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsymm_64`].
pub unsafe fn rocblas_zsymm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymm_64(
            handle, side, uplo, m, n, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsymm_batched`].
pub unsafe fn rocblas_zsymm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymm_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsymm_batched_64`].
pub unsafe fn rocblas_zsymm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymm_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsymm_strided_batched`].
pub unsafe fn rocblas_zsymm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymm_strided_batched(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsymm_strided_batched_64`].
pub unsafe fn rocblas_zsymm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymm_strided_batched_64(
            handle,
            side,
            uplo,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsymv`].
pub unsafe fn rocblas_zsymv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsymv(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocblas_zsymv_64`].
pub unsafe fn rocblas_zsymv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsymv_64(handle, uplo, n, alpha, A, lda, x, incx, beta, y, incy) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zsymv_batched`].
pub unsafe fn rocblas_zsymv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymv_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsymv_batched_64`].
pub unsafe fn rocblas_zsymv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *const rocblas_double_complex,
    incx: i64,
    beta: *const rocblas_double_complex,
    y: *const *mut rocblas_double_complex,
    incy: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymv_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            x,
            incx,
            beta,
            y,
            incy,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsymv_strided_batched`].
pub unsafe fn rocblas_zsymv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymv_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsymv_strided_batched_64`].
pub unsafe fn rocblas_zsymv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    beta: *const rocblas_double_complex,
    y: *mut rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsymv_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            A,
            lda,
            strideA,
            x,
            incx,
            stridex,
            beta,
            y,
            incy,
            stridey,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyr`].
pub unsafe fn rocblas_zsyr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsyr(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zsyr2`].
pub unsafe fn rocblas_zsyr2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsyr2(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zsyr2_64`].
pub unsafe fn rocblas_zsyr2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    y: *const rocblas_double_complex,
    incy: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsyr2_64(handle, uplo, n, alpha, x, incx, y, incy, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zsyr2_batched`].
pub unsafe fn rocblas_zsyr2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    y: *const *const rocblas_double_complex,
    incy: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyr2_batched_64`].
pub unsafe fn rocblas_zsyr2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: i64,
    y: *const *const rocblas_double_complex,
    incy: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            y,
            incy,
            A,
            lda,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyr2_strided_batched`].
pub unsafe fn rocblas_zsyr2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: rocblas_int,
    stridey: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyr2_strided_batched_64`].
pub unsafe fn rocblas_zsyr2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    y: *const rocblas_double_complex,
    incy: i64,
    stridey: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            y,
            incy,
            stridey,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyr2k`].
pub unsafe fn rocblas_zsyr2k(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2k(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyr2k_64`].
pub unsafe fn rocblas_zsyr2k_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2k_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyr2k_batched`].
pub unsafe fn rocblas_zsyr2k_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2k_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyr2k_batched_64`].
pub unsafe fn rocblas_zsyr2k_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2k_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyr2k_strided_batched`].
pub unsafe fn rocblas_zsyr2k_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2k_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyr2k_strided_batched_64`].
pub unsafe fn rocblas_zsyr2k_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr2k_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyr_64`].
pub unsafe fn rocblas_zsyr_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsyr_64(handle, uplo, n, alpha, x, incx, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_zsyr_batched`].
pub unsafe fn rocblas_zsyr_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsyr_batched(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyr_batched_64`].
pub unsafe fn rocblas_zsyr_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const *const rocblas_double_complex,
    incx: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsyr_batched_64(handle, uplo, n, alpha, x, incx, A, lda, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zsyr_strided_batched`].
pub unsafe fn rocblas_zsyr_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: rocblas_int,
    stridex: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr_strided_batched(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyr_strided_batched_64`].
pub unsafe fn rocblas_zsyr_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    alpha: *const rocblas_double_complex,
    x: *const rocblas_double_complex,
    incx: i64,
    stridex: rocblas_stride,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyr_strided_batched_64(
            handle,
            uplo,
            n,
            alpha,
            x,
            incx,
            stridex,
            A,
            lda,
            strideA,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyrk`].
pub unsafe fn rocblas_zsyrk(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsyrk(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocblas_zsyrk_64`].
pub unsafe fn rocblas_zsyrk_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_zsyrk_64(handle, uplo, transA, n, k, alpha, A, lda, beta, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_zsyrk_batched`].
pub unsafe fn rocblas_zsyrk_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrk_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyrk_batched_64`].
pub unsafe fn rocblas_zsyrk_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrk_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyrk_strided_batched`].
pub unsafe fn rocblas_zsyrk_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrk_strided_batched(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyrk_strided_batched_64`].
pub unsafe fn rocblas_zsyrk_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrk_strided_batched_64(
            handle,
            uplo,
            transA,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyrkx`].
pub unsafe fn rocblas_zsyrkx(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrkx(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyrkx_64`].
pub unsafe fn rocblas_zsyrkx_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrkx_64(
            handle, uplo, trans, n, k, alpha, A, lda, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyrkx_batched`].
pub unsafe fn rocblas_zsyrkx_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrkx_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyrkx_batched_64`].
pub unsafe fn rocblas_zsyrkx_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    beta: *const rocblas_double_complex,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrkx_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            B,
            ldb,
            beta,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_zsyrkx_strided_batched`].
pub unsafe fn rocblas_zsyrkx_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: rocblas_int,
    k: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrkx_strided_batched(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_zsyrkx_strided_batched_64`].
pub unsafe fn rocblas_zsyrkx_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    n: i64,
    k: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    beta: *const rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_zsyrkx_strided_batched_64(
            handle,
            uplo,
            trans,
            n,
            k,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            beta,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztbmv`].
pub unsafe fn rocblas_ztbmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztbmv(handle, uplo, trans, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztbmv_64`].
pub unsafe fn rocblas_ztbmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztbmv_64(handle, uplo, trans, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztbmv_batched`].
pub unsafe fn rocblas_ztbmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztbmv_batched(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztbmv_batched_64`].
pub unsafe fn rocblas_ztbmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztbmv_batched_64(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztbmv_strided_batched`].
pub unsafe fn rocblas_ztbmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztbmv_strided_batched(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztbmv_strided_batched_64`].
pub unsafe fn rocblas_ztbmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztbmv_strided_batched_64(
            handle,
            uplo,
            trans,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztbsv`].
pub unsafe fn rocblas_ztbsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztbsv(handle, uplo, transA, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztbsv_64`].
pub unsafe fn rocblas_ztbsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztbsv_64(handle, uplo, transA, diag, n, k, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztbsv_batched`].
pub unsafe fn rocblas_ztbsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztbsv_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztbsv_batched_64`].
pub unsafe fn rocblas_ztbsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztbsv_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            x,
            incx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztbsv_strided_batched`].
pub unsafe fn rocblas_ztbsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    k: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztbsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztbsv_strided_batched_64`].
pub unsafe fn rocblas_ztbsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    k: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztbsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            k,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztpmv`].
pub unsafe fn rocblas_ztpmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztpmv(handle, uplo, transA, diag, n, A, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztpmv_64`].
pub unsafe fn rocblas_ztpmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztpmv_64(handle, uplo, transA, diag, n, A, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztpmv_batched`].
pub unsafe fn rocblas_ztpmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const rocblas_double_complex,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztpmv_batched(handle, uplo, transA, diag, n, A, x, incx, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztpmv_batched_64`].
pub unsafe fn rocblas_ztpmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const rocblas_double_complex,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztpmv_batched_64(handle, uplo, transA, diag, n, A, x, incx, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ztpmv_strided_batched`].
pub unsafe fn rocblas_ztpmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztpmv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztpmv_strided_batched_64`].
pub unsafe fn rocblas_ztpmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_double_complex,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztpmv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztpsv`].
pub unsafe fn rocblas_ztpsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztpsv(handle, uplo, transA, diag, n, AP, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztpsv_64`].
pub unsafe fn rocblas_ztpsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztpsv_64(handle, uplo, transA, diag, n, AP, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztpsv_batched`].
pub unsafe fn rocblas_ztpsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const *const rocblas_double_complex,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztpsv_batched(handle, uplo, transA, diag, n, AP, x, incx, batch_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztpsv_batched_64`].
pub unsafe fn rocblas_ztpsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const *const rocblas_double_complex,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztpsv_batched_64(handle, uplo, transA, diag, n, AP, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztpsv_strided_batched`].
pub unsafe fn rocblas_ztpsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    AP: *const rocblas_double_complex,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztpsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztpsv_strided_batched_64`].
pub unsafe fn rocblas_ztpsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    AP: *const rocblas_double_complex,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztpsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            AP,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_ztpttr`].
pub unsafe fn rocblas_ztpttr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    AP: *const rocblas_double_complex,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztpttr(handle, uplo, n, AP, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztrmm`].
pub unsafe fn rocblas_ztrmm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmm(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrmm_64`].
pub unsafe fn rocblas_ztrmm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *const rocblas_double_complex,
    ldb: i64,
    C: *mut rocblas_double_complex,
    ldc: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmm_64(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrmm_batched`].
pub unsafe fn rocblas_ztrmm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *const rocblas_double_complex,
    ldb: rocblas_int,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmm_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztrmm_batched_64`].
pub unsafe fn rocblas_ztrmm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *const rocblas_double_complex,
    ldb: i64,
    C: *const *mut rocblas_double_complex,
    ldc: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmm_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrmm_strided_batched`].
pub unsafe fn rocblas_ztrmm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: rocblas_int,
    stride_B: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    stride_C: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmm_strided_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztrmm_strided_batched_64`].
pub unsafe fn rocblas_ztrmm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    B: *const rocblas_double_complex,
    ldb: i64,
    stride_B: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: i64,
    stride_C: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmm_strided_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_A,
            B,
            ldb,
            stride_B,
            C,
            ldc,
            stride_C,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrmv`].
pub unsafe fn rocblas_ztrmv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztrmv(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztrmv_64`].
pub unsafe fn rocblas_ztrmv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztrmv_64(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztrmv_batched`].
pub unsafe fn rocblas_ztrmv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmv_batched(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztrmv_batched_64`].
pub unsafe fn rocblas_ztrmv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmv_batched_64(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrmv_strided_batched`].
pub unsafe fn rocblas_ztrmv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztrmv_strided_batched_64`].
pub unsafe fn rocblas_ztrmv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrmv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrsm`].
pub unsafe fn rocblas_ztrsm(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsm(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrsm_64`].
pub unsafe fn rocblas_ztrsm_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    B: *mut rocblas_double_complex,
    ldb: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsm_64(
            handle, side, uplo, transA, diag, m, n, alpha, A, lda, B, ldb,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrsm_batched`].
pub unsafe fn rocblas_ztrsm_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsm_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrsm_batched_64`].
pub unsafe fn rocblas_ztrsm_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const *const rocblas_double_complex,
    lda: i64,
    B: *const *mut rocblas_double_complex,
    ldb: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsm_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            B,
            ldb,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrsm_strided_batched`].
pub unsafe fn rocblas_ztrsm_strided_batched(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: rocblas_int,
    n: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    stride_b: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsm_strided_batched(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztrsm_strided_batched_64`].
pub unsafe fn rocblas_ztrsm_strided_batched_64(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    m: i64,
    n: i64,
    alpha: *const rocblas_double_complex,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_a: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: i64,
    stride_b: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsm_strided_batched_64(
            handle,
            side,
            uplo,
            transA,
            diag,
            m,
            n,
            alpha,
            A,
            lda,
            stride_a,
            B,
            ldb,
            stride_b,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrsv`].
pub unsafe fn rocblas_ztrsv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztrsv(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztrsv_64`].
pub unsafe fn rocblas_ztrsv_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztrsv_64(handle, uplo, transA, diag, n, A, lda, x, incx) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztrsv_batched`].
pub unsafe fn rocblas_ztrsv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    x: *const *mut rocblas_double_complex,
    incx: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsv_batched(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztrsv_batched_64`].
pub unsafe fn rocblas_ztrsv_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const *const rocblas_double_complex,
    lda: i64,
    x: *const *mut rocblas_double_complex,
    incx: i64,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsv_batched_64(handle, uplo, transA, diag, n, A, lda, x, incx, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrsv_strided_batched`].
pub unsafe fn rocblas_ztrsv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    stride_x: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsv_strided_batched(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocblas_ztrsv_strided_batched_64`].
pub unsafe fn rocblas_ztrsv_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    transA: rocblas_operation,
    diag: rocblas_diagonal,
    n: i64,
    A: *const rocblas_double_complex,
    lda: i64,
    stride_A: rocblas_stride,
    x: *mut rocblas_double_complex,
    incx: i64,
    stride_x: rocblas_stride,
    batch_count: i64,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrsv_strided_batched_64(
            handle,
            uplo,
            transA,
            diag,
            n,
            A,
            lda,
            stride_A,
            x,
            incx,
            stride_x,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocblas_ztrtri`].
pub unsafe fn rocblas_ztrtri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    invA: *mut rocblas_double_complex,
    ldinvA: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztrtri(handle, uplo, diag, n, A, lda, invA, ldinvA) }.result()
}
/// Thin wrapper over [`sys::rocblas_ztrtri_batched`].
pub unsafe fn rocblas_ztrtri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *const rocblas_double_complex,
    lda: rocblas_int,
    invA: *const *mut rocblas_double_complex,
    ldinvA: rocblas_int,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztrtri_batched(handle, uplo, diag, n, A, lda, invA, ldinvA, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocblas_ztrtri_strided_batched`].
pub unsafe fn rocblas_ztrtri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    stride_a: rocblas_stride,
    invA: *mut rocblas_double_complex,
    ldinvA: rocblas_int,
    stride_invA: rocblas_stride,
    batch_count: rocblas_int,
) -> RocblasResult<()> {
    unsafe {
        sys::rocblas_ztrtri_strided_batched(
            handle,
            uplo,
            diag,
            n,
            A,
            lda,
            stride_a,
            invA,
            ldinvA,
            stride_invA,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocblas_ztrttp`].
pub unsafe fn rocblas_ztrttp(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const rocblas_double_complex,
    lda: rocblas_int,
    AP: *mut rocblas_double_complex,
) -> RocblasResult<()> {
    unsafe { sys::rocblas_ztrttp(handle, uplo, n, A, lda, AP) }.result()
}
