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
pub type RocsolverResult<T> = core::result::Result<T, RocsolverError>;
/// A status code from the library.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RocsolverError(pub crate::rocblas::sys::rocblas_status);
impl RocsolverError {
    /// Treats the success variant as `Ok(())`.
    pub fn result(self) -> RocsolverResult<()> {
        if self.0 == crate::rocblas::sys::rocblas_status::rocblas_status_success {
            core::result::Result::Ok(())
        } else {
            core::result::Result::Err(self)
        }
    }
    /// The raw status code.
    #[must_use]
    pub fn code(&self) -> crate::rocblas::sys::rocblas_status {
        self.0
    }
    /// The status variant name, in words.
    #[must_use]
    pub fn description(&self) -> &'static str {
        match self.0 {
            crate::rocblas::sys::rocblas_status::rocblas_status_success => "rocblas status success",
            crate::rocblas::sys::rocblas_status::rocblas_status_invalid_handle => {
                "rocblas status invalid handle"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_not_implemented => {
                "rocblas status not implemented"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_invalid_pointer => {
                "rocblas status invalid pointer"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_invalid_size => {
                "rocblas status invalid size"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_memory_error => {
                "rocblas status memory error"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_internal_error => {
                "rocblas status internal error"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_perf_degraded => {
                "rocblas status perf degraded"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_size_query_mismatch => {
                "rocblas status size query mismatch"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_size_increased => {
                "rocblas status size increased"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_size_unchanged => {
                "rocblas status size unchanged"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_invalid_value => {
                "rocblas status invalid value"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_continue => {
                "rocblas status continue"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_check_numerics_fail => {
                "rocblas status check numerics fail"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_excluded_from_build => {
                "rocblas status excluded from build"
            }
            crate::rocblas::sys::rocblas_status::rocblas_status_arch_mismatch => {
                "rocblas status arch mismatch"
            }
            _ => "unknown status",
        }
    }
}
impl std::fmt::Debug for RocsolverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}({:?}: {})",
            stringify!(RocsolverError),
            self.0,
            self.description()
        )
    }
}
impl std::fmt::Display for RocsolverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.description())
    }
}
impl std::error::Error for RocsolverError {}
pub(crate) trait StatusExt {
    fn result(self) -> RocsolverResult<()>;
}
impl StatusExt for crate::rocblas::sys::rocblas_status {
    fn result(self) -> RocsolverResult<()> {
        RocsolverError(self).result()
    }
}
/// Thin wrapper over [`sys::rocsolver_cbdsqr`].
pub unsafe fn rocsolver_cbdsqr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nv: rocblas_int,
    nu: rocblas_int,
    nc: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cbdsqr(
            handle, uplo, n, nv, nu, nc, D, E, V, ldv, U, ldu, C, ldc, info,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ccholqr`].
pub unsafe fn rocsolver_ccholqr(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    W: *mut rocblas_float_complex,
    ldw: rocblas_int,
    sigma: *mut f32,
    nr: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ccholqr(handle, cholshift, cholnum, m, n, A, lda, W, ldw, sigma, nr) }
        .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ccholqr_64`].
pub unsafe fn rocsolver_ccholqr_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    W: *mut rocblas_float_complex,
    ldw: i64,
    sigma: *mut f32,
    nr: *mut i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ccholqr_64(handle, cholshift, cholnum, m, n, A, lda, W, ldw, sigma, nr)
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ccholqr_batched`].
pub unsafe fn rocsolver_ccholqr_batched(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    W: *mut rocblas_float_complex,
    ldw: rocblas_int,
    strideW: rocblas_stride,
    sigma: *mut f32,
    nr: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ccholqr_batched(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ccholqr_batched_64`].
pub unsafe fn rocsolver_ccholqr_batched_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    W: *mut rocblas_float_complex,
    ldw: i64,
    strideW: rocblas_stride,
    sigma: *mut f32,
    nr: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ccholqr_batched_64(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ccholqr_strided_batched`].
pub unsafe fn rocsolver_ccholqr_strided_batched(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    W: *mut rocblas_float_complex,
    ldw: rocblas_int,
    strideW: rocblas_stride,
    sigma: *mut f32,
    nr: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ccholqr_strided_batched(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            strideA,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ccholqr_strided_batched_64`].
pub unsafe fn rocsolver_ccholqr_strided_batched_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    W: *mut rocblas_float_complex,
    ldw: i64,
    strideW: rocblas_stride,
    sigma: *mut f32,
    nr: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ccholqr_strided_batched_64(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            strideA,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgebd2`].
pub unsafe fn rocsolver_cgebd2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut rocblas_float_complex,
    taup: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgebd2(handle, m, n, A, lda, D, E, tauq, taup) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgebd2_batched`].
pub unsafe fn rocsolver_cgebd2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tauq: *mut rocblas_float_complex,
    strideQ: rocblas_stride,
    taup: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgebd2_batched(
            handle,
            m,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgebd2_strided_batched`].
pub unsafe fn rocsolver_cgebd2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tauq: *mut rocblas_float_complex,
    strideQ: rocblas_stride,
    taup: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgebd2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeblttrf_npvt`].
pub unsafe fn rocsolver_cgeblttrf_npvt(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeblttrf_npvt(handle, nb, nblocks, A, lda, B, ldb, C, ldc, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeblttrf_npvt_batched`].
pub unsafe fn rocsolver_cgeblttrf_npvt_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeblttrf_npvt_batched(
            handle,
            nb,
            nblocks,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeblttrf_npvt_interleaved_batched`].
pub unsafe fn rocsolver_cgeblttrf_npvt_interleaved_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut rocblas_float_complex,
    inca: rocblas_int,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    incb: rocblas_int,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut rocblas_float_complex,
    incc: rocblas_int,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeblttrf_npvt_interleaved_batched(
            handle,
            nb,
            nblocks,
            A,
            inca,
            lda,
            strideA,
            B,
            incb,
            ldb,
            strideB,
            C,
            incc,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeblttrf_npvt_strided_batched`].
pub unsafe fn rocsolver_cgeblttrf_npvt_strided_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeblttrf_npvt_strided_batched(
            handle,
            nb,
            nblocks,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeblttrs_npvt`].
pub unsafe fn rocsolver_cgeblttrs_npvt(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    X: *mut rocblas_float_complex,
    ldx: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeblttrs_npvt(handle, nb, nblocks, nrhs, A, lda, B, ldb, C, ldc, X, ldx)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeblttrs_npvt_batched`].
pub unsafe fn rocsolver_cgeblttrs_npvt_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    X: *const *mut rocblas_float_complex,
    ldx: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeblttrs_npvt_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            X,
            ldx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeblttrs_npvt_interleaved_batched`].
pub unsafe fn rocsolver_cgeblttrs_npvt_interleaved_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    inca: rocblas_int,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    incb: rocblas_int,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut rocblas_float_complex,
    incc: rocblas_int,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    X: *mut rocblas_float_complex,
    incx: rocblas_int,
    ldx: rocblas_int,
    strideX: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeblttrs_npvt_interleaved_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            inca,
            lda,
            strideA,
            B,
            incb,
            ldb,
            strideB,
            C,
            incc,
            ldc,
            strideC,
            X,
            incx,
            ldx,
            strideX,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeblttrs_npvt_strided_batched`].
pub unsafe fn rocsolver_cgeblttrs_npvt_strided_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    X: *mut rocblas_float_complex,
    ldx: rocblas_int,
    strideX: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeblttrs_npvt_strided_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            C,
            ldc,
            strideC,
            X,
            ldx,
            strideX,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgebrd`].
pub unsafe fn rocsolver_cgebrd(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut rocblas_float_complex,
    taup: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgebrd(handle, m, n, A, lda, D, E, tauq, taup) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgebrd_batched`].
pub unsafe fn rocsolver_cgebrd_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tauq: *mut rocblas_float_complex,
    strideQ: rocblas_stride,
    taup: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgebrd_batched(
            handle,
            m,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgebrd_strided_batched`].
pub unsafe fn rocsolver_cgebrd_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tauq: *mut rocblas_float_complex,
    strideQ: rocblas_stride,
    taup: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgebrd_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_cgecon`].
pub unsafe fn rocsolver_cgecon(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    anorm: *const f32,
    rcond: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgecon(handle, norm_type, n, A, lda, anorm, rcond) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_cgecon_64`].
pub unsafe fn rocsolver_cgecon_64(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    anorm: *const f32,
    rcond: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgecon_64(handle, norm_type, n, A, lda, anorm, rcond) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_cgeev`].
pub unsafe fn rocsolver_cgeev(
    handle: rocblas_handle,
    jobvl: rocblas_evect,
    jobvr: rocblas_evect,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    w: *mut rocblas_float_complex,
    VL: *mut rocblas_float_complex,
    ldvl: rocblas_int,
    VR: *mut rocblas_float_complex,
    ldvr: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeev(handle, jobvl, jobvr, n, A, lda, w, VL, ldvl, VR, ldvr, info) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_cgehd2`].
pub unsafe fn rocsolver_cgehd2(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    tau: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgehd2(handle, n, ilo, ihi, A, lda, tau) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_cgehd2_batched`].
pub unsafe fn rocsolver_cgehd2_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    tau: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgehd2_batched(handle, n, ilo, ihi, A, lda, tau, strideP, batch_count) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_cgehd2_strided_batched`].
pub unsafe fn rocsolver_cgehd2_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    tau: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgehd2_strided_batched(
            handle,
            n,
            ilo,
            ihi,
            A,
            lda,
            strideA,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_cgehrd`].
pub unsafe fn rocsolver_cgehrd(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    tau: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgehrd(handle, n, ilo, ihi, A, lda, tau) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_cgehrd_batched`].
pub unsafe fn rocsolver_cgehrd_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    tau: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgehrd_batched(handle, n, ilo, ihi, A, lda, tau, strideP, batch_count) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_cgehrd_strided_batched`].
pub unsafe fn rocsolver_cgehrd_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    tau: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgehrd_strided_batched(
            handle,
            n,
            ilo,
            ihi,
            A,
            lda,
            strideA,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgelq2`].
pub unsafe fn rocsolver_cgelq2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgelq2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgelq2_batched`].
pub unsafe fn rocsolver_cgelq2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgelq2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgelq2_strided_batched`].
pub unsafe fn rocsolver_cgelq2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgelq2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgelqf`].
pub unsafe fn rocsolver_cgelqf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgelqf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgelqf_batched`].
pub unsafe fn rocsolver_cgelqf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgelqf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgelqf_strided_batched`].
pub unsafe fn rocsolver_cgelqf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgelqf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgels`].
pub unsafe fn rocsolver_cgels(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgels(handle, trans, m, n, nrhs, A, lda, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgels_batched`].
pub unsafe fn rocsolver_cgels_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgels_batched(handle, trans, m, n, nrhs, A, lda, B, ldb, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgels_strided_batched`].
pub unsafe fn rocsolver_cgels_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgels_strided_batched(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeql2`].
pub unsafe fn rocsolver_cgeql2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeql2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgeql2_batched`].
pub unsafe fn rocsolver_cgeql2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeql2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeql2_strided_batched`].
pub unsafe fn rocsolver_cgeql2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeql2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeqlf`].
pub unsafe fn rocsolver_cgeqlf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqlf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgeqlf_batched`].
pub unsafe fn rocsolver_cgeqlf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqlf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeqlf_strided_batched`].
pub unsafe fn rocsolver_cgeqlf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeqlf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeqr2`].
pub unsafe fn rocsolver_cgeqr2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqr2(handle, m, n, A, lda, ipiv) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cgeqr2_64`].
pub unsafe fn rocsolver_cgeqr2_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqr2_64(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgeqr2_batched`].
pub unsafe fn rocsolver_cgeqr2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqr2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_cgeqr2_batched_64`].
pub unsafe fn rocsolver_cgeqr2_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqr2_batched_64(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeqr2_strided_batched`].
pub unsafe fn rocsolver_cgeqr2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeqr2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
/// Thin wrapper over [`sys::rocsolver_cgeqr2_strided_batched_64`].
pub unsafe fn rocsolver_cgeqr2_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeqr2_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeqrf`].
pub unsafe fn rocsolver_cgeqrf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqrf(handle, m, n, A, lda, ipiv) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cgeqrf_64`].
pub unsafe fn rocsolver_cgeqrf_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqrf_64(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgeqrf_batched`].
pub unsafe fn rocsolver_cgeqrf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqrf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_cgeqrf_batched_64`].
pub unsafe fn rocsolver_cgeqrf_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgeqrf_batched_64(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgeqrf_strided_batched`].
pub unsafe fn rocsolver_cgeqrf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeqrf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
/// Thin wrapper over [`sys::rocsolver_cgeqrf_strided_batched_64`].
pub unsafe fn rocsolver_cgeqrf_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgeqrf_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgerq2`].
pub unsafe fn rocsolver_cgerq2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgerq2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgerq2_batched`].
pub unsafe fn rocsolver_cgerq2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgerq2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgerq2_strided_batched`].
pub unsafe fn rocsolver_cgerq2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgerq2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgerqf`].
pub unsafe fn rocsolver_cgerqf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgerqf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgerqf_batched`].
pub unsafe fn rocsolver_cgerqf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgerqf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgerqf_strided_batched`].
pub unsafe fn rocsolver_cgerqf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgerqf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_cgesdd`].
pub unsafe fn rocsolver_cgesdd(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    S: *mut f32,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesdd(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            info,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_cgesdd_batched`].
pub unsafe fn rocsolver_cgesdd_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesdd_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_cgesdd_strided_batched`].
pub unsafe fn rocsolver_cgesdd_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesdd_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesv`].
pub unsafe fn rocsolver_cgesv(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgesv(handle, n, nrhs, A, lda, ipiv, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgesv_batched`].
pub unsafe fn rocsolver_cgesv_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesv_batched(
            handle,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesv_strided_batched`].
pub unsafe fn rocsolver_cgesv_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesv_strided_batched(
            handle,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesvd`].
pub unsafe fn rocsolver_cgesvd(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    S: *mut f32,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    E: *mut f32,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesvd(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            E,
            fast_alg,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesvd_batched`].
pub unsafe fn rocsolver_cgesvd_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesvd_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            E,
            strideE,
            fast_alg,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesvd_strided_batched`].
pub unsafe fn rocsolver_cgesvd_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesvd_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            E,
            strideE,
            fast_alg,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesvdj`].
pub unsafe fn rocsolver_cgesvdj(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f32,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesvdj(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            U,
            ldu,
            V,
            ldv,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesvdj_batched`].
pub unsafe fn rocsolver_cgesvdj_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesvdj_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesvdj_strided_batched`].
pub unsafe fn rocsolver_cgesvdj_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesvdj_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesvdx`].
pub unsafe fn rocsolver_cgesvdx(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f32,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesvdx(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            U,
            ldu,
            V,
            ldv,
            ifail,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesvdx_batched`].
pub unsafe fn rocsolver_cgesvdx_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesvdx_batched(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgesvdx_strided_batched`].
pub unsafe fn rocsolver_cgesvdx_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut rocblas_float_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgesvdx_strided_batched(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetf2`].
pub unsafe fn rocsolver_cgetf2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetf2(handle, m, n, A, lda, ipiv, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cgetf2_64`].
pub unsafe fn rocsolver_cgetf2_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetf2_64(handle, m, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetf2_batched`].
pub unsafe fn rocsolver_cgetf2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetf2_batched(handle, m, n, A, lda, ipiv, strideP, info, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_cgetf2_batched_64`].
pub unsafe fn rocsolver_cgetf2_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetf2_batched_64(handle, m, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetf2_npvt`].
pub unsafe fn rocsolver_cgetf2_npvt(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetf2_npvt(handle, m, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cgetf2_npvt_64`].
pub unsafe fn rocsolver_cgetf2_npvt_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetf2_npvt_64(handle, m, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetf2_npvt_batched`].
pub unsafe fn rocsolver_cgetf2_npvt_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetf2_npvt_batched(handle, m, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cgetf2_npvt_batched_64`].
pub unsafe fn rocsolver_cgetf2_npvt_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetf2_npvt_batched_64(handle, m, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetf2_npvt_strided_batched`].
pub unsafe fn rocsolver_cgetf2_npvt_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetf2_npvt_strided_batched(handle, m, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_cgetf2_npvt_strided_batched_64`].
pub unsafe fn rocsolver_cgetf2_npvt_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetf2_npvt_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetf2_strided_batched`].
pub unsafe fn rocsolver_cgetf2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetf2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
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
/// Thin wrapper over [`sys::rocsolver_cgetf2_strided_batched_64`].
pub unsafe fn rocsolver_cgetf2_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetf2_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetrf`].
pub unsafe fn rocsolver_cgetrf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrf(handle, m, n, A, lda, ipiv, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cgetrf_64`].
pub unsafe fn rocsolver_cgetrf_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrf_64(handle, m, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetrf_batched`].
pub unsafe fn rocsolver_cgetrf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrf_batched(handle, m, n, A, lda, ipiv, strideP, info, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_cgetrf_batched_64`].
pub unsafe fn rocsolver_cgetrf_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrf_batched_64(handle, m, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetrf_npvt`].
pub unsafe fn rocsolver_cgetrf_npvt(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrf_npvt(handle, m, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cgetrf_npvt_64`].
pub unsafe fn rocsolver_cgetrf_npvt_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrf_npvt_64(handle, m, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetrf_npvt_batched`].
pub unsafe fn rocsolver_cgetrf_npvt_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrf_npvt_batched(handle, m, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cgetrf_npvt_batched_64`].
pub unsafe fn rocsolver_cgetrf_npvt_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrf_npvt_batched_64(handle, m, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetrf_npvt_strided_batched`].
pub unsafe fn rocsolver_cgetrf_npvt_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrf_npvt_strided_batched(handle, m, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_cgetrf_npvt_strided_batched_64`].
pub unsafe fn rocsolver_cgetrf_npvt_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrf_npvt_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetrf_strided_batched`].
pub unsafe fn rocsolver_cgetrf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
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
/// Thin wrapper over [`sys::rocsolver_cgetrf_strided_batched_64`].
pub unsafe fn rocsolver_cgetrf_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrf_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri`].
pub unsafe fn rocsolver_cgetri(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetri(handle, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_batched`].
pub unsafe fn rocsolver_cgetri_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetri_batched(handle, n, A, lda, ipiv, strideP, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_npvt`].
pub unsafe fn rocsolver_cgetri_npvt(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetri_npvt(handle, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_npvt_batched`].
pub unsafe fn rocsolver_cgetri_npvt_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetri_npvt_batched(handle, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_npvt_outofplace`].
pub unsafe fn rocsolver_cgetri_npvt_outofplace(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetri_npvt_outofplace(handle, n, A, lda, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_npvt_outofplace_batched`].
pub unsafe fn rocsolver_cgetri_npvt_outofplace_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetri_npvt_outofplace_batched(handle, n, A, lda, C, ldc, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_npvt_outofplace_strided_batched`].
pub unsafe fn rocsolver_cgetri_npvt_outofplace_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetri_npvt_outofplace_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_npvt_strided_batched`].
pub unsafe fn rocsolver_cgetri_npvt_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetri_npvt_strided_batched(handle, n, A, lda, strideA, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_outofplace`].
pub unsafe fn rocsolver_cgetri_outofplace(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetri_outofplace(handle, n, A, lda, ipiv, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_outofplace_batched`].
pub unsafe fn rocsolver_cgetri_outofplace_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    C: *const *mut rocblas_float_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetri_outofplace_batched(
            handle,
            n,
            A,
            lda,
            ipiv,
            strideP,
            C,
            ldc,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_outofplace_strided_batched`].
pub unsafe fn rocsolver_cgetri_outofplace_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetri_outofplace_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetri_strided_batched`].
pub unsafe fn rocsolver_cgetri_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetri_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetrs`].
pub unsafe fn rocsolver_cgetrs(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrs(handle, trans, n, nrhs, A, lda, ipiv, B, ldb) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cgetrs_64`].
pub unsafe fn rocsolver_cgetrs_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    ipiv: *const i64,
    B: *mut rocblas_float_complex,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrs_64(handle, trans, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cgetrs_batched`].
pub unsafe fn rocsolver_cgetrs_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrs_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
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
/// Thin wrapper over [`sys::rocsolver_cgetrs_batched_64`].
pub unsafe fn rocsolver_cgetrs_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    ipiv: *const i64,
    strideP: rocblas_stride,
    B: *const *mut rocblas_float_complex,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrs_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_cgetrs_npvt`].
pub unsafe fn rocsolver_cgetrs_npvt(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrs_npvt(handle, trans, n, nrhs, A, lda, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_cgetrs_npvt_64`].
pub unsafe fn rocsolver_cgetrs_npvt_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    B: *mut rocblas_float_complex,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cgetrs_npvt_64(handle, trans, n, nrhs, A, lda, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_cgetrs_npvt_batched`].
pub unsafe fn rocsolver_cgetrs_npvt_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrs_npvt_batched(handle, trans, n, nrhs, A, lda, B, ldb, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_cgetrs_npvt_batched_64`].
pub unsafe fn rocsolver_cgetrs_npvt_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    B: *const *mut rocblas_float_complex,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrs_npvt_batched_64(handle, trans, n, nrhs, A, lda, B, ldb, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_cgetrs_npvt_strided_batched`].
pub unsafe fn rocsolver_cgetrs_npvt_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrs_npvt_strided_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_cgetrs_npvt_strided_batched_64`].
pub unsafe fn rocsolver_cgetrs_npvt_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrs_npvt_strided_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cgetrs_strided_batched`].
pub unsafe fn rocsolver_cgetrs_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *const rocblas_int,
    strideP: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrs_strided_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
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
/// Thin wrapper over [`sys::rocsolver_cgetrs_strided_batched_64`].
pub unsafe fn rocsolver_cgetrs_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *const i64,
    strideP: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cgetrs_strided_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheev`].
pub unsafe fn rocsolver_cheev(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cheev(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_cheev_64`].
pub unsafe fn rocsolver_cheev_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    D: *mut f32,
    E: *mut f32,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cheev_64(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cheev_batched`].
pub unsafe fn rocsolver_cheev_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheev_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_cheev_batched_64`].
pub unsafe fn rocsolver_cheev_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheev_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheev_strided_batched`].
pub unsafe fn rocsolver_cheev_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheev_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_cheev_strided_batched_64`].
pub unsafe fn rocsolver_cheev_strided_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheev_strided_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevd`].
pub unsafe fn rocsolver_cheevd(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cheevd(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_cheevd_64`].
pub unsafe fn rocsolver_cheevd_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    D: *mut f32,
    E: *mut f32,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cheevd_64(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cheevd_batched`].
pub unsafe fn rocsolver_cheevd_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevd_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_cheevd_batched_64`].
pub unsafe fn rocsolver_cheevd_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevd_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevd_strided_batched`].
pub unsafe fn rocsolver_cheevd_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevd_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_cheevd_strided_batched_64`].
pub unsafe fn rocsolver_cheevd_strided_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevd_strided_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevdj`].
pub unsafe fn rocsolver_cheevdj(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cheevdj(handle, evect, uplo, n, A, lda, D, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cheevdj_batched`].
pub unsafe fn rocsolver_cheevdj_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevdj_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevdj_strided_batched`].
pub unsafe fn rocsolver_cheevdj_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevdj_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            info,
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
/// Thin wrapper over [`sys::rocsolver_cheevdx`].
pub unsafe fn rocsolver_cheevdx(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    Z: *mut rocblas_float_complex,
    ldz: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevdx(
            handle, evect, erange, uplo, n, A, lda, vl, vu, il, iu, nev, W, Z, ldz, info,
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
/// Thin wrapper over [`sys::rocsolver_cheevdx_batched`].
pub unsafe fn rocsolver_cheevdx_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *const *mut rocblas_float_complex,
    ldz: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevdx_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_cheevdx_strided_batched`].
pub unsafe fn rocsolver_cheevdx_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *mut rocblas_float_complex,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevdx_strided_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevj`].
pub unsafe fn rocsolver_cheevj(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevj(
            handle, esort, evect, uplo, n, A, lda, abstol, residual, max_sweeps, n_sweeps, W, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevj_batched`].
pub unsafe fn rocsolver_cheevj_batched(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevj_batched(
            handle,
            esort,
            evect,
            uplo,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevj_strided_batched`].
pub unsafe fn rocsolver_cheevj_strided_batched(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevj_strided_batched(
            handle,
            esort,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevx`].
pub unsafe fn rocsolver_cheevx(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    Z: *mut rocblas_float_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevx(
            handle, evect, erange, uplo, n, A, lda, vl, vu, il, iu, abstol, nev, W, Z, ldz, ifail,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevx_batched`].
pub unsafe fn rocsolver_cheevx_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *const *mut rocblas_float_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevx_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cheevx_strided_batched`].
pub unsafe fn rocsolver_cheevx_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *mut rocblas_float_complex,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cheevx_strided_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegs2`].
pub unsafe fn rocsolver_chegs2(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_chegs2(handle, itype, uplo, n, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_chegs2_batched`].
pub unsafe fn rocsolver_chegs2_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_chegs2_batched(handle, itype, uplo, n, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_chegs2_strided_batched`].
pub unsafe fn rocsolver_chegs2_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegs2_strided_batched(
            handle,
            itype,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegst`].
pub unsafe fn rocsolver_chegst(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_chegst(handle, itype, uplo, n, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_chegst_batched`].
pub unsafe fn rocsolver_chegst_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_chegst_batched(handle, itype, uplo, n, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_chegst_strided_batched`].
pub unsafe fn rocsolver_chegst_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegst_strided_batched(
            handle,
            itype,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegv`].
pub unsafe fn rocsolver_chegv(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_chegv(handle, itype, evect, uplo, n, A, lda, B, ldb, D, E, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_chegv_batched`].
pub unsafe fn rocsolver_chegv_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegv_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegv_strided_batched`].
pub unsafe fn rocsolver_chegv_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegv_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvd`].
pub unsafe fn rocsolver_chegvd(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_chegvd(handle, itype, evect, uplo, n, A, lda, B, ldb, D, E, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvd_batched`].
pub unsafe fn rocsolver_chegvd_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvd_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvd_strided_batched`].
pub unsafe fn rocsolver_chegvd_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvd_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvdj`].
pub unsafe fn rocsolver_chegvdj(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    D: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_chegvdj(handle, itype, evect, uplo, n, A, lda, B, ldb, D, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvdj_batched`].
pub unsafe fn rocsolver_chegvdj_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvdj_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvdj_strided_batched`].
pub unsafe fn rocsolver_chegvdj_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvdj_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            info,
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
/// Thin wrapper over [`sys::rocsolver_chegvdx`].
pub unsafe fn rocsolver_chegvdx(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    Z: *mut rocblas_float_complex,
    ldz: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvdx(
            handle, itype, evect, erange, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, Z, ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_chegvdx_batched`].
pub unsafe fn rocsolver_chegvdx_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *const *mut rocblas_float_complex,
    ldz: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvdx_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_chegvdx_strided_batched`].
pub unsafe fn rocsolver_chegvdx_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *mut rocblas_float_complex,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvdx_strided_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvj`].
pub unsafe fn rocsolver_chegvj(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvj(
            handle, itype, evect, uplo, n, A, lda, B, ldb, abstol, residual, max_sweeps, n_sweeps,
            W, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvj_batched`].
pub unsafe fn rocsolver_chegvj_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvj_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvj_strided_batched`].
pub unsafe fn rocsolver_chegvj_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvj_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvx`].
pub unsafe fn rocsolver_chegvx(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    Z: *mut rocblas_float_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvx(
            handle, itype, evect, erange, uplo, n, A, lda, B, ldb, vl, vu, il, iu, abstol, nev, W,
            Z, ldz, ifail, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvx_batched`].
pub unsafe fn rocsolver_chegvx_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *const *mut rocblas_float_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvx_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chegvx_strided_batched`].
pub unsafe fn rocsolver_chegvx_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *mut rocblas_float_complex,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chegvx_strided_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chetd2`].
pub unsafe fn rocsolver_chetd2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_chetd2(handle, uplo, n, A, lda, D, E, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_chetd2_batched`].
pub unsafe fn rocsolver_chetd2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tau: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chetd2_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chetd2_strided_batched`].
pub unsafe fn rocsolver_chetd2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tau: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chetd2_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chetrd`].
pub unsafe fn rocsolver_chetrd(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_chetrd(handle, uplo, n, A, lda, D, E, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_chetrd_batched`].
pub unsafe fn rocsolver_chetrd_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tau: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chetrd_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_chetrd_strided_batched`].
pub unsafe fn rocsolver_chetrd_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tau: *mut rocblas_float_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_chetrd_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_clabrd`].
pub unsafe fn rocsolver_clabrd(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut rocblas_float_complex,
    taup: *mut rocblas_float_complex,
    X: *mut rocblas_float_complex,
    ldx: rocblas_int,
    Y: *mut rocblas_float_complex,
    ldy: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clabrd(handle, m, n, k, A, lda, D, E, tauq, taup, X, ldx, Y, ldy) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_clacgv`].
pub unsafe fn rocsolver_clacgv(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clacgv(handle, n, x, incx) }.result()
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
/// Thin wrapper over [`sys::rocsolver_clacgv_64`].
pub unsafe fn rocsolver_clacgv_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clacgv_64(handle, n, x, incx) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_clange`].
pub unsafe fn rocsolver_clange(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    norm: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clange(handle, norm_type, m, n, A, lda, norm) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_clange_64`].
pub unsafe fn rocsolver_clange_64(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    m: i64,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    norm: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clange_64(handle, norm_type, m, n, A, lda, norm) }.result()
}
/// Thin wrapper over [`sys::rocsolver_clarf`].
pub unsafe fn rocsolver_clarf(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    alpha: *const rocblas_float_complex,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clarf(handle, side, m, n, x, incx, alpha, A, lda) }.result()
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
/// Thin wrapper over [`sys::rocsolver_clarf_64`].
pub unsafe fn rocsolver_clarf_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    x: *mut rocblas_float_complex,
    incx: i64,
    alpha: *const rocblas_float_complex,
    A: *mut rocblas_float_complex,
    lda: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clarf_64(handle, side, m, n, x, incx, alpha, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_clarfb`].
pub unsafe fn rocsolver_clarfb(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    direct: rocblas_direct,
    storev: rocblas_storev,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    T: *mut rocblas_float_complex,
    ldt: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_clarfb(
            handle, side, trans, direct, storev, m, n, k, V, ldv, T, ldt, A, lda,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_clarfg`].
pub unsafe fn rocsolver_clarfg(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *mut rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: rocblas_int,
    tau: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clarfg(handle, n, alpha, x, incx, tau) }.result()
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
/// Thin wrapper over [`sys::rocsolver_clarfg_64`].
pub unsafe fn rocsolver_clarfg_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *mut rocblas_float_complex,
    x: *mut rocblas_float_complex,
    incx: i64,
    tau: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clarfg_64(handle, n, alpha, x, incx, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_clarft`].
pub unsafe fn rocsolver_clarft(
    handle: rocblas_handle,
    direct: rocblas_direct,
    storev: rocblas_storev,
    n: rocblas_int,
    k: rocblas_int,
    V: *mut rocblas_float_complex,
    ldv: rocblas_int,
    tau: *mut rocblas_float_complex,
    T: *mut rocblas_float_complex,
    ldt: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clarft(handle, direct, storev, n, k, V, ldv, tau, T, ldt) }.result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_clarft_64`].
pub unsafe fn rocsolver_clarft_64(
    handle: rocblas_handle,
    direct: rocblas_direct,
    storev: rocblas_storev,
    n: i64,
    k: i64,
    V: *mut rocblas_float_complex,
    ldv: i64,
    tau: *mut rocblas_float_complex,
    T: *mut rocblas_float_complex,
    ldt: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clarft_64(handle, direct, storev, n, k, V, ldv, tau, T, ldt) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_clasr`].
pub unsafe fn rocsolver_clasr(
    handle: rocblas_handle,
    side: rocblas_side,
    pivot: rocblas_pivot,
    direct: rocblas_direct,
    m: rocblas_int,
    n: rocblas_int,
    C: *mut f32,
    S: *mut f32,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clasr(handle, side, pivot, direct, m, n, C, S, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_claswp`].
pub unsafe fn rocsolver_claswp(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    k1: rocblas_int,
    k2: rocblas_int,
    ipiv: *const rocblas_int,
    incp: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_claswp(handle, n, A, lda, k1, k2, ipiv, incp) }.result()
}
/// Thin wrapper over [`sys::rocsolver_clasyf`].
pub unsafe fn rocsolver_clasyf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nb: rocblas_int,
    kb: *mut rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clasyf(handle, uplo, n, nb, kb, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_clatrd`].
pub unsafe fn rocsolver_clatrd(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    E: *mut f32,
    tau: *mut rocblas_float_complex,
    W: *mut rocblas_float_complex,
    ldw: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clatrd(handle, uplo, n, k, A, lda, E, tau, W, ldw) }.result()
}
/// Thin wrapper over [`sys::rocsolver_clauum`].
pub unsafe fn rocsolver_clauum(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_clauum(handle, uplo, n, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cposv`].
pub unsafe fn rocsolver_cposv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cposv(handle, uplo, n, nrhs, A, lda, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cposv_batched`].
pub unsafe fn rocsolver_cposv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cposv_batched(handle, uplo, n, nrhs, A, lda, B, ldb, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cposv_strided_batched`].
pub unsafe fn rocsolver_cposv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cposv_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cpotf2`].
pub unsafe fn rocsolver_cpotf2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotf2(handle, uplo, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cpotf2_64`].
pub unsafe fn rocsolver_cpotf2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotf2_64(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cpotf2_batched`].
pub unsafe fn rocsolver_cpotf2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotf2_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cpotf2_batched_64`].
pub unsafe fn rocsolver_cpotf2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotf2_batched_64(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cpotf2_strided_batched`].
pub unsafe fn rocsolver_cpotf2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cpotf2_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_cpotf2_strided_batched_64`].
pub unsafe fn rocsolver_cpotf2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cpotf2_strided_batched_64(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cpotrf`].
pub unsafe fn rocsolver_cpotrf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotrf(handle, uplo, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cpotrf_64`].
pub unsafe fn rocsolver_cpotrf_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotrf_64(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cpotrf_batched`].
pub unsafe fn rocsolver_cpotrf_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotrf_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cpotrf_batched_64`].
pub unsafe fn rocsolver_cpotrf_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotrf_batched_64(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cpotrf_strided_batched`].
pub unsafe fn rocsolver_cpotrf_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cpotrf_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_cpotrf_strided_batched_64`].
pub unsafe fn rocsolver_cpotrf_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cpotrf_strided_batched_64(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cpotri`].
pub unsafe fn rocsolver_cpotri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotri(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cpotri_batched`].
pub unsafe fn rocsolver_cpotri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotri_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cpotri_strided_batched`].
pub unsafe fn rocsolver_cpotri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cpotri_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cpotrs`].
pub unsafe fn rocsolver_cpotrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotrs(handle, uplo, n, nrhs, A, lda, B, ldb) }.result()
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
/// Thin wrapper over [`sys::rocsolver_cpotrs_64`].
pub unsafe fn rocsolver_cpotrs_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    B: *mut rocblas_float_complex,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotrs_64(handle, uplo, n, nrhs, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cpotrs_batched`].
pub unsafe fn rocsolver_cpotrs_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotrs_batched(handle, uplo, n, nrhs, A, lda, B, ldb, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_cpotrs_batched_64`].
pub unsafe fn rocsolver_cpotrs_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    B: *const *mut rocblas_float_complex,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cpotrs_batched_64(handle, uplo, n, nrhs, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cpotrs_strided_batched`].
pub unsafe fn rocsolver_cpotrs_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cpotrs_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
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
/// Thin wrapper over [`sys::rocsolver_cpotrs_strided_batched_64`].
pub unsafe fn rocsolver_cpotrs_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_cpotrs_strided_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_create_handle`].
pub unsafe fn rocsolver_create_handle(handle: *mut rocsolver_handle) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_create_handle(handle) }.result()
}
/// Thin wrapper over [`sys::rocsolver_create_rfinfo`].
pub unsafe fn rocsolver_create_rfinfo(
    rfinfo: *mut rocsolver_rfinfo,
    handle: rocblas_handle,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_create_rfinfo(rfinfo, handle) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_csrperm_host`].
pub unsafe fn rocsolver_csrperm_host(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    base: rocblas_int,
    nnzA: rocblas_int,
    ptrA: *mut rocblas_int,
    indA: *mut rocblas_int,
    p: *const rocblas_int,
    q: *const rocblas_int,
    map: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_csrperm_host(handle, m, n, base, nnzA, ptrA, indA, p, q, map) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_csrsymamd_host`].
pub unsafe fn rocsolver_csrsymamd_host(
    handle: rocblas_handle,
    n: rocblas_int,
    base: rocblas_int,
    nnzA: rocblas_int,
    ptrA: *const rocblas_int,
    indA: *const rocblas_int,
    p: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_csrsymamd_host(handle, n, base, nnzA, ptrA, indA, p) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_csrsymrcm_host`].
pub unsafe fn rocsolver_csrsymrcm_host(
    handle: rocblas_handle,
    n: rocblas_int,
    base: rocblas_int,
    nnzA: rocblas_int,
    ptrA: *const rocblas_int,
    indA: *const rocblas_int,
    p: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_csrsymrcm_host(handle, n, base, nnzA, ptrA, indA, p) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cstedc`].
pub unsafe fn rocsolver_cstedc(
    handle: rocblas_handle,
    evect: rocblas_evect,
    n: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cstedc(handle, evect, n, D, E, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cstein`].
pub unsafe fn rocsolver_cstein(
    handle: rocblas_handle,
    n: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    iblock: *mut rocblas_int,
    isplit: *mut rocblas_int,
    Z: *mut rocblas_float_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cstein(handle, n, D, E, nev, W, iblock, isplit, Z, ldz, ifail, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_csteqr`].
pub unsafe fn rocsolver_csteqr(
    handle: rocblas_handle,
    evect: rocblas_evect,
    n: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_csteqr(handle, evect, n, D, E, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_csytf2`].
pub unsafe fn rocsolver_csytf2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_csytf2(handle, uplo, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_csytf2_batched`].
pub unsafe fn rocsolver_csytf2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_csytf2_batched(handle, uplo, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_csytf2_strided_batched`].
pub unsafe fn rocsolver_csytf2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_csytf2_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_csytrf`].
pub unsafe fn rocsolver_csytrf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_csytrf(handle, uplo, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_csytrf_batched`].
pub unsafe fn rocsolver_csytrf_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_csytrf_batched(handle, uplo, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_csytrf_strided_batched`].
pub unsafe fn rocsolver_csytrf_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_csytrf_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_csytrs`].
pub unsafe fn rocsolver_csytrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_csytrs(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_csytrs`].
pub unsafe fn rocsolver_csytrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_csytrs(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_csytrs_64`].
pub unsafe fn rocsolver_csytrs_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut i64,
    B: *mut rocblas_float_complex,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_csytrs_64(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_csytrs_batched`].
pub unsafe fn rocsolver_csytrs_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut rocblas_float_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_csytrs_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_csytrs_batched_64`].
pub unsafe fn rocsolver_csytrs_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *const *mut rocblas_float_complex,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    B: *const *mut rocblas_float_complex,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_csytrs_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_csytrs_strided_batched`].
pub unsafe fn rocsolver_csytrs_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_csytrs_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_csytrs_strided_batched_64`].
pub unsafe fn rocsolver_csytrs_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_float_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    B: *mut rocblas_float_complex,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_csytrs_strided_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ctrtri`].
pub unsafe fn rocsolver_ctrtri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ctrtri(handle, uplo, diag, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ctrtri_batched`].
pub unsafe fn rocsolver_ctrtri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *mut rocblas_float_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ctrtri_batched(handle, uplo, diag, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_ctrtri_strided_batched`].
pub unsafe fn rocsolver_ctrtri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ctrtri_strided_batched(
            handle,
            uplo,
            diag,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_cung2l`].
pub unsafe fn rocsolver_cung2l(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cung2l(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cung2r`].
pub unsafe fn rocsolver_cung2r(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cung2r(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cungbr`].
pub unsafe fn rocsolver_cungbr(
    handle: rocblas_handle,
    storev: rocblas_storev,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cungbr(handle, storev, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cungl2`].
pub unsafe fn rocsolver_cungl2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cungl2(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cunglq`].
pub unsafe fn rocsolver_cunglq(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cunglq(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cungql`].
pub unsafe fn rocsolver_cungql(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cungql(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cungqr`].
pub unsafe fn rocsolver_cungqr(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cungqr(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cungtr`].
pub unsafe fn rocsolver_cungtr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cungtr(handle, uplo, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cunm2l`].
pub unsafe fn rocsolver_cunm2l(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cunm2l(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cunm2r`].
pub unsafe fn rocsolver_cunm2r(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cunm2r(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cunmbr`].
pub unsafe fn rocsolver_cunmbr(
    handle: rocblas_handle,
    storev: rocblas_storev,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cunmbr(handle, storev, side, trans, m, n, k, A, lda, ipiv, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_cunml2`].
pub unsafe fn rocsolver_cunml2(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cunml2(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cunmlq`].
pub unsafe fn rocsolver_cunmlq(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cunmlq(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cunmql`].
pub unsafe fn rocsolver_cunmql(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cunmql(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cunmqr`].
pub unsafe fn rocsolver_cunmqr(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cunmqr(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_cunmtr`].
pub unsafe fn rocsolver_cunmtr(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_float_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_float_complex,
    C: *mut rocblas_float_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_cunmtr(handle, side, uplo, trans, m, n, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dbdsqr`].
pub unsafe fn rocsolver_dbdsqr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nv: rocblas_int,
    nu: rocblas_int,
    nc: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    V: *mut f64,
    ldv: rocblas_int,
    U: *mut f64,
    ldu: rocblas_int,
    C: *mut f64,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dbdsqr(
            handle, uplo, n, nv, nu, nc, D, E, V, ldv, U, ldu, C, ldc, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dbdsvdx`].
pub unsafe fn rocsolver_dbdsvdx(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    svect: rocblas_svect,
    srange: rocblas_srange,
    n: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f64,
    Z: *mut f64,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dbdsvdx(
            handle, uplo, svect, srange, n, D, E, vl, vu, il, iu, nsv, S, Z, ldz, ifail, info,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dcholqr`].
pub unsafe fn rocsolver_dcholqr(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    W: *mut f64,
    ldw: rocblas_int,
    sigma: *mut f64,
    nr: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dcholqr(handle, cholshift, cholnum, m, n, A, lda, W, ldw, sigma, nr) }
        .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dcholqr_64`].
pub unsafe fn rocsolver_dcholqr_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    W: *mut f64,
    ldw: i64,
    sigma: *mut f64,
    nr: *mut i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcholqr_64(handle, cholshift, cholnum, m, n, A, lda, W, ldw, sigma, nr)
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dcholqr_batched`].
pub unsafe fn rocsolver_dcholqr_batched(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    W: *mut f64,
    ldw: rocblas_int,
    strideW: rocblas_stride,
    sigma: *mut f64,
    nr: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcholqr_batched(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dcholqr_batched_64`].
pub unsafe fn rocsolver_dcholqr_batched_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    W: *mut f64,
    ldw: i64,
    strideW: rocblas_stride,
    sigma: *mut f64,
    nr: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcholqr_batched_64(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dcholqr_strided_batched`].
pub unsafe fn rocsolver_dcholqr_strided_batched(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    W: *mut f64,
    ldw: rocblas_int,
    strideW: rocblas_stride,
    sigma: *mut f64,
    nr: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcholqr_strided_batched(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            strideA,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dcholqr_strided_batched_64`].
pub unsafe fn rocsolver_dcholqr_strided_batched_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    W: *mut f64,
    ldw: i64,
    strideW: rocblas_stride,
    sigma: *mut f64,
    nr: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcholqr_strided_batched_64(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            strideA,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dcsrrf_analysis`].
pub unsafe fn rocsolver_dcsrrf_analysis(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    nnzM: rocblas_int,
    ptrM: *mut rocblas_int,
    indM: *mut rocblas_int,
    valM: *mut f64,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f64,
    pivP: *mut rocblas_int,
    pivQ: *mut rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    rfinfo: rocsolver_rfinfo,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcsrrf_analysis(
            handle, n, nrhs, nnzM, ptrM, indM, valM, nnzT, ptrT, indT, valT, pivP, pivQ, B, ldb,
            rfinfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dcsrrf_refactchol`].
pub unsafe fn rocsolver_dcsrrf_refactchol(
    handle: rocblas_handle,
    n: rocblas_int,
    nnzA: rocblas_int,
    ptrA: *mut rocblas_int,
    indA: *mut rocblas_int,
    valA: *mut f64,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f64,
    pivQ: *mut rocblas_int,
    rfinfo: rocsolver_rfinfo,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcsrrf_refactchol(
            handle, n, nnzA, ptrA, indA, valA, nnzT, ptrT, indT, valT, pivQ, rfinfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dcsrrf_refactlu`].
pub unsafe fn rocsolver_dcsrrf_refactlu(
    handle: rocblas_handle,
    n: rocblas_int,
    nnzA: rocblas_int,
    ptrA: *mut rocblas_int,
    indA: *mut rocblas_int,
    valA: *mut f64,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f64,
    pivP: *mut rocblas_int,
    pivQ: *mut rocblas_int,
    rfinfo: rocsolver_rfinfo,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcsrrf_refactlu(
            handle, n, nnzA, ptrA, indA, valA, nnzT, ptrT, indT, valT, pivP, pivQ, rfinfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dcsrrf_solve`].
pub unsafe fn rocsolver_dcsrrf_solve(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f64,
    pivP: *mut rocblas_int,
    pivQ: *mut rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    rfinfo: rocsolver_rfinfo,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcsrrf_solve(
            handle, n, nrhs, nnzT, ptrT, indT, valT, pivP, pivQ, B, ldb, rfinfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dcsrrf_splitlu`].
pub unsafe fn rocsolver_dcsrrf_splitlu(
    handle: rocblas_handle,
    n: rocblas_int,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f64,
    ptrL: *mut rocblas_int,
    indL: *mut rocblas_int,
    valL: *mut f64,
    ptrU: *mut rocblas_int,
    indU: *mut rocblas_int,
    valU: *mut f64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcsrrf_splitlu(
            handle, n, nnzT, ptrT, indT, valT, ptrL, indL, valL, ptrU, indU, valU,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dcsrrf_sumlu`].
pub unsafe fn rocsolver_dcsrrf_sumlu(
    handle: rocblas_handle,
    n: rocblas_int,
    nnzL: rocblas_int,
    ptrL: *mut rocblas_int,
    indL: *mut rocblas_int,
    valL: *mut f64,
    nnzU: rocblas_int,
    ptrU: *mut rocblas_int,
    indU: *mut rocblas_int,
    valU: *mut f64,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dcsrrf_sumlu(
            handle, n, nnzL, ptrL, indL, valL, nnzU, ptrU, indU, valU, ptrT, indT, valT,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_destroy_handle`].
pub unsafe fn rocsolver_destroy_handle(handle: rocsolver_handle) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_destroy_handle(handle) }.result()
}
/// Thin wrapper over [`sys::rocsolver_destroy_rfinfo`].
pub unsafe fn rocsolver_destroy_rfinfo(rfinfo: rocsolver_rfinfo) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_destroy_rfinfo(rfinfo) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgebd2`].
pub unsafe fn rocsolver_dgebd2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut f64,
    taup: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgebd2(handle, m, n, A, lda, D, E, tauq, taup) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgebd2_batched`].
pub unsafe fn rocsolver_dgebd2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tauq: *mut f64,
    strideQ: rocblas_stride,
    taup: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgebd2_batched(
            handle,
            m,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgebd2_strided_batched`].
pub unsafe fn rocsolver_dgebd2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tauq: *mut f64,
    strideQ: rocblas_stride,
    taup: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgebd2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeblttrf_npvt`].
pub unsafe fn rocsolver_dgeblttrf_npvt(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    C: *mut f64,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeblttrf_npvt(handle, nb, nblocks, A, lda, B, ldb, C, ldc, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeblttrf_npvt_batched`].
pub unsafe fn rocsolver_dgeblttrf_npvt_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    C: *const *mut f64,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeblttrf_npvt_batched(
            handle,
            nb,
            nblocks,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeblttrf_npvt_interleaved_batched`].
pub unsafe fn rocsolver_dgeblttrf_npvt_interleaved_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut f64,
    inca: rocblas_int,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    incb: rocblas_int,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut f64,
    incc: rocblas_int,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeblttrf_npvt_interleaved_batched(
            handle,
            nb,
            nblocks,
            A,
            inca,
            lda,
            strideA,
            B,
            incb,
            ldb,
            strideB,
            C,
            incc,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeblttrf_npvt_strided_batched`].
pub unsafe fn rocsolver_dgeblttrf_npvt_strided_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut f64,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeblttrf_npvt_strided_batched(
            handle,
            nb,
            nblocks,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeblttrs_npvt`].
pub unsafe fn rocsolver_dgeblttrs_npvt(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    C: *mut f64,
    ldc: rocblas_int,
    X: *mut f64,
    ldx: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeblttrs_npvt(handle, nb, nblocks, nrhs, A, lda, B, ldb, C, ldc, X, ldx)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeblttrs_npvt_batched`].
pub unsafe fn rocsolver_dgeblttrs_npvt_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    C: *const *mut f64,
    ldc: rocblas_int,
    X: *const *mut f64,
    ldx: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeblttrs_npvt_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            X,
            ldx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeblttrs_npvt_interleaved_batched`].
pub unsafe fn rocsolver_dgeblttrs_npvt_interleaved_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    inca: rocblas_int,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    incb: rocblas_int,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut f64,
    incc: rocblas_int,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    X: *mut f64,
    incx: rocblas_int,
    ldx: rocblas_int,
    strideX: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeblttrs_npvt_interleaved_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            inca,
            lda,
            strideA,
            B,
            incb,
            ldb,
            strideB,
            C,
            incc,
            ldc,
            strideC,
            X,
            incx,
            ldx,
            strideX,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeblttrs_npvt_strided_batched`].
pub unsafe fn rocsolver_dgeblttrs_npvt_strided_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut f64,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    X: *mut f64,
    ldx: rocblas_int,
    strideX: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeblttrs_npvt_strided_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            C,
            ldc,
            strideC,
            X,
            ldx,
            strideX,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgebrd`].
pub unsafe fn rocsolver_dgebrd(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut f64,
    taup: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgebrd(handle, m, n, A, lda, D, E, tauq, taup) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgebrd_batched`].
pub unsafe fn rocsolver_dgebrd_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tauq: *mut f64,
    strideQ: rocblas_stride,
    taup: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgebrd_batched(
            handle,
            m,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgebrd_strided_batched`].
pub unsafe fn rocsolver_dgebrd_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tauq: *mut f64,
    strideQ: rocblas_stride,
    taup: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgebrd_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_dgecon`].
pub unsafe fn rocsolver_dgecon(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    anorm: *const f64,
    rcond: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgecon(handle, norm_type, n, A, lda, anorm, rcond) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_dgecon_64`].
pub unsafe fn rocsolver_dgecon_64(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    n: i64,
    A: *mut f64,
    lda: i64,
    anorm: *const f64,
    rcond: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgecon_64(handle, norm_type, n, A, lda, anorm, rcond) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_dgeev`].
pub unsafe fn rocsolver_dgeev(
    handle: rocblas_handle,
    jobvl: rocblas_evect,
    jobvr: rocblas_evect,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    wr: *mut f64,
    wi: *mut f64,
    VL: *mut f64,
    ldvl: rocblas_int,
    VR: *mut f64,
    ldvr: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeev(
            handle, jobvl, jobvr, n, A, lda, wr, wi, VL, ldvl, VR, ldvr, info,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_dgehd2`].
pub unsafe fn rocsolver_dgehd2(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    tau: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgehd2(handle, n, ilo, ihi, A, lda, tau) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_dgehd2_batched`].
pub unsafe fn rocsolver_dgehd2_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    tau: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgehd2_batched(handle, n, ilo, ihi, A, lda, tau, strideP, batch_count) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_dgehd2_strided_batched`].
pub unsafe fn rocsolver_dgehd2_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    tau: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgehd2_strided_batched(
            handle,
            n,
            ilo,
            ihi,
            A,
            lda,
            strideA,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_dgehrd`].
pub unsafe fn rocsolver_dgehrd(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    tau: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgehrd(handle, n, ilo, ihi, A, lda, tau) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_dgehrd_batched`].
pub unsafe fn rocsolver_dgehrd_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    tau: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgehrd_batched(handle, n, ilo, ihi, A, lda, tau, strideP, batch_count) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_dgehrd_strided_batched`].
pub unsafe fn rocsolver_dgehrd_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    tau: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgehrd_strided_batched(
            handle,
            n,
            ilo,
            ihi,
            A,
            lda,
            strideA,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgelq2`].
pub unsafe fn rocsolver_dgelq2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgelq2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgelq2_batched`].
pub unsafe fn rocsolver_dgelq2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgelq2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgelq2_strided_batched`].
pub unsafe fn rocsolver_dgelq2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgelq2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgelqf`].
pub unsafe fn rocsolver_dgelqf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgelqf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgelqf_batched`].
pub unsafe fn rocsolver_dgelqf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgelqf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgelqf_strided_batched`].
pub unsafe fn rocsolver_dgelqf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgelqf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgels`].
pub unsafe fn rocsolver_dgels(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgels(handle, trans, m, n, nrhs, A, lda, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgels_batched`].
pub unsafe fn rocsolver_dgels_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgels_batched(handle, trans, m, n, nrhs, A, lda, B, ldb, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgels_strided_batched`].
pub unsafe fn rocsolver_dgels_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgels_strided_batched(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeql2`].
pub unsafe fn rocsolver_dgeql2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeql2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgeql2_batched`].
pub unsafe fn rocsolver_dgeql2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeql2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeql2_strided_batched`].
pub unsafe fn rocsolver_dgeql2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeql2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeqlf`].
pub unsafe fn rocsolver_dgeqlf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqlf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgeqlf_batched`].
pub unsafe fn rocsolver_dgeqlf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqlf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeqlf_strided_batched`].
pub unsafe fn rocsolver_dgeqlf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeqlf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeqr2`].
pub unsafe fn rocsolver_dgeqr2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqr2(handle, m, n, A, lda, ipiv) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dgeqr2_64`].
pub unsafe fn rocsolver_dgeqr2_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqr2_64(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgeqr2_batched`].
pub unsafe fn rocsolver_dgeqr2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqr2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_dgeqr2_batched_64`].
pub unsafe fn rocsolver_dgeqr2_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqr2_batched_64(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeqr2_strided_batched`].
pub unsafe fn rocsolver_dgeqr2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeqr2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
/// Thin wrapper over [`sys::rocsolver_dgeqr2_strided_batched_64`].
pub unsafe fn rocsolver_dgeqr2_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeqr2_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeqrf`].
pub unsafe fn rocsolver_dgeqrf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqrf(handle, m, n, A, lda, ipiv) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dgeqrf_64`].
pub unsafe fn rocsolver_dgeqrf_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqrf_64(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgeqrf_batched`].
pub unsafe fn rocsolver_dgeqrf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqrf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_dgeqrf_batched_64`].
pub unsafe fn rocsolver_dgeqrf_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgeqrf_batched_64(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgeqrf_strided_batched`].
pub unsafe fn rocsolver_dgeqrf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeqrf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
/// Thin wrapper over [`sys::rocsolver_dgeqrf_strided_batched_64`].
pub unsafe fn rocsolver_dgeqrf_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgeqrf_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgerq2`].
pub unsafe fn rocsolver_dgerq2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgerq2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgerq2_batched`].
pub unsafe fn rocsolver_dgerq2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgerq2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgerq2_strided_batched`].
pub unsafe fn rocsolver_dgerq2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgerq2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgerqf`].
pub unsafe fn rocsolver_dgerqf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgerqf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgerqf_batched`].
pub unsafe fn rocsolver_dgerqf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgerqf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgerqf_strided_batched`].
pub unsafe fn rocsolver_dgerqf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgerqf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_dgesdd`].
pub unsafe fn rocsolver_dgesdd(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    S: *mut f64,
    U: *mut f64,
    ldu: rocblas_int,
    V: *mut f64,
    ldv: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesdd(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            info,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_dgesdd_batched`].
pub unsafe fn rocsolver_dgesdd_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut f64,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f64,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesdd_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_dgesdd_strided_batched`].
pub unsafe fn rocsolver_dgesdd_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut f64,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f64,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesdd_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesv`].
pub unsafe fn rocsolver_dgesv(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgesv(handle, n, nrhs, A, lda, ipiv, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgesv_batched`].
pub unsafe fn rocsolver_dgesv_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut f64,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesv_batched(
            handle,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesv_strided_batched`].
pub unsafe fn rocsolver_dgesv_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesv_strided_batched(
            handle,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesvd`].
pub unsafe fn rocsolver_dgesvd(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    S: *mut f64,
    U: *mut f64,
    ldu: rocblas_int,
    V: *mut f64,
    ldv: rocblas_int,
    E: *mut f64,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesvd(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            E,
            fast_alg,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesvd_batched`].
pub unsafe fn rocsolver_dgesvd_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut f64,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f64,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesvd_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            E,
            strideE,
            fast_alg,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesvd_strided_batched`].
pub unsafe fn rocsolver_dgesvd_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut f64,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f64,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesvd_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            E,
            strideE,
            fast_alg,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesvdj`].
pub unsafe fn rocsolver_dgesvdj(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f64,
    U: *mut f64,
    ldu: rocblas_int,
    V: *mut f64,
    ldv: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesvdj(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            U,
            ldu,
            V,
            ldv,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesvdj_batched`].
pub unsafe fn rocsolver_dgesvdj_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut f64,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f64,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesvdj_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesvdj_strided_batched`].
pub unsafe fn rocsolver_dgesvdj_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut f64,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f64,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesvdj_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesvdx`].
pub unsafe fn rocsolver_dgesvdx(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f64,
    U: *mut f64,
    ldu: rocblas_int,
    V: *mut f64,
    ldv: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesvdx(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            U,
            ldu,
            V,
            ldv,
            ifail,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesvdx_batched`].
pub unsafe fn rocsolver_dgesvdx_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut f64,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f64,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesvdx_batched(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgesvdx_strided_batched`].
pub unsafe fn rocsolver_dgesvdx_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut f64,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f64,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgesvdx_strided_batched(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetf2`].
pub unsafe fn rocsolver_dgetf2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetf2(handle, m, n, A, lda, ipiv, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dgetf2_64`].
pub unsafe fn rocsolver_dgetf2_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    ipiv: *mut i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetf2_64(handle, m, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetf2_batched`].
pub unsafe fn rocsolver_dgetf2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetf2_batched(handle, m, n, A, lda, ipiv, strideP, info, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_dgetf2_batched_64`].
pub unsafe fn rocsolver_dgetf2_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetf2_batched_64(handle, m, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetf2_npvt`].
pub unsafe fn rocsolver_dgetf2_npvt(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetf2_npvt(handle, m, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dgetf2_npvt_64`].
pub unsafe fn rocsolver_dgetf2_npvt_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetf2_npvt_64(handle, m, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetf2_npvt_batched`].
pub unsafe fn rocsolver_dgetf2_npvt_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetf2_npvt_batched(handle, m, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dgetf2_npvt_batched_64`].
pub unsafe fn rocsolver_dgetf2_npvt_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetf2_npvt_batched_64(handle, m, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetf2_npvt_strided_batched`].
pub unsafe fn rocsolver_dgetf2_npvt_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetf2_npvt_strided_batched(handle, m, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_dgetf2_npvt_strided_batched_64`].
pub unsafe fn rocsolver_dgetf2_npvt_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetf2_npvt_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetf2_strided_batched`].
pub unsafe fn rocsolver_dgetf2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetf2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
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
/// Thin wrapper over [`sys::rocsolver_dgetf2_strided_batched_64`].
pub unsafe fn rocsolver_dgetf2_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetf2_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetrf`].
pub unsafe fn rocsolver_dgetrf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrf(handle, m, n, A, lda, ipiv, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dgetrf_64`].
pub unsafe fn rocsolver_dgetrf_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    ipiv: *mut i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrf_64(handle, m, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetrf_batched`].
pub unsafe fn rocsolver_dgetrf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrf_batched(handle, m, n, A, lda, ipiv, strideP, info, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_dgetrf_batched_64`].
pub unsafe fn rocsolver_dgetrf_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrf_batched_64(handle, m, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetrf_npvt`].
pub unsafe fn rocsolver_dgetrf_npvt(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrf_npvt(handle, m, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dgetrf_npvt_64`].
pub unsafe fn rocsolver_dgetrf_npvt_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrf_npvt_64(handle, m, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetrf_npvt_batched`].
pub unsafe fn rocsolver_dgetrf_npvt_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrf_npvt_batched(handle, m, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dgetrf_npvt_batched_64`].
pub unsafe fn rocsolver_dgetrf_npvt_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrf_npvt_batched_64(handle, m, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetrf_npvt_strided_batched`].
pub unsafe fn rocsolver_dgetrf_npvt_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrf_npvt_strided_batched(handle, m, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_dgetrf_npvt_strided_batched_64`].
pub unsafe fn rocsolver_dgetrf_npvt_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrf_npvt_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetrf_strided_batched`].
pub unsafe fn rocsolver_dgetrf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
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
/// Thin wrapper over [`sys::rocsolver_dgetrf_strided_batched_64`].
pub unsafe fn rocsolver_dgetrf_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrf_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri`].
pub unsafe fn rocsolver_dgetri(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetri(handle, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_batched`].
pub unsafe fn rocsolver_dgetri_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetri_batched(handle, n, A, lda, ipiv, strideP, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_npvt`].
pub unsafe fn rocsolver_dgetri_npvt(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetri_npvt(handle, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_npvt_batched`].
pub unsafe fn rocsolver_dgetri_npvt_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetri_npvt_batched(handle, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_npvt_outofplace`].
pub unsafe fn rocsolver_dgetri_npvt_outofplace(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    C: *mut f64,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetri_npvt_outofplace(handle, n, A, lda, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_npvt_outofplace_batched`].
pub unsafe fn rocsolver_dgetri_npvt_outofplace_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    C: *const *mut f64,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetri_npvt_outofplace_batched(handle, n, A, lda, C, ldc, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_npvt_outofplace_strided_batched`].
pub unsafe fn rocsolver_dgetri_npvt_outofplace_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    C: *mut f64,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetri_npvt_outofplace_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_npvt_strided_batched`].
pub unsafe fn rocsolver_dgetri_npvt_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetri_npvt_strided_batched(handle, n, A, lda, strideA, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_outofplace`].
pub unsafe fn rocsolver_dgetri_outofplace(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    C: *mut f64,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetri_outofplace(handle, n, A, lda, ipiv, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_outofplace_batched`].
pub unsafe fn rocsolver_dgetri_outofplace_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    C: *const *mut f64,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetri_outofplace_batched(
            handle,
            n,
            A,
            lda,
            ipiv,
            strideP,
            C,
            ldc,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_outofplace_strided_batched`].
pub unsafe fn rocsolver_dgetri_outofplace_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    C: *mut f64,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetri_outofplace_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetri_strided_batched`].
pub unsafe fn rocsolver_dgetri_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetri_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetrs`].
pub unsafe fn rocsolver_dgetrs(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrs(handle, trans, n, nrhs, A, lda, ipiv, B, ldb) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dgetrs_64`].
pub unsafe fn rocsolver_dgetrs_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut f64,
    lda: i64,
    ipiv: *const i64,
    B: *mut f64,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrs_64(handle, trans, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dgetrs_batched`].
pub unsafe fn rocsolver_dgetrs_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut f64,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrs_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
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
/// Thin wrapper over [`sys::rocsolver_dgetrs_batched_64`].
pub unsafe fn rocsolver_dgetrs_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *const *mut f64,
    lda: i64,
    ipiv: *const i64,
    strideP: rocblas_stride,
    B: *const *mut f64,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrs_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_dgetrs_npvt`].
pub unsafe fn rocsolver_dgetrs_npvt(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrs_npvt(handle, trans, n, nrhs, A, lda, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_dgetrs_npvt_64`].
pub unsafe fn rocsolver_dgetrs_npvt_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut f64,
    lda: i64,
    B: *mut f64,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dgetrs_npvt_64(handle, trans, n, nrhs, A, lda, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_dgetrs_npvt_batched`].
pub unsafe fn rocsolver_dgetrs_npvt_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrs_npvt_batched(handle, trans, n, nrhs, A, lda, B, ldb, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_dgetrs_npvt_batched_64`].
pub unsafe fn rocsolver_dgetrs_npvt_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *const *mut f64,
    lda: i64,
    B: *const *mut f64,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrs_npvt_batched_64(handle, trans, n, nrhs, A, lda, B, ldb, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_dgetrs_npvt_strided_batched`].
pub unsafe fn rocsolver_dgetrs_npvt_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrs_npvt_strided_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_dgetrs_npvt_strided_batched_64`].
pub unsafe fn rocsolver_dgetrs_npvt_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrs_npvt_strided_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dgetrs_strided_batched`].
pub unsafe fn rocsolver_dgetrs_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *const rocblas_int,
    strideP: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrs_strided_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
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
/// Thin wrapper over [`sys::rocsolver_dgetrs_strided_batched_64`].
pub unsafe fn rocsolver_dgetrs_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *const i64,
    strideP: rocblas_stride,
    B: *mut f64,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dgetrs_strided_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dlabrd`].
pub unsafe fn rocsolver_dlabrd(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut f64,
    taup: *mut f64,
    X: *mut f64,
    ldx: rocblas_int,
    Y: *mut f64,
    ldy: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlabrd(handle, m, n, k, A, lda, D, E, tauq, taup, X, ldx, Y, ldy) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_dlange`].
pub unsafe fn rocsolver_dlange(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    norm: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlange(handle, norm_type, m, n, A, lda, norm) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_dlange_64`].
pub unsafe fn rocsolver_dlange_64(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    m: i64,
    n: i64,
    A: *mut f64,
    lda: i64,
    norm: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlange_64(handle, norm_type, m, n, A, lda, norm) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dlarf`].
pub unsafe fn rocsolver_dlarf(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    x: *mut f64,
    incx: rocblas_int,
    alpha: *const f64,
    A: *mut f64,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlarf(handle, side, m, n, x, incx, alpha, A, lda) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dlarf_64`].
pub unsafe fn rocsolver_dlarf_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    x: *mut f64,
    incx: i64,
    alpha: *const f64,
    A: *mut f64,
    lda: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlarf_64(handle, side, m, n, x, incx, alpha, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dlarfb`].
pub unsafe fn rocsolver_dlarfb(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    direct: rocblas_direct,
    storev: rocblas_storev,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    V: *mut f64,
    ldv: rocblas_int,
    T: *mut f64,
    ldt: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dlarfb(
            handle, side, trans, direct, storev, m, n, k, V, ldv, T, ldt, A, lda,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dlarfg`].
pub unsafe fn rocsolver_dlarfg(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *mut f64,
    x: *mut f64,
    incx: rocblas_int,
    tau: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlarfg(handle, n, alpha, x, incx, tau) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dlarfg_64`].
pub unsafe fn rocsolver_dlarfg_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *mut f64,
    x: *mut f64,
    incx: i64,
    tau: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlarfg_64(handle, n, alpha, x, incx, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dlarft`].
pub unsafe fn rocsolver_dlarft(
    handle: rocblas_handle,
    direct: rocblas_direct,
    storev: rocblas_storev,
    n: rocblas_int,
    k: rocblas_int,
    V: *mut f64,
    ldv: rocblas_int,
    tau: *mut f64,
    T: *mut f64,
    ldt: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlarft(handle, direct, storev, n, k, V, ldv, tau, T, ldt) }.result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dlarft_64`].
pub unsafe fn rocsolver_dlarft_64(
    handle: rocblas_handle,
    direct: rocblas_direct,
    storev: rocblas_storev,
    n: i64,
    k: i64,
    V: *mut f64,
    ldv: i64,
    tau: *mut f64,
    T: *mut f64,
    ldt: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlarft_64(handle, direct, storev, n, k, V, ldv, tau, T, ldt) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_dlasr`].
pub unsafe fn rocsolver_dlasr(
    handle: rocblas_handle,
    side: rocblas_side,
    pivot: rocblas_pivot,
    direct: rocblas_direct,
    m: rocblas_int,
    n: rocblas_int,
    C: *mut f64,
    S: *mut f64,
    A: *mut f64,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlasr(handle, side, pivot, direct, m, n, C, S, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dlaswp`].
pub unsafe fn rocsolver_dlaswp(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    k1: rocblas_int,
    k2: rocblas_int,
    ipiv: *const rocblas_int,
    incp: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlaswp(handle, n, A, lda, k1, k2, ipiv, incp) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dlasyf`].
pub unsafe fn rocsolver_dlasyf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nb: rocblas_int,
    kb: *mut rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlasyf(handle, uplo, n, nb, kb, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dlatrd`].
pub unsafe fn rocsolver_dlatrd(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    E: *mut f64,
    tau: *mut f64,
    W: *mut f64,
    ldw: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlatrd(handle, uplo, n, k, A, lda, E, tau, W, ldw) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dlauum`].
pub unsafe fn rocsolver_dlauum(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dlauum(handle, uplo, n, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorg2l`].
pub unsafe fn rocsolver_dorg2l(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorg2l(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorg2r`].
pub unsafe fn rocsolver_dorg2r(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorg2r(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorgbr`].
pub unsafe fn rocsolver_dorgbr(
    handle: rocblas_handle,
    storev: rocblas_storev,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorgbr(handle, storev, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorgl2`].
pub unsafe fn rocsolver_dorgl2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorgl2(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorglq`].
pub unsafe fn rocsolver_dorglq(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorglq(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorgql`].
pub unsafe fn rocsolver_dorgql(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorgql(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorgqr`].
pub unsafe fn rocsolver_dorgqr(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorgqr(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorgtr`].
pub unsafe fn rocsolver_dorgtr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorgtr(handle, uplo, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorm2l`].
pub unsafe fn rocsolver_dorm2l(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorm2l(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dorm2r`].
pub unsafe fn rocsolver_dorm2r(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorm2r(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dormbr`].
pub unsafe fn rocsolver_dormbr(
    handle: rocblas_handle,
    storev: rocblas_storev,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dormbr(handle, storev, side, trans, m, n, k, A, lda, ipiv, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dorml2`].
pub unsafe fn rocsolver_dorml2(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dorml2(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dormlq`].
pub unsafe fn rocsolver_dormlq(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dormlq(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dormql`].
pub unsafe fn rocsolver_dormql(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dormql(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dormqr`].
pub unsafe fn rocsolver_dormqr(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dormqr(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dormtr`].
pub unsafe fn rocsolver_dormtr(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dormtr(handle, side, uplo, trans, m, n, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dposv`].
pub unsafe fn rocsolver_dposv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dposv(handle, uplo, n, nrhs, A, lda, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dposv_batched`].
pub unsafe fn rocsolver_dposv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dposv_batched(handle, uplo, n, nrhs, A, lda, B, ldb, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dposv_strided_batched`].
pub unsafe fn rocsolver_dposv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dposv_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dpotf2`].
pub unsafe fn rocsolver_dpotf2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotf2(handle, uplo, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dpotf2_64`].
pub unsafe fn rocsolver_dpotf2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f64,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotf2_64(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dpotf2_batched`].
pub unsafe fn rocsolver_dpotf2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotf2_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dpotf2_batched_64`].
pub unsafe fn rocsolver_dpotf2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotf2_batched_64(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dpotf2_strided_batched`].
pub unsafe fn rocsolver_dpotf2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dpotf2_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_dpotf2_strided_batched_64`].
pub unsafe fn rocsolver_dpotf2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dpotf2_strided_batched_64(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dpotrf`].
pub unsafe fn rocsolver_dpotrf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotrf(handle, uplo, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dpotrf_64`].
pub unsafe fn rocsolver_dpotrf_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f64,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotrf_64(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dpotrf_batched`].
pub unsafe fn rocsolver_dpotrf_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotrf_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dpotrf_batched_64`].
pub unsafe fn rocsolver_dpotrf_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotrf_batched_64(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dpotrf_strided_batched`].
pub unsafe fn rocsolver_dpotrf_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dpotrf_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_dpotrf_strided_batched_64`].
pub unsafe fn rocsolver_dpotrf_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dpotrf_strided_batched_64(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dpotri`].
pub unsafe fn rocsolver_dpotri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotri(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dpotri_batched`].
pub unsafe fn rocsolver_dpotri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotri_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dpotri_strided_batched`].
pub unsafe fn rocsolver_dpotri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dpotri_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dpotrs`].
pub unsafe fn rocsolver_dpotrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotrs(handle, uplo, n, nrhs, A, lda, B, ldb) }.result()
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
/// Thin wrapper over [`sys::rocsolver_dpotrs_64`].
pub unsafe fn rocsolver_dpotrs_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut f64,
    lda: i64,
    B: *mut f64,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotrs_64(handle, uplo, n, nrhs, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dpotrs_batched`].
pub unsafe fn rocsolver_dpotrs_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotrs_batched(handle, uplo, n, nrhs, A, lda, B, ldb, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_dpotrs_batched_64`].
pub unsafe fn rocsolver_dpotrs_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *const *mut f64,
    lda: i64,
    B: *const *mut f64,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dpotrs_batched_64(handle, uplo, n, nrhs, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dpotrs_strided_batched`].
pub unsafe fn rocsolver_dpotrs_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dpotrs_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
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
/// Thin wrapper over [`sys::rocsolver_dpotrs_strided_batched_64`].
pub unsafe fn rocsolver_dpotrs_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dpotrs_strided_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dstebz`].
pub unsafe fn rocsolver_dstebz(
    handle: rocblas_handle,
    erange: rocblas_erange,
    eorder: rocblas_eorder,
    n: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    D: *mut f64,
    E: *mut f64,
    nev: *mut rocblas_int,
    nsplit: *mut rocblas_int,
    W: *mut f64,
    iblock: *mut rocblas_int,
    isplit: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dstebz(
            handle, erange, eorder, n, vl, vu, il, iu, abstol, D, E, nev, nsplit, W, iblock,
            isplit, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dstedc`].
pub unsafe fn rocsolver_dstedc(
    handle: rocblas_handle,
    evect: rocblas_evect,
    n: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dstedc(handle, evect, n, D, E, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dstein`].
pub unsafe fn rocsolver_dstein(
    handle: rocblas_handle,
    n: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    iblock: *mut rocblas_int,
    isplit: *mut rocblas_int,
    Z: *mut f64,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dstein(handle, n, D, E, nev, W, iblock, isplit, Z, ldz, ifail, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dsteqr`].
pub unsafe fn rocsolver_dsteqr(
    handle: rocblas_handle,
    evect: rocblas_evect,
    n: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    C: *mut f64,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsteqr(handle, evect, n, D, E, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsterf`].
pub unsafe fn rocsolver_dsterf(
    handle: rocblas_handle,
    n: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsterf(handle, n, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsyev`].
pub unsafe fn rocsolver_dsyev(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsyev(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dsyev_64`].
pub unsafe fn rocsolver_dsyev_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f64,
    lda: i64,
    D: *mut f64,
    E: *mut f64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsyev_64(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsyev_batched`].
pub unsafe fn rocsolver_dsyev_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyev_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dsyev_batched_64`].
pub unsafe fn rocsolver_dsyev_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyev_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyev_strided_batched`].
pub unsafe fn rocsolver_dsyev_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyev_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dsyev_strided_batched_64`].
pub unsafe fn rocsolver_dsyev_strided_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyev_strided_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevd`].
pub unsafe fn rocsolver_dsyevd(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsyevd(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dsyevd_64`].
pub unsafe fn rocsolver_dsyevd_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f64,
    lda: i64,
    D: *mut f64,
    E: *mut f64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsyevd_64(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevd_batched`].
pub unsafe fn rocsolver_dsyevd_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevd_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dsyevd_batched_64`].
pub unsafe fn rocsolver_dsyevd_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut f64,
    lda: i64,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevd_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevd_strided_batched`].
pub unsafe fn rocsolver_dsyevd_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevd_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_dsyevd_strided_batched_64`].
pub unsafe fn rocsolver_dsyevd_strided_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevd_strided_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevdj`].
pub unsafe fn rocsolver_dsyevdj(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsyevdj(handle, evect, uplo, n, A, lda, D, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevdj_batched`].
pub unsafe fn rocsolver_dsyevdj_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevdj_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevdj_strided_batched`].
pub unsafe fn rocsolver_dsyevdj_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevdj_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            info,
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
/// Thin wrapper over [`sys::rocsolver_dsyevdx`].
pub unsafe fn rocsolver_dsyevdx(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    Z: *mut f64,
    ldz: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevdx(
            handle, evect, erange, uplo, n, A, lda, vl, vu, il, iu, nev, W, Z, ldz, info,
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
/// Thin wrapper over [`sys::rocsolver_dsyevdx_batched`].
pub unsafe fn rocsolver_dsyevdx_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *const *mut f64,
    ldz: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevdx_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_dsyevdx_strided_batched`].
pub unsafe fn rocsolver_dsyevdx_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *mut f64,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevdx_strided_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevj`].
pub unsafe fn rocsolver_dsyevj(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevj(
            handle, esort, evect, uplo, n, A, lda, abstol, residual, max_sweeps, n_sweeps, W, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevj_batched`].
pub unsafe fn rocsolver_dsyevj_batched(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevj_batched(
            handle,
            esort,
            evect,
            uplo,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevj_strided_batched`].
pub unsafe fn rocsolver_dsyevj_strided_batched(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevj_strided_batched(
            handle,
            esort,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevx`].
pub unsafe fn rocsolver_dsyevx(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    Z: *mut f64,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevx(
            handle, evect, erange, uplo, n, A, lda, vl, vu, il, iu, abstol, nev, W, Z, ldz, ifail,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevx_batched`].
pub unsafe fn rocsolver_dsyevx_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *const *mut f64,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevx_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsyevx_strided_batched`].
pub unsafe fn rocsolver_dsyevx_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *mut f64,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsyevx_strided_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygs2`].
pub unsafe fn rocsolver_dsygs2(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsygs2(handle, itype, uplo, n, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsygs2_batched`].
pub unsafe fn rocsolver_dsygs2_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsygs2_batched(handle, itype, uplo, n, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygs2_strided_batched`].
pub unsafe fn rocsolver_dsygs2_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygs2_strided_batched(
            handle,
            itype,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygst`].
pub unsafe fn rocsolver_dsygst(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsygst(handle, itype, uplo, n, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsygst_batched`].
pub unsafe fn rocsolver_dsygst_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsygst_batched(handle, itype, uplo, n, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygst_strided_batched`].
pub unsafe fn rocsolver_dsygst_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygst_strided_batched(
            handle,
            itype,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygv`].
pub unsafe fn rocsolver_dsygv(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsygv(handle, itype, evect, uplo, n, A, lda, B, ldb, D, E, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygv_batched`].
pub unsafe fn rocsolver_dsygv_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygv_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygv_strided_batched`].
pub unsafe fn rocsolver_dsygv_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygv_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvd`].
pub unsafe fn rocsolver_dsygvd(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsygvd(handle, itype, evect, uplo, n, A, lda, B, ldb, D, E, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvd_batched`].
pub unsafe fn rocsolver_dsygvd_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvd_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvd_strided_batched`].
pub unsafe fn rocsolver_dsygvd_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvd_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvdj`].
pub unsafe fn rocsolver_dsygvdj(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    D: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsygvdj(handle, itype, evect, uplo, n, A, lda, B, ldb, D, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvdj_batched`].
pub unsafe fn rocsolver_dsygvdj_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvdj_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvdj_strided_batched`].
pub unsafe fn rocsolver_dsygvdj_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvdj_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            info,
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
/// Thin wrapper over [`sys::rocsolver_dsygvdx`].
pub unsafe fn rocsolver_dsygvdx(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    Z: *mut f64,
    ldz: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvdx(
            handle, itype, evect, erange, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, Z, ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_dsygvdx_batched`].
pub unsafe fn rocsolver_dsygvdx_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *const *mut f64,
    ldz: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvdx_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_dsygvdx_strided_batched`].
pub unsafe fn rocsolver_dsygvdx_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *mut f64,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvdx_strided_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvj`].
pub unsafe fn rocsolver_dsygvj(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvj(
            handle, itype, evect, uplo, n, A, lda, B, ldb, abstol, residual, max_sweeps, n_sweeps,
            W, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvj_batched`].
pub unsafe fn rocsolver_dsygvj_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvj_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvj_strided_batched`].
pub unsafe fn rocsolver_dsygvj_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvj_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvx`].
pub unsafe fn rocsolver_dsygvx(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    Z: *mut f64,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvx(
            handle, itype, evect, erange, uplo, n, A, lda, B, ldb, vl, vu, il, iu, abstol, nev, W,
            Z, ldz, ifail, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvx_batched`].
pub unsafe fn rocsolver_dsygvx_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    B: *const *mut f64,
    ldb: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *const *mut f64,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvx_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsygvx_strided_batched`].
pub unsafe fn rocsolver_dsygvx_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *mut f64,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsygvx_strided_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsytd2`].
pub unsafe fn rocsolver_dsytd2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsytd2(handle, uplo, n, A, lda, D, E, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsytd2_batched`].
pub unsafe fn rocsolver_dsytd2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tau: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytd2_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsytd2_strided_batched`].
pub unsafe fn rocsolver_dsytd2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tau: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytd2_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsytf2`].
pub unsafe fn rocsolver_dsytf2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsytf2(handle, uplo, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsytf2_batched`].
pub unsafe fn rocsolver_dsytf2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytf2_batched(handle, uplo, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsytf2_strided_batched`].
pub unsafe fn rocsolver_dsytf2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytf2_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsytrd`].
pub unsafe fn rocsolver_dsytrd(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsytrd(handle, uplo, n, A, lda, D, E, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsytrd_batched`].
pub unsafe fn rocsolver_dsytrd_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tau: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytrd_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsytrd_strided_batched`].
pub unsafe fn rocsolver_dsytrd_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tau: *mut f64,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytrd_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsytrf`].
pub unsafe fn rocsolver_dsytrf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsytrf(handle, uplo, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dsytrf_batched`].
pub unsafe fn rocsolver_dsytrf_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytrf_batched(handle, uplo, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dsytrf_strided_batched`].
pub unsafe fn rocsolver_dsytrf_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytrf_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_dsytrs`].
pub unsafe fn rocsolver_dsytrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsytrs(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_dsytrs`].
pub unsafe fn rocsolver_dsytrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    B: *mut f64,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsytrs(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_dsytrs_64`].
pub unsafe fn rocsolver_dsytrs_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut f64,
    lda: i64,
    ipiv: *mut i64,
    B: *mut f64,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dsytrs_64(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_dsytrs_batched`].
pub unsafe fn rocsolver_dsytrs_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut f64,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytrs_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_dsytrs_batched_64`].
pub unsafe fn rocsolver_dsytrs_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *const *mut f64,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    B: *const *mut f64,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytrs_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_dsytrs_strided_batched`].
pub unsafe fn rocsolver_dsytrs_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *mut f64,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytrs_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_dsytrs_strided_batched_64`].
pub unsafe fn rocsolver_dsytrs_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut f64,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    B: *mut f64,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dsytrs_strided_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_dtrtri`].
pub unsafe fn rocsolver_dtrtri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dtrtri(handle, uplo, diag, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_dtrtri_batched`].
pub unsafe fn rocsolver_dtrtri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *mut f64,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dtrtri_batched(handle, uplo, diag, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_dtrtri_strided_batched`].
pub unsafe fn rocsolver_dtrtri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_dtrtri_strided_batched(
            handle,
            uplo,
            diag,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_dz_geev`].
pub unsafe fn rocsolver_dz_geev(
    handle: rocblas_handle,
    jobvl: rocblas_evect,
    jobvr: rocblas_evect,
    n: rocblas_int,
    A: *mut f64,
    lda: rocblas_int,
    w: *mut rocblas_double_complex,
    VL: *mut f64,
    ldvl: rocblas_int,
    VR: *mut f64,
    ldvr: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_dz_geev(handle, jobvl, jobvr, n, A, lda, w, VL, ldvl, VR, ldvr, info) }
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_get_alg_mode`].
pub unsafe fn rocsolver_get_alg_mode(
    handle: rocblas_handle,
    func: rocsolver_function,
    mode: *mut rocsolver_alg_mode,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_get_alg_mode(handle, func, mode) }.result()
}
/// Thin wrapper over [`sys::rocsolver_get_matrix`].
pub unsafe fn rocsolver_get_matrix(
    rows: rocsolver_int,
    cols: rocsolver_int,
    elem_size: rocsolver_int,
    a: *const ::std::os::raw::c_void,
    lda: rocsolver_int,
    b: *mut ::std::os::raw::c_void,
    ldb: rocsolver_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_get_matrix(rows, cols, elem_size, a, lda, b, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_get_rfinfo_mode`].
pub unsafe fn rocsolver_get_rfinfo_mode(
    rfinfo: rocsolver_rfinfo,
    mode: *mut rocsolver_rfinfo_mode,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_get_rfinfo_mode(rfinfo, mode) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_get_rfinfo_zero_pivot`].
pub unsafe fn rocsolver_get_rfinfo_zero_pivot(
    rfinfo: rocsolver_rfinfo,
    rfzero_pivot: *mut ::std::os::raw::c_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_get_rfinfo_zero_pivot(rfinfo, rfzero_pivot) }.result()
}
/// Thin wrapper over [`sys::rocsolver_get_stream`].
pub unsafe fn rocsolver_get_stream(
    handle: rocsolver_handle,
    stream: *mut hipStream_t,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_get_stream(handle, stream) }.result()
}
/// Thin wrapper over [`sys::rocsolver_get_vector`].
pub unsafe fn rocsolver_get_vector(
    n: rocsolver_int,
    elem_size: rocsolver_int,
    x: *const ::std::os::raw::c_void,
    incx: rocsolver_int,
    y: *mut ::std::os::raw::c_void,
    incy: rocsolver_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_get_vector(n, elem_size, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocsolver_get_version_string`].
pub unsafe fn rocsolver_get_version_string(
    buf: *mut ::std::os::raw::c_char,
    len: usize,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_get_version_string(buf, len) }.result()
}
/// Thin wrapper over [`sys::rocsolver_get_version_string_size`].
pub unsafe fn rocsolver_get_version_string_size(len: *mut usize) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_get_version_string_size(len) }.result()
}
/// Thin wrapper over [`sys::rocsolver_log_begin`].
pub unsafe fn rocsolver_log_begin() -> RocsolverResult<()> {
    unsafe { sys::rocsolver_log_begin() }.result()
}
/// Thin wrapper over [`sys::rocsolver_log_end`].
pub unsafe fn rocsolver_log_end() -> RocsolverResult<()> {
    unsafe { sys::rocsolver_log_end() }.result()
}
/// Thin wrapper over [`sys::rocsolver_log_flush_profile`].
pub unsafe fn rocsolver_log_flush_profile() -> RocsolverResult<()> {
    unsafe { sys::rocsolver_log_flush_profile() }.result()
}
/// Thin wrapper over [`sys::rocsolver_log_restore_defaults`].
pub unsafe fn rocsolver_log_restore_defaults() -> RocsolverResult<()> {
    unsafe { sys::rocsolver_log_restore_defaults() }.result()
}
/// Thin wrapper over [`sys::rocsolver_log_set_layer_mode`].
pub unsafe fn rocsolver_log_set_layer_mode(
    layer_mode: rocblas_layer_mode_flags,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_log_set_layer_mode(layer_mode) }.result()
}
/// Thin wrapper over [`sys::rocsolver_log_set_max_levels`].
pub unsafe fn rocsolver_log_set_max_levels(max_levels: rocblas_int) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_log_set_max_levels(max_levels) }.result()
}
/// Thin wrapper over [`sys::rocsolver_log_write_profile`].
pub unsafe fn rocsolver_log_write_profile() -> RocsolverResult<()> {
    unsafe { sys::rocsolver_log_write_profile() }.result()
}
/// Thin wrapper over [`sys::rocsolver_sbdsqr`].
pub unsafe fn rocsolver_sbdsqr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nv: rocblas_int,
    nu: rocblas_int,
    nc: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    V: *mut f32,
    ldv: rocblas_int,
    U: *mut f32,
    ldu: rocblas_int,
    C: *mut f32,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sbdsqr(
            handle, uplo, n, nv, nu, nc, D, E, V, ldv, U, ldu, C, ldc, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sbdsvdx`].
pub unsafe fn rocsolver_sbdsvdx(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    svect: rocblas_svect,
    srange: rocblas_srange,
    n: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f32,
    Z: *mut f32,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sbdsvdx(
            handle, uplo, svect, srange, n, D, E, vl, vu, il, iu, nsv, S, Z, ldz, ifail, info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_sc_geev`].
pub unsafe fn rocsolver_sc_geev(
    handle: rocblas_handle,
    jobvl: rocblas_evect,
    jobvr: rocblas_evect,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    w: *mut rocblas_float_complex,
    VL: *mut f32,
    ldvl: rocblas_int,
    VR: *mut f32,
    ldvr: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sc_geev(handle, jobvl, jobvr, n, A, lda, w, VL, ldvl, VR, ldvr, info) }
        .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_scholqr`].
pub unsafe fn rocsolver_scholqr(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    W: *mut f32,
    ldw: rocblas_int,
    sigma: *mut f32,
    nr: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_scholqr(handle, cholshift, cholnum, m, n, A, lda, W, ldw, sigma, nr) }
        .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_scholqr_64`].
pub unsafe fn rocsolver_scholqr_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    W: *mut f32,
    ldw: i64,
    sigma: *mut f32,
    nr: *mut i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scholqr_64(handle, cholshift, cholnum, m, n, A, lda, W, ldw, sigma, nr)
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_scholqr_batched`].
pub unsafe fn rocsolver_scholqr_batched(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    W: *mut f32,
    ldw: rocblas_int,
    strideW: rocblas_stride,
    sigma: *mut f32,
    nr: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scholqr_batched(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_scholqr_batched_64`].
pub unsafe fn rocsolver_scholqr_batched_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    W: *mut f32,
    ldw: i64,
    strideW: rocblas_stride,
    sigma: *mut f32,
    nr: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scholqr_batched_64(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_scholqr_strided_batched`].
pub unsafe fn rocsolver_scholqr_strided_batched(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    W: *mut f32,
    ldw: rocblas_int,
    strideW: rocblas_stride,
    sigma: *mut f32,
    nr: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scholqr_strided_batched(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            strideA,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_scholqr_strided_batched_64`].
pub unsafe fn rocsolver_scholqr_strided_batched_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    W: *mut f32,
    ldw: i64,
    strideW: rocblas_stride,
    sigma: *mut f32,
    nr: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scholqr_strided_batched_64(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            strideA,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_scsrrf_analysis`].
pub unsafe fn rocsolver_scsrrf_analysis(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    nnzM: rocblas_int,
    ptrM: *mut rocblas_int,
    indM: *mut rocblas_int,
    valM: *mut f32,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f32,
    pivP: *mut rocblas_int,
    pivQ: *mut rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    rfinfo: rocsolver_rfinfo,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scsrrf_analysis(
            handle, n, nrhs, nnzM, ptrM, indM, valM, nnzT, ptrT, indT, valT, pivP, pivQ, B, ldb,
            rfinfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_scsrrf_refactchol`].
pub unsafe fn rocsolver_scsrrf_refactchol(
    handle: rocblas_handle,
    n: rocblas_int,
    nnzA: rocblas_int,
    ptrA: *mut rocblas_int,
    indA: *mut rocblas_int,
    valA: *mut f32,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f32,
    pivQ: *mut rocblas_int,
    rfinfo: rocsolver_rfinfo,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scsrrf_refactchol(
            handle, n, nnzA, ptrA, indA, valA, nnzT, ptrT, indT, valT, pivQ, rfinfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_scsrrf_refactlu`].
pub unsafe fn rocsolver_scsrrf_refactlu(
    handle: rocblas_handle,
    n: rocblas_int,
    nnzA: rocblas_int,
    ptrA: *mut rocblas_int,
    indA: *mut rocblas_int,
    valA: *mut f32,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f32,
    pivP: *mut rocblas_int,
    pivQ: *mut rocblas_int,
    rfinfo: rocsolver_rfinfo,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scsrrf_refactlu(
            handle, n, nnzA, ptrA, indA, valA, nnzT, ptrT, indT, valT, pivP, pivQ, rfinfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_scsrrf_solve`].
pub unsafe fn rocsolver_scsrrf_solve(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f32,
    pivP: *mut rocblas_int,
    pivQ: *mut rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    rfinfo: rocsolver_rfinfo,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scsrrf_solve(
            handle, n, nrhs, nnzT, ptrT, indT, valT, pivP, pivQ, B, ldb, rfinfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_scsrrf_splitlu`].
pub unsafe fn rocsolver_scsrrf_splitlu(
    handle: rocblas_handle,
    n: rocblas_int,
    nnzT: rocblas_int,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f32,
    ptrL: *mut rocblas_int,
    indL: *mut rocblas_int,
    valL: *mut f32,
    ptrU: *mut rocblas_int,
    indU: *mut rocblas_int,
    valU: *mut f32,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scsrrf_splitlu(
            handle, n, nnzT, ptrT, indT, valT, ptrL, indL, valL, ptrU, indU, valU,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_scsrrf_sumlu`].
pub unsafe fn rocsolver_scsrrf_sumlu(
    handle: rocblas_handle,
    n: rocblas_int,
    nnzL: rocblas_int,
    ptrL: *mut rocblas_int,
    indL: *mut rocblas_int,
    valL: *mut f32,
    nnzU: rocblas_int,
    ptrU: *mut rocblas_int,
    indU: *mut rocblas_int,
    valU: *mut f32,
    ptrT: *mut rocblas_int,
    indT: *mut rocblas_int,
    valT: *mut f32,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_scsrrf_sumlu(
            handle, n, nnzL, ptrL, indL, valL, nnzU, ptrU, indU, valU, ptrT, indT, valT,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_set_alg_mode`].
pub unsafe fn rocsolver_set_alg_mode(
    handle: rocblas_handle,
    func: rocsolver_function,
    mode: rocsolver_alg_mode,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_set_alg_mode(handle, func, mode) }.result()
}
/// Thin wrapper over [`sys::rocsolver_set_matrix`].
pub unsafe fn rocsolver_set_matrix(
    rows: rocsolver_int,
    cols: rocsolver_int,
    elem_size: rocsolver_int,
    a: *const ::std::os::raw::c_void,
    lda: rocsolver_int,
    b: *mut ::std::os::raw::c_void,
    ldb: rocsolver_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_set_matrix(rows, cols, elem_size, a, lda, b, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_set_rfinfo_mode`].
pub unsafe fn rocsolver_set_rfinfo_mode(
    rfinfo: rocsolver_rfinfo,
    mode: rocsolver_rfinfo_mode,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_set_rfinfo_mode(rfinfo, mode) }.result()
}
/// Thin wrapper over [`sys::rocsolver_set_stream`].
pub unsafe fn rocsolver_set_stream(
    handle: rocsolver_handle,
    stream: hipStream_t,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_set_stream(handle, stream) }.result()
}
/// Thin wrapper over [`sys::rocsolver_set_vector`].
pub unsafe fn rocsolver_set_vector(
    n: rocsolver_int,
    elem_size: rocsolver_int,
    x: *const ::std::os::raw::c_void,
    incx: rocsolver_int,
    y: *mut ::std::os::raw::c_void,
    incy: rocsolver_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_set_vector(n, elem_size, x, incx, y, incy) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgebd2`].
pub unsafe fn rocsolver_sgebd2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut f32,
    taup: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgebd2(handle, m, n, A, lda, D, E, tauq, taup) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgebd2_batched`].
pub unsafe fn rocsolver_sgebd2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tauq: *mut f32,
    strideQ: rocblas_stride,
    taup: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgebd2_batched(
            handle,
            m,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgebd2_strided_batched`].
pub unsafe fn rocsolver_sgebd2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tauq: *mut f32,
    strideQ: rocblas_stride,
    taup: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgebd2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeblttrf_npvt`].
pub unsafe fn rocsolver_sgeblttrf_npvt(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    C: *mut f32,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeblttrf_npvt(handle, nb, nblocks, A, lda, B, ldb, C, ldc, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeblttrf_npvt_batched`].
pub unsafe fn rocsolver_sgeblttrf_npvt_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    C: *const *mut f32,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeblttrf_npvt_batched(
            handle,
            nb,
            nblocks,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeblttrf_npvt_interleaved_batched`].
pub unsafe fn rocsolver_sgeblttrf_npvt_interleaved_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut f32,
    inca: rocblas_int,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    incb: rocblas_int,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut f32,
    incc: rocblas_int,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeblttrf_npvt_interleaved_batched(
            handle,
            nb,
            nblocks,
            A,
            inca,
            lda,
            strideA,
            B,
            incb,
            ldb,
            strideB,
            C,
            incc,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeblttrf_npvt_strided_batched`].
pub unsafe fn rocsolver_sgeblttrf_npvt_strided_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut f32,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeblttrf_npvt_strided_batched(
            handle,
            nb,
            nblocks,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeblttrs_npvt`].
pub unsafe fn rocsolver_sgeblttrs_npvt(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    C: *mut f32,
    ldc: rocblas_int,
    X: *mut f32,
    ldx: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeblttrs_npvt(handle, nb, nblocks, nrhs, A, lda, B, ldb, C, ldc, X, ldx)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeblttrs_npvt_batched`].
pub unsafe fn rocsolver_sgeblttrs_npvt_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    C: *const *mut f32,
    ldc: rocblas_int,
    X: *const *mut f32,
    ldx: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeblttrs_npvt_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            X,
            ldx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeblttrs_npvt_interleaved_batched`].
pub unsafe fn rocsolver_sgeblttrs_npvt_interleaved_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    inca: rocblas_int,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    incb: rocblas_int,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut f32,
    incc: rocblas_int,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    X: *mut f32,
    incx: rocblas_int,
    ldx: rocblas_int,
    strideX: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeblttrs_npvt_interleaved_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            inca,
            lda,
            strideA,
            B,
            incb,
            ldb,
            strideB,
            C,
            incc,
            ldc,
            strideC,
            X,
            incx,
            ldx,
            strideX,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeblttrs_npvt_strided_batched`].
pub unsafe fn rocsolver_sgeblttrs_npvt_strided_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut f32,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    X: *mut f32,
    ldx: rocblas_int,
    strideX: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeblttrs_npvt_strided_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            C,
            ldc,
            strideC,
            X,
            ldx,
            strideX,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgebrd`].
pub unsafe fn rocsolver_sgebrd(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut f32,
    taup: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgebrd(handle, m, n, A, lda, D, E, tauq, taup) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgebrd_batched`].
pub unsafe fn rocsolver_sgebrd_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tauq: *mut f32,
    strideQ: rocblas_stride,
    taup: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgebrd_batched(
            handle,
            m,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgebrd_strided_batched`].
pub unsafe fn rocsolver_sgebrd_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tauq: *mut f32,
    strideQ: rocblas_stride,
    taup: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgebrd_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_sgecon`].
pub unsafe fn rocsolver_sgecon(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    anorm: *const f32,
    rcond: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgecon(handle, norm_type, n, A, lda, anorm, rcond) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_sgecon_64`].
pub unsafe fn rocsolver_sgecon_64(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    n: i64,
    A: *mut f32,
    lda: i64,
    anorm: *const f32,
    rcond: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgecon_64(handle, norm_type, n, A, lda, anorm, rcond) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_sgeev`].
pub unsafe fn rocsolver_sgeev(
    handle: rocblas_handle,
    jobvl: rocblas_evect,
    jobvr: rocblas_evect,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    wr: *mut f32,
    wi: *mut f32,
    VL: *mut f32,
    ldvl: rocblas_int,
    VR: *mut f32,
    ldvr: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeev(
            handle, jobvl, jobvr, n, A, lda, wr, wi, VL, ldvl, VR, ldvr, info,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_sgehd2`].
pub unsafe fn rocsolver_sgehd2(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    tau: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgehd2(handle, n, ilo, ihi, A, lda, tau) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_sgehd2_batched`].
pub unsafe fn rocsolver_sgehd2_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    tau: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgehd2_batched(handle, n, ilo, ihi, A, lda, tau, strideP, batch_count) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_sgehd2_strided_batched`].
pub unsafe fn rocsolver_sgehd2_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    tau: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgehd2_strided_batched(
            handle,
            n,
            ilo,
            ihi,
            A,
            lda,
            strideA,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_sgehrd`].
pub unsafe fn rocsolver_sgehrd(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    tau: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgehrd(handle, n, ilo, ihi, A, lda, tau) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_sgehrd_batched`].
pub unsafe fn rocsolver_sgehrd_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    tau: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgehrd_batched(handle, n, ilo, ihi, A, lda, tau, strideP, batch_count) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_sgehrd_strided_batched`].
pub unsafe fn rocsolver_sgehrd_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    tau: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgehrd_strided_batched(
            handle,
            n,
            ilo,
            ihi,
            A,
            lda,
            strideA,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgelq2`].
pub unsafe fn rocsolver_sgelq2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgelq2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgelq2_batched`].
pub unsafe fn rocsolver_sgelq2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgelq2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgelq2_strided_batched`].
pub unsafe fn rocsolver_sgelq2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgelq2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgelqf`].
pub unsafe fn rocsolver_sgelqf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgelqf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgelqf_batched`].
pub unsafe fn rocsolver_sgelqf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgelqf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgelqf_strided_batched`].
pub unsafe fn rocsolver_sgelqf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgelqf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgels`].
pub unsafe fn rocsolver_sgels(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgels(handle, trans, m, n, nrhs, A, lda, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgels_batched`].
pub unsafe fn rocsolver_sgels_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgels_batched(handle, trans, m, n, nrhs, A, lda, B, ldb, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgels_strided_batched`].
pub unsafe fn rocsolver_sgels_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgels_strided_batched(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeql2`].
pub unsafe fn rocsolver_sgeql2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeql2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgeql2_batched`].
pub unsafe fn rocsolver_sgeql2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeql2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeql2_strided_batched`].
pub unsafe fn rocsolver_sgeql2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeql2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeqlf`].
pub unsafe fn rocsolver_sgeqlf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqlf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgeqlf_batched`].
pub unsafe fn rocsolver_sgeqlf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqlf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeqlf_strided_batched`].
pub unsafe fn rocsolver_sgeqlf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeqlf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeqr2`].
pub unsafe fn rocsolver_sgeqr2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqr2(handle, m, n, A, lda, ipiv) }.result()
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
/// Thin wrapper over [`sys::rocsolver_sgeqr2_64`].
pub unsafe fn rocsolver_sgeqr2_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqr2_64(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgeqr2_batched`].
pub unsafe fn rocsolver_sgeqr2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqr2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_sgeqr2_batched_64`].
pub unsafe fn rocsolver_sgeqr2_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqr2_batched_64(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeqr2_strided_batched`].
pub unsafe fn rocsolver_sgeqr2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeqr2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
/// Thin wrapper over [`sys::rocsolver_sgeqr2_strided_batched_64`].
pub unsafe fn rocsolver_sgeqr2_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeqr2_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeqrf`].
pub unsafe fn rocsolver_sgeqrf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqrf(handle, m, n, A, lda, ipiv) }.result()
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
/// Thin wrapper over [`sys::rocsolver_sgeqrf_64`].
pub unsafe fn rocsolver_sgeqrf_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqrf_64(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgeqrf_batched`].
pub unsafe fn rocsolver_sgeqrf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqrf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_sgeqrf_batched_64`].
pub unsafe fn rocsolver_sgeqrf_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgeqrf_batched_64(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgeqrf_strided_batched`].
pub unsafe fn rocsolver_sgeqrf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeqrf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
/// Thin wrapper over [`sys::rocsolver_sgeqrf_strided_batched_64`].
pub unsafe fn rocsolver_sgeqrf_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgeqrf_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgerq2`].
pub unsafe fn rocsolver_sgerq2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgerq2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgerq2_batched`].
pub unsafe fn rocsolver_sgerq2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgerq2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgerq2_strided_batched`].
pub unsafe fn rocsolver_sgerq2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgerq2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgerqf`].
pub unsafe fn rocsolver_sgerqf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgerqf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgerqf_batched`].
pub unsafe fn rocsolver_sgerqf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgerqf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgerqf_strided_batched`].
pub unsafe fn rocsolver_sgerqf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgerqf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_sgesdd`].
pub unsafe fn rocsolver_sgesdd(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    S: *mut f32,
    U: *mut f32,
    ldu: rocblas_int,
    V: *mut f32,
    ldv: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesdd(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            info,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_sgesdd_batched`].
pub unsafe fn rocsolver_sgesdd_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut f32,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f32,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesdd_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_sgesdd_strided_batched`].
pub unsafe fn rocsolver_sgesdd_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut f32,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f32,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesdd_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesv`].
pub unsafe fn rocsolver_sgesv(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgesv(handle, n, nrhs, A, lda, ipiv, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgesv_batched`].
pub unsafe fn rocsolver_sgesv_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut f32,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesv_batched(
            handle,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesv_strided_batched`].
pub unsafe fn rocsolver_sgesv_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesv_strided_batched(
            handle,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesvd`].
pub unsafe fn rocsolver_sgesvd(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    S: *mut f32,
    U: *mut f32,
    ldu: rocblas_int,
    V: *mut f32,
    ldv: rocblas_int,
    E: *mut f32,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesvd(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            E,
            fast_alg,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesvd_batched`].
pub unsafe fn rocsolver_sgesvd_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut f32,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f32,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesvd_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            E,
            strideE,
            fast_alg,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesvd_strided_batched`].
pub unsafe fn rocsolver_sgesvd_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut f32,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f32,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesvd_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            E,
            strideE,
            fast_alg,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesvdj`].
pub unsafe fn rocsolver_sgesvdj(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f32,
    U: *mut f32,
    ldu: rocblas_int,
    V: *mut f32,
    ldv: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesvdj(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            U,
            ldu,
            V,
            ldv,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesvdj_batched`].
pub unsafe fn rocsolver_sgesvdj_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut f32,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f32,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesvdj_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesvdj_strided_batched`].
pub unsafe fn rocsolver_sgesvdj_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut f32,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f32,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesvdj_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesvdx`].
pub unsafe fn rocsolver_sgesvdx(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f32,
    U: *mut f32,
    ldu: rocblas_int,
    V: *mut f32,
    ldv: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesvdx(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            U,
            ldu,
            V,
            ldv,
            ifail,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesvdx_batched`].
pub unsafe fn rocsolver_sgesvdx_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut f32,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f32,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesvdx_batched(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgesvdx_strided_batched`].
pub unsafe fn rocsolver_sgesvdx_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f32,
    strideS: rocblas_stride,
    U: *mut f32,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut f32,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgesvdx_strided_batched(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetf2`].
pub unsafe fn rocsolver_sgetf2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetf2(handle, m, n, A, lda, ipiv, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_sgetf2_64`].
pub unsafe fn rocsolver_sgetf2_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    ipiv: *mut i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetf2_64(handle, m, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetf2_batched`].
pub unsafe fn rocsolver_sgetf2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetf2_batched(handle, m, n, A, lda, ipiv, strideP, info, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_sgetf2_batched_64`].
pub unsafe fn rocsolver_sgetf2_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetf2_batched_64(handle, m, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetf2_npvt`].
pub unsafe fn rocsolver_sgetf2_npvt(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetf2_npvt(handle, m, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_sgetf2_npvt_64`].
pub unsafe fn rocsolver_sgetf2_npvt_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetf2_npvt_64(handle, m, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetf2_npvt_batched`].
pub unsafe fn rocsolver_sgetf2_npvt_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetf2_npvt_batched(handle, m, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_sgetf2_npvt_batched_64`].
pub unsafe fn rocsolver_sgetf2_npvt_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetf2_npvt_batched_64(handle, m, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetf2_npvt_strided_batched`].
pub unsafe fn rocsolver_sgetf2_npvt_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetf2_npvt_strided_batched(handle, m, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_sgetf2_npvt_strided_batched_64`].
pub unsafe fn rocsolver_sgetf2_npvt_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetf2_npvt_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetf2_strided_batched`].
pub unsafe fn rocsolver_sgetf2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetf2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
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
/// Thin wrapper over [`sys::rocsolver_sgetf2_strided_batched_64`].
pub unsafe fn rocsolver_sgetf2_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetf2_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetrf`].
pub unsafe fn rocsolver_sgetrf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrf(handle, m, n, A, lda, ipiv, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_sgetrf_64`].
pub unsafe fn rocsolver_sgetrf_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    ipiv: *mut i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrf_64(handle, m, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetrf_batched`].
pub unsafe fn rocsolver_sgetrf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrf_batched(handle, m, n, A, lda, ipiv, strideP, info, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_sgetrf_batched_64`].
pub unsafe fn rocsolver_sgetrf_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrf_batched_64(handle, m, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetrf_npvt`].
pub unsafe fn rocsolver_sgetrf_npvt(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrf_npvt(handle, m, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_sgetrf_npvt_64`].
pub unsafe fn rocsolver_sgetrf_npvt_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrf_npvt_64(handle, m, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetrf_npvt_batched`].
pub unsafe fn rocsolver_sgetrf_npvt_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrf_npvt_batched(handle, m, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_sgetrf_npvt_batched_64`].
pub unsafe fn rocsolver_sgetrf_npvt_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrf_npvt_batched_64(handle, m, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetrf_npvt_strided_batched`].
pub unsafe fn rocsolver_sgetrf_npvt_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrf_npvt_strided_batched(handle, m, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_sgetrf_npvt_strided_batched_64`].
pub unsafe fn rocsolver_sgetrf_npvt_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrf_npvt_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetrf_strided_batched`].
pub unsafe fn rocsolver_sgetrf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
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
/// Thin wrapper over [`sys::rocsolver_sgetrf_strided_batched_64`].
pub unsafe fn rocsolver_sgetrf_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrf_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri`].
pub unsafe fn rocsolver_sgetri(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetri(handle, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_batched`].
pub unsafe fn rocsolver_sgetri_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetri_batched(handle, n, A, lda, ipiv, strideP, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_npvt`].
pub unsafe fn rocsolver_sgetri_npvt(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetri_npvt(handle, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_npvt_batched`].
pub unsafe fn rocsolver_sgetri_npvt_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetri_npvt_batched(handle, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_npvt_outofplace`].
pub unsafe fn rocsolver_sgetri_npvt_outofplace(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    C: *mut f32,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetri_npvt_outofplace(handle, n, A, lda, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_npvt_outofplace_batched`].
pub unsafe fn rocsolver_sgetri_npvt_outofplace_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    C: *const *mut f32,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetri_npvt_outofplace_batched(handle, n, A, lda, C, ldc, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_npvt_outofplace_strided_batched`].
pub unsafe fn rocsolver_sgetri_npvt_outofplace_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    C: *mut f32,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetri_npvt_outofplace_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_npvt_strided_batched`].
pub unsafe fn rocsolver_sgetri_npvt_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetri_npvt_strided_batched(handle, n, A, lda, strideA, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_outofplace`].
pub unsafe fn rocsolver_sgetri_outofplace(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    C: *mut f32,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetri_outofplace(handle, n, A, lda, ipiv, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_outofplace_batched`].
pub unsafe fn rocsolver_sgetri_outofplace_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    C: *const *mut f32,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetri_outofplace_batched(
            handle,
            n,
            A,
            lda,
            ipiv,
            strideP,
            C,
            ldc,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_outofplace_strided_batched`].
pub unsafe fn rocsolver_sgetri_outofplace_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    C: *mut f32,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetri_outofplace_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetri_strided_batched`].
pub unsafe fn rocsolver_sgetri_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetri_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetrs`].
pub unsafe fn rocsolver_sgetrs(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrs(handle, trans, n, nrhs, A, lda, ipiv, B, ldb) }.result()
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
/// Thin wrapper over [`sys::rocsolver_sgetrs_64`].
pub unsafe fn rocsolver_sgetrs_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut f32,
    lda: i64,
    ipiv: *const i64,
    B: *mut f32,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrs_64(handle, trans, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sgetrs_batched`].
pub unsafe fn rocsolver_sgetrs_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut f32,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrs_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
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
/// Thin wrapper over [`sys::rocsolver_sgetrs_batched_64`].
pub unsafe fn rocsolver_sgetrs_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *const *mut f32,
    lda: i64,
    ipiv: *const i64,
    strideP: rocblas_stride,
    B: *const *mut f32,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrs_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_sgetrs_npvt`].
pub unsafe fn rocsolver_sgetrs_npvt(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrs_npvt(handle, trans, n, nrhs, A, lda, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_sgetrs_npvt_64`].
pub unsafe fn rocsolver_sgetrs_npvt_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut f32,
    lda: i64,
    B: *mut f32,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sgetrs_npvt_64(handle, trans, n, nrhs, A, lda, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_sgetrs_npvt_batched`].
pub unsafe fn rocsolver_sgetrs_npvt_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrs_npvt_batched(handle, trans, n, nrhs, A, lda, B, ldb, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_sgetrs_npvt_batched_64`].
pub unsafe fn rocsolver_sgetrs_npvt_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *const *mut f32,
    lda: i64,
    B: *const *mut f32,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrs_npvt_batched_64(handle, trans, n, nrhs, A, lda, B, ldb, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_sgetrs_npvt_strided_batched`].
pub unsafe fn rocsolver_sgetrs_npvt_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrs_npvt_strided_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_sgetrs_npvt_strided_batched_64`].
pub unsafe fn rocsolver_sgetrs_npvt_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrs_npvt_strided_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sgetrs_strided_batched`].
pub unsafe fn rocsolver_sgetrs_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *const rocblas_int,
    strideP: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrs_strided_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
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
/// Thin wrapper over [`sys::rocsolver_sgetrs_strided_batched_64`].
pub unsafe fn rocsolver_sgetrs_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *const i64,
    strideP: rocblas_stride,
    B: *mut f32,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sgetrs_strided_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_slabrd`].
pub unsafe fn rocsolver_slabrd(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut f32,
    taup: *mut f32,
    X: *mut f32,
    ldx: rocblas_int,
    Y: *mut f32,
    ldy: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slabrd(handle, m, n, k, A, lda, D, E, tauq, taup, X, ldx, Y, ldy) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_slange`].
pub unsafe fn rocsolver_slange(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    norm: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slange(handle, norm_type, m, n, A, lda, norm) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_slange_64`].
pub unsafe fn rocsolver_slange_64(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    m: i64,
    n: i64,
    A: *mut f32,
    lda: i64,
    norm: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slange_64(handle, norm_type, m, n, A, lda, norm) }.result()
}
/// Thin wrapper over [`sys::rocsolver_slarf`].
pub unsafe fn rocsolver_slarf(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    x: *mut f32,
    incx: rocblas_int,
    alpha: *const f32,
    A: *mut f32,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slarf(handle, side, m, n, x, incx, alpha, A, lda) }.result()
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
/// Thin wrapper over [`sys::rocsolver_slarf_64`].
pub unsafe fn rocsolver_slarf_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    x: *mut f32,
    incx: i64,
    alpha: *const f32,
    A: *mut f32,
    lda: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slarf_64(handle, side, m, n, x, incx, alpha, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_slarfb`].
pub unsafe fn rocsolver_slarfb(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    direct: rocblas_direct,
    storev: rocblas_storev,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    V: *mut f32,
    ldv: rocblas_int,
    T: *mut f32,
    ldt: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_slarfb(
            handle, side, trans, direct, storev, m, n, k, V, ldv, T, ldt, A, lda,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_slarfg`].
pub unsafe fn rocsolver_slarfg(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *mut f32,
    x: *mut f32,
    incx: rocblas_int,
    tau: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slarfg(handle, n, alpha, x, incx, tau) }.result()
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
/// Thin wrapper over [`sys::rocsolver_slarfg_64`].
pub unsafe fn rocsolver_slarfg_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *mut f32,
    x: *mut f32,
    incx: i64,
    tau: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slarfg_64(handle, n, alpha, x, incx, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_slarft`].
pub unsafe fn rocsolver_slarft(
    handle: rocblas_handle,
    direct: rocblas_direct,
    storev: rocblas_storev,
    n: rocblas_int,
    k: rocblas_int,
    V: *mut f32,
    ldv: rocblas_int,
    tau: *mut f32,
    T: *mut f32,
    ldt: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slarft(handle, direct, storev, n, k, V, ldv, tau, T, ldt) }.result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_slarft_64`].
pub unsafe fn rocsolver_slarft_64(
    handle: rocblas_handle,
    direct: rocblas_direct,
    storev: rocblas_storev,
    n: i64,
    k: i64,
    V: *mut f32,
    ldv: i64,
    tau: *mut f32,
    T: *mut f32,
    ldt: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slarft_64(handle, direct, storev, n, k, V, ldv, tau, T, ldt) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_slasr`].
pub unsafe fn rocsolver_slasr(
    handle: rocblas_handle,
    side: rocblas_side,
    pivot: rocblas_pivot,
    direct: rocblas_direct,
    m: rocblas_int,
    n: rocblas_int,
    C: *mut f32,
    S: *mut f32,
    A: *mut f32,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slasr(handle, side, pivot, direct, m, n, C, S, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_slaswp`].
pub unsafe fn rocsolver_slaswp(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    k1: rocblas_int,
    k2: rocblas_int,
    ipiv: *const rocblas_int,
    incp: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slaswp(handle, n, A, lda, k1, k2, ipiv, incp) }.result()
}
/// Thin wrapper over [`sys::rocsolver_slasyf`].
pub unsafe fn rocsolver_slasyf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nb: rocblas_int,
    kb: *mut rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slasyf(handle, uplo, n, nb, kb, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_slatrd`].
pub unsafe fn rocsolver_slatrd(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    E: *mut f32,
    tau: *mut f32,
    W: *mut f32,
    ldw: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slatrd(handle, uplo, n, k, A, lda, E, tau, W, ldw) }.result()
}
/// Thin wrapper over [`sys::rocsolver_slauum`].
pub unsafe fn rocsolver_slauum(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_slauum(handle, uplo, n, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorg2l`].
pub unsafe fn rocsolver_sorg2l(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorg2l(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorg2r`].
pub unsafe fn rocsolver_sorg2r(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorg2r(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorgbr`].
pub unsafe fn rocsolver_sorgbr(
    handle: rocblas_handle,
    storev: rocblas_storev,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorgbr(handle, storev, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorgl2`].
pub unsafe fn rocsolver_sorgl2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorgl2(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorglq`].
pub unsafe fn rocsolver_sorglq(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorglq(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorgql`].
pub unsafe fn rocsolver_sorgql(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorgql(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorgqr`].
pub unsafe fn rocsolver_sorgqr(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorgqr(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorgtr`].
pub unsafe fn rocsolver_sorgtr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorgtr(handle, uplo, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorm2l`].
pub unsafe fn rocsolver_sorm2l(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorm2l(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sorm2r`].
pub unsafe fn rocsolver_sorm2r(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorm2r(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sormbr`].
pub unsafe fn rocsolver_sormbr(
    handle: rocblas_handle,
    storev: rocblas_storev,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sormbr(handle, storev, side, trans, m, n, k, A, lda, ipiv, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_sorml2`].
pub unsafe fn rocsolver_sorml2(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sorml2(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sormlq`].
pub unsafe fn rocsolver_sormlq(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sormlq(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sormql`].
pub unsafe fn rocsolver_sormql(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sormql(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sormqr`].
pub unsafe fn rocsolver_sormqr(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sormqr(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sormtr`].
pub unsafe fn rocsolver_sormtr(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sormtr(handle, side, uplo, trans, m, n, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sposv`].
pub unsafe fn rocsolver_sposv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sposv(handle, uplo, n, nrhs, A, lda, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sposv_batched`].
pub unsafe fn rocsolver_sposv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sposv_batched(handle, uplo, n, nrhs, A, lda, B, ldb, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sposv_strided_batched`].
pub unsafe fn rocsolver_sposv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sposv_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_spotf2`].
pub unsafe fn rocsolver_spotf2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotf2(handle, uplo, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_spotf2_64`].
pub unsafe fn rocsolver_spotf2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f32,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotf2_64(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_spotf2_batched`].
pub unsafe fn rocsolver_spotf2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotf2_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_spotf2_batched_64`].
pub unsafe fn rocsolver_spotf2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotf2_batched_64(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_spotf2_strided_batched`].
pub unsafe fn rocsolver_spotf2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_spotf2_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_spotf2_strided_batched_64`].
pub unsafe fn rocsolver_spotf2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_spotf2_strided_batched_64(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_spotrf`].
pub unsafe fn rocsolver_spotrf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotrf(handle, uplo, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_spotrf_64`].
pub unsafe fn rocsolver_spotrf_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f32,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotrf_64(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_spotrf_batched`].
pub unsafe fn rocsolver_spotrf_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotrf_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_spotrf_batched_64`].
pub unsafe fn rocsolver_spotrf_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotrf_batched_64(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_spotrf_strided_batched`].
pub unsafe fn rocsolver_spotrf_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_spotrf_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_spotrf_strided_batched_64`].
pub unsafe fn rocsolver_spotrf_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_spotrf_strided_batched_64(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_spotri`].
pub unsafe fn rocsolver_spotri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotri(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_spotri_batched`].
pub unsafe fn rocsolver_spotri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotri_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_spotri_strided_batched`].
pub unsafe fn rocsolver_spotri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_spotri_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_spotrs`].
pub unsafe fn rocsolver_spotrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotrs(handle, uplo, n, nrhs, A, lda, B, ldb) }.result()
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
/// Thin wrapper over [`sys::rocsolver_spotrs_64`].
pub unsafe fn rocsolver_spotrs_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut f32,
    lda: i64,
    B: *mut f32,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotrs_64(handle, uplo, n, nrhs, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_spotrs_batched`].
pub unsafe fn rocsolver_spotrs_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotrs_batched(handle, uplo, n, nrhs, A, lda, B, ldb, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_spotrs_batched_64`].
pub unsafe fn rocsolver_spotrs_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *const *mut f32,
    lda: i64,
    B: *const *mut f32,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_spotrs_batched_64(handle, uplo, n, nrhs, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_spotrs_strided_batched`].
pub unsafe fn rocsolver_spotrs_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_spotrs_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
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
/// Thin wrapper over [`sys::rocsolver_spotrs_strided_batched_64`].
pub unsafe fn rocsolver_spotrs_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_spotrs_strided_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sstebz`].
pub unsafe fn rocsolver_sstebz(
    handle: rocblas_handle,
    erange: rocblas_erange,
    eorder: rocblas_eorder,
    n: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    D: *mut f32,
    E: *mut f32,
    nev: *mut rocblas_int,
    nsplit: *mut rocblas_int,
    W: *mut f32,
    iblock: *mut rocblas_int,
    isplit: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_sstebz(
            handle, erange, eorder, n, vl, vu, il, iu, abstol, D, E, nev, nsplit, W, iblock,
            isplit, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_sstedc`].
pub unsafe fn rocsolver_sstedc(
    handle: rocblas_handle,
    evect: rocblas_evect,
    n: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sstedc(handle, evect, n, D, E, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_sstein`].
pub unsafe fn rocsolver_sstein(
    handle: rocblas_handle,
    n: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    iblock: *mut rocblas_int,
    isplit: *mut rocblas_int,
    Z: *mut f32,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_sstein(handle, n, D, E, nev, W, iblock, isplit, Z, ldz, ifail, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_ssteqr`].
pub unsafe fn rocsolver_ssteqr(
    handle: rocblas_handle,
    evect: rocblas_evect,
    n: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    C: *mut f32,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssteqr(handle, evect, n, D, E, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssterf`].
pub unsafe fn rocsolver_ssterf(
    handle: rocblas_handle,
    n: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssterf(handle, n, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssyev`].
pub unsafe fn rocsolver_ssyev(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssyev(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ssyev_64`].
pub unsafe fn rocsolver_ssyev_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f32,
    lda: i64,
    D: *mut f32,
    E: *mut f32,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssyev_64(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssyev_batched`].
pub unsafe fn rocsolver_ssyev_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyev_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ssyev_batched_64`].
pub unsafe fn rocsolver_ssyev_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyev_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyev_strided_batched`].
pub unsafe fn rocsolver_ssyev_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyev_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ssyev_strided_batched_64`].
pub unsafe fn rocsolver_ssyev_strided_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyev_strided_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevd`].
pub unsafe fn rocsolver_ssyevd(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssyevd(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ssyevd_64`].
pub unsafe fn rocsolver_ssyevd_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f32,
    lda: i64,
    D: *mut f32,
    E: *mut f32,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssyevd_64(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevd_batched`].
pub unsafe fn rocsolver_ssyevd_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevd_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ssyevd_batched_64`].
pub unsafe fn rocsolver_ssyevd_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut f32,
    lda: i64,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevd_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevd_strided_batched`].
pub unsafe fn rocsolver_ssyevd_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevd_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_ssyevd_strided_batched_64`].
pub unsafe fn rocsolver_ssyevd_strided_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevd_strided_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevdj`].
pub unsafe fn rocsolver_ssyevdj(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssyevdj(handle, evect, uplo, n, A, lda, D, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevdj_batched`].
pub unsafe fn rocsolver_ssyevdj_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevdj_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevdj_strided_batched`].
pub unsafe fn rocsolver_ssyevdj_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevdj_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            info,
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
/// Thin wrapper over [`sys::rocsolver_ssyevdx`].
pub unsafe fn rocsolver_ssyevdx(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    Z: *mut f32,
    ldz: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevdx(
            handle, evect, erange, uplo, n, A, lda, vl, vu, il, iu, nev, W, Z, ldz, info,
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
/// Thin wrapper over [`sys::rocsolver_ssyevdx_batched`].
pub unsafe fn rocsolver_ssyevdx_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *const *mut f32,
    ldz: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevdx_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_ssyevdx_strided_batched`].
pub unsafe fn rocsolver_ssyevdx_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *mut f32,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevdx_strided_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevj`].
pub unsafe fn rocsolver_ssyevj(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevj(
            handle, esort, evect, uplo, n, A, lda, abstol, residual, max_sweeps, n_sweeps, W, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevj_batched`].
pub unsafe fn rocsolver_ssyevj_batched(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevj_batched(
            handle,
            esort,
            evect,
            uplo,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevj_strided_batched`].
pub unsafe fn rocsolver_ssyevj_strided_batched(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevj_strided_batched(
            handle,
            esort,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevx`].
pub unsafe fn rocsolver_ssyevx(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    Z: *mut f32,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevx(
            handle, evect, erange, uplo, n, A, lda, vl, vu, il, iu, abstol, nev, W, Z, ldz, ifail,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevx_batched`].
pub unsafe fn rocsolver_ssyevx_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *const *mut f32,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevx_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssyevx_strided_batched`].
pub unsafe fn rocsolver_ssyevx_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *mut f32,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssyevx_strided_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygs2`].
pub unsafe fn rocsolver_ssygs2(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssygs2(handle, itype, uplo, n, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssygs2_batched`].
pub unsafe fn rocsolver_ssygs2_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssygs2_batched(handle, itype, uplo, n, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygs2_strided_batched`].
pub unsafe fn rocsolver_ssygs2_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygs2_strided_batched(
            handle,
            itype,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygst`].
pub unsafe fn rocsolver_ssygst(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssygst(handle, itype, uplo, n, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssygst_batched`].
pub unsafe fn rocsolver_ssygst_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssygst_batched(handle, itype, uplo, n, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygst_strided_batched`].
pub unsafe fn rocsolver_ssygst_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygst_strided_batched(
            handle,
            itype,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygv`].
pub unsafe fn rocsolver_ssygv(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssygv(handle, itype, evect, uplo, n, A, lda, B, ldb, D, E, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygv_batched`].
pub unsafe fn rocsolver_ssygv_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygv_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygv_strided_batched`].
pub unsafe fn rocsolver_ssygv_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygv_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvd`].
pub unsafe fn rocsolver_ssygvd(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssygvd(handle, itype, evect, uplo, n, A, lda, B, ldb, D, E, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvd_batched`].
pub unsafe fn rocsolver_ssygvd_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvd_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvd_strided_batched`].
pub unsafe fn rocsolver_ssygvd_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvd_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvdj`].
pub unsafe fn rocsolver_ssygvdj(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    D: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssygvdj(handle, itype, evect, uplo, n, A, lda, B, ldb, D, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvdj_batched`].
pub unsafe fn rocsolver_ssygvdj_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvdj_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvdj_strided_batched`].
pub unsafe fn rocsolver_ssygvdj_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvdj_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            info,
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
/// Thin wrapper over [`sys::rocsolver_ssygvdx`].
pub unsafe fn rocsolver_ssygvdx(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    Z: *mut f32,
    ldz: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvdx(
            handle, itype, evect, erange, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, Z, ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_ssygvdx_batched`].
pub unsafe fn rocsolver_ssygvdx_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *const *mut f32,
    ldz: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvdx_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_ssygvdx_strided_batched`].
pub unsafe fn rocsolver_ssygvdx_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *mut f32,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvdx_strided_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvj`].
pub unsafe fn rocsolver_ssygvj(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvj(
            handle, itype, evect, uplo, n, A, lda, B, ldb, abstol, residual, max_sweeps, n_sweeps,
            W, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvj_batched`].
pub unsafe fn rocsolver_ssygvj_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvj_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvj_strided_batched`].
pub unsafe fn rocsolver_ssygvj_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    abstol: f32,
    residual: *mut f32,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvj_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvx`].
pub unsafe fn rocsolver_ssygvx(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    Z: *mut f32,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvx(
            handle, itype, evect, erange, uplo, n, A, lda, B, ldb, vl, vu, il, iu, abstol, nev, W,
            Z, ldz, ifail, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvx_batched`].
pub unsafe fn rocsolver_ssygvx_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    B: *const *mut f32,
    ldb: rocblas_int,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *const *mut f32,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvx_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssygvx_strided_batched`].
pub unsafe fn rocsolver_ssygvx_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    vl: f32,
    vu: f32,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f32,
    nev: *mut rocblas_int,
    W: *mut f32,
    strideW: rocblas_stride,
    Z: *mut f32,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssygvx_strided_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssytd2`].
pub unsafe fn rocsolver_ssytd2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssytd2(handle, uplo, n, A, lda, D, E, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssytd2_batched`].
pub unsafe fn rocsolver_ssytd2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tau: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytd2_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssytd2_strided_batched`].
pub unsafe fn rocsolver_ssytd2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tau: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytd2_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssytf2`].
pub unsafe fn rocsolver_ssytf2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssytf2(handle, uplo, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssytf2_batched`].
pub unsafe fn rocsolver_ssytf2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytf2_batched(handle, uplo, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssytf2_strided_batched`].
pub unsafe fn rocsolver_ssytf2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytf2_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssytrd`].
pub unsafe fn rocsolver_ssytrd(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut f32,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssytrd(handle, uplo, n, A, lda, D, E, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssytrd_batched`].
pub unsafe fn rocsolver_ssytrd_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tau: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytrd_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssytrd_strided_batched`].
pub unsafe fn rocsolver_ssytrd_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f32,
    strideD: rocblas_stride,
    E: *mut f32,
    strideE: rocblas_stride,
    tau: *mut f32,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytrd_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssytrf`].
pub unsafe fn rocsolver_ssytrf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssytrf(handle, uplo, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ssytrf_batched`].
pub unsafe fn rocsolver_ssytrf_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytrf_batched(handle, uplo, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ssytrf_strided_batched`].
pub unsafe fn rocsolver_ssytrf_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytrf_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_ssytrs`].
pub unsafe fn rocsolver_ssytrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssytrs(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_ssytrs`].
pub unsafe fn rocsolver_ssytrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    B: *mut f32,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssytrs(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_ssytrs_64`].
pub unsafe fn rocsolver_ssytrs_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut f32,
    lda: i64,
    ipiv: *mut i64,
    B: *mut f32,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ssytrs_64(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_ssytrs_batched`].
pub unsafe fn rocsolver_ssytrs_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut f32,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytrs_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_ssytrs_batched_64`].
pub unsafe fn rocsolver_ssytrs_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *const *mut f32,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    B: *const *mut f32,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytrs_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_ssytrs_strided_batched`].
pub unsafe fn rocsolver_ssytrs_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *mut f32,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytrs_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_ssytrs_strided_batched_64`].
pub unsafe fn rocsolver_ssytrs_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut f32,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    B: *mut f32,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ssytrs_strided_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_strtri`].
pub unsafe fn rocsolver_strtri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_strtri(handle, uplo, diag, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_strtri_batched`].
pub unsafe fn rocsolver_strtri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *mut f32,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_strtri_batched(handle, uplo, diag, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_strtri_strided_batched`].
pub unsafe fn rocsolver_strtri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *mut f32,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_strtri_strided_batched(
            handle,
            uplo,
            diag,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zbdsqr`].
pub unsafe fn rocsolver_zbdsqr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nv: rocblas_int,
    nu: rocblas_int,
    nc: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zbdsqr(
            handle, uplo, n, nv, nu, nc, D, E, V, ldv, U, ldu, C, ldc, info,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zcholqr`].
pub unsafe fn rocsolver_zcholqr(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    W: *mut rocblas_double_complex,
    ldw: rocblas_int,
    sigma: *mut f64,
    nr: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zcholqr(handle, cholshift, cholnum, m, n, A, lda, W, ldw, sigma, nr) }
        .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zcholqr_64`].
pub unsafe fn rocsolver_zcholqr_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    W: *mut rocblas_double_complex,
    ldw: i64,
    sigma: *mut f64,
    nr: *mut i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zcholqr_64(handle, cholshift, cholnum, m, n, A, lda, W, ldw, sigma, nr)
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zcholqr_batched`].
pub unsafe fn rocsolver_zcholqr_batched(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    W: *mut rocblas_double_complex,
    ldw: rocblas_int,
    strideW: rocblas_stride,
    sigma: *mut f64,
    nr: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zcholqr_batched(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zcholqr_batched_64`].
pub unsafe fn rocsolver_zcholqr_batched_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    W: *mut rocblas_double_complex,
    ldw: i64,
    strideW: rocblas_stride,
    sigma: *mut f64,
    nr: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zcholqr_batched_64(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zcholqr_strided_batched`].
pub unsafe fn rocsolver_zcholqr_strided_batched(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    W: *mut rocblas_double_complex,
    ldw: rocblas_int,
    strideW: rocblas_stride,
    sigma: *mut f64,
    nr: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zcholqr_strided_batched(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            strideA,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zcholqr_strided_batched_64`].
pub unsafe fn rocsolver_zcholqr_strided_batched_64(
    handle: rocblas_handle,
    cholshift: rocsolver_cholqr_shift,
    cholnum: rocblas_int,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    W: *mut rocblas_double_complex,
    ldw: i64,
    strideW: rocblas_stride,
    sigma: *mut f64,
    nr: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zcholqr_strided_batched_64(
            handle,
            cholshift,
            cholnum,
            m,
            n,
            A,
            lda,
            strideA,
            W,
            ldw,
            strideW,
            sigma,
            nr,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgebd2`].
pub unsafe fn rocsolver_zgebd2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut rocblas_double_complex,
    taup: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgebd2(handle, m, n, A, lda, D, E, tauq, taup) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgebd2_batched`].
pub unsafe fn rocsolver_zgebd2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tauq: *mut rocblas_double_complex,
    strideQ: rocblas_stride,
    taup: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgebd2_batched(
            handle,
            m,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgebd2_strided_batched`].
pub unsafe fn rocsolver_zgebd2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tauq: *mut rocblas_double_complex,
    strideQ: rocblas_stride,
    taup: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgebd2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeblttrf_npvt`].
pub unsafe fn rocsolver_zgeblttrf_npvt(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeblttrf_npvt(handle, nb, nblocks, A, lda, B, ldb, C, ldc, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeblttrf_npvt_batched`].
pub unsafe fn rocsolver_zgeblttrf_npvt_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeblttrf_npvt_batched(
            handle,
            nb,
            nblocks,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeblttrf_npvt_interleaved_batched`].
pub unsafe fn rocsolver_zgeblttrf_npvt_interleaved_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut rocblas_double_complex,
    inca: rocblas_int,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    incb: rocblas_int,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut rocblas_double_complex,
    incc: rocblas_int,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeblttrf_npvt_interleaved_batched(
            handle,
            nb,
            nblocks,
            A,
            inca,
            lda,
            strideA,
            B,
            incb,
            ldb,
            strideB,
            C,
            incc,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeblttrf_npvt_strided_batched`].
pub unsafe fn rocsolver_zgeblttrf_npvt_strided_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeblttrf_npvt_strided_batched(
            handle,
            nb,
            nblocks,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeblttrs_npvt`].
pub unsafe fn rocsolver_zgeblttrs_npvt(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    X: *mut rocblas_double_complex,
    ldx: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeblttrs_npvt(handle, nb, nblocks, nrhs, A, lda, B, ldb, C, ldc, X, ldx)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeblttrs_npvt_batched`].
pub unsafe fn rocsolver_zgeblttrs_npvt_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    X: *const *mut rocblas_double_complex,
    ldx: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeblttrs_npvt_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            lda,
            B,
            ldb,
            C,
            ldc,
            X,
            ldx,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeblttrs_npvt_interleaved_batched`].
pub unsafe fn rocsolver_zgeblttrs_npvt_interleaved_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    inca: rocblas_int,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    incb: rocblas_int,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut rocblas_double_complex,
    incc: rocblas_int,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    X: *mut rocblas_double_complex,
    incx: rocblas_int,
    ldx: rocblas_int,
    strideX: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeblttrs_npvt_interleaved_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            inca,
            lda,
            strideA,
            B,
            incb,
            ldb,
            strideB,
            C,
            incc,
            ldc,
            strideC,
            X,
            incx,
            ldx,
            strideX,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeblttrs_npvt_strided_batched`].
pub unsafe fn rocsolver_zgeblttrs_npvt_strided_batched(
    handle: rocblas_handle,
    nb: rocblas_int,
    nblocks: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    X: *mut rocblas_double_complex,
    ldx: rocblas_int,
    strideX: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeblttrs_npvt_strided_batched(
            handle,
            nb,
            nblocks,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            C,
            ldc,
            strideC,
            X,
            ldx,
            strideX,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgebrd`].
pub unsafe fn rocsolver_zgebrd(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut rocblas_double_complex,
    taup: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgebrd(handle, m, n, A, lda, D, E, tauq, taup) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgebrd_batched`].
pub unsafe fn rocsolver_zgebrd_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tauq: *mut rocblas_double_complex,
    strideQ: rocblas_stride,
    taup: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgebrd_batched(
            handle,
            m,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgebrd_strided_batched`].
pub unsafe fn rocsolver_zgebrd_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tauq: *mut rocblas_double_complex,
    strideQ: rocblas_stride,
    taup: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgebrd_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tauq,
            strideQ,
            taup,
            strideP,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_zgecon`].
pub unsafe fn rocsolver_zgecon(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    anorm: *const f64,
    rcond: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgecon(handle, norm_type, n, A, lda, anorm, rcond) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_zgecon_64`].
pub unsafe fn rocsolver_zgecon_64(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    anorm: *const f64,
    rcond: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgecon_64(handle, norm_type, n, A, lda, anorm, rcond) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_zgeev`].
pub unsafe fn rocsolver_zgeev(
    handle: rocblas_handle,
    jobvl: rocblas_evect,
    jobvr: rocblas_evect,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    w: *mut rocblas_double_complex,
    VL: *mut rocblas_double_complex,
    ldvl: rocblas_int,
    VR: *mut rocblas_double_complex,
    ldvr: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeev(handle, jobvl, jobvr, n, A, lda, w, VL, ldvl, VR, ldvr, info) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_zgehd2`].
pub unsafe fn rocsolver_zgehd2(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    tau: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgehd2(handle, n, ilo, ihi, A, lda, tau) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_zgehd2_batched`].
pub unsafe fn rocsolver_zgehd2_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    tau: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgehd2_batched(handle, n, ilo, ihi, A, lda, tau, strideP, batch_count) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_zgehd2_strided_batched`].
pub unsafe fn rocsolver_zgehd2_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    tau: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgehd2_strided_batched(
            handle,
            n,
            ilo,
            ihi,
            A,
            lda,
            strideA,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_zgehrd`].
pub unsafe fn rocsolver_zgehrd(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    tau: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgehrd(handle, n, ilo, ihi, A, lda, tau) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_zgehrd_batched`].
pub unsafe fn rocsolver_zgehrd_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    tau: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgehrd_batched(handle, n, ilo, ihi, A, lda, tau, strideP, batch_count) }
        .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocsolver_zgehrd_strided_batched`].
pub unsafe fn rocsolver_zgehrd_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    ilo: rocblas_int,
    ihi: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    tau: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgehrd_strided_batched(
            handle,
            n,
            ilo,
            ihi,
            A,
            lda,
            strideA,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgelq2`].
pub unsafe fn rocsolver_zgelq2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgelq2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgelq2_batched`].
pub unsafe fn rocsolver_zgelq2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgelq2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgelq2_strided_batched`].
pub unsafe fn rocsolver_zgelq2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgelq2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgelqf`].
pub unsafe fn rocsolver_zgelqf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgelqf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgelqf_batched`].
pub unsafe fn rocsolver_zgelqf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgelqf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgelqf_strided_batched`].
pub unsafe fn rocsolver_zgelqf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgelqf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgels`].
pub unsafe fn rocsolver_zgels(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgels(handle, trans, m, n, nrhs, A, lda, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgels_batched`].
pub unsafe fn rocsolver_zgels_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgels_batched(handle, trans, m, n, nrhs, A, lda, B, ldb, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgels_strided_batched`].
pub unsafe fn rocsolver_zgels_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgels_strided_batched(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeql2`].
pub unsafe fn rocsolver_zgeql2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeql2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgeql2_batched`].
pub unsafe fn rocsolver_zgeql2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeql2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeql2_strided_batched`].
pub unsafe fn rocsolver_zgeql2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeql2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeqlf`].
pub unsafe fn rocsolver_zgeqlf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqlf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgeqlf_batched`].
pub unsafe fn rocsolver_zgeqlf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqlf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeqlf_strided_batched`].
pub unsafe fn rocsolver_zgeqlf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeqlf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeqr2`].
pub unsafe fn rocsolver_zgeqr2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqr2(handle, m, n, A, lda, ipiv) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zgeqr2_64`].
pub unsafe fn rocsolver_zgeqr2_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqr2_64(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgeqr2_batched`].
pub unsafe fn rocsolver_zgeqr2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqr2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_zgeqr2_batched_64`].
pub unsafe fn rocsolver_zgeqr2_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqr2_batched_64(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeqr2_strided_batched`].
pub unsafe fn rocsolver_zgeqr2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeqr2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
/// Thin wrapper over [`sys::rocsolver_zgeqr2_strided_batched_64`].
pub unsafe fn rocsolver_zgeqr2_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeqr2_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeqrf`].
pub unsafe fn rocsolver_zgeqrf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqrf(handle, m, n, A, lda, ipiv) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zgeqrf_64`].
pub unsafe fn rocsolver_zgeqrf_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqrf_64(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgeqrf_batched`].
pub unsafe fn rocsolver_zgeqrf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqrf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_zgeqrf_batched_64`].
pub unsafe fn rocsolver_zgeqrf_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgeqrf_batched_64(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgeqrf_strided_batched`].
pub unsafe fn rocsolver_zgeqrf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeqrf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
/// Thin wrapper over [`sys::rocsolver_zgeqrf_strided_batched_64`].
pub unsafe fn rocsolver_zgeqrf_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgeqrf_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgerq2`].
pub unsafe fn rocsolver_zgerq2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgerq2(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgerq2_batched`].
pub unsafe fn rocsolver_zgerq2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgerq2_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgerq2_strided_batched`].
pub unsafe fn rocsolver_zgerq2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgerq2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgerqf`].
pub unsafe fn rocsolver_zgerqf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgerqf(handle, m, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgerqf_batched`].
pub unsafe fn rocsolver_zgerqf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgerqf_batched(handle, m, n, A, lda, ipiv, strideP, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgerqf_strided_batched`].
pub unsafe fn rocsolver_zgerqf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgerqf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_zgesdd`].
pub unsafe fn rocsolver_zgesdd(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    S: *mut f64,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesdd(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            info,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_zgesdd_batched`].
pub unsafe fn rocsolver_zgesdd_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesdd_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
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
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_zgesdd_strided_batched`].
pub unsafe fn rocsolver_zgesdd_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesdd_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesv`].
pub unsafe fn rocsolver_zgesv(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgesv(handle, n, nrhs, A, lda, ipiv, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgesv_batched`].
pub unsafe fn rocsolver_zgesv_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesv_batched(
            handle,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesv_strided_batched`].
pub unsafe fn rocsolver_zgesv_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesv_strided_batched(
            handle,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesvd`].
pub unsafe fn rocsolver_zgesvd(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    S: *mut f64,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    E: *mut f64,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesvd(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            E,
            fast_alg,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesvd_batched`].
pub unsafe fn rocsolver_zgesvd_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesvd_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            E,
            strideE,
            fast_alg,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesvd_strided_batched`].
pub unsafe fn rocsolver_zgesvd_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    fast_alg: rocblas_workmode,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesvd_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            E,
            strideE,
            fast_alg,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesvdj`].
pub unsafe fn rocsolver_zgesvdj(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f64,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesvdj(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            U,
            ldu,
            V,
            ldv,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesvdj_batched`].
pub unsafe fn rocsolver_zgesvdj_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesvdj_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesvdj_strided_batched`].
pub unsafe fn rocsolver_zgesvdj_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesvdj_strided_batched(
            handle,
            left_svect,
            right_svect,
            m,
            n,
            A,
            lda,
            strideA,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesvdx`].
pub unsafe fn rocsolver_zgesvdx(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f64,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesvdx(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            U,
            ldu,
            V,
            ldv,
            ifail,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesvdx_batched`].
pub unsafe fn rocsolver_zgesvdx_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesvdx_batched(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgesvdx_strided_batched`].
pub unsafe fn rocsolver_zgesvdx_strided_batched(
    handle: rocblas_handle,
    left_svect: rocblas_svect,
    right_svect: rocblas_svect,
    srange: rocblas_srange,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nsv: *mut rocblas_int,
    S: *mut f64,
    strideS: rocblas_stride,
    U: *mut rocblas_double_complex,
    ldu: rocblas_int,
    strideU: rocblas_stride,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    strideV: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgesvdx_strided_batched(
            handle,
            left_svect,
            right_svect,
            srange,
            m,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            nsv,
            S,
            strideS,
            U,
            ldu,
            strideU,
            V,
            ldv,
            strideV,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetf2`].
pub unsafe fn rocsolver_zgetf2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetf2(handle, m, n, A, lda, ipiv, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zgetf2_64`].
pub unsafe fn rocsolver_zgetf2_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetf2_64(handle, m, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetf2_batched`].
pub unsafe fn rocsolver_zgetf2_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetf2_batched(handle, m, n, A, lda, ipiv, strideP, info, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_zgetf2_batched_64`].
pub unsafe fn rocsolver_zgetf2_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetf2_batched_64(handle, m, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetf2_npvt`].
pub unsafe fn rocsolver_zgetf2_npvt(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetf2_npvt(handle, m, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zgetf2_npvt_64`].
pub unsafe fn rocsolver_zgetf2_npvt_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetf2_npvt_64(handle, m, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetf2_npvt_batched`].
pub unsafe fn rocsolver_zgetf2_npvt_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetf2_npvt_batched(handle, m, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zgetf2_npvt_batched_64`].
pub unsafe fn rocsolver_zgetf2_npvt_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetf2_npvt_batched_64(handle, m, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetf2_npvt_strided_batched`].
pub unsafe fn rocsolver_zgetf2_npvt_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetf2_npvt_strided_batched(handle, m, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_zgetf2_npvt_strided_batched_64`].
pub unsafe fn rocsolver_zgetf2_npvt_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetf2_npvt_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetf2_strided_batched`].
pub unsafe fn rocsolver_zgetf2_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetf2_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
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
/// Thin wrapper over [`sys::rocsolver_zgetf2_strided_batched_64`].
pub unsafe fn rocsolver_zgetf2_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetf2_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetrf`].
pub unsafe fn rocsolver_zgetrf(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrf(handle, m, n, A, lda, ipiv, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zgetrf_64`].
pub unsafe fn rocsolver_zgetrf_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrf_64(handle, m, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetrf_batched`].
pub unsafe fn rocsolver_zgetrf_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrf_batched(handle, m, n, A, lda, ipiv, strideP, info, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_zgetrf_batched_64`].
pub unsafe fn rocsolver_zgetrf_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrf_batched_64(handle, m, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetrf_npvt`].
pub unsafe fn rocsolver_zgetrf_npvt(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrf_npvt(handle, m, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zgetrf_npvt_64`].
pub unsafe fn rocsolver_zgetrf_npvt_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrf_npvt_64(handle, m, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetrf_npvt_batched`].
pub unsafe fn rocsolver_zgetrf_npvt_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrf_npvt_batched(handle, m, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zgetrf_npvt_batched_64`].
pub unsafe fn rocsolver_zgetrf_npvt_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrf_npvt_batched_64(handle, m, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetrf_npvt_strided_batched`].
pub unsafe fn rocsolver_zgetrf_npvt_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrf_npvt_strided_batched(handle, m, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_zgetrf_npvt_strided_batched_64`].
pub unsafe fn rocsolver_zgetrf_npvt_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrf_npvt_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetrf_strided_batched`].
pub unsafe fn rocsolver_zgetrf_strided_batched(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrf_strided_batched(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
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
/// Thin wrapper over [`sys::rocsolver_zgetrf_strided_batched_64`].
pub unsafe fn rocsolver_zgetrf_strided_batched_64(
    handle: rocblas_handle,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrf_strided_batched_64(
            handle,
            m,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri`].
pub unsafe fn rocsolver_zgetri(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetri(handle, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_batched`].
pub unsafe fn rocsolver_zgetri_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetri_batched(handle, n, A, lda, ipiv, strideP, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_npvt`].
pub unsafe fn rocsolver_zgetri_npvt(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetri_npvt(handle, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_npvt_batched`].
pub unsafe fn rocsolver_zgetri_npvt_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetri_npvt_batched(handle, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_npvt_outofplace`].
pub unsafe fn rocsolver_zgetri_npvt_outofplace(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetri_npvt_outofplace(handle, n, A, lda, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_npvt_outofplace_batched`].
pub unsafe fn rocsolver_zgetri_npvt_outofplace_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetri_npvt_outofplace_batched(handle, n, A, lda, C, ldc, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_npvt_outofplace_strided_batched`].
pub unsafe fn rocsolver_zgetri_npvt_outofplace_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetri_npvt_outofplace_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_npvt_strided_batched`].
pub unsafe fn rocsolver_zgetri_npvt_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetri_npvt_strided_batched(handle, n, A, lda, strideA, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_outofplace`].
pub unsafe fn rocsolver_zgetri_outofplace(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetri_outofplace(handle, n, A, lda, ipiv, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_outofplace_batched`].
pub unsafe fn rocsolver_zgetri_outofplace_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    C: *const *mut rocblas_double_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetri_outofplace_batched(
            handle,
            n,
            A,
            lda,
            ipiv,
            strideP,
            C,
            ldc,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_outofplace_strided_batched`].
pub unsafe fn rocsolver_zgetri_outofplace_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    strideC: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetri_outofplace_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            C,
            ldc,
            strideC,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetri_strided_batched`].
pub unsafe fn rocsolver_zgetri_strided_batched(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetri_strided_batched(
            handle,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetrs`].
pub unsafe fn rocsolver_zgetrs(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrs(handle, trans, n, nrhs, A, lda, ipiv, B, ldb) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zgetrs_64`].
pub unsafe fn rocsolver_zgetrs_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    ipiv: *const i64,
    B: *mut rocblas_double_complex,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrs_64(handle, trans, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zgetrs_batched`].
pub unsafe fn rocsolver_zgetrs_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrs_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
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
/// Thin wrapper over [`sys::rocsolver_zgetrs_batched_64`].
pub unsafe fn rocsolver_zgetrs_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    ipiv: *const i64,
    strideP: rocblas_stride,
    B: *const *mut rocblas_double_complex,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrs_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_zgetrs_npvt`].
pub unsafe fn rocsolver_zgetrs_npvt(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrs_npvt(handle, trans, n, nrhs, A, lda, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_zgetrs_npvt_64`].
pub unsafe fn rocsolver_zgetrs_npvt_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    B: *mut rocblas_double_complex,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zgetrs_npvt_64(handle, trans, n, nrhs, A, lda, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_zgetrs_npvt_batched`].
pub unsafe fn rocsolver_zgetrs_npvt_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrs_npvt_batched(handle, trans, n, nrhs, A, lda, B, ldb, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_zgetrs_npvt_batched_64`].
pub unsafe fn rocsolver_zgetrs_npvt_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    B: *const *mut rocblas_double_complex,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrs_npvt_batched_64(handle, trans, n, nrhs, A, lda, B, ldb, batch_count)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_zgetrs_npvt_strided_batched`].
pub unsafe fn rocsolver_zgetrs_npvt_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrs_npvt_strided_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_zgetrs_npvt_strided_batched_64`].
pub unsafe fn rocsolver_zgetrs_npvt_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrs_npvt_strided_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zgetrs_strided_batched`].
pub unsafe fn rocsolver_zgetrs_strided_batched(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *const rocblas_int,
    strideP: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrs_strided_batched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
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
/// Thin wrapper over [`sys::rocsolver_zgetrs_strided_batched_64`].
pub unsafe fn rocsolver_zgetrs_strided_batched_64(
    handle: rocblas_handle,
    trans: rocblas_operation,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *const i64,
    strideP: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zgetrs_strided_batched_64(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheev`].
pub unsafe fn rocsolver_zheev(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zheev(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zheev_64`].
pub unsafe fn rocsolver_zheev_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    D: *mut f64,
    E: *mut f64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zheev_64(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zheev_batched`].
pub unsafe fn rocsolver_zheev_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheev_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zheev_batched_64`].
pub unsafe fn rocsolver_zheev_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheev_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheev_strided_batched`].
pub unsafe fn rocsolver_zheev_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheev_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zheev_strided_batched_64`].
pub unsafe fn rocsolver_zheev_strided_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheev_strided_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevd`].
pub unsafe fn rocsolver_zheevd(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zheevd(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zheevd_64`].
pub unsafe fn rocsolver_zheevd_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    D: *mut f64,
    E: *mut f64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zheevd_64(handle, evect, uplo, n, A, lda, D, E, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zheevd_batched`].
pub unsafe fn rocsolver_zheevd_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevd_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zheevd_batched_64`].
pub unsafe fn rocsolver_zheevd_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevd_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevd_strided_batched`].
pub unsafe fn rocsolver_zheevd_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevd_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zheevd_strided_batched_64`].
pub unsafe fn rocsolver_zheevd_strided_batched_64(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevd_strided_batched_64(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevdj`].
pub unsafe fn rocsolver_zheevdj(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zheevdj(handle, evect, uplo, n, A, lda, D, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zheevdj_batched`].
pub unsafe fn rocsolver_zheevdj_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevdj_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevdj_strided_batched`].
pub unsafe fn rocsolver_zheevdj_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevdj_strided_batched(
            handle,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            info,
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
/// Thin wrapper over [`sys::rocsolver_zheevdx`].
pub unsafe fn rocsolver_zheevdx(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    Z: *mut rocblas_double_complex,
    ldz: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevdx(
            handle, evect, erange, uplo, n, A, lda, vl, vu, il, iu, nev, W, Z, ldz, info,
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
/// Thin wrapper over [`sys::rocsolver_zheevdx_batched`].
pub unsafe fn rocsolver_zheevdx_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *const *mut rocblas_double_complex,
    ldz: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevdx_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_zheevdx_strided_batched`].
pub unsafe fn rocsolver_zheevdx_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *mut rocblas_double_complex,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevdx_strided_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevj`].
pub unsafe fn rocsolver_zheevj(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevj(
            handle, esort, evect, uplo, n, A, lda, abstol, residual, max_sweeps, n_sweeps, W, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevj_batched`].
pub unsafe fn rocsolver_zheevj_batched(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevj_batched(
            handle,
            esort,
            evect,
            uplo,
            n,
            A,
            lda,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevj_strided_batched`].
pub unsafe fn rocsolver_zheevj_strided_batched(
    handle: rocblas_handle,
    esort: rocblas_esort,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevj_strided_batched(
            handle,
            esort,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevx`].
pub unsafe fn rocsolver_zheevx(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    Z: *mut rocblas_double_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevx(
            handle, evect, erange, uplo, n, A, lda, vl, vu, il, iu, abstol, nev, W, Z, ldz, ifail,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevx_batched`].
pub unsafe fn rocsolver_zheevx_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *const *mut rocblas_double_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevx_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zheevx_strided_batched`].
pub unsafe fn rocsolver_zheevx_strided_batched(
    handle: rocblas_handle,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *mut rocblas_double_complex,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zheevx_strided_batched(
            handle,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegs2`].
pub unsafe fn rocsolver_zhegs2(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zhegs2(handle, itype, uplo, n, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zhegs2_batched`].
pub unsafe fn rocsolver_zhegs2_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zhegs2_batched(handle, itype, uplo, n, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegs2_strided_batched`].
pub unsafe fn rocsolver_zhegs2_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegs2_strided_batched(
            handle,
            itype,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegst`].
pub unsafe fn rocsolver_zhegst(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zhegst(handle, itype, uplo, n, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zhegst_batched`].
pub unsafe fn rocsolver_zhegst_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zhegst_batched(handle, itype, uplo, n, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegst_strided_batched`].
pub unsafe fn rocsolver_zhegst_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegst_strided_batched(
            handle,
            itype,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegv`].
pub unsafe fn rocsolver_zhegv(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zhegv(handle, itype, evect, uplo, n, A, lda, B, ldb, D, E, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegv_batched`].
pub unsafe fn rocsolver_zhegv_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegv_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegv_strided_batched`].
pub unsafe fn rocsolver_zhegv_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegv_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvd`].
pub unsafe fn rocsolver_zhegvd(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zhegvd(handle, itype, evect, uplo, n, A, lda, B, ldb, D, E, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvd_batched`].
pub unsafe fn rocsolver_zhegvd_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvd_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvd_strided_batched`].
pub unsafe fn rocsolver_zhegvd_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvd_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            E,
            strideE,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvdj`].
pub unsafe fn rocsolver_zhegvdj(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    D: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zhegvdj(handle, itype, evect, uplo, n, A, lda, B, ldb, D, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvdj_batched`].
pub unsafe fn rocsolver_zhegvdj_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvdj_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            D,
            strideD,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvdj_strided_batched`].
pub unsafe fn rocsolver_zhegvdj_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvdj_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            D,
            strideD,
            info,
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
/// Thin wrapper over [`sys::rocsolver_zhegvdx`].
pub unsafe fn rocsolver_zhegvdx(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    Z: *mut rocblas_double_complex,
    ldz: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvdx(
            handle, itype, evect, erange, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, Z, ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_zhegvdx_batched`].
pub unsafe fn rocsolver_zhegvdx_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *const *mut rocblas_double_complex,
    ldz: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvdx_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            info,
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
/// Thin wrapper over [`sys::rocsolver_zhegvdx_strided_batched`].
pub unsafe fn rocsolver_zhegvdx_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *mut rocblas_double_complex,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvdx_strided_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            vl,
            vu,
            il,
            iu,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvj`].
pub unsafe fn rocsolver_zhegvj(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvj(
            handle, itype, evect, uplo, n, A, lda, B, ldb, abstol, residual, max_sweeps, n_sweeps,
            W, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvj_batched`].
pub unsafe fn rocsolver_zhegvj_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvj_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvj_strided_batched`].
pub unsafe fn rocsolver_zhegvj_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    abstol: f64,
    residual: *mut f64,
    max_sweeps: rocblas_int,
    n_sweeps: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvj_strided_batched(
            handle,
            itype,
            evect,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            abstol,
            residual,
            max_sweeps,
            n_sweeps,
            W,
            strideW,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvx`].
pub unsafe fn rocsolver_zhegvx(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    Z: *mut rocblas_double_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvx(
            handle, itype, evect, erange, uplo, n, A, lda, B, ldb, vl, vu, il, iu, abstol, nev, W,
            Z, ldz, ifail, info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvx_batched`].
pub unsafe fn rocsolver_zhegvx_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *const *mut rocblas_double_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvx_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            B,
            ldb,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhegvx_strided_batched`].
pub unsafe fn rocsolver_zhegvx_strided_batched(
    handle: rocblas_handle,
    itype: rocblas_eform,
    evect: rocblas_evect,
    erange: rocblas_erange,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    vl: f64,
    vu: f64,
    il: rocblas_int,
    iu: rocblas_int,
    abstol: f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    strideW: rocblas_stride,
    Z: *mut rocblas_double_complex,
    ldz: rocblas_int,
    strideZ: rocblas_stride,
    ifail: *mut rocblas_int,
    strideF: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhegvx_strided_batched(
            handle,
            itype,
            evect,
            erange,
            uplo,
            n,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            vl,
            vu,
            il,
            iu,
            abstol,
            nev,
            W,
            strideW,
            Z,
            ldz,
            strideZ,
            ifail,
            strideF,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhetd2`].
pub unsafe fn rocsolver_zhetd2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zhetd2(handle, uplo, n, A, lda, D, E, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zhetd2_batched`].
pub unsafe fn rocsolver_zhetd2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tau: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhetd2_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhetd2_strided_batched`].
pub unsafe fn rocsolver_zhetd2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tau: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhetd2_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhetrd`].
pub unsafe fn rocsolver_zhetrd(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zhetrd(handle, uplo, n, A, lda, D, E, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zhetrd_batched`].
pub unsafe fn rocsolver_zhetrd_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tau: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhetrd_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zhetrd_strided_batched`].
pub unsafe fn rocsolver_zhetrd_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    D: *mut f64,
    strideD: rocblas_stride,
    E: *mut f64,
    strideE: rocblas_stride,
    tau: *mut rocblas_double_complex,
    strideP: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zhetrd_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            D,
            strideD,
            E,
            strideE,
            tau,
            strideP,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zlabrd`].
pub unsafe fn rocsolver_zlabrd(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut rocblas_double_complex,
    taup: *mut rocblas_double_complex,
    X: *mut rocblas_double_complex,
    ldx: rocblas_int,
    Y: *mut rocblas_double_complex,
    ldy: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlabrd(handle, m, n, k, A, lda, D, E, tauq, taup, X, ldx, Y, ldy) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zlacgv`].
pub unsafe fn rocsolver_zlacgv(
    handle: rocblas_handle,
    n: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlacgv(handle, n, x, incx) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zlacgv_64`].
pub unsafe fn rocsolver_zlacgv_64(
    handle: rocblas_handle,
    n: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlacgv_64(handle, n, x, incx) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_zlange`].
pub unsafe fn rocsolver_zlange(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    norm: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlange(handle, norm_type, m, n, A, lda, norm) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_zlange_64`].
pub unsafe fn rocsolver_zlange_64(
    handle: rocblas_handle,
    norm_type: rocsolver_norm_type,
    m: i64,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    norm: *mut f64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlange_64(handle, norm_type, m, n, A, lda, norm) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zlarf`].
pub unsafe fn rocsolver_zlarf(
    handle: rocblas_handle,
    side: rocblas_side,
    m: rocblas_int,
    n: rocblas_int,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    alpha: *const rocblas_double_complex,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlarf(handle, side, m, n, x, incx, alpha, A, lda) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zlarf_64`].
pub unsafe fn rocsolver_zlarf_64(
    handle: rocblas_handle,
    side: rocblas_side,
    m: i64,
    n: i64,
    x: *mut rocblas_double_complex,
    incx: i64,
    alpha: *const rocblas_double_complex,
    A: *mut rocblas_double_complex,
    lda: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlarf_64(handle, side, m, n, x, incx, alpha, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zlarfb`].
pub unsafe fn rocsolver_zlarfb(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    direct: rocblas_direct,
    storev: rocblas_storev,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    T: *mut rocblas_double_complex,
    ldt: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zlarfb(
            handle, side, trans, direct, storev, m, n, k, V, ldv, T, ldt, A, lda,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zlarfg`].
pub unsafe fn rocsolver_zlarfg(
    handle: rocblas_handle,
    n: rocblas_int,
    alpha: *mut rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: rocblas_int,
    tau: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlarfg(handle, n, alpha, x, incx, tau) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zlarfg_64`].
pub unsafe fn rocsolver_zlarfg_64(
    handle: rocblas_handle,
    n: i64,
    alpha: *mut rocblas_double_complex,
    x: *mut rocblas_double_complex,
    incx: i64,
    tau: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlarfg_64(handle, n, alpha, x, incx, tau) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zlarft`].
pub unsafe fn rocsolver_zlarft(
    handle: rocblas_handle,
    direct: rocblas_direct,
    storev: rocblas_storev,
    n: rocblas_int,
    k: rocblas_int,
    V: *mut rocblas_double_complex,
    ldv: rocblas_int,
    tau: *mut rocblas_double_complex,
    T: *mut rocblas_double_complex,
    ldt: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlarft(handle, direct, storev, n, k, V, ldv, tau, T, ldt) }.result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::rocsolver_zlarft_64`].
pub unsafe fn rocsolver_zlarft_64(
    handle: rocblas_handle,
    direct: rocblas_direct,
    storev: rocblas_storev,
    n: i64,
    k: i64,
    V: *mut rocblas_double_complex,
    ldv: i64,
    tau: *mut rocblas_double_complex,
    T: *mut rocblas_double_complex,
    ldt: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlarft_64(handle, direct, storev, n, k, V, ldv, tau, T, ldt) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::rocsolver_zlasr`].
pub unsafe fn rocsolver_zlasr(
    handle: rocblas_handle,
    side: rocblas_side,
    pivot: rocblas_pivot,
    direct: rocblas_direct,
    m: rocblas_int,
    n: rocblas_int,
    C: *mut f64,
    S: *mut f64,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlasr(handle, side, pivot, direct, m, n, C, S, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zlaswp`].
pub unsafe fn rocsolver_zlaswp(
    handle: rocblas_handle,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    k1: rocblas_int,
    k2: rocblas_int,
    ipiv: *const rocblas_int,
    incp: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlaswp(handle, n, A, lda, k1, k2, ipiv, incp) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zlasyf`].
pub unsafe fn rocsolver_zlasyf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nb: rocblas_int,
    kb: *mut rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlasyf(handle, uplo, n, nb, kb, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zlatrd`].
pub unsafe fn rocsolver_zlatrd(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    E: *mut f64,
    tau: *mut rocblas_double_complex,
    W: *mut rocblas_double_complex,
    ldw: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlatrd(handle, uplo, n, k, A, lda, E, tau, W, ldw) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zlauum`].
pub unsafe fn rocsolver_zlauum(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zlauum(handle, uplo, n, A, lda) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zposv`].
pub unsafe fn rocsolver_zposv(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zposv(handle, uplo, n, nrhs, A, lda, B, ldb, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zposv_batched`].
pub unsafe fn rocsolver_zposv_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zposv_batched(handle, uplo, n, nrhs, A, lda, B, ldb, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zposv_strided_batched`].
pub unsafe fn rocsolver_zposv_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zposv_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zpotf2`].
pub unsafe fn rocsolver_zpotf2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotf2(handle, uplo, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zpotf2_64`].
pub unsafe fn rocsolver_zpotf2_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotf2_64(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zpotf2_batched`].
pub unsafe fn rocsolver_zpotf2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotf2_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zpotf2_batched_64`].
pub unsafe fn rocsolver_zpotf2_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotf2_batched_64(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zpotf2_strided_batched`].
pub unsafe fn rocsolver_zpotf2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zpotf2_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_zpotf2_strided_batched_64`].
pub unsafe fn rocsolver_zpotf2_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zpotf2_strided_batched_64(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zpotrf`].
pub unsafe fn rocsolver_zpotrf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotrf(handle, uplo, n, A, lda, info) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zpotrf_64`].
pub unsafe fn rocsolver_zpotrf_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    info: *mut i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotrf_64(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zpotrf_batched`].
pub unsafe fn rocsolver_zpotrf_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotrf_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zpotrf_batched_64`].
pub unsafe fn rocsolver_zpotrf_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotrf_batched_64(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zpotrf_strided_batched`].
pub unsafe fn rocsolver_zpotrf_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zpotrf_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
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
/// Thin wrapper over [`sys::rocsolver_zpotrf_strided_batched_64`].
pub unsafe fn rocsolver_zpotrf_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    info: *mut i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zpotrf_strided_batched_64(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zpotri`].
pub unsafe fn rocsolver_zpotri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotri(handle, uplo, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zpotri_batched`].
pub unsafe fn rocsolver_zpotri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotri_batched(handle, uplo, n, A, lda, info, batch_count) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zpotri_strided_batched`].
pub unsafe fn rocsolver_zpotri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zpotri_strided_batched(handle, uplo, n, A, lda, strideA, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zpotrs`].
pub unsafe fn rocsolver_zpotrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotrs(handle, uplo, n, nrhs, A, lda, B, ldb) }.result()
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
/// Thin wrapper over [`sys::rocsolver_zpotrs_64`].
pub unsafe fn rocsolver_zpotrs_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    B: *mut rocblas_double_complex,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotrs_64(handle, uplo, n, nrhs, A, lda, B, ldb) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zpotrs_batched`].
pub unsafe fn rocsolver_zpotrs_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotrs_batched(handle, uplo, n, nrhs, A, lda, B, ldb, batch_count) }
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
/// Thin wrapper over [`sys::rocsolver_zpotrs_batched_64`].
pub unsafe fn rocsolver_zpotrs_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    B: *const *mut rocblas_double_complex,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zpotrs_batched_64(handle, uplo, n, nrhs, A, lda, B, ldb, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zpotrs_strided_batched`].
pub unsafe fn rocsolver_zpotrs_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zpotrs_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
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
/// Thin wrapper over [`sys::rocsolver_zpotrs_strided_batched_64`].
pub unsafe fn rocsolver_zpotrs_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zpotrs_strided_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zstedc`].
pub unsafe fn rocsolver_zstedc(
    handle: rocblas_handle,
    evect: rocblas_evect,
    n: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zstedc(handle, evect, n, D, E, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zstein`].
pub unsafe fn rocsolver_zstein(
    handle: rocblas_handle,
    n: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    nev: *mut rocblas_int,
    W: *mut f64,
    iblock: *mut rocblas_int,
    isplit: *mut rocblas_int,
    Z: *mut rocblas_double_complex,
    ldz: rocblas_int,
    ifail: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zstein(handle, n, D, E, nev, W, iblock, isplit, Z, ldz, ifail, info) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zsteqr`].
pub unsafe fn rocsolver_zsteqr(
    handle: rocblas_handle,
    evect: rocblas_evect,
    n: rocblas_int,
    D: *mut f64,
    E: *mut f64,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zsteqr(handle, evect, n, D, E, C, ldc, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zsytf2`].
pub unsafe fn rocsolver_zsytf2(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zsytf2(handle, uplo, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zsytf2_batched`].
pub unsafe fn rocsolver_zsytf2_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zsytf2_batched(handle, uplo, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zsytf2_strided_batched`].
pub unsafe fn rocsolver_zsytf2_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zsytf2_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zsytrf`].
pub unsafe fn rocsolver_zsytrf(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zsytrf(handle, uplo, n, A, lda, ipiv, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zsytrf_batched`].
pub unsafe fn rocsolver_zsytrf_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zsytrf_batched(handle, uplo, n, A, lda, ipiv, strideP, info, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zsytrf_strided_batched`].
pub unsafe fn rocsolver_zsytrf_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zsytrf_strided_batched(
            handle,
            uplo,
            n,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            info,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_zsytrs`].
pub unsafe fn rocsolver_zsytrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zsytrs(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::rocsolver_zsytrs`].
pub unsafe fn rocsolver_zsytrs(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *const rocblas_int,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zsytrs(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_zsytrs_64`].
pub unsafe fn rocsolver_zsytrs_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut i64,
    B: *mut rocblas_double_complex,
    ldb: i64,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zsytrs_64(handle, uplo, n, nrhs, A, lda, ipiv, B, ldb) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocsolver_zsytrs_batched`].
pub unsafe fn rocsolver_zsytrs_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *const *mut rocblas_double_complex,
    ldb: rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zsytrs_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_zsytrs_batched_64`].
pub unsafe fn rocsolver_zsytrs_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *const *mut rocblas_double_complex,
    lda: i64,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    B: *const *mut rocblas_double_complex,
    ldb: i64,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zsytrs_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            ipiv,
            strideP,
            B,
            ldb,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_zsytrs_strided_batched`].
pub unsafe fn rocsolver_zsytrs_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    nrhs: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    ipiv: *mut rocblas_int,
    strideP: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: rocblas_int,
    strideB: rocblas_stride,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zsytrs_strided_batched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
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
/// Thin wrapper over [`sys::rocsolver_zsytrs_strided_batched_64`].
pub unsafe fn rocsolver_zsytrs_strided_batched_64(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: i64,
    nrhs: i64,
    A: *mut rocblas_double_complex,
    lda: i64,
    strideA: rocblas_stride,
    ipiv: *mut i64,
    strideP: rocblas_stride,
    B: *mut rocblas_double_complex,
    ldb: i64,
    strideB: rocblas_stride,
    batch_count: i64,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_zsytrs_strided_batched_64(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            strideA,
            ipiv,
            strideP,
            B,
            ldb,
            strideB,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_ztrtri`].
pub unsafe fn rocsolver_ztrtri(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ztrtri(handle, uplo, diag, n, A, lda, info) }.result()
}
/// Thin wrapper over [`sys::rocsolver_ztrtri_batched`].
pub unsafe fn rocsolver_ztrtri_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *const *mut rocblas_double_complex,
    lda: rocblas_int,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_ztrtri_batched(handle, uplo, diag, n, A, lda, info, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_ztrtri_strided_batched`].
pub unsafe fn rocsolver_ztrtri_strided_batched(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    diag: rocblas_diagonal,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    strideA: rocblas_stride,
    info: *mut rocblas_int,
    batch_count: rocblas_int,
) -> RocsolverResult<()> {
    unsafe {
        sys::rocsolver_ztrtri_strided_batched(
            handle,
            uplo,
            diag,
            n,
            A,
            lda,
            strideA,
            info,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::rocsolver_zung2l`].
pub unsafe fn rocsolver_zung2l(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zung2l(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zung2r`].
pub unsafe fn rocsolver_zung2r(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zung2r(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zungbr`].
pub unsafe fn rocsolver_zungbr(
    handle: rocblas_handle,
    storev: rocblas_storev,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zungbr(handle, storev, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zungl2`].
pub unsafe fn rocsolver_zungl2(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zungl2(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zunglq`].
pub unsafe fn rocsolver_zunglq(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zunglq(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zungql`].
pub unsafe fn rocsolver_zungql(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zungql(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zungqr`].
pub unsafe fn rocsolver_zungqr(
    handle: rocblas_handle,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zungqr(handle, m, n, k, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zungtr`].
pub unsafe fn rocsolver_zungtr(
    handle: rocblas_handle,
    uplo: rocblas_fill,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zungtr(handle, uplo, n, A, lda, ipiv) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zunm2l`].
pub unsafe fn rocsolver_zunm2l(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zunm2l(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zunm2r`].
pub unsafe fn rocsolver_zunm2r(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zunm2r(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zunmbr`].
pub unsafe fn rocsolver_zunmbr(
    handle: rocblas_handle,
    storev: rocblas_storev,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zunmbr(handle, storev, side, trans, m, n, k, A, lda, ipiv, C, ldc) }
        .result()
}
/// Thin wrapper over [`sys::rocsolver_zunml2`].
pub unsafe fn rocsolver_zunml2(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zunml2(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zunmlq`].
pub unsafe fn rocsolver_zunmlq(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zunmlq(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zunmql`].
pub unsafe fn rocsolver_zunmql(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zunmql(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zunmqr`].
pub unsafe fn rocsolver_zunmqr(
    handle: rocblas_handle,
    side: rocblas_side,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    k: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zunmqr(handle, side, trans, m, n, k, A, lda, ipiv, C, ldc) }.result()
}
/// Thin wrapper over [`sys::rocsolver_zunmtr`].
pub unsafe fn rocsolver_zunmtr(
    handle: rocblas_handle,
    side: rocblas_side,
    uplo: rocblas_fill,
    trans: rocblas_operation,
    m: rocblas_int,
    n: rocblas_int,
    A: *mut rocblas_double_complex,
    lda: rocblas_int,
    ipiv: *mut rocblas_double_complex,
    C: *mut rocblas_double_complex,
    ldc: rocblas_int,
) -> RocsolverResult<()> {
    unsafe { sys::rocsolver_zunmtr(handle, side, uplo, trans, m, n, A, lda, ipiv, C, ldc) }.result()
}
