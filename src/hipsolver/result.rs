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
pub type HipsolverResult<T> = core::result::Result<T, HipsolverError>;
/// A status code from the library.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HipsolverError(pub sys::hipsolverStatus_t);
impl HipsolverError {
    /// Treats the success variant as `Ok(())`.
    pub fn result(self) -> HipsolverResult<()> {
        if self.0 == sys::hipsolverStatus_t::HIPSOLVER_STATUS_SUCCESS {
            core::result::Result::Ok(())
        } else {
            core::result::Result::Err(self)
        }
    }
    /// The raw status code.
    #[must_use]
    pub fn code(&self) -> sys::hipsolverStatus_t {
        self.0
    }
    /// The status variant name, in words.
    #[must_use]
    pub fn description(&self) -> &'static str {
        match self.0 {
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_SUCCESS => "hipsolver success",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_NOT_INITIALIZED => "hipsolver not initialized",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_ALLOC_FAILED => "hipsolver alloc failed",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_INVALID_VALUE => "hipsolver invalid value",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_MAPPING_ERROR => "hipsolver mapping error",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_EXECUTION_FAILED => {
                "hipsolver execution failed"
            }
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_INTERNAL_ERROR => "hipsolver internal error",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_NOT_SUPPORTED => "hipsolver not supported",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_ARCH_MISMATCH => "hipsolver arch mismatch",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_HANDLE_IS_NULLPTR => {
                "hipsolver handle is nullptr"
            }
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_INVALID_ENUM => "hipsolver invalid enum",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_UNKNOWN => "hipsolver unknown",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_ZERO_PIVOT => "hipsolver zero pivot",
            sys::hipsolverStatus_t::HIPSOLVER_STATUS_MATRIX_TYPE_NOT_SUPPORTED => {
                "hipsolver matrix type not supported"
            }
            _ => "unknown status",
        }
    }
}
impl std::fmt::Debug for HipsolverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}({:?}: {})",
            stringify!(HipsolverError),
            self.0,
            self.description()
        )
    }
}
impl std::fmt::Display for HipsolverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.description())
    }
}
impl std::error::Error for HipsolverError {}
pub(crate) trait StatusExt {
    fn result(self) -> HipsolverResult<()>;
}
impl StatusExt for sys::hipsolverStatus_t {
    fn result(self) -> HipsolverResult<()> {
        HipsolverError(self).result()
    }
}
/// Thin wrapper over [`sys::hipsolverCCgels`].
pub unsafe fn hipsolverCCgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCCgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCCgels_bufferSize`].
pub unsafe fn hipsolverCCgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCCgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverCCgesv`].
pub unsafe fn hipsolverCCgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCCgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCCgesv_bufferSize`].
pub unsafe fn hipsolverCCgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCCgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCEgels`].
pub unsafe fn hipsolverCEgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCEgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCEgels_bufferSize`].
pub unsafe fn hipsolverCEgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCEgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCEgesv`].
pub unsafe fn hipsolverCEgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCEgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCEgesv_bufferSize`].
pub unsafe fn hipsolverCEgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCEgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCKgels`].
pub unsafe fn hipsolverCKgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCKgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCKgels_bufferSize`].
pub unsafe fn hipsolverCKgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCKgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCKgesv`].
pub unsafe fn hipsolverCKgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCKgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCKgesv_bufferSize`].
pub unsafe fn hipsolverCKgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCKgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCYgels`].
pub unsafe fn hipsolverCYgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCYgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCYgels_bufferSize`].
pub unsafe fn hipsolverCYgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCYgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCYgesv`].
pub unsafe fn hipsolverCYgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCYgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverCYgesv_bufferSize`].
pub unsafe fn hipsolverCYgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCYgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgebrd`].
pub unsafe fn hipsolverCgebrd(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut hipFloatComplex,
    taup: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCgebrd(handle, m, n, A, lda, D, E, tauq, taup, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverCgebrd_bufferSize`].
pub unsafe fn hipsolverCgebrd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCgebrd_bufferSize(handle, m, n, lwork) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgelsBatched`].
pub unsafe fn hipsolverCgelsBatched(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    C: *mut *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgelsBatched(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            C,
            ldc,
            work,
            lwork,
            hInfo,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgelsBatched_bufferSize`].
pub unsafe fn hipsolverCgelsBatched_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    C: *mut *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgelsBatched_bufferSize(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            C,
            ldc,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgeqrf`].
pub unsafe fn hipsolverCgeqrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCgeqrf(handle, m, n, A, lda, tau, work, lwork, devInfo) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgeqrfBatched`].
pub unsafe fn hipsolverCgeqrfBatched(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgeqrfBatched(handle, m, n, A, lda, tau, work, lwork, hInfo, batch_count)
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgeqrfBatched_bufferSize`].
pub unsafe fn hipsolverCgeqrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCgeqrfBatched_bufferSize(handle, m, n, A, lda, lwork, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverCgeqrf_bufferSize`].
pub unsafe fn hipsolverCgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCgeqrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverCgesvd`].
pub unsafe fn hipsolverCgesvd(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    rwork: *mut f32,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgesvd(
            handle, jobu, jobv, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, rwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgesvd_bufferSize`].
pub unsafe fn hipsolverCgesvd_bufferSize(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCgesvd_bufferSize(handle, jobu, jobv, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverCgesvdj`].
pub unsafe fn hipsolverCgesvdj(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgesvdj(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgesvdjBatched`].
pub unsafe fn hipsolverCgesvdjBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgesvdjBatched(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgesvdjBatched_bufferSize`].
pub unsafe fn hipsolverCgesvdjBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *const f32,
    U: *const hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *const hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgesvdjBatched_bufferSize(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgesvdj_bufferSize`].
pub unsafe fn hipsolverCgesvdj_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *const f32,
    U: *const hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *const hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgesvdj_bufferSize(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgetrf`].
pub unsafe fn hipsolverCgetrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCgetrf(handle, m, n, A, lda, work, lwork, devIpiv, devInfo) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgetrfBatched`].
pub unsafe fn hipsolverCgetrfBatched(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: usize,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgetrfBatched(
            handle,
            m,
            n,
            A,
            lda,
            work,
            lwork,
            devIpiv,
            strideP,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgetrfBatched_bufferSize`].
pub unsafe fn hipsolverCgetrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgetrfBatched_bufferSize(handle, m, n, A, lda, strideP, lwork, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgetrf_bufferSize`].
pub unsafe fn hipsolverCgetrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCgetrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgetriBatched`].
pub unsafe fn hipsolverCgetriBatched(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    C: *mut *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: usize,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgetriBatched(
            handle,
            n,
            A,
            lda,
            devIpiv,
            strideP,
            C,
            ldc,
            work,
            lwork,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgetriBatched_bufferSize`].
pub unsafe fn hipsolverCgetriBatched_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    C: *mut *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgetriBatched_bufferSize(
            handle,
            n,
            A,
            lda,
            devIpiv,
            strideP,
            C,
            ldc,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgetrs`].
pub unsafe fn hipsolverCgetrs(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgetrs(
            handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgetrsBatched`].
pub unsafe fn hipsolverCgetrsBatched(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    B: *mut *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgetrsBatched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            devIpiv,
            strideP,
            B,
            ldb,
            work,
            lwork,
            hInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverCgetrsBatched_bufferSize`].
pub unsafe fn hipsolverCgetrsBatched_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    B: *mut *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgetrsBatched_bufferSize(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            devIpiv,
            strideP,
            B,
            ldb,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCgetrs_bufferSize`].
pub unsafe fn hipsolverCgetrs_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCgetrs_bufferSize(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCheevd`].
pub unsafe fn hipsolverCheevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCheevd(handle, jobz, uplo, n, A, lda, D, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverCheevd_bufferSize`].
pub unsafe fn hipsolverCheevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCheevd_bufferSize(handle, jobz, uplo, n, A, lda, D, lwork) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsolverCheevdx`].
pub unsafe fn hipsolverCheevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCheevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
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
/// Thin wrapper over [`sys::hipsolverCheevdx_bufferSize`].
pub unsafe fn hipsolverCheevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCheevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCheevj`].
pub unsafe fn hipsolverCheevj(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCheevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCheevjBatched`].
pub unsafe fn hipsolverCheevjBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCheevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCheevjBatched_bufferSize`].
pub unsafe fn hipsolverCheevjBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCheevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCheevj_bufferSize`].
pub unsafe fn hipsolverCheevj_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCheevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverChegvd`].
pub unsafe fn hipsolverChegvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverChegvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverChegvd_bufferSize`].
pub unsafe fn hipsolverChegvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverChegvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsolverChegvdx`].
pub unsafe fn hipsolverChegvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverChegvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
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
/// Thin wrapper over [`sys::hipsolverChegvdx_bufferSize`].
pub unsafe fn hipsolverChegvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverChegvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverChegvj`].
pub unsafe fn hipsolverChegvj(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverChegvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverChegvj_bufferSize`].
pub unsafe fn hipsolverChegvj_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverChegvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverChetrd`].
pub unsafe fn hipsolverChetrd(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverChetrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverChetrd_bufferSize`].
pub unsafe fn hipsolverChetrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverChetrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverCpotrf`].
pub unsafe fn hipsolverCpotrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverCpotrfBatched`].
pub unsafe fn hipsolverCpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCpotrfBatched(handle, uplo, n, A, lda, work, lwork, devInfo, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCpotrfBatched_bufferSize`].
pub unsafe fn hipsolverCpotrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCpotrfBatched_bufferSize(handle, uplo, n, A, lda, lwork, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverCpotrf_bufferSize`].
pub unsafe fn hipsolverCpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverCpotri`].
pub unsafe fn hipsolverCpotri(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverCpotri_bufferSize`].
pub unsafe fn hipsolverCpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverCpotrs`].
pub unsafe fn hipsolverCpotrs(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverCpotrsBatched`].
pub unsafe fn hipsolverCpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCpotrsBatched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            B,
            ldb,
            work,
            lwork,
            devInfo,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCpotrsBatched_bufferSize`].
pub unsafe fn hipsolverCpotrsBatched_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCpotrsBatched_bufferSize(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            B,
            ldb,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCpotrs_bufferSize`].
pub unsafe fn hipsolverCpotrs_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCpotrs_bufferSize(handle, uplo, n, nrhs, A, lda, B, ldb, lwork) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverCreate`].
pub unsafe fn hipsolverCreate(handle: *mut hipsolverHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCreate(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverCreateGesvdjInfo`].
pub unsafe fn hipsolverCreateGesvdjInfo(info: *mut hipsolverGesvdjInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCreateGesvdjInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsolverCreateSyevjInfo`].
pub unsafe fn hipsolverCreateSyevjInfo(info: *mut hipsolverSyevjInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCreateSyevjInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsolverCsytrf`].
pub unsafe fn hipsolverCsytrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverCsytrf_bufferSize`].
pub unsafe fn hipsolverCsytrf_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCsytrf_bufferSize(handle, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverCungbr`].
pub unsafe fn hipsolverCungbr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCungbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverCungbr_bufferSize`].
pub unsafe fn hipsolverCungbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCungbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverCungqr`].
pub unsafe fn hipsolverCungqr(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCungqr(handle, m, n, k, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverCungqr_bufferSize`].
pub unsafe fn hipsolverCungqr_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCungqr_bufferSize(handle, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverCungtr`].
pub unsafe fn hipsolverCungtr(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCungtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverCungtr_bufferSize`].
pub unsafe fn hipsolverCungtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverCungtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverCunmqr`].
pub unsafe fn hipsolverCunmqr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    C: *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCunmqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCunmqr_bufferSize`].
pub unsafe fn hipsolverCunmqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    C: *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCunmqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCunmtr`].
pub unsafe fn hipsolverCunmtr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    C: *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCunmtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverCunmtr_bufferSize`].
pub unsafe fn hipsolverCunmtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    C: *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverCunmtr_bufferSize(handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDBgels`].
pub unsafe fn hipsolverDBgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDBgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDBgels_bufferSize`].
pub unsafe fn hipsolverDBgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDBgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDBgesv`].
pub unsafe fn hipsolverDBgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDBgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDBgesv_bufferSize`].
pub unsafe fn hipsolverDBgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDBgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDDgels`].
pub unsafe fn hipsolverDDgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDDgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDDgels_bufferSize`].
pub unsafe fn hipsolverDDgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDDgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDDgesv`].
pub unsafe fn hipsolverDDgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDDgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDDgesv_bufferSize`].
pub unsafe fn hipsolverDDgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDDgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDHgels`].
pub unsafe fn hipsolverDHgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDHgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDHgels_bufferSize`].
pub unsafe fn hipsolverDHgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDHgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDHgesv`].
pub unsafe fn hipsolverDHgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDHgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDHgesv_bufferSize`].
pub unsafe fn hipsolverDHgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDHgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDSgels`].
pub unsafe fn hipsolverDSgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDSgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDSgels_bufferSize`].
pub unsafe fn hipsolverDSgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDSgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDSgesv`].
pub unsafe fn hipsolverDSgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDSgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDSgesv_bufferSize`].
pub unsafe fn hipsolverDSgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDSgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDXgels`].
pub unsafe fn hipsolverDXgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDXgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDXgels_bufferSize`].
pub unsafe fn hipsolverDXgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDXgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDXgesv`].
pub unsafe fn hipsolverDXgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDXgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDXgesv_bufferSize`].
pub unsafe fn hipsolverDXgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDXgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDestroy`].
pub unsafe fn hipsolverDestroy(handle: hipsolverHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDestroy(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverDestroyGesvdjInfo`].
pub unsafe fn hipsolverDestroyGesvdjInfo(info: hipsolverGesvdjInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDestroyGesvdjInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsolverDestroySyevjInfo`].
pub unsafe fn hipsolverDestroySyevjInfo(info: hipsolverSyevjInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDestroySyevjInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsolverDgebrd`].
pub unsafe fn hipsolverDgebrd(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut f64,
    taup: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDgebrd(handle, m, n, A, lda, D, E, tauq, taup, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDgebrd_bufferSize`].
pub unsafe fn hipsolverDgebrd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDgebrd_bufferSize(handle, m, n, lwork) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgelsBatched`].
pub unsafe fn hipsolverDgelsBatched(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    C: *mut *mut f64,
    ldc: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgelsBatched(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            C,
            ldc,
            work,
            lwork,
            hInfo,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgelsBatched_bufferSize`].
pub unsafe fn hipsolverDgelsBatched_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    C: *mut *mut f64,
    ldc: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgelsBatched_bufferSize(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            C,
            ldc,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDgeqrf`].
pub unsafe fn hipsolverDgeqrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDgeqrf(handle, m, n, A, lda, tau, work, lwork, devInfo) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgeqrfBatched`].
pub unsafe fn hipsolverDgeqrfBatched(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut *mut f64,
    work: *mut f64,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgeqrfBatched(handle, m, n, A, lda, tau, work, lwork, hInfo, batch_count)
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgeqrfBatched_bufferSize`].
pub unsafe fn hipsolverDgeqrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDgeqrfBatched_bufferSize(handle, m, n, A, lda, lwork, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDgeqrf_bufferSize`].
pub unsafe fn hipsolverDgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDgeqrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDgesvd`].
pub unsafe fn hipsolverDgesvd(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut f64,
    ldu: ::std::os::raw::c_int,
    V: *mut f64,
    ldv: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    rwork: *mut f64,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgesvd(
            handle, jobu, jobv, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, rwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDgesvd_bufferSize`].
pub unsafe fn hipsolverDgesvd_bufferSize(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDgesvd_bufferSize(handle, jobu, jobv, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDgesvdj`].
pub unsafe fn hipsolverDgesvdj(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut f64,
    ldu: ::std::os::raw::c_int,
    V: *mut f64,
    ldv: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgesvdj(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDgesvdjBatched`].
pub unsafe fn hipsolverDgesvdjBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut f64,
    ldu: ::std::os::raw::c_int,
    V: *mut f64,
    ldv: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgesvdjBatched(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDgesvdjBatched_bufferSize`].
pub unsafe fn hipsolverDgesvdjBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    S: *const f64,
    U: *const f64,
    ldu: ::std::os::raw::c_int,
    V: *const f64,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgesvdjBatched_bufferSize(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDgesvdj_bufferSize`].
pub unsafe fn hipsolverDgesvdj_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    S: *const f64,
    U: *const f64,
    ldu: ::std::os::raw::c_int,
    V: *const f64,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgesvdj_bufferSize(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDgetrf`].
pub unsafe fn hipsolverDgetrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDgetrf(handle, m, n, A, lda, work, lwork, devIpiv, devInfo) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgetrfBatched`].
pub unsafe fn hipsolverDgetrfBatched(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: usize,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgetrfBatched(
            handle,
            m,
            n,
            A,
            lda,
            work,
            lwork,
            devIpiv,
            strideP,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgetrfBatched_bufferSize`].
pub unsafe fn hipsolverDgetrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgetrfBatched_bufferSize(handle, m, n, A, lda, strideP, lwork, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDgetrf_bufferSize`].
pub unsafe fn hipsolverDgetrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDgetrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgetriBatched`].
pub unsafe fn hipsolverDgetriBatched(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    C: *mut *mut f64,
    ldc: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: usize,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgetriBatched(
            handle,
            n,
            A,
            lda,
            devIpiv,
            strideP,
            C,
            ldc,
            work,
            lwork,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgetriBatched_bufferSize`].
pub unsafe fn hipsolverDgetriBatched_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    C: *mut *mut f64,
    ldc: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgetriBatched_bufferSize(
            handle,
            n,
            A,
            lda,
            devIpiv,
            strideP,
            C,
            ldc,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDgetrs`].
pub unsafe fn hipsolverDgetrs(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgetrs(
            handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgetrsBatched`].
pub unsafe fn hipsolverDgetrsBatched(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    B: *mut *mut f64,
    ldb: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgetrsBatched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            devIpiv,
            strideP,
            B,
            ldb,
            work,
            lwork,
            hInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDgetrsBatched_bufferSize`].
pub unsafe fn hipsolverDgetrsBatched_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    B: *mut *mut f64,
    ldb: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgetrsBatched_bufferSize(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            devIpiv,
            strideP,
            B,
            ldb,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDgetrs_bufferSize`].
pub unsafe fn hipsolverDgetrs_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDgetrs_bufferSize(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCCgels`].
pub unsafe fn hipsolverDnCCgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCCgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCCgels_bufferSize`].
pub unsafe fn hipsolverDnCCgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCCgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCCgesv`].
pub unsafe fn hipsolverDnCCgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCCgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCCgesv_bufferSize`].
pub unsafe fn hipsolverDnCCgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCCgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCEgels`].
pub unsafe fn hipsolverDnCEgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCEgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCEgels_bufferSize`].
pub unsafe fn hipsolverDnCEgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCEgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCEgesv`].
pub unsafe fn hipsolverDnCEgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCEgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCEgesv_bufferSize`].
pub unsafe fn hipsolverDnCEgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCEgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCKgels`].
pub unsafe fn hipsolverDnCKgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCKgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCKgels_bufferSize`].
pub unsafe fn hipsolverDnCKgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCKgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCKgesv`].
pub unsafe fn hipsolverDnCKgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCKgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCKgesv_bufferSize`].
pub unsafe fn hipsolverDnCKgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCKgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCYgels`].
pub unsafe fn hipsolverDnCYgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCYgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCYgels_bufferSize`].
pub unsafe fn hipsolverDnCYgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCYgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCYgesv`].
pub unsafe fn hipsolverDnCYgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCYgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCYgesv_bufferSize`].
pub unsafe fn hipsolverDnCYgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipFloatComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCYgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCgebrd`].
pub unsafe fn hipsolverDnCgebrd(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut hipFloatComplex,
    taup: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgebrd(handle, m, n, A, lda, D, E, tauq, taup, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDnCgebrd_bufferSize`].
pub unsafe fn hipsolverDnCgebrd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgebrd_bufferSize(handle, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCgeqrf`].
pub unsafe fn hipsolverDnCgeqrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgeqrf(handle, m, n, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCgeqrf_bufferSize`].
pub unsafe fn hipsolverDnCgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgeqrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCgesvd`].
pub unsafe fn hipsolverDnCgesvd(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    rwork: *mut f32,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCgesvd(
            handle, jobu, jobv, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, rwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCgesvd_bufferSize`].
pub unsafe fn hipsolverDnCgesvd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgesvd_bufferSize(handle, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCgesvdaStridedBatched`].
pub unsafe fn hipsolverDnCgesvdaStridedBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    rank: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    strideA: ::std::os::raw::c_longlong,
    S: *mut f32,
    strideS: ::std::os::raw::c_longlong,
    U: *mut hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    strideU: ::std::os::raw::c_longlong,
    V: *mut hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    strideV: ::std::os::raw::c_longlong,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    hRnrmF: *mut f64,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCgesvdaStridedBatched(
            handle,
            jobz,
            rank,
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
            work,
            lwork,
            devInfo,
            hRnrmF,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCgesvdaStridedBatched_bufferSize`].
pub unsafe fn hipsolverDnCgesvdaStridedBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    rank: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    strideA: ::std::os::raw::c_longlong,
    S: *const f32,
    strideS: ::std::os::raw::c_longlong,
    U: *const hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    strideU: ::std::os::raw::c_longlong,
    V: *const hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    strideV: ::std::os::raw::c_longlong,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCgesvdaStridedBatched_bufferSize(
            handle,
            jobz,
            rank,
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
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCgesvdj`].
pub unsafe fn hipsolverDnCgesvdj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCgesvdj(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCgesvdjBatched`].
pub unsafe fn hipsolverDnCgesvdjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCgesvdjBatched(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCgesvdjBatched_bufferSize`].
pub unsafe fn hipsolverDnCgesvdjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *const f32,
    U: *const hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *const hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCgesvdjBatched_bufferSize(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCgesvdj_bufferSize`].
pub unsafe fn hipsolverDnCgesvdj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    S: *const f32,
    U: *const hipFloatComplex,
    ldu: ::std::os::raw::c_int,
    V: *const hipFloatComplex,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCgesvdj_bufferSize(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCgetrf`].
pub unsafe fn hipsolverDnCgetrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    devIpiv: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgetrf(handle, m, n, A, lda, work, devIpiv, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCgetrf_bufferSize`].
pub unsafe fn hipsolverDnCgetrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgetrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCgetrs`].
pub unsafe fn hipsolverDnCgetrs(
    handle: hipsolverHandle_t,
    trans: hipblasOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
        .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnCgetrs`].
pub unsafe fn hipsolverDnCgetrs(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCgetrs`].
pub unsafe fn hipsolverDnCgetrs(
    handle: hipsolverHandle_t,
    trans: hipblasOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnCheevd`].
pub unsafe fn hipsolverDnCheevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCheevd(handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCheevd`].
pub unsafe fn hipsolverDnCheevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCheevd(handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnCheevd_bufferSize`].
pub unsafe fn hipsolverDnCheevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCheevd_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCheevd_bufferSize`].
pub unsafe fn hipsolverDnCheevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCheevd_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCheevdx`].
pub unsafe fn hipsolverDnCheevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnCheevdx`].
pub unsafe fn hipsolverDnCheevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCheevdx`].
pub unsafe fn hipsolverDnCheevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnCheevdx_bufferSize`].
pub unsafe fn hipsolverDnCheevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnCheevdx_bufferSize`].
pub unsafe fn hipsolverDnCheevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCheevdx_bufferSize`].
pub unsafe fn hipsolverDnCheevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnCheevj`].
pub unsafe fn hipsolverDnCheevj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCheevj`].
pub unsafe fn hipsolverDnCheevj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnCheevjBatched`].
pub unsafe fn hipsolverDnCheevjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCheevjBatched`].
pub unsafe fn hipsolverDnCheevjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnCheevjBatched_bufferSize`].
pub unsafe fn hipsolverDnCheevjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCheevjBatched_bufferSize`].
pub unsafe fn hipsolverDnCheevjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCheevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnCheevj_bufferSize`].
pub unsafe fn hipsolverDnCheevj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCheevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCheevj_bufferSize`].
pub unsafe fn hipsolverDnCheevj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCheevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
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
/// Thin wrapper over [`sys::hipsolverDnChegvd`].
pub unsafe fn hipsolverDnChegvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnChegvd`].
pub unsafe fn hipsolverDnChegvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnChegvd_bufferSize`].
pub unsafe fn hipsolverDnChegvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnChegvd_bufferSize`].
pub unsafe fn hipsolverDnChegvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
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
/// Thin wrapper over [`sys::hipsolverDnChegvdx`].
pub unsafe fn hipsolverDnChegvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnChegvdx`].
pub unsafe fn hipsolverDnChegvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnChegvdx`].
pub unsafe fn hipsolverDnChegvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnChegvdx_bufferSize`].
pub unsafe fn hipsolverDnChegvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnChegvdx_bufferSize`].
pub unsafe fn hipsolverDnChegvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnChegvdx_bufferSize`].
pub unsafe fn hipsolverDnChegvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnChegvj`].
pub unsafe fn hipsolverDnChegvj(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnChegvj`].
pub unsafe fn hipsolverDnChegvj(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnChegvj_bufferSize`].
pub unsafe fn hipsolverDnChegvj_bufferSize(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnChegvj_bufferSize`].
pub unsafe fn hipsolverDnChegvj_bufferSize(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnChegvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnChetrd`].
pub unsafe fn hipsolverDnChetrd(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnChetrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnChetrd`].
pub unsafe fn hipsolverDnChetrd(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnChetrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnChetrd_bufferSize`].
pub unsafe fn hipsolverDnChetrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *const f32,
    E: *const f32,
    tau: *const hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnChetrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnChetrd_bufferSize`].
pub unsafe fn hipsolverDnChetrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    D: *const f32,
    E: *const f32,
    tau: *const hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnChetrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCpotrf`].
pub unsafe fn hipsolverDnCpotrf(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCpotrf`].
pub unsafe fn hipsolverDnCpotrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCpotrfBatched`].
pub unsafe fn hipsolverDnCpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotrfBatched(handle, uplo, n, A, lda, devInfo, batch_count) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCpotrfBatched`].
pub unsafe fn hipsolverDnCpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotrfBatched(handle, uplo, n, A, lda, devInfo, batch_count) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCpotrf_bufferSize`].
pub unsafe fn hipsolverDnCpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCpotrf_bufferSize`].
pub unsafe fn hipsolverDnCpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCpotri`].
pub unsafe fn hipsolverDnCpotri(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCpotri`].
pub unsafe fn hipsolverDnCpotri(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCpotri_bufferSize`].
pub unsafe fn hipsolverDnCpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCpotri_bufferSize`].
pub unsafe fn hipsolverDnCpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCpotrs`].
pub unsafe fn hipsolverDnCpotrs(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCpotrs`].
pub unsafe fn hipsolverDnCpotrs(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCpotrsBatched`].
pub unsafe fn hipsolverDnCpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCpotrsBatched(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo, batch_count)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCpotrsBatched`].
pub unsafe fn hipsolverDnCpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    B: *mut *mut hipFloatComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCpotrsBatched(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnCreate`].
pub unsafe fn hipsolverDnCreate(handle: *mut hipsolverHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCreate(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCreateGesvdjInfo`].
pub unsafe fn hipsolverDnCreateGesvdjInfo(info: *mut hipsolverGesvdjInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCreateGesvdjInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCreateParams`].
pub unsafe fn hipsolverDnCreateParams(params: *mut hipsolverDnParams_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCreateParams(params) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCreateSyevjInfo`].
pub unsafe fn hipsolverDnCreateSyevjInfo(info: *mut hipsolverSyevjInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCreateSyevjInfo(info) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCsytrf`].
pub unsafe fn hipsolverDnCsytrf(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCsytrf`].
pub unsafe fn hipsolverDnCsytrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCsytrf_bufferSize`].
pub unsafe fn hipsolverDnCsytrf_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCsytrf_bufferSize(handle, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCungbr`].
pub unsafe fn hipsolverDnCungbr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCungbr`].
pub unsafe fn hipsolverDnCungbr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnCungbr_bufferSize`].
pub unsafe fn hipsolverDnCungbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCungbr_bufferSize`].
pub unsafe fn hipsolverDnCungbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCungqr`].
pub unsafe fn hipsolverDnCungqr(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungqr(handle, m, n, k, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnCungqr_bufferSize`].
pub unsafe fn hipsolverDnCungqr_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungqr_bufferSize(handle, m, n, k, A, lda, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCungtr`].
pub unsafe fn hipsolverDnCungtr(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCungtr`].
pub unsafe fn hipsolverDnCungtr(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCungtr_bufferSize`].
pub unsafe fn hipsolverDnCungtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCungtr_bufferSize`].
pub unsafe fn hipsolverDnCungtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnCungtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnCunmqr`].
pub unsafe fn hipsolverDnCunmqr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    C: *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCunmqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCunmqr`].
pub unsafe fn hipsolverDnCunmqr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    C: *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCunmqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnCunmqr_bufferSize`].
pub unsafe fn hipsolverDnCunmqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    C: *const hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCunmqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCunmqr_bufferSize`].
pub unsafe fn hipsolverDnCunmqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    C: *const hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCunmqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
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
/// Thin wrapper over [`sys::hipsolverDnCunmtr`].
pub unsafe fn hipsolverDnCunmtr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    uplo: hipblasFillMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    C: *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCunmtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCunmtr`].
pub unsafe fn hipsolverDnCunmtr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipFloatComplex,
    C: *mut hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipFloatComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCunmtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnCunmtr_bufferSize`].
pub unsafe fn hipsolverDnCunmtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    uplo: hipblasFillMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    C: *const hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCunmtr_bufferSize(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnCunmtr_bufferSize`].
pub unsafe fn hipsolverDnCunmtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipFloatComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipFloatComplex,
    C: *const hipFloatComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnCunmtr_bufferSize(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDBgels`].
pub unsafe fn hipsolverDnDBgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDBgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDBgels_bufferSize`].
pub unsafe fn hipsolverDnDBgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDBgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDBgesv`].
pub unsafe fn hipsolverDnDBgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDBgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDBgesv_bufferSize`].
pub unsafe fn hipsolverDnDBgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDBgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDDgels`].
pub unsafe fn hipsolverDnDDgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDDgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDDgels_bufferSize`].
pub unsafe fn hipsolverDnDDgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDDgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDDgesv`].
pub unsafe fn hipsolverDnDDgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDDgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDDgesv_bufferSize`].
pub unsafe fn hipsolverDnDDgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDDgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDHgels`].
pub unsafe fn hipsolverDnDHgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDHgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDHgels_bufferSize`].
pub unsafe fn hipsolverDnDHgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDHgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDHgesv`].
pub unsafe fn hipsolverDnDHgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDHgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDHgesv_bufferSize`].
pub unsafe fn hipsolverDnDHgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDHgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDSgels`].
pub unsafe fn hipsolverDnDSgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDSgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDSgels_bufferSize`].
pub unsafe fn hipsolverDnDSgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDSgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDSgesv`].
pub unsafe fn hipsolverDnDSgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDSgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDSgesv_bufferSize`].
pub unsafe fn hipsolverDnDSgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDSgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDXgels`].
pub unsafe fn hipsolverDnDXgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDXgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDXgels_bufferSize`].
pub unsafe fn hipsolverDnDXgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDXgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDXgesv`].
pub unsafe fn hipsolverDnDXgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDXgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDXgesv_bufferSize`].
pub unsafe fn hipsolverDnDXgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDXgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDestroy`].
pub unsafe fn hipsolverDnDestroy(handle: hipsolverHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDestroy(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDestroyGesvdjInfo`].
pub unsafe fn hipsolverDnDestroyGesvdjInfo(info: hipsolverGesvdjInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDestroyGesvdjInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDestroyParams`].
pub unsafe fn hipsolverDnDestroyParams(params: hipsolverDnParams_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDestroyParams(params) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDestroySyevjInfo`].
pub unsafe fn hipsolverDnDestroySyevjInfo(info: hipsolverSyevjInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDestroySyevjInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDgebrd`].
pub unsafe fn hipsolverDnDgebrd(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut f64,
    taup: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgebrd(handle, m, n, A, lda, D, E, tauq, taup, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDnDgebrd_bufferSize`].
pub unsafe fn hipsolverDnDgebrd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgebrd_bufferSize(handle, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDgeqrf`].
pub unsafe fn hipsolverDnDgeqrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgeqrf(handle, m, n, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDgeqrf_bufferSize`].
pub unsafe fn hipsolverDnDgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgeqrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDgesvd`].
pub unsafe fn hipsolverDnDgesvd(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut f64,
    ldu: ::std::os::raw::c_int,
    V: *mut f64,
    ldv: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    rwork: *mut f64,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDgesvd(
            handle, jobu, jobv, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, rwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDgesvd_bufferSize`].
pub unsafe fn hipsolverDnDgesvd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgesvd_bufferSize(handle, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDgesvdaStridedBatched`].
pub unsafe fn hipsolverDnDgesvdaStridedBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    rank: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    strideA: ::std::os::raw::c_longlong,
    S: *mut f64,
    strideS: ::std::os::raw::c_longlong,
    U: *mut f64,
    ldu: ::std::os::raw::c_int,
    strideU: ::std::os::raw::c_longlong,
    V: *mut f64,
    ldv: ::std::os::raw::c_int,
    strideV: ::std::os::raw::c_longlong,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    hRnrmF: *mut f64,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDgesvdaStridedBatched(
            handle,
            jobz,
            rank,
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
            work,
            lwork,
            devInfo,
            hRnrmF,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDgesvdaStridedBatched_bufferSize`].
pub unsafe fn hipsolverDnDgesvdaStridedBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    rank: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    strideA: ::std::os::raw::c_longlong,
    S: *const f64,
    strideS: ::std::os::raw::c_longlong,
    U: *const f64,
    ldu: ::std::os::raw::c_int,
    strideU: ::std::os::raw::c_longlong,
    V: *const f64,
    ldv: ::std::os::raw::c_int,
    strideV: ::std::os::raw::c_longlong,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDgesvdaStridedBatched_bufferSize(
            handle,
            jobz,
            rank,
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
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDgesvdj`].
pub unsafe fn hipsolverDnDgesvdj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut f64,
    ldu: ::std::os::raw::c_int,
    V: *mut f64,
    ldv: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDgesvdj(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDgesvdjBatched`].
pub unsafe fn hipsolverDnDgesvdjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut f64,
    ldu: ::std::os::raw::c_int,
    V: *mut f64,
    ldv: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDgesvdjBatched(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDgesvdjBatched_bufferSize`].
pub unsafe fn hipsolverDnDgesvdjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    S: *const f64,
    U: *const f64,
    ldu: ::std::os::raw::c_int,
    V: *const f64,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDgesvdjBatched_bufferSize(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDgesvdj_bufferSize`].
pub unsafe fn hipsolverDnDgesvdj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    S: *const f64,
    U: *const f64,
    ldu: ::std::os::raw::c_int,
    V: *const f64,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDgesvdj_bufferSize(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnDgetrf`].
pub unsafe fn hipsolverDnDgetrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    devIpiv: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgetrf(handle, m, n, A, lda, work, devIpiv, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDgetrf_bufferSize`].
pub unsafe fn hipsolverDnDgetrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgetrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDgetrs`].
pub unsafe fn hipsolverDnDgetrs(
    handle: hipsolverHandle_t,
    trans: hipblasOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
        .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnDgetrs`].
pub unsafe fn hipsolverDnDgetrs(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDgetrs`].
pub unsafe fn hipsolverDnDgetrs(
    handle: hipsolverHandle_t,
    trans: hipblasOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnDorgbr`].
pub unsafe fn hipsolverDnDorgbr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDorgbr`].
pub unsafe fn hipsolverDnDorgbr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnDorgbr_bufferSize`].
pub unsafe fn hipsolverDnDorgbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDorgbr_bufferSize`].
pub unsafe fn hipsolverDnDorgbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDorgqr`].
pub unsafe fn hipsolverDnDorgqr(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgqr(handle, m, n, k, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDorgqr_bufferSize`].
pub unsafe fn hipsolverDnDorgqr_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgqr_bufferSize(handle, m, n, k, A, lda, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDorgtr`].
pub unsafe fn hipsolverDnDorgtr(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDorgtr`].
pub unsafe fn hipsolverDnDorgtr(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDorgtr_bufferSize`].
pub unsafe fn hipsolverDnDorgtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDorgtr_bufferSize`].
pub unsafe fn hipsolverDnDorgtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDorgtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDormqr`].
pub unsafe fn hipsolverDnDormqr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDormqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDormqr`].
pub unsafe fn hipsolverDnDormqr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDormqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDormqr_bufferSize`].
pub unsafe fn hipsolverDnDormqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    C: *const f64,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDormqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDormqr_bufferSize`].
pub unsafe fn hipsolverDnDormqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    C: *const f64,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDormqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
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
/// Thin wrapper over [`sys::hipsolverDnDormtr`].
pub unsafe fn hipsolverDnDormtr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    uplo: hipblasFillMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDormtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDormtr`].
pub unsafe fn hipsolverDnDormtr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDormtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDormtr_bufferSize`].
pub unsafe fn hipsolverDnDormtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    uplo: hipblasFillMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    C: *const f64,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDormtr_bufferSize(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDormtr_bufferSize`].
pub unsafe fn hipsolverDnDormtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    tau: *const f64,
    C: *const f64,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDormtr_bufferSize(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDpotrf`].
pub unsafe fn hipsolverDnDpotrf(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDpotrf`].
pub unsafe fn hipsolverDnDpotrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDpotrfBatched`].
pub unsafe fn hipsolverDnDpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotrfBatched(handle, uplo, n, A, lda, devInfo, batch_count) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDpotrfBatched`].
pub unsafe fn hipsolverDnDpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotrfBatched(handle, uplo, n, A, lda, devInfo, batch_count) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDpotrf_bufferSize`].
pub unsafe fn hipsolverDnDpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDpotrf_bufferSize`].
pub unsafe fn hipsolverDnDpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDpotri`].
pub unsafe fn hipsolverDnDpotri(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDpotri`].
pub unsafe fn hipsolverDnDpotri(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDpotri_bufferSize`].
pub unsafe fn hipsolverDnDpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDpotri_bufferSize`].
pub unsafe fn hipsolverDnDpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDpotrs`].
pub unsafe fn hipsolverDnDpotrs(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDpotrs`].
pub unsafe fn hipsolverDnDpotrs(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDpotrsBatched`].
pub unsafe fn hipsolverDnDpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut *mut f64,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDpotrsBatched(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo, batch_count)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDpotrsBatched`].
pub unsafe fn hipsolverDnDpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut *mut f64,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDpotrsBatched(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo, batch_count)
    }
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
/// Thin wrapper over [`sys::hipsolverDnDsyevd`].
pub unsafe fn hipsolverDnDsyevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsyevd(handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsyevd`].
pub unsafe fn hipsolverDnDsyevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsyevd(handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnDsyevd_bufferSize`].
pub unsafe fn hipsolverDnDsyevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsyevd_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsyevd_bufferSize`].
pub unsafe fn hipsolverDnDsyevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsyevd_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDsyevdx`].
pub unsafe fn hipsolverDnDsyevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnDsyevdx`].
pub unsafe fn hipsolverDnDsyevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsyevdx`].
pub unsafe fn hipsolverDnDsyevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsyevdx_bufferSize`].
pub unsafe fn hipsolverDnDsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnDsyevdx_bufferSize`].
pub unsafe fn hipsolverDnDsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsyevdx_bufferSize`].
pub unsafe fn hipsolverDnDsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsyevj`].
pub unsafe fn hipsolverDnDsyevj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsyevj`].
pub unsafe fn hipsolverDnDsyevj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsyevjBatched`].
pub unsafe fn hipsolverDnDsyevjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsyevjBatched`].
pub unsafe fn hipsolverDnDsyevjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsyevjBatched_bufferSize`].
pub unsafe fn hipsolverDnDsyevjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsyevjBatched_bufferSize`].
pub unsafe fn hipsolverDnDsyevjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsyevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsyevj_bufferSize`].
pub unsafe fn hipsolverDnDsyevj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsyevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsyevj_bufferSize`].
pub unsafe fn hipsolverDnDsyevj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsyevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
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
/// Thin wrapper over [`sys::hipsolverDnDsygvd`].
pub unsafe fn hipsolverDnDsygvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsygvd`].
pub unsafe fn hipsolverDnDsygvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsygvd_bufferSize`].
pub unsafe fn hipsolverDnDsygvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsygvd_bufferSize`].
pub unsafe fn hipsolverDnDsygvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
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
/// Thin wrapper over [`sys::hipsolverDnDsygvdx`].
pub unsafe fn hipsolverDnDsygvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnDsygvdx`].
pub unsafe fn hipsolverDnDsygvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsygvdx`].
pub unsafe fn hipsolverDnDsygvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsygvdx_bufferSize`].
pub unsafe fn hipsolverDnDsygvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnDsygvdx_bufferSize`].
pub unsafe fn hipsolverDnDsygvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsygvdx_bufferSize`].
pub unsafe fn hipsolverDnDsygvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsygvj`].
pub unsafe fn hipsolverDnDsygvj(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsygvj`].
pub unsafe fn hipsolverDnDsygvj(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsygvj_bufferSize`].
pub unsafe fn hipsolverDnDsygvj_bufferSize(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsygvj_bufferSize`].
pub unsafe fn hipsolverDnDsygvj_bufferSize(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnDsygvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnDsytrd`].
pub unsafe fn hipsolverDnDsytrd(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsytrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsytrd`].
pub unsafe fn hipsolverDnDsytrd(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsytrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnDsytrd_bufferSize`].
pub unsafe fn hipsolverDnDsytrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    D: *const f64,
    E: *const f64,
    tau: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsytrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsytrd_bufferSize`].
pub unsafe fn hipsolverDnDsytrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    D: *const f64,
    E: *const f64,
    tau: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsytrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnDsytrf`].
pub unsafe fn hipsolverDnDsytrf(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnDsytrf`].
pub unsafe fn hipsolverDnDsytrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnDsytrf_bufferSize`].
pub unsafe fn hipsolverDnDsytrf_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnDsytrf_bufferSize(handle, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnGetDeterministicMode`].
pub unsafe fn hipsolverDnGetDeterministicMode(
    handle: hipsolverHandle_t,
    mode: *mut hipsolverDeterministicMode_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnGetDeterministicMode(handle, mode) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnGetStream`].
pub unsafe fn hipsolverDnGetStream(
    handle: hipsolverHandle_t,
    streamId: *mut hipStream_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnGetStream(handle, streamId) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSInfosCreate`].
pub unsafe fn hipsolverDnIRSInfosCreate(
    infos_ptr: *mut hipsolverDnIRSInfos_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSInfosCreate(infos_ptr) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSInfosDestroy`].
pub unsafe fn hipsolverDnIRSInfosDestroy(infos: hipsolverDnIRSInfos_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSInfosDestroy(infos) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSInfosGetMaxIters`].
pub unsafe fn hipsolverDnIRSInfosGetMaxIters(
    infos: hipsolverDnIRSInfos_t,
    maxiters: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSInfosGetMaxIters(infos, maxiters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSInfosGetNiters`].
pub unsafe fn hipsolverDnIRSInfosGetNiters(
    infos: hipsolverDnIRSInfos_t,
    niters: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSInfosGetNiters(infos, niters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSInfosGetOuterNiters`].
pub unsafe fn hipsolverDnIRSInfosGetOuterNiters(
    infos: hipsolverDnIRSInfos_t,
    outer_niters: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSInfosGetOuterNiters(infos, outer_niters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSInfosGetResidualHistory`].
pub unsafe fn hipsolverDnIRSInfosGetResidualHistory(
    infos: hipsolverDnIRSInfos_t,
    residual_history: *mut *mut ::std::os::raw::c_void,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSInfosGetResidualHistory(infos, residual_history) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSInfosRequestResidual`].
pub unsafe fn hipsolverDnIRSInfosRequestResidual(
    infos: hipsolverDnIRSInfos_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSInfosRequestResidual(infos) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsCreate`].
pub unsafe fn hipsolverDnIRSParamsCreate(
    params: *mut hipsolverDnIRSParams_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsCreate(params) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsDestroy`].
pub unsafe fn hipsolverDnIRSParamsDestroy(params: hipsolverDnIRSParams_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsDestroy(params) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsDisableFallback`].
pub unsafe fn hipsolverDnIRSParamsDisableFallback(
    params: hipsolverDnIRSParams_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsDisableFallback(params) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsEnableFallback`].
pub unsafe fn hipsolverDnIRSParamsEnableFallback(
    params: hipsolverDnIRSParams_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsEnableFallback(params) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsGetMaxIters`].
pub unsafe fn hipsolverDnIRSParamsGetMaxIters(
    params: hipsolverDnIRSParams_t,
    maxiters: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsGetMaxIters(params, maxiters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsSetMaxIters`].
pub unsafe fn hipsolverDnIRSParamsSetMaxIters(
    params: hipsolverDnIRSParams_t,
    maxiters: hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsSetMaxIters(params, maxiters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsSetMaxItersInner`].
pub unsafe fn hipsolverDnIRSParamsSetMaxItersInner(
    params: hipsolverDnIRSParams_t,
    maxiters_inner: hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsSetMaxItersInner(params, maxiters_inner) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsSetRefinementSolver`].
pub unsafe fn hipsolverDnIRSParamsSetRefinementSolver(
    params: hipsolverDnIRSParams_t,
    solver: hipsolverIRSRefinement_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsSetRefinementSolver(params, solver) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsSetSolverLowestPrecision`].
pub unsafe fn hipsolverDnIRSParamsSetSolverLowestPrecision(
    params: hipsolverDnIRSParams_t,
    solver_lowest_precision: hipsolverPrecType_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsSetSolverLowestPrecision(params, solver_lowest_precision) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsSetSolverMainPrecision`].
pub unsafe fn hipsolverDnIRSParamsSetSolverMainPrecision(
    params: hipsolverDnIRSParams_t,
    solver_main_precision: hipsolverPrecType_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsSetSolverMainPrecision(params, solver_main_precision) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsSetSolverPrecisions`].
pub unsafe fn hipsolverDnIRSParamsSetSolverPrecisions(
    params: hipsolverDnIRSParams_t,
    solver_main_precision: hipsolverPrecType_t,
    solver_lowest_precision: hipsolverPrecType_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnIRSParamsSetSolverPrecisions(
            params,
            solver_main_precision,
            solver_lowest_precision,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsSetTol`].
pub unsafe fn hipsolverDnIRSParamsSetTol(
    params: hipsolverDnIRSParams_t,
    val: f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsSetTol(params, val) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSParamsSetTolInner`].
pub unsafe fn hipsolverDnIRSParamsSetTolInner(
    params: hipsolverDnIRSParams_t,
    val: f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSParamsSetTolInner(params, val) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSXgels`].
pub unsafe fn hipsolverDnIRSXgels(
    handle: hipsolverDnHandle_t,
    gels_irs_params: hipsolverDnIRSParams_t,
    gels_irs_infos: hipsolverDnIRSInfos_t,
    m: hipsolver_int_t,
    n: hipsolver_int_t,
    nrhs: hipsolver_int_t,
    dA: *mut ::std::os::raw::c_void,
    ldda: hipsolver_int_t,
    dB: *mut ::std::os::raw::c_void,
    lddb: hipsolver_int_t,
    dX: *mut ::std::os::raw::c_void,
    lddx: hipsolver_int_t,
    dWorkspace: *mut ::std::os::raw::c_void,
    lwork_bytes: usize,
    niters: *mut hipsolver_int_t,
    d_info: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnIRSXgels(
            handle,
            gels_irs_params,
            gels_irs_infos,
            m,
            n,
            nrhs,
            dA,
            ldda,
            dB,
            lddb,
            dX,
            lddx,
            dWorkspace,
            lwork_bytes,
            niters,
            d_info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSXgels_bufferSize`].
pub unsafe fn hipsolverDnIRSXgels_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnIRSParams_t,
    m: hipsolver_int_t,
    n: hipsolver_int_t,
    nrhs: hipsolver_int_t,
    lwork_bytes: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSXgels_bufferSize(handle, params, m, n, nrhs, lwork_bytes) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSXgesv`].
pub unsafe fn hipsolverDnIRSXgesv(
    handle: hipsolverDnHandle_t,
    gesv_irs_params: hipsolverDnIRSParams_t,
    gesv_irs_infos: hipsolverDnIRSInfos_t,
    n: hipsolver_int_t,
    nrhs: hipsolver_int_t,
    dA: *mut ::std::os::raw::c_void,
    ldda: hipsolver_int_t,
    dB: *mut ::std::os::raw::c_void,
    lddb: hipsolver_int_t,
    dX: *mut ::std::os::raw::c_void,
    lddx: hipsolver_int_t,
    dWorkspace: *mut ::std::os::raw::c_void,
    lwork_bytes: usize,
    niters: *mut hipsolver_int_t,
    d_info: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnIRSXgesv(
            handle,
            gesv_irs_params,
            gesv_irs_infos,
            n,
            nrhs,
            dA,
            ldda,
            dB,
            lddb,
            dX,
            lddx,
            dWorkspace,
            lwork_bytes,
            niters,
            d_info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnIRSXgesv_bufferSize`].
pub unsafe fn hipsolverDnIRSXgesv_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnIRSParams_t,
    n: hipsolver_int_t,
    nrhs: hipsolver_int_t,
    lwork_bytes: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnIRSXgesv_bufferSize(handle, params, n, nrhs, lwork_bytes) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSBgels`].
pub unsafe fn hipsolverDnSBgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSBgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSBgels_bufferSize`].
pub unsafe fn hipsolverDnSBgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSBgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSBgesv`].
pub unsafe fn hipsolverDnSBgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSBgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSBgesv_bufferSize`].
pub unsafe fn hipsolverDnSBgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSBgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSHgels`].
pub unsafe fn hipsolverDnSHgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSHgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSHgels_bufferSize`].
pub unsafe fn hipsolverDnSHgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSHgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSHgesv`].
pub unsafe fn hipsolverDnSHgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSHgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSHgesv_bufferSize`].
pub unsafe fn hipsolverDnSHgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSHgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSSgels`].
pub unsafe fn hipsolverDnSSgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSSgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSSgels_bufferSize`].
pub unsafe fn hipsolverDnSSgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSSgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSSgesv`].
pub unsafe fn hipsolverDnSSgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSSgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSSgesv_bufferSize`].
pub unsafe fn hipsolverDnSSgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSSgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSXgels`].
pub unsafe fn hipsolverDnSXgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSXgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSXgels_bufferSize`].
pub unsafe fn hipsolverDnSXgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSXgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSXgesv`].
pub unsafe fn hipsolverDnSXgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSXgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSXgesv_bufferSize`].
pub unsafe fn hipsolverDnSXgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSXgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSetAdvOptions`].
pub unsafe fn hipsolverDnSetAdvOptions(
    params: hipsolverDnParams_t,
    func: hipsolverDnFunction_t,
    alg: hipsolverAlgMode_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSetAdvOptions(params, func, alg) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSetDeterministicMode`].
pub unsafe fn hipsolverDnSetDeterministicMode(
    handle: hipsolverHandle_t,
    mode: hipsolverDeterministicMode_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSetDeterministicMode(handle, mode) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSetStream`].
pub unsafe fn hipsolverDnSetStream(
    handle: hipsolverHandle_t,
    streamId: hipStream_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSetStream(handle, streamId) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSgebrd`].
pub unsafe fn hipsolverDnSgebrd(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut f32,
    taup: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgebrd(handle, m, n, A, lda, D, E, tauq, taup, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDnSgebrd_bufferSize`].
pub unsafe fn hipsolverDnSgebrd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgebrd_bufferSize(handle, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSgeqrf`].
pub unsafe fn hipsolverDnSgeqrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgeqrf(handle, m, n, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSgeqrf_bufferSize`].
pub unsafe fn hipsolverDnSgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgeqrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSgesvd`].
pub unsafe fn hipsolverDnSgesvd(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut f32,
    ldu: ::std::os::raw::c_int,
    V: *mut f32,
    ldv: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    rwork: *mut f32,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSgesvd(
            handle, jobu, jobv, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, rwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSgesvd_bufferSize`].
pub unsafe fn hipsolverDnSgesvd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgesvd_bufferSize(handle, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSgesvdaStridedBatched`].
pub unsafe fn hipsolverDnSgesvdaStridedBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    rank: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    strideA: ::std::os::raw::c_longlong,
    S: *mut f32,
    strideS: ::std::os::raw::c_longlong,
    U: *mut f32,
    ldu: ::std::os::raw::c_int,
    strideU: ::std::os::raw::c_longlong,
    V: *mut f32,
    ldv: ::std::os::raw::c_int,
    strideV: ::std::os::raw::c_longlong,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    hRnrmF: *mut f64,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSgesvdaStridedBatched(
            handle,
            jobz,
            rank,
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
            work,
            lwork,
            devInfo,
            hRnrmF,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSgesvdaStridedBatched_bufferSize`].
pub unsafe fn hipsolverDnSgesvdaStridedBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    rank: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    strideA: ::std::os::raw::c_longlong,
    S: *const f32,
    strideS: ::std::os::raw::c_longlong,
    U: *const f32,
    ldu: ::std::os::raw::c_int,
    strideU: ::std::os::raw::c_longlong,
    V: *const f32,
    ldv: ::std::os::raw::c_int,
    strideV: ::std::os::raw::c_longlong,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSgesvdaStridedBatched_bufferSize(
            handle,
            jobz,
            rank,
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
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSgesvdj`].
pub unsafe fn hipsolverDnSgesvdj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut f32,
    ldu: ::std::os::raw::c_int,
    V: *mut f32,
    ldv: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSgesvdj(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSgesvdjBatched`].
pub unsafe fn hipsolverDnSgesvdjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut f32,
    ldu: ::std::os::raw::c_int,
    V: *mut f32,
    ldv: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSgesvdjBatched(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSgesvdjBatched_bufferSize`].
pub unsafe fn hipsolverDnSgesvdjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    S: *const f32,
    U: *const f32,
    ldu: ::std::os::raw::c_int,
    V: *const f32,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSgesvdjBatched_bufferSize(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSgesvdj_bufferSize`].
pub unsafe fn hipsolverDnSgesvdj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    S: *const f32,
    U: *const f32,
    ldu: ::std::os::raw::c_int,
    V: *const f32,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSgesvdj_bufferSize(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnSgetrf`].
pub unsafe fn hipsolverDnSgetrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    devIpiv: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgetrf(handle, m, n, A, lda, work, devIpiv, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSgetrf_bufferSize`].
pub unsafe fn hipsolverDnSgetrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgetrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSgetrs`].
pub unsafe fn hipsolverDnSgetrs(
    handle: hipsolverHandle_t,
    trans: hipblasOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
        .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnSgetrs`].
pub unsafe fn hipsolverDnSgetrs(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSgetrs`].
pub unsafe fn hipsolverDnSgetrs(
    handle: hipsolverHandle_t,
    trans: hipblasOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnSorgbr`].
pub unsafe fn hipsolverDnSorgbr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSorgbr`].
pub unsafe fn hipsolverDnSorgbr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnSorgbr_bufferSize`].
pub unsafe fn hipsolverDnSorgbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSorgbr_bufferSize`].
pub unsafe fn hipsolverDnSorgbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSorgqr`].
pub unsafe fn hipsolverDnSorgqr(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgqr(handle, m, n, k, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSorgqr_bufferSize`].
pub unsafe fn hipsolverDnSorgqr_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgqr_bufferSize(handle, m, n, k, A, lda, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSorgtr`].
pub unsafe fn hipsolverDnSorgtr(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSorgtr`].
pub unsafe fn hipsolverDnSorgtr(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSorgtr_bufferSize`].
pub unsafe fn hipsolverDnSorgtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSorgtr_bufferSize`].
pub unsafe fn hipsolverDnSorgtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSorgtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSormqr`].
pub unsafe fn hipsolverDnSormqr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSormqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSormqr`].
pub unsafe fn hipsolverDnSormqr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSormqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSormqr_bufferSize`].
pub unsafe fn hipsolverDnSormqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    C: *const f32,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSormqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSormqr_bufferSize`].
pub unsafe fn hipsolverDnSormqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    C: *const f32,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSormqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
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
/// Thin wrapper over [`sys::hipsolverDnSormtr`].
pub unsafe fn hipsolverDnSormtr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    uplo: hipblasFillMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSormtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSormtr`].
pub unsafe fn hipsolverDnSormtr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSormtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSormtr_bufferSize`].
pub unsafe fn hipsolverDnSormtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    uplo: hipblasFillMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    C: *const f32,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSormtr_bufferSize(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSormtr_bufferSize`].
pub unsafe fn hipsolverDnSormtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    tau: *const f32,
    C: *const f32,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSormtr_bufferSize(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSpotrf`].
pub unsafe fn hipsolverDnSpotrf(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSpotrf`].
pub unsafe fn hipsolverDnSpotrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSpotrfBatched`].
pub unsafe fn hipsolverDnSpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotrfBatched(handle, uplo, n, A, lda, devInfo, batch_count) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSpotrfBatched`].
pub unsafe fn hipsolverDnSpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotrfBatched(handle, uplo, n, A, lda, devInfo, batch_count) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSpotrf_bufferSize`].
pub unsafe fn hipsolverDnSpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSpotrf_bufferSize`].
pub unsafe fn hipsolverDnSpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSpotri`].
pub unsafe fn hipsolverDnSpotri(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSpotri`].
pub unsafe fn hipsolverDnSpotri(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSpotri_bufferSize`].
pub unsafe fn hipsolverDnSpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSpotri_bufferSize`].
pub unsafe fn hipsolverDnSpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSpotrs`].
pub unsafe fn hipsolverDnSpotrs(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSpotrs`].
pub unsafe fn hipsolverDnSpotrs(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSpotrsBatched`].
pub unsafe fn hipsolverDnSpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut *mut f32,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSpotrsBatched(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo, batch_count)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSpotrsBatched`].
pub unsafe fn hipsolverDnSpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut *mut f32,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSpotrsBatched(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo, batch_count)
    }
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
/// Thin wrapper over [`sys::hipsolverDnSsyevd`].
pub unsafe fn hipsolverDnSsyevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsyevd(handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsyevd`].
pub unsafe fn hipsolverDnSsyevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsyevd(handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnSsyevd_bufferSize`].
pub unsafe fn hipsolverDnSsyevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsyevd_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsyevd_bufferSize`].
pub unsafe fn hipsolverDnSsyevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsyevd_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSsyevdx`].
pub unsafe fn hipsolverDnSsyevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnSsyevdx`].
pub unsafe fn hipsolverDnSsyevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsyevdx`].
pub unsafe fn hipsolverDnSsyevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsyevdx_bufferSize`].
pub unsafe fn hipsolverDnSsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnSsyevdx_bufferSize`].
pub unsafe fn hipsolverDnSsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsyevdx_bufferSize`].
pub unsafe fn hipsolverDnSsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsyevj`].
pub unsafe fn hipsolverDnSsyevj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsyevj`].
pub unsafe fn hipsolverDnSsyevj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsyevjBatched`].
pub unsafe fn hipsolverDnSsyevjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsyevjBatched`].
pub unsafe fn hipsolverDnSsyevjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsyevjBatched_bufferSize`].
pub unsafe fn hipsolverDnSsyevjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsyevjBatched_bufferSize`].
pub unsafe fn hipsolverDnSsyevjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsyevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsyevj_bufferSize`].
pub unsafe fn hipsolverDnSsyevj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsyevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsyevj_bufferSize`].
pub unsafe fn hipsolverDnSsyevj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsyevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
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
/// Thin wrapper over [`sys::hipsolverDnSsygvd`].
pub unsafe fn hipsolverDnSsygvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsygvd`].
pub unsafe fn hipsolverDnSsygvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsygvd_bufferSize`].
pub unsafe fn hipsolverDnSsygvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsygvd_bufferSize`].
pub unsafe fn hipsolverDnSsygvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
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
/// Thin wrapper over [`sys::hipsolverDnSsygvdx`].
pub unsafe fn hipsolverDnSsygvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnSsygvdx`].
pub unsafe fn hipsolverDnSsygvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsygvdx`].
pub unsafe fn hipsolverDnSsygvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsygvdx_bufferSize`].
pub unsafe fn hipsolverDnSsygvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnSsygvdx_bufferSize`].
pub unsafe fn hipsolverDnSsygvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsygvdx_bufferSize`].
pub unsafe fn hipsolverDnSsygvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsygvj`].
pub unsafe fn hipsolverDnSsygvj(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsygvj`].
pub unsafe fn hipsolverDnSsygvj(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsygvj_bufferSize`].
pub unsafe fn hipsolverDnSsygvj_bufferSize(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsygvj_bufferSize`].
pub unsafe fn hipsolverDnSsygvj_bufferSize(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnSsygvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnSsytrd`].
pub unsafe fn hipsolverDnSsytrd(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsytrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsytrd`].
pub unsafe fn hipsolverDnSsytrd(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsytrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnSsytrd_bufferSize`].
pub unsafe fn hipsolverDnSsytrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    D: *const f32,
    E: *const f32,
    tau: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsytrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsytrd_bufferSize`].
pub unsafe fn hipsolverDnSsytrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    D: *const f32,
    E: *const f32,
    tau: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsytrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnSsytrf`].
pub unsafe fn hipsolverDnSsytrf(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnSsytrf`].
pub unsafe fn hipsolverDnSsytrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnSsytrf_bufferSize`].
pub unsafe fn hipsolverDnSsytrf_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnSsytrf_bufferSize(handle, n, A, lda, lwork) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnXgeev`].
pub unsafe fn hipsolverDnXgeev(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    jobvl: hipsolverEigMode_t,
    jobvr: hipsolverEigMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    dataTypeVL: hipDataType,
    VL: *mut ::std::os::raw::c_void,
    ldvl: i64,
    dataTypeVR: hipDataType,
    VR: *mut ::std::os::raw::c_void,
    ldvr: i64,
    computeType: hipDataType,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeev(
            handle,
            params,
            jobvl,
            jobvr,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            dataTypeVL,
            VL,
            ldvl,
            dataTypeVR,
            VR,
            ldvr,
            computeType,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgeev`].
pub unsafe fn hipsolverDnXgeev(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobvl: hipsolverEigMode_t,
    jobvr: hipsolverEigMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    dataTypeVL: hipDataType,
    VL: *mut ::std::os::raw::c_void,
    ldvl: i64,
    dataTypeVR: hipDataType,
    VR: *mut ::std::os::raw::c_void,
    ldvr: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeev(
            handle,
            params,
            jobvl,
            jobvr,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            dataTypeVL,
            VL,
            ldvl,
            dataTypeVR,
            VR,
            ldvr,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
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
/// Thin wrapper over [`sys::hipsolverDnXgeev_bufferSize`].
pub unsafe fn hipsolverDnXgeev_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    jobvl: hipsolverEigMode_t,
    jobvr: hipsolverEigMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *const ::std::os::raw::c_void,
    dataTypeVL: hipDataType,
    VL: *const ::std::os::raw::c_void,
    ldvl: i64,
    dataTypeVR: hipDataType,
    VR: *const ::std::os::raw::c_void,
    ldvr: i64,
    computeType: hipDataType,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeev_bufferSize(
            handle,
            params,
            jobvl,
            jobvr,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            dataTypeVL,
            VL,
            ldvl,
            dataTypeVR,
            VR,
            ldvr,
            computeType,
            lworkOnDevice,
            lworkOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgeev_bufferSize`].
pub unsafe fn hipsolverDnXgeev_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobvl: hipsolverEigMode_t,
    jobvr: hipsolverEigMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *const ::std::os::raw::c_void,
    dataTypeVL: hipDataType,
    VL: *const ::std::os::raw::c_void,
    ldvl: i64,
    dataTypeVR: hipDataType,
    VR: *const ::std::os::raw::c_void,
    ldvr: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeev_bufferSize(
            handle,
            params,
            jobvl,
            jobvr,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            dataTypeVL,
            VL,
            ldvl,
            dataTypeVR,
            VR,
            ldvr,
            computeType,
            lwork,
            workspaceInBytesOnHost,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnXgeqrf`].
pub unsafe fn hipsolverDnXgeqrf(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeTau: hipDataType,
    tau: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeqrf(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeTau,
            tau,
            computeType,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnXgeqrf`].
pub unsafe fn hipsolverDnXgeqrf(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeTau: hipDataType,
    tau: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    bufferOnDevice: *mut ::std::os::raw::c_void,
    workspaceInBytesOnDevice: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    info: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeqrf(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeTau,
            tau,
            computeType,
            bufferOnDevice,
            workspaceInBytesOnDevice,
            bufferOnHost,
            workspaceInBytesOnHost,
            info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgeqrf`].
pub unsafe fn hipsolverDnXgeqrf(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeTau: hipDataType,
    tau: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeqrf(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeTau,
            tau,
            computeType,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
            devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnXgeqrf_bufferSize`].
pub unsafe fn hipsolverDnXgeqrf_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeTau: hipDataType,
    tau: *const ::std::os::raw::c_void,
    computeType: hipDataType,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeqrf_bufferSize(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeTau,
            tau,
            computeType,
            lworkOnDevice,
            lworkOnHost,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnXgeqrf_bufferSize`].
pub unsafe fn hipsolverDnXgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeTau: hipDataType,
    tau: *const ::std::os::raw::c_void,
    computeType: hipDataType,
    workspaceInBytesOnDevice: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeqrf_bufferSize(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeTau,
            tau,
            computeType,
            workspaceInBytesOnDevice,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgeqrf_bufferSize`].
pub unsafe fn hipsolverDnXgeqrf_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeTau: hipDataType,
    tau: *const ::std::os::raw::c_void,
    computeType: hipDataType,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgeqrf_bufferSize(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeTau,
            tau,
            computeType,
            lworkOnDevice,
            lworkOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgesvd`].
pub unsafe fn hipsolverDnXgesvd(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobu: ::std::os::raw::c_schar,
    jobvt: ::std::os::raw::c_schar,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgesvd(
            handle,
            params,
            jobu,
            jobvt,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgesvd_bufferSize`].
pub unsafe fn hipsolverDnXgesvd_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobu: ::std::os::raw::c_schar,
    jobvt: ::std::os::raw::c_schar,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgesvd_bufferSize(
            handle,
            params,
            jobu,
            jobvt,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnXgesvdjGetResidual`].
pub unsafe fn hipsolverDnXgesvdjGetResidual(
    handle: hipsolverDnHandle_t,
    info: hipsolverGesvdjInfo_t,
    residual: *mut f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXgesvdjGetResidual(handle, info, residual) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnXgesvdjGetSweeps`].
pub unsafe fn hipsolverDnXgesvdjGetSweeps(
    handle: hipsolverDnHandle_t,
    info: hipsolverGesvdjInfo_t,
    executed_sweeps: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXgesvdjGetSweeps(handle, info, executed_sweeps) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnXgesvdjSetMaxSweeps`].
pub unsafe fn hipsolverDnXgesvdjSetMaxSweeps(
    info: hipsolverGesvdjInfo_t,
    max_sweeps: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXgesvdjSetMaxSweeps(info, max_sweeps) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnXgesvdjSetSortEig`].
pub unsafe fn hipsolverDnXgesvdjSetSortEig(
    info: hipsolverGesvdjInfo_t,
    sort_eig: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXgesvdjSetSortEig(info, sort_eig) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnXgesvdjSetTolerance`].
pub unsafe fn hipsolverDnXgesvdjSetTolerance(
    info: hipsolverGesvdjInfo_t,
    tolerance: f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXgesvdjSetTolerance(info, tolerance) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgesvdp`].
pub unsafe fn hipsolverDnXgesvdp(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
    h_err_sigma: *mut f64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgesvdp(
            handle,
            params,
            jobz,
            econ,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
            h_err_sigma,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgesvdp_bufferSize`].
pub unsafe fn hipsolverDnXgesvdp_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgesvdp_bufferSize(
            handle,
            params,
            jobz,
            econ,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgesvdr`].
pub unsafe fn hipsolverDnXgesvdr(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: i64,
    n: i64,
    k: i64,
    p: i64,
    niters: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgesvdr(
            handle,
            params,
            jobu,
            jobv,
            m,
            n,
            k,
            p,
            niters,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgesvdr_bufferSize`].
pub unsafe fn hipsolverDnXgesvdr_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: i64,
    n: i64,
    k: i64,
    p: i64,
    niters: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgesvdr_bufferSize(
            handle,
            params,
            jobu,
            jobv,
            m,
            n,
            k,
            p,
            niters,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            lwork,
            workspaceInBytesOnHost,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnXgetrf`].
pub unsafe fn hipsolverDnXgetrf(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *mut i64,
    computeType: hipDataType,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgetrf(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            devIpiv,
            computeType,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnXgetrf`].
pub unsafe fn hipsolverDnXgetrf(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *mut i64,
    computeType: hipDataType,
    bufferOnDevice: *mut ::std::os::raw::c_void,
    workspaceInBytesOnDevice: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgetrf(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            devIpiv,
            computeType,
            bufferOnDevice,
            workspaceInBytesOnDevice,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgetrf`].
pub unsafe fn hipsolverDnXgetrf(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *mut i64,
    computeType: hipDataType,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgetrf(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            devIpiv,
            computeType,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
            devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnXgetrf_bufferSize`].
pub unsafe fn hipsolverDnXgetrf_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    computeType: hipDataType,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgetrf_bufferSize(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            computeType,
            lworkOnDevice,
            lworkOnHost,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnXgetrf_bufferSize`].
pub unsafe fn hipsolverDnXgetrf_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgetrf_bufferSize(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgetrf_bufferSize`].
pub unsafe fn hipsolverDnXgetrf_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    computeType: hipDataType,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgetrf_bufferSize(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            computeType,
            lworkOnDevice,
            lworkOnHost,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnXgetrs`].
pub unsafe fn hipsolverDnXgetrs(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    trans: hipsolverOperation_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *const i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgetrs(
            handle, params, trans, n, nrhs, dataTypeA, A, lda, devIpiv, dataTypeB, B, ldb, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnXgetrs`].
pub unsafe fn hipsolverDnXgetrs(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    trans: hipsolverOperation_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *mut i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgetrs(
            handle, params, trans, n, nrhs, dataTypeA, A, lda, devIpiv, dataTypeB, B, ldb, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXgetrs`].
pub unsafe fn hipsolverDnXgetrs(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    trans: hipsolverOperation_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *const i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXgetrs(
            handle, params, trans, n, nrhs, dataTypeA, A, lda, devIpiv, dataTypeB, B, ldb, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::hipsolverDnXlarft`].
pub unsafe fn hipsolverDnXlarft(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    direct: hipsolverDirectMode_t,
    storev: hipsolverStorevMode_t,
    n: i64,
    k: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    dataTypeTau: hipDataType,
    tau: *mut ::std::os::raw::c_void,
    dataTypeT: hipDataType,
    T: *mut ::std::os::raw::c_void,
    ldt: i64,
    computeType: hipDataType,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXlarft(
            handle,
            params,
            direct,
            storev,
            n,
            k,
            dataTypeV,
            V,
            ldv,
            dataTypeTau,
            tau,
            dataTypeT,
            T,
            ldt,
            computeType,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXlarft`].
pub unsafe fn hipsolverDnXlarft(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    direct: hipsolverDirectMode_t,
    storev: hipsolverStorevMode_t,
    n: i64,
    k: i64,
    dataTypeV: hipDataType,
    V: *const ::std::os::raw::c_void,
    ldv: i64,
    dataTypeTau: hipDataType,
    tau: *const ::std::os::raw::c_void,
    dataTypeT: hipDataType,
    T: *mut ::std::os::raw::c_void,
    ldt: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXlarft(
            handle,
            params,
            direct,
            storev,
            n,
            k,
            dataTypeV,
            V,
            ldv,
            dataTypeTau,
            tau,
            dataTypeT,
            T,
            ldt,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::hipsolverDnXlarft_bufferSize`].
pub unsafe fn hipsolverDnXlarft_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    direct: hipsolverDirectMode_t,
    storev: hipsolverStorevMode_t,
    n: i64,
    k: i64,
    dataTypeV: hipDataType,
    V: *const ::std::os::raw::c_void,
    ldv: i64,
    dataTypeTau: hipDataType,
    tau: *const ::std::os::raw::c_void,
    dataTypeT: hipDataType,
    T: *mut ::std::os::raw::c_void,
    ldt: i64,
    computeType: hipDataType,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXlarft_bufferSize(
            handle,
            params,
            direct,
            storev,
            n,
            k,
            dataTypeV,
            V,
            ldv,
            dataTypeTau,
            tau,
            dataTypeT,
            T,
            ldt,
            computeType,
            lworkOnDevice,
            lworkOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXlarft_bufferSize`].
pub unsafe fn hipsolverDnXlarft_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    direct: hipsolverDirectMode_t,
    storev: hipsolverStorevMode_t,
    n: i64,
    k: i64,
    dataTypeV: hipDataType,
    V: *const ::std::os::raw::c_void,
    ldv: i64,
    dataTypeTau: hipDataType,
    tau: *const ::std::os::raw::c_void,
    dataTypeT: hipDataType,
    T: *mut ::std::os::raw::c_void,
    ldt: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXlarft_bufferSize(
            handle,
            params,
            direct,
            storev,
            n,
            k,
            dataTypeV,
            V,
            ldv,
            dataTypeTau,
            tau,
            dataTypeT,
            T,
            ldt,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnXpotrf`].
pub unsafe fn hipsolverDnXpotrf(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXpotrf(
            handle,
            params,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnXpotrf_bufferSize`].
pub unsafe fn hipsolverDnXpotrf_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXpotrf_bufferSize(
            handle,
            params,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            computeType,
            lwork,
            workspaceInBytesOnHost,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnXpotrs`].
pub unsafe fn hipsolverDnXpotrs(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    info: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXpotrs(
            handle, params, uplo, n, nrhs, dataTypeA, A, lda, dataTypeB, B, ldb, info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXpotrs`].
pub unsafe fn hipsolverDnXpotrs(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXpotrs(
            handle, params, uplo, n, nrhs, dataTypeA, A, lda, dataTypeB, B, ldb, devInfo,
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
/// Thin wrapper over [`sys::hipsolverDnXsyevBatched`].
pub unsafe fn hipsolverDnXsyevBatched(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
    batchSize: i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevBatched(
            handle,
            params,
            jobz,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            computeType,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
            devInfo,
            batchSize,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXsyevBatched`].
pub unsafe fn hipsolverDnXsyevBatched(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    info: *mut ::std::os::raw::c_int,
    batch_count: i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevBatched(
            handle,
            params,
            jobz,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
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
/// Thin wrapper over [`sys::hipsolverDnXsyevBatched_bufferSize`].
pub unsafe fn hipsolverDnXsyevBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *const ::std::os::raw::c_void,
    computeType: hipDataType,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
    batchSize: i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevBatched_bufferSize(
            handle,
            params,
            jobz,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            computeType,
            lworkOnDevice,
            lworkOnHost,
            batchSize,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXsyevBatched_bufferSize`].
pub unsafe fn hipsolverDnXsyevBatched_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *const ::std::os::raw::c_void,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
    batch_count: i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevBatched_bufferSize(
            handle,
            params,
            jobz,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            computeType,
            lwork,
            workspaceInBytesOnHost,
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
/// Thin wrapper over [`sys::hipsolverDnXsyevd`].
pub unsafe fn hipsolverDnXsyevd(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevd(
            handle,
            params,
            jobz,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            computeType,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXsyevd`].
pub unsafe fn hipsolverDnXsyevd(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    evect: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeD: hipDataType,
    D: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevd(
            handle,
            params,
            evect,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeD,
            D,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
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
/// Thin wrapper over [`sys::hipsolverDnXsyevd_bufferSize`].
pub unsafe fn hipsolverDnXsyevd_bufferSize(
    handle: hipsolverDnHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *const ::std::os::raw::c_void,
    computeType: hipDataType,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevd_bufferSize(
            handle,
            params,
            jobz,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            computeType,
            lworkOnDevice,
            lworkOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXsyevd_bufferSize`].
pub unsafe fn hipsolverDnXsyevd_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    evect: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeD: hipDataType,
    D: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevd_bufferSize(
            handle,
            params,
            evect,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeD,
            D,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXsyevdx`].
pub unsafe fn hipsolverDnXsyevdx(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    evect: hipsolverEigMode_t,
    erange: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    vl: *mut ::std::os::raw::c_void,
    vu: *mut ::std::os::raw::c_void,
    il: i64,
    iu: i64,
    h_nev: *mut i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevdx(
            handle,
            params,
            evect,
            erange,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            h_nev,
            dataTypeW,
            W,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXsyevdx_bufferSize`].
pub unsafe fn hipsolverDnXsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    evect: hipsolverEigMode_t,
    erange: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    vl: *mut ::std::os::raw::c_void,
    vu: *mut ::std::os::raw::c_void,
    il: i64,
    iu: i64,
    h_nev: *mut i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsyevdx_bufferSize(
            handle,
            params,
            evect,
            erange,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            h_nev,
            dataTypeW,
            W,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnXsyevjGetResidual`].
pub unsafe fn hipsolverDnXsyevjGetResidual(
    handle: hipsolverDnHandle_t,
    info: hipsolverSyevjInfo_t,
    residual: *mut f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXsyevjGetResidual(handle, info, residual) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnXsyevjGetSweeps`].
pub unsafe fn hipsolverDnXsyevjGetSweeps(
    handle: hipsolverDnHandle_t,
    info: hipsolverSyevjInfo_t,
    executed_sweeps: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXsyevjGetSweeps(handle, info, executed_sweeps) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnXsyevjSetMaxSweeps`].
pub unsafe fn hipsolverDnXsyevjSetMaxSweeps(
    info: hipsolverSyevjInfo_t,
    max_sweeps: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXsyevjSetMaxSweeps(info, max_sweeps) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnXsyevjSetSortEig`].
pub unsafe fn hipsolverDnXsyevjSetSortEig(
    info: hipsolverSyevjInfo_t,
    sort_eig: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXsyevjSetSortEig(info, sort_eig) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnXsyevjSetTolerance`].
pub unsafe fn hipsolverDnXsyevjSetTolerance(
    info: hipsolverSyevjInfo_t,
    tolerance: f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnXsyevjSetTolerance(info, tolerance) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnXsytrs`].
pub unsafe fn hipsolverDnXsytrs(
    handle: hipsolverDnHandle_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *const i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsytrs(
            handle,
            uplo,
            n,
            nrhs,
            dataTypeA,
            A,
            lda,
            devIpiv,
            dataTypeB,
            B,
            ldb,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXsytrs`].
pub unsafe fn hipsolverDnXsytrs(
    handle: hipsolverDnHandle_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    ipiv: *const i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    bufferOnDevice: *mut ::std::os::raw::c_void,
    workspaceInBytesOnDevice: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsytrs(
            handle,
            uplo,
            n,
            nrhs,
            dataTypeA,
            A,
            lda,
            ipiv,
            dataTypeB,
            B,
            ldb,
            bufferOnDevice,
            workspaceInBytesOnDevice,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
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
/// Thin wrapper over [`sys::hipsolverDnXsytrs_bufferSize`].
pub unsafe fn hipsolverDnXsytrs_bufferSize(
    handle: hipsolverDnHandle_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *const i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsytrs_bufferSize(
            handle,
            uplo,
            n,
            nrhs,
            dataTypeA,
            A,
            lda,
            devIpiv,
            dataTypeB,
            B,
            ldb,
            lworkOnDevice,
            lworkOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXsytrs_bufferSize`].
pub unsafe fn hipsolverDnXsytrs_bufferSize(
    handle: hipsolverDnHandle_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    ipiv: *const i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    workspaceInBytesOnDevice: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXsytrs_bufferSize(
            handle,
            uplo,
            n,
            nrhs,
            dataTypeA,
            A,
            lda,
            ipiv,
            dataTypeB,
            B,
            ldb,
            workspaceInBytesOnDevice,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDnXtrtri`].
pub unsafe fn hipsolverDnXtrtri(
    handle: hipsolverDnHandle_t,
    uplo: hipsolverFillMode_t,
    diag: hipsolverDiagType_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    workOnDevice: *mut ::std::os::raw::c_void,
    lworkOnDevice: usize,
    workOnHost: *mut ::std::os::raw::c_void,
    lworkOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXtrtri(
            handle,
            uplo,
            diag,
            n,
            dataTypeA,
            A,
            lda,
            workOnDevice,
            lworkOnDevice,
            workOnHost,
            lworkOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXtrtri`].
pub unsafe fn hipsolverDnXtrtri(
    handle: hipsolverDnHandle_t,
    uplo: hipsolverFillMode_t,
    diag: hipblasDiagType_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    bufferOnDevice: *mut ::std::os::raw::c_void,
    workspaceInBytesOnDevice: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXtrtri(
            handle,
            uplo,
            diag,
            n,
            dataTypeA,
            A,
            lda,
            bufferOnDevice,
            workspaceInBytesOnDevice,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverDnXtrtri_bufferSize`].
pub unsafe fn hipsolverDnXtrtri_bufferSize(
    handle: hipsolverDnHandle_t,
    uplo: hipsolverFillMode_t,
    diag: hipsolverDiagType_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    lworkOnDevice: *mut usize,
    lworkOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXtrtri_bufferSize(
            handle,
            uplo,
            diag,
            n,
            dataTypeA,
            A,
            lda,
            lworkOnDevice,
            lworkOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnXtrtri_bufferSize`].
pub unsafe fn hipsolverDnXtrtri_bufferSize(
    handle: hipsolverDnHandle_t,
    uplo: hipsolverFillMode_t,
    diag: hipblasDiagType_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    workspaceInBytesOnDevice: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnXtrtri_bufferSize(
            handle,
            uplo,
            diag,
            n,
            dataTypeA,
            A,
            lda,
            workspaceInBytesOnDevice,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZCgels`].
pub unsafe fn hipsolverDnZCgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZCgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZCgels_bufferSize`].
pub unsafe fn hipsolverDnZCgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZCgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZCgesv`].
pub unsafe fn hipsolverDnZCgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZCgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZCgesv_bufferSize`].
pub unsafe fn hipsolverDnZCgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZCgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZEgels`].
pub unsafe fn hipsolverDnZEgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZEgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZEgels_bufferSize`].
pub unsafe fn hipsolverDnZEgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZEgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZEgesv`].
pub unsafe fn hipsolverDnZEgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZEgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZEgesv_bufferSize`].
pub unsafe fn hipsolverDnZEgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZEgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZKgels`].
pub unsafe fn hipsolverDnZKgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZKgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZKgels_bufferSize`].
pub unsafe fn hipsolverDnZKgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZKgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZKgesv`].
pub unsafe fn hipsolverDnZKgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZKgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZKgesv_bufferSize`].
pub unsafe fn hipsolverDnZKgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZKgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZYgels`].
pub unsafe fn hipsolverDnZYgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZYgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZYgels_bufferSize`].
pub unsafe fn hipsolverDnZYgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZYgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZYgesv`].
pub unsafe fn hipsolverDnZYgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZYgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZYgesv_bufferSize`].
pub unsafe fn hipsolverDnZYgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZYgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZZgels`].
pub unsafe fn hipsolverDnZZgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZZgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZZgels_bufferSize`].
pub unsafe fn hipsolverDnZZgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZZgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZZgesv`].
pub unsafe fn hipsolverDnZZgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZZgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZZgesv_bufferSize`].
pub unsafe fn hipsolverDnZZgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZZgesv_bufferSize(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZgebrd`].
pub unsafe fn hipsolverDnZgebrd(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut hipDoubleComplex,
    taup: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgebrd(handle, m, n, A, lda, D, E, tauq, taup, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDnZgebrd_bufferSize`].
pub unsafe fn hipsolverDnZgebrd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgebrd_bufferSize(handle, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnZgeqrf`].
pub unsafe fn hipsolverDnZgeqrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgeqrf(handle, m, n, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnZgeqrf_bufferSize`].
pub unsafe fn hipsolverDnZgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgeqrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnZgesvd`].
pub unsafe fn hipsolverDnZgesvd(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    rwork: *mut f64,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZgesvd(
            handle, jobu, jobv, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, rwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZgesvd_bufferSize`].
pub unsafe fn hipsolverDnZgesvd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgesvd_bufferSize(handle, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnZgesvdaStridedBatched`].
pub unsafe fn hipsolverDnZgesvdaStridedBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    rank: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    strideA: ::std::os::raw::c_longlong,
    S: *mut f64,
    strideS: ::std::os::raw::c_longlong,
    U: *mut hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    strideU: ::std::os::raw::c_longlong,
    V: *mut hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    strideV: ::std::os::raw::c_longlong,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    hRnrmF: *mut f64,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZgesvdaStridedBatched(
            handle,
            jobz,
            rank,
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
            work,
            lwork,
            devInfo,
            hRnrmF,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZgesvdaStridedBatched_bufferSize`].
pub unsafe fn hipsolverDnZgesvdaStridedBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    rank: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    strideA: ::std::os::raw::c_longlong,
    S: *const f64,
    strideS: ::std::os::raw::c_longlong,
    U: *const hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    strideU: ::std::os::raw::c_longlong,
    V: *const hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    strideV: ::std::os::raw::c_longlong,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZgesvdaStridedBatched_bufferSize(
            handle,
            jobz,
            rank,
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
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZgesvdj`].
pub unsafe fn hipsolverDnZgesvdj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZgesvdj(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZgesvdjBatched`].
pub unsafe fn hipsolverDnZgesvdjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZgesvdjBatched(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZgesvdjBatched_bufferSize`].
pub unsafe fn hipsolverDnZgesvdjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *const f64,
    U: *const hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *const hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZgesvdjBatched_bufferSize(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZgesvdj_bufferSize`].
pub unsafe fn hipsolverDnZgesvdj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *const f64,
    U: *const hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *const hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZgesvdj_bufferSize(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDnZgetrf`].
pub unsafe fn hipsolverDnZgetrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    devIpiv: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgetrf(handle, m, n, A, lda, work, devIpiv, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnZgetrf_bufferSize`].
pub unsafe fn hipsolverDnZgetrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgetrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZgetrs`].
pub unsafe fn hipsolverDnZgetrs(
    handle: hipsolverHandle_t,
    trans: hipblasOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
        .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnZgetrs`].
pub unsafe fn hipsolverDnZgetrs(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZgetrs`].
pub unsafe fn hipsolverDnZgetrs(
    handle: hipsolverHandle_t,
    trans: hipblasOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *const ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZgetrs(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnZheevd`].
pub unsafe fn hipsolverDnZheevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZheevd(handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZheevd`].
pub unsafe fn hipsolverDnZheevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZheevd(handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnZheevd_bufferSize`].
pub unsafe fn hipsolverDnZheevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZheevd_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZheevd_bufferSize`].
pub unsafe fn hipsolverDnZheevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZheevd_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZheevdx`].
pub unsafe fn hipsolverDnZheevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnZheevdx`].
pub unsafe fn hipsolverDnZheevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZheevdx`].
pub unsafe fn hipsolverDnZheevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZheevdx_bufferSize`].
pub unsafe fn hipsolverDnZheevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnZheevdx_bufferSize`].
pub unsafe fn hipsolverDnZheevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZheevdx_bufferSize`].
pub unsafe fn hipsolverDnZheevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZheevj`].
pub unsafe fn hipsolverDnZheevj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZheevj`].
pub unsafe fn hipsolverDnZheevj(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZheevjBatched`].
pub unsafe fn hipsolverDnZheevjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZheevjBatched`].
pub unsafe fn hipsolverDnZheevjBatched(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZheevjBatched_bufferSize`].
pub unsafe fn hipsolverDnZheevjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZheevjBatched_bufferSize`].
pub unsafe fn hipsolverDnZheevjBatched_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZheevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZheevj_bufferSize`].
pub unsafe fn hipsolverDnZheevj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZheevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZheevj_bufferSize`].
pub unsafe fn hipsolverDnZheevj_bufferSize(
    handle: hipsolverDnHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZheevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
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
/// Thin wrapper over [`sys::hipsolverDnZhegvd`].
pub unsafe fn hipsolverDnZhegvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZhegvd`].
pub unsafe fn hipsolverDnZhegvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZhegvd_bufferSize`].
pub unsafe fn hipsolverDnZhegvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZhegvd_bufferSize`].
pub unsafe fn hipsolverDnZhegvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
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
/// Thin wrapper over [`sys::hipsolverDnZhegvdx`].
pub unsafe fn hipsolverDnZhegvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnZhegvdx`].
pub unsafe fn hipsolverDnZhegvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZhegvdx`].
pub unsafe fn hipsolverDnZhegvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZhegvdx_bufferSize`].
pub unsafe fn hipsolverDnZhegvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverDnZhegvdx_bufferSize`].
pub unsafe fn hipsolverDnZhegvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZhegvdx_bufferSize`].
pub unsafe fn hipsolverDnZhegvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZhegvj`].
pub unsafe fn hipsolverDnZhegvj(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZhegvj`].
pub unsafe fn hipsolverDnZhegvj(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZhegvj_bufferSize`].
pub unsafe fn hipsolverDnZhegvj_bufferSize(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZhegvj_bufferSize`].
pub unsafe fn hipsolverDnZhegvj_bufferSize(
    handle: hipsolverDnHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZhegvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZhetrd`].
pub unsafe fn hipsolverDnZhetrd(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZhetrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZhetrd`].
pub unsafe fn hipsolverDnZhetrd(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZhetrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnZhetrd_bufferSize`].
pub unsafe fn hipsolverDnZhetrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *const f64,
    E: *const f64,
    tau: *const hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZhetrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZhetrd_bufferSize`].
pub unsafe fn hipsolverDnZhetrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *const f64,
    E: *const f64,
    tau: *const hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZhetrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZpotrf`].
pub unsafe fn hipsolverDnZpotrf(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZpotrf`].
pub unsafe fn hipsolverDnZpotrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZpotrfBatched`].
pub unsafe fn hipsolverDnZpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotrfBatched(handle, uplo, n, A, lda, devInfo, batch_count) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZpotrfBatched`].
pub unsafe fn hipsolverDnZpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotrfBatched(handle, uplo, n, A, lda, devInfo, batch_count) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZpotrf_bufferSize`].
pub unsafe fn hipsolverDnZpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZpotrf_bufferSize`].
pub unsafe fn hipsolverDnZpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZpotri`].
pub unsafe fn hipsolverDnZpotri(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZpotri`].
pub unsafe fn hipsolverDnZpotri(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZpotri_bufferSize`].
pub unsafe fn hipsolverDnZpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZpotri_bufferSize`].
pub unsafe fn hipsolverDnZpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZpotrs`].
pub unsafe fn hipsolverDnZpotrs(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZpotrs`].
pub unsafe fn hipsolverDnZpotrs(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZpotrsBatched`].
pub unsafe fn hipsolverDnZpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZpotrsBatched(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo, batch_count)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZpotrsBatched`].
pub unsafe fn hipsolverDnZpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZpotrsBatched(handle, uplo, n, nrhs, A, lda, B, ldb, devInfo, batch_count)
    }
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
/// Thin wrapper over [`sys::hipsolverDnZsytrf`].
pub unsafe fn hipsolverDnZsytrf(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZsytrf`].
pub unsafe fn hipsolverDnZsytrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnZsytrf_bufferSize`].
pub unsafe fn hipsolverDnZsytrf_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZsytrf_bufferSize(handle, n, A, lda, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZungbr`].
pub unsafe fn hipsolverDnZungbr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZungbr`].
pub unsafe fn hipsolverDnZungbr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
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
/// Thin wrapper over [`sys::hipsolverDnZungbr_bufferSize`].
pub unsafe fn hipsolverDnZungbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZungbr_bufferSize`].
pub unsafe fn hipsolverDnZungbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnZungqr`].
pub unsafe fn hipsolverDnZungqr(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungqr(handle, m, n, k, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDnZungqr_bufferSize`].
pub unsafe fn hipsolverDnZungqr_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungqr_bufferSize(handle, m, n, k, A, lda, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZungtr`].
pub unsafe fn hipsolverDnZungtr(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZungtr`].
pub unsafe fn hipsolverDnZungtr(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZungtr_bufferSize`].
pub unsafe fn hipsolverDnZungtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZungtr_bufferSize`].
pub unsafe fn hipsolverDnZungtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDnZungtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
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
/// Thin wrapper over [`sys::hipsolverDnZunmqr`].
pub unsafe fn hipsolverDnZunmqr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZunmqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZunmqr`].
pub unsafe fn hipsolverDnZunmqr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZunmqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZunmqr_bufferSize`].
pub unsafe fn hipsolverDnZunmqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    C: *const hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZunmqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZunmqr_bufferSize`].
pub unsafe fn hipsolverDnZunmqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    C: *const hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZunmqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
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
/// Thin wrapper over [`sys::hipsolverDnZunmtr`].
pub unsafe fn hipsolverDnZunmtr(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    uplo: hipblasFillMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZunmtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZunmtr`].
pub unsafe fn hipsolverDnZunmtr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZunmtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverDnZunmtr_bufferSize`].
pub unsafe fn hipsolverDnZunmtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipblasSideMode_t,
    uplo: hipblasFillMode_t,
    trans: hipblasOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    C: *const hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZunmtr_bufferSize(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverDnZunmtr_bufferSize`].
pub unsafe fn hipsolverDnZunmtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *const hipDoubleComplex,
    C: *const hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDnZunmtr_bufferSize(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDorgbr`].
pub unsafe fn hipsolverDorgbr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDorgbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDorgbr_bufferSize`].
pub unsafe fn hipsolverDorgbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDorgbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDorgqr`].
pub unsafe fn hipsolverDorgqr(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDorgqr(handle, m, n, k, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDorgqr_bufferSize`].
pub unsafe fn hipsolverDorgqr_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDorgqr_bufferSize(handle, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDorgtr`].
pub unsafe fn hipsolverDorgtr(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDorgtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDorgtr_bufferSize`].
pub unsafe fn hipsolverDorgtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDorgtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDormqr`].
pub unsafe fn hipsolverDormqr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDormqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDormqr_bufferSize`].
pub unsafe fn hipsolverDormqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDormqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDormtr`].
pub unsafe fn hipsolverDormtr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDormtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDormtr_bufferSize`].
pub unsafe fn hipsolverDormtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    tau: *mut f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDormtr_bufferSize(handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDpotrf`].
pub unsafe fn hipsolverDpotrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDpotrfBatched`].
pub unsafe fn hipsolverDpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDpotrfBatched(handle, uplo, n, A, lda, work, lwork, devInfo, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDpotrfBatched_bufferSize`].
pub unsafe fn hipsolverDpotrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDpotrfBatched_bufferSize(handle, uplo, n, A, lda, lwork, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDpotrf_bufferSize`].
pub unsafe fn hipsolverDpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDpotri`].
pub unsafe fn hipsolverDpotri(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDpotri_bufferSize`].
pub unsafe fn hipsolverDpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDpotrs`].
pub unsafe fn hipsolverDpotrs(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDpotrsBatched`].
pub unsafe fn hipsolverDpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut *mut f64,
    ldb: ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDpotrsBatched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            B,
            ldb,
            work,
            lwork,
            devInfo,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDpotrsBatched_bufferSize`].
pub unsafe fn hipsolverDpotrsBatched_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut *mut f64,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDpotrsBatched_bufferSize(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            B,
            ldb,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDpotrs_bufferSize`].
pub unsafe fn hipsolverDpotrs_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDpotrs_bufferSize(handle, uplo, n, nrhs, A, lda, B, ldb, lwork) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDsyevd`].
pub unsafe fn hipsolverDsyevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDsyevd(handle, jobz, uplo, n, A, lda, D, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDsyevd_bufferSize`].
pub unsafe fn hipsolverDsyevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDsyevd_bufferSize(handle, jobz, uplo, n, A, lda, D, lwork) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsolverDsyevdx`].
pub unsafe fn hipsolverDsyevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsyevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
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
/// Thin wrapper over [`sys::hipsolverDsyevdx_bufferSize`].
pub unsafe fn hipsolverDsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsyevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDsyevj`].
pub unsafe fn hipsolverDsyevj(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsyevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDsyevjBatched`].
pub unsafe fn hipsolverDsyevjBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsyevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDsyevjBatched_bufferSize`].
pub unsafe fn hipsolverDsyevjBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsyevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDsyevj_bufferSize`].
pub unsafe fn hipsolverDsyevj_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDsyevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDsygvd`].
pub unsafe fn hipsolverDsygvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsygvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDsygvd_bufferSize`].
pub unsafe fn hipsolverDsygvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsygvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsolverDsygvdx`].
pub unsafe fn hipsolverDsygvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsygvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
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
/// Thin wrapper over [`sys::hipsolverDsygvdx_bufferSize`].
pub unsafe fn hipsolverDsygvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsygvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDsygvj`].
pub unsafe fn hipsolverDsygvj(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsygvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDsygvj_bufferSize`].
pub unsafe fn hipsolverDsygvj_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverDsygvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverDsytrd`].
pub unsafe fn hipsolverDsytrd(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut f64,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDsytrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverDsytrd_bufferSize`].
pub unsafe fn hipsolverDsytrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDsytrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverDsytrf`].
pub unsafe fn hipsolverDsytrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut f64,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverDsytrf_bufferSize`].
pub unsafe fn hipsolverDsytrf_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut f64,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverDsytrf_bufferSize(handle, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverGetDeterministicMode`].
pub unsafe fn hipsolverGetDeterministicMode(
    handle: hipsolverHandle_t,
    mode: *mut hipsolverDeterministicMode_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverGetDeterministicMode(handle, mode) }.result()
}
/// Thin wrapper over [`sys::hipsolverGetStream`].
pub unsafe fn hipsolverGetStream(
    handle: hipsolverHandle_t,
    streamId: *mut hipStream_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverGetStream(handle, streamId) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSInfosCreate`].
pub unsafe fn hipsolverIRSInfosCreate(
    infos_ptr: *mut hipsolverDnIRSInfos_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSInfosCreate(infos_ptr) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSInfosDestroy`].
pub unsafe fn hipsolverIRSInfosDestroy(infos: hipsolverDnIRSInfos_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSInfosDestroy(infos) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSInfosGetMaxIters`].
pub unsafe fn hipsolverIRSInfosGetMaxIters(
    infos: hipsolverDnIRSInfos_t,
    maxiters: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSInfosGetMaxIters(infos, maxiters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSInfosGetNiters`].
pub unsafe fn hipsolverIRSInfosGetNiters(
    infos: hipsolverDnIRSInfos_t,
    niters: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSInfosGetNiters(infos, niters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSInfosGetOuterNiters`].
pub unsafe fn hipsolverIRSInfosGetOuterNiters(
    infos: hipsolverDnIRSInfos_t,
    outer_niters: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSInfosGetOuterNiters(infos, outer_niters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSInfosGetResidualHistory`].
pub unsafe fn hipsolverIRSInfosGetResidualHistory(
    infos: hipsolverDnIRSInfos_t,
    residual_history: *mut *mut ::std::os::raw::c_void,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSInfosGetResidualHistory(infos, residual_history) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSInfosRequestResidual`].
pub unsafe fn hipsolverIRSInfosRequestResidual(
    infos: hipsolverDnIRSInfos_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSInfosRequestResidual(infos) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsCreate`].
pub unsafe fn hipsolverIRSParamsCreate(params: *mut hipsolverDnIRSParams_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsCreate(params) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsDestroy`].
pub unsafe fn hipsolverIRSParamsDestroy(params: hipsolverDnIRSParams_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsDestroy(params) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsDisableFallback`].
pub unsafe fn hipsolverIRSParamsDisableFallback(
    params: hipsolverDnIRSParams_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsDisableFallback(params) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsEnableFallback`].
pub unsafe fn hipsolverIRSParamsEnableFallback(
    params: hipsolverDnIRSParams_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsEnableFallback(params) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsGetMaxIters`].
pub unsafe fn hipsolverIRSParamsGetMaxIters(
    params: hipsolverDnIRSParams_t,
    maxiters: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsGetMaxIters(params, maxiters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsSetMaxIters`].
pub unsafe fn hipsolverIRSParamsSetMaxIters(
    params: hipsolverDnIRSParams_t,
    maxiters: hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsSetMaxIters(params, maxiters) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsSetMaxItersInner`].
pub unsafe fn hipsolverIRSParamsSetMaxItersInner(
    params: hipsolverDnIRSParams_t,
    maxiters_inner: hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsSetMaxItersInner(params, maxiters_inner) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsSetRefinementSolver`].
pub unsafe fn hipsolverIRSParamsSetRefinementSolver(
    params: hipsolverDnIRSParams_t,
    solver: hipsolverIRSRefinement_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsSetRefinementSolver(params, solver) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsSetSolverLowestPrecision`].
pub unsafe fn hipsolverIRSParamsSetSolverLowestPrecision(
    params: hipsolverDnIRSParams_t,
    solver_lowest_precision: hipsolverPrecType_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsSetSolverLowestPrecision(params, solver_lowest_precision) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsSetSolverMainPrecision`].
pub unsafe fn hipsolverIRSParamsSetSolverMainPrecision(
    params: hipsolverDnIRSParams_t,
    solver_main_precision: hipsolverPrecType_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsSetSolverMainPrecision(params, solver_main_precision) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsSetSolverPrecisions`].
pub unsafe fn hipsolverIRSParamsSetSolverPrecisions(
    params: hipsolverDnIRSParams_t,
    solver_main_precision: hipsolverPrecType_t,
    solver_lowest_precision: hipsolverPrecType_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverIRSParamsSetSolverPrecisions(
            params,
            solver_main_precision,
            solver_lowest_precision,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsSetTol`].
pub unsafe fn hipsolverIRSParamsSetTol(
    params: hipsolverDnIRSParams_t,
    val: f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsSetTol(params, val) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSParamsSetTolInner`].
pub unsafe fn hipsolverIRSParamsSetTolInner(
    params: hipsolverDnIRSParams_t,
    val: f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSParamsSetTolInner(params, val) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSXgels`].
pub unsafe fn hipsolverIRSXgels(
    handle: hipsolverHandle_t,
    gels_irs_params: hipsolverDnIRSParams_t,
    gels_irs_infos: hipsolverDnIRSInfos_t,
    m: hipsolver_int_t,
    n: hipsolver_int_t,
    nrhs: hipsolver_int_t,
    dA: *mut ::std::os::raw::c_void,
    ldda: hipsolver_int_t,
    dB: *mut ::std::os::raw::c_void,
    lddb: hipsolver_int_t,
    dX: *mut ::std::os::raw::c_void,
    lddx: hipsolver_int_t,
    dWorkspace: *mut ::std::os::raw::c_void,
    lwork_bytes: usize,
    niters: *mut hipsolver_int_t,
    d_info: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverIRSXgels(
            handle,
            gels_irs_params,
            gels_irs_infos,
            m,
            n,
            nrhs,
            dA,
            ldda,
            dB,
            lddb,
            dX,
            lddx,
            dWorkspace,
            lwork_bytes,
            niters,
            d_info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSXgels_bufferSize`].
pub unsafe fn hipsolverIRSXgels_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnIRSParams_t,
    m: hipsolver_int_t,
    n: hipsolver_int_t,
    nrhs: hipsolver_int_t,
    lwork_bytes: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSXgels_bufferSize(handle, params, m, n, nrhs, lwork_bytes) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSXgesv`].
pub unsafe fn hipsolverIRSXgesv(
    handle: hipsolverHandle_t,
    gesv_irs_params: hipsolverDnIRSParams_t,
    gesv_irs_infos: hipsolverDnIRSInfos_t,
    n: hipsolver_int_t,
    nrhs: hipsolver_int_t,
    dA: *mut ::std::os::raw::c_void,
    ldda: hipsolver_int_t,
    dB: *mut ::std::os::raw::c_void,
    lddb: hipsolver_int_t,
    dX: *mut ::std::os::raw::c_void,
    lddx: hipsolver_int_t,
    dWorkspace: *mut ::std::os::raw::c_void,
    lwork_bytes: usize,
    niters: *mut hipsolver_int_t,
    d_info: *mut hipsolver_int_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverIRSXgesv(
            handle,
            gesv_irs_params,
            gesv_irs_infos,
            n,
            nrhs,
            dA,
            ldda,
            dB,
            lddb,
            dX,
            lddx,
            dWorkspace,
            lwork_bytes,
            niters,
            d_info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverIRSXgesv_bufferSize`].
pub unsafe fn hipsolverIRSXgesv_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnIRSParams_t,
    n: hipsolver_int_t,
    nrhs: hipsolver_int_t,
    lwork_bytes: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverIRSXgesv_bufferSize(handle, params, n, nrhs, lwork_bytes) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgCreate`].
pub unsafe fn hipsolverMgCreate(handle: *mut hipsolverMgHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverMgCreate(handle) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgCreateDeviceGrid`].
pub unsafe fn hipsolverMgCreateDeviceGrid(
    grid: *mut hipsolverMgGrid_t,
    numRowDevices: i32,
    numColDevices: i32,
    deviceId: *const i32,
    mapping: hipsolverMgGridMapping_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgCreateDeviceGrid(grid, numRowDevices, numColDevices, deviceId, mapping)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgCreateMatrixDesc`].
pub unsafe fn hipsolverMgCreateMatrixDesc(
    desc: *mut hipsolverMgMatrixDesc_t,
    numRows: i64,
    numCols: i64,
    rowBlockSize: i64,
    colBlockSize: i64,
    dataType: hipDataType,
    grid: hipsolverMgGrid_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgCreateMatrixDesc(
            desc,
            numRows,
            numCols,
            rowBlockSize,
            colBlockSize,
            dataType,
            grid,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgDestroy`].
pub unsafe fn hipsolverMgDestroy(handle: hipsolverMgHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverMgDestroy(handle) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgDestroyGrid`].
pub unsafe fn hipsolverMgDestroyGrid(grid: hipsolverMgGrid_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverMgDestroyGrid(grid) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgDestroyMatrixDesc`].
pub unsafe fn hipsolverMgDestroyMatrixDesc(desc: hipsolverMgMatrixDesc_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverMgDestroyMatrixDesc(desc) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgDeviceSelect`].
pub unsafe fn hipsolverMgDeviceSelect(
    handle: hipsolverMgHandle_t,
    nbDevices: ::std::os::raw::c_int,
    deviceId: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverMgDeviceSelect(handle, nbDevices, deviceId) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgGetrf`].
pub unsafe fn hipsolverMgGetrf(
    handle: hipsolverMgHandle_t,
    M: ::std::os::raw::c_int,
    N: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    array_d_IPIV: *mut *mut ::std::os::raw::c_int,
    computeType: hipDataType,
    array_d_work: *mut *mut ::std::os::raw::c_void,
    lwork: i64,
    info: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgGetrf(
            handle,
            M,
            N,
            array_d_A,
            IA,
            JA,
            descrA,
            array_d_IPIV,
            computeType,
            array_d_work,
            lwork,
            info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgGetrf_bufferSize`].
pub unsafe fn hipsolverMgGetrf_bufferSize(
    handle: hipsolverMgHandle_t,
    M: ::std::os::raw::c_int,
    N: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    array_d_IPIV: *mut *mut ::std::os::raw::c_int,
    computeType: hipDataType,
    lwork: *mut i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgGetrf_bufferSize(
            handle,
            M,
            N,
            array_d_A,
            IA,
            JA,
            descrA,
            array_d_IPIV,
            computeType,
            lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgGetrs`].
pub unsafe fn hipsolverMgGetrs(
    handle: hipsolverMgHandle_t,
    TRANS: hipblasOperation_t,
    N: ::std::os::raw::c_int,
    NRHS: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    array_d_IPIV: *mut *mut ::std::os::raw::c_int,
    array_d_B: *mut *mut ::std::os::raw::c_void,
    IB: ::std::os::raw::c_int,
    JB: ::std::os::raw::c_int,
    descrB: hipLibMgMatrixDesc_t,
    computeType: hipDataType,
    array_d_work: *mut *mut ::std::os::raw::c_void,
    lwork: i64,
    info: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgGetrs(
            handle,
            TRANS,
            N,
            NRHS,
            array_d_A,
            IA,
            JA,
            descrA,
            array_d_IPIV,
            array_d_B,
            IB,
            JB,
            descrB,
            computeType,
            array_d_work,
            lwork,
            info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgGetrs_bufferSize`].
pub unsafe fn hipsolverMgGetrs_bufferSize(
    handle: hipsolverMgHandle_t,
    TRANS: hipblasOperation_t,
    N: ::std::os::raw::c_int,
    NRHS: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    array_d_IPIV: *mut *mut ::std::os::raw::c_int,
    array_d_B: *mut *mut ::std::os::raw::c_void,
    IB: ::std::os::raw::c_int,
    JB: ::std::os::raw::c_int,
    descrB: hipLibMgMatrixDesc_t,
    computeType: hipDataType,
    lwork: *mut i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgGetrs_bufferSize(
            handle,
            TRANS,
            N,
            NRHS,
            array_d_A,
            IA,
            JA,
            descrA,
            array_d_IPIV,
            array_d_B,
            IB,
            JB,
            descrB,
            computeType,
            lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgPotrf`].
pub unsafe fn hipsolverMgPotrf(
    handle: hipsolverMgHandle_t,
    uplo: hipblasFillMode_t,
    N: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    computeType: hipDataType,
    array_d_work: *mut *mut ::std::os::raw::c_void,
    lwork: i64,
    info: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgPotrf(
            handle,
            uplo,
            N,
            array_d_A,
            IA,
            JA,
            descrA,
            computeType,
            array_d_work,
            lwork,
            info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgPotrf_bufferSize`].
pub unsafe fn hipsolverMgPotrf_bufferSize(
    handle: hipsolverMgHandle_t,
    uplo: hipblasFillMode_t,
    N: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    computeType: hipDataType,
    lwork: *mut i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgPotrf_bufferSize(
            handle,
            uplo,
            N,
            array_d_A,
            IA,
            JA,
            descrA,
            computeType,
            lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgPotri`].
pub unsafe fn hipsolverMgPotri(
    handle: hipsolverMgHandle_t,
    uplo: hipblasFillMode_t,
    N: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    computeType: hipDataType,
    array_d_work: *mut *mut ::std::os::raw::c_void,
    lwork: i64,
    info: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgPotri(
            handle,
            uplo,
            N,
            array_d_A,
            IA,
            JA,
            descrA,
            computeType,
            array_d_work,
            lwork,
            info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgPotri_bufferSize`].
pub unsafe fn hipsolverMgPotri_bufferSize(
    handle: hipsolverMgHandle_t,
    uplo: hipblasFillMode_t,
    N: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    computeType: hipDataType,
    lwork: *mut i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgPotri_bufferSize(
            handle,
            uplo,
            N,
            array_d_A,
            IA,
            JA,
            descrA,
            computeType,
            lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgPotrs`].
pub unsafe fn hipsolverMgPotrs(
    handle: hipsolverMgHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    array_d_B: *mut *mut ::std::os::raw::c_void,
    IB: ::std::os::raw::c_int,
    JB: ::std::os::raw::c_int,
    descrB: hipLibMgMatrixDesc_t,
    computeType: hipDataType,
    array_d_work: *mut *mut ::std::os::raw::c_void,
    lwork: i64,
    info: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgPotrs(
            handle,
            uplo,
            n,
            nrhs,
            array_d_A,
            IA,
            JA,
            descrA,
            array_d_B,
            IB,
            JB,
            descrB,
            computeType,
            array_d_work,
            lwork,
            info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgPotrs_bufferSize`].
pub unsafe fn hipsolverMgPotrs_bufferSize(
    handle: hipsolverMgHandle_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    array_d_B: *mut *mut ::std::os::raw::c_void,
    IB: ::std::os::raw::c_int,
    JB: ::std::os::raw::c_int,
    descrB: hipLibMgMatrixDesc_t,
    computeType: hipDataType,
    lwork: *mut i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgPotrs_bufferSize(
            handle,
            uplo,
            n,
            nrhs,
            array_d_A,
            IA,
            JA,
            descrA,
            array_d_B,
            IB,
            JB,
            descrB,
            computeType,
            lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgSyevd`].
pub unsafe fn hipsolverMgSyevd(
    handle: hipsolverMgHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    N: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    W: *mut ::std::os::raw::c_void,
    dataTypeW: hipDataType,
    computeType: hipDataType,
    array_d_work: *mut *mut ::std::os::raw::c_void,
    lwork: i64,
    info: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgSyevd(
            handle,
            jobz,
            uplo,
            N,
            array_d_A,
            IA,
            JA,
            descrA,
            W,
            dataTypeW,
            computeType,
            array_d_work,
            lwork,
            info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverMgSyevd_bufferSize`].
pub unsafe fn hipsolverMgSyevd_bufferSize(
    handle: hipsolverMgHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipblasFillMode_t,
    N: ::std::os::raw::c_int,
    array_d_A: *mut *mut ::std::os::raw::c_void,
    IA: ::std::os::raw::c_int,
    JA: ::std::os::raw::c_int,
    descrA: hipLibMgMatrixDesc_t,
    W: *mut ::std::os::raw::c_void,
    dataTypeW: hipDataType,
    computeType: hipDataType,
    lwork: *mut i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverMgSyevd_bufferSize(
            handle,
            jobz,
            uplo,
            N,
            array_d_A,
            IA,
            JA,
            descrA,
            W,
            dataTypeW,
            computeType,
            lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverRfAccessBundledFactorsDevice`].
pub unsafe fn hipsolverRfAccessBundledFactorsDevice(
    handle: hipsolverRfHandle_t,
    nnzM: *mut ::std::os::raw::c_int,
    Mp: *mut *mut ::std::os::raw::c_int,
    Mi: *mut *mut ::std::os::raw::c_int,
    Mx: *mut *mut f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfAccessBundledFactorsDevice(handle, nnzM, Mp, Mi, Mx) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfAnalyze`].
pub unsafe fn hipsolverRfAnalyze(handle: hipsolverRfHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfAnalyze(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfBatchAnalyze`].
pub unsafe fn hipsolverRfBatchAnalyze(handle: hipsolverRfHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfBatchAnalyze(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfBatchRefactor`].
pub unsafe fn hipsolverRfBatchRefactor(handle: hipsolverRfHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfBatchRefactor(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfBatchResetValues`].
pub unsafe fn hipsolverRfBatchResetValues(
    batchSize: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *mut ::std::os::raw::c_int,
    csrColIndA: *mut ::std::os::raw::c_int,
    csrValA_array: *mut *mut f64,
    P: *mut ::std::os::raw::c_int,
    Q: *mut ::std::os::raw::c_int,
    handle: hipsolverRfHandle_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverRfBatchResetValues(
            batchSize,
            n,
            nnzA,
            csrRowPtrA,
            csrColIndA,
            csrValA_array,
            P,
            Q,
            handle,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverRfBatchSetupHost`].
pub unsafe fn hipsolverRfBatchSetupHost(
    batchSize: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    h_csrRowPtrA: *mut ::std::os::raw::c_int,
    h_csrColIndA: *mut ::std::os::raw::c_int,
    h_csrValA_array: *mut *mut f64,
    nnzL: ::std::os::raw::c_int,
    h_csrRowPtrL: *mut ::std::os::raw::c_int,
    h_csrColIndL: *mut ::std::os::raw::c_int,
    h_csrValL: *mut f64,
    nnzU: ::std::os::raw::c_int,
    h_csrRowPtrU: *mut ::std::os::raw::c_int,
    h_csrColIndU: *mut ::std::os::raw::c_int,
    h_csrValU: *mut f64,
    h_P: *mut ::std::os::raw::c_int,
    h_Q: *mut ::std::os::raw::c_int,
    handle: hipsolverRfHandle_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverRfBatchSetupHost(
            batchSize,
            n,
            nnzA,
            h_csrRowPtrA,
            h_csrColIndA,
            h_csrValA_array,
            nnzL,
            h_csrRowPtrL,
            h_csrColIndL,
            h_csrValL,
            nnzU,
            h_csrRowPtrU,
            h_csrColIndU,
            h_csrValU,
            h_P,
            h_Q,
            handle,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverRfBatchSolve`].
pub unsafe fn hipsolverRfBatchSolve(
    handle: hipsolverRfHandle_t,
    P: *mut ::std::os::raw::c_int,
    Q: *mut ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    Temp: *mut f64,
    ldt: ::std::os::raw::c_int,
    XF_array: *mut *mut f64,
    ldxf: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfBatchSolve(handle, P, Q, nrhs, Temp, ldt, XF_array, ldxf) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfBatchZeroPivot`].
pub unsafe fn hipsolverRfBatchZeroPivot(
    handle: hipsolverRfHandle_t,
    position: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfBatchZeroPivot(handle, position) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfCreate`].
pub unsafe fn hipsolverRfCreate(handle: *mut hipsolverRfHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfCreate(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfDestroy`].
pub unsafe fn hipsolverRfDestroy(handle: hipsolverRfHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfDestroy(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfExtractBundledFactorsHost`].
pub unsafe fn hipsolverRfExtractBundledFactorsHost(
    handle: hipsolverRfHandle_t,
    h_nnzM: *mut ::std::os::raw::c_int,
    h_Mp: *mut *mut ::std::os::raw::c_int,
    h_Mi: *mut *mut ::std::os::raw::c_int,
    h_Mx: *mut *mut f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfExtractBundledFactorsHost(handle, h_nnzM, h_Mp, h_Mi, h_Mx) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfExtractSplitFactorsHost`].
pub unsafe fn hipsolverRfExtractSplitFactorsHost(
    handle: hipsolverRfHandle_t,
    h_nnzL: *mut ::std::os::raw::c_int,
    h_Lp: *mut *mut ::std::os::raw::c_int,
    h_Li: *mut *mut ::std::os::raw::c_int,
    h_Lx: *mut *mut f64,
    h_nnzU: *mut ::std::os::raw::c_int,
    h_Up: *mut *mut ::std::os::raw::c_int,
    h_Ui: *mut *mut ::std::os::raw::c_int,
    h_Ux: *mut *mut f64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverRfExtractSplitFactorsHost(
            handle, h_nnzL, h_Lp, h_Li, h_Lx, h_nnzU, h_Up, h_Ui, h_Ux,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverRfGetAlgs`].
pub unsafe fn hipsolverRfGetAlgs(
    handle: hipsolverRfHandle_t,
    fact_alg: *mut hipsolverRfFactorization_t,
    solve_alg: *mut hipsolverRfTriangularSolve_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfGetAlgs(handle, fact_alg, solve_alg) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfGetMatrixFormat`].
pub unsafe fn hipsolverRfGetMatrixFormat(
    handle: hipsolverRfHandle_t,
    format: *mut hipsolverRfMatrixFormat_t,
    diag: *mut hipsolverRfUnitDiagonal_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfGetMatrixFormat(handle, format, diag) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfGetNumericBoostReport`].
pub unsafe fn hipsolverRfGetNumericBoostReport(
    handle: hipsolverRfHandle_t,
    report: *mut hipsolverRfNumericBoostReport_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfGetNumericBoostReport(handle, report) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfGetNumericProperties`].
pub unsafe fn hipsolverRfGetNumericProperties(
    handle: hipsolverRfHandle_t,
    zero: *mut f64,
    boost: *mut f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfGetNumericProperties(handle, zero, boost) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfGetResetValuesFastMode`].
pub unsafe fn hipsolverRfGetResetValuesFastMode(
    handle: hipsolverRfHandle_t,
    fastMode: *mut hipsolverRfResetValuesFastMode_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfGetResetValuesFastMode(handle, fastMode) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfGet_Algs`].
pub unsafe fn hipsolverRfGet_Algs(
    handle: hipsolverRfHandle_t,
    fact_alg: *mut hipsolverRfFactorization_t,
    solve_alg: *mut hipsolverRfTriangularSolve_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfGet_Algs(handle, fact_alg, solve_alg) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfRefactor`].
pub unsafe fn hipsolverRfRefactor(handle: hipsolverRfHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfRefactor(handle) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfResetValues`].
pub unsafe fn hipsolverRfResetValues(
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *mut ::std::os::raw::c_int,
    csrColIndA: *mut ::std::os::raw::c_int,
    csrValA: *mut f64,
    P: *mut ::std::os::raw::c_int,
    Q: *mut ::std::os::raw::c_int,
    handle: hipsolverRfHandle_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfResetValues(n, nnzA, csrRowPtrA, csrColIndA, csrValA, P, Q, handle) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverRfSetAlgs`].
pub unsafe fn hipsolverRfSetAlgs(
    handle: hipsolverRfHandle_t,
    fact_alg: hipsolverRfFactorization_t,
    solve_alg: hipsolverRfTriangularSolve_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfSetAlgs(handle, fact_alg, solve_alg) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfSetMatrixFormat`].
pub unsafe fn hipsolverRfSetMatrixFormat(
    handle: hipsolverRfHandle_t,
    format: hipsolverRfMatrixFormat_t,
    diag: hipsolverRfUnitDiagonal_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfSetMatrixFormat(handle, format, diag) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfSetNumericProperties`].
pub unsafe fn hipsolverRfSetNumericProperties(
    handle: hipsolverRfHandle_t,
    effective_zero: f64,
    boost_val: f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfSetNumericProperties(handle, effective_zero, boost_val) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfSetResetValuesFastMode`].
pub unsafe fn hipsolverRfSetResetValuesFastMode(
    handle: hipsolverRfHandle_t,
    fastMode: hipsolverRfResetValuesFastMode_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfSetResetValuesFastMode(handle, fastMode) }.result()
}
/// Thin wrapper over [`sys::hipsolverRfSetupDevice`].
pub unsafe fn hipsolverRfSetupDevice(
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *mut ::std::os::raw::c_int,
    csrColIndA: *mut ::std::os::raw::c_int,
    csrValA: *mut f64,
    nnzL: ::std::os::raw::c_int,
    csrRowPtrL: *mut ::std::os::raw::c_int,
    csrColIndL: *mut ::std::os::raw::c_int,
    csrValL: *mut f64,
    nnzU: ::std::os::raw::c_int,
    csrRowPtrU: *mut ::std::os::raw::c_int,
    csrColIndU: *mut ::std::os::raw::c_int,
    csrValU: *mut f64,
    P: *mut ::std::os::raw::c_int,
    Q: *mut ::std::os::raw::c_int,
    handle: hipsolverRfHandle_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverRfSetupDevice(
            n, nnzA, csrRowPtrA, csrColIndA, csrValA, nnzL, csrRowPtrL, csrColIndL, csrValL, nnzU,
            csrRowPtrU, csrColIndU, csrValU, P, Q, handle,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverRfSetupHost`].
pub unsafe fn hipsolverRfSetupHost(
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    h_csrRowPtrA: *mut ::std::os::raw::c_int,
    h_csrColIndA: *mut ::std::os::raw::c_int,
    h_csrValA: *mut f64,
    nnzL: ::std::os::raw::c_int,
    h_csrRowPtrL: *mut ::std::os::raw::c_int,
    h_csrColIndL: *mut ::std::os::raw::c_int,
    h_csrValL: *mut f64,
    nnzU: ::std::os::raw::c_int,
    h_csrRowPtrU: *mut ::std::os::raw::c_int,
    h_csrColIndU: *mut ::std::os::raw::c_int,
    h_csrValU: *mut f64,
    h_P: *mut ::std::os::raw::c_int,
    h_Q: *mut ::std::os::raw::c_int,
    handle: hipsolverRfHandle_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverRfSetupHost(
            n,
            nnzA,
            h_csrRowPtrA,
            h_csrColIndA,
            h_csrValA,
            nnzL,
            h_csrRowPtrL,
            h_csrColIndL,
            h_csrValL,
            nnzU,
            h_csrRowPtrU,
            h_csrColIndU,
            h_csrValU,
            h_P,
            h_Q,
            handle,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverRfSolve`].
pub unsafe fn hipsolverRfSolve(
    handle: hipsolverRfHandle_t,
    P: *mut ::std::os::raw::c_int,
    Q: *mut ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    Temp: *mut f64,
    ldt: ::std::os::raw::c_int,
    XF: *mut f64,
    ldxf: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverRfSolve(handle, P, Q, nrhs, Temp, ldt, XF, ldxf) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSBgels`].
pub unsafe fn hipsolverSBgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSBgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSBgels_bufferSize`].
pub unsafe fn hipsolverSBgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSBgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSBgesv`].
pub unsafe fn hipsolverSBgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSBgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSBgesv_bufferSize`].
pub unsafe fn hipsolverSBgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSBgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSHgels`].
pub unsafe fn hipsolverSHgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSHgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSHgels_bufferSize`].
pub unsafe fn hipsolverSHgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSHgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSHgesv`].
pub unsafe fn hipsolverSHgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSHgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSHgesv_bufferSize`].
pub unsafe fn hipsolverSHgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSHgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSSgels`].
pub unsafe fn hipsolverSSgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSSgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSSgels_bufferSize`].
pub unsafe fn hipsolverSSgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSSgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverSSgesv`].
pub unsafe fn hipsolverSSgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSSgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSSgesv_bufferSize`].
pub unsafe fn hipsolverSSgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSSgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSXgels`].
pub unsafe fn hipsolverSXgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSXgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSXgels_bufferSize`].
pub unsafe fn hipsolverSXgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSXgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSXgesv`].
pub unsafe fn hipsolverSXgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSXgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSXgesv_bufferSize`].
pub unsafe fn hipsolverSXgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSXgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSetDeterministicMode`].
pub unsafe fn hipsolverSetDeterministicMode(
    handle: hipsolverHandle_t,
    mode: hipsolverDeterministicMode_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSetDeterministicMode(handle, mode) }.result()
}
/// Thin wrapper over [`sys::hipsolverSetStream`].
pub unsafe fn hipsolverSetStream(
    handle: hipsolverHandle_t,
    streamId: hipStream_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSetStream(handle, streamId) }.result()
}
/// Thin wrapper over [`sys::hipsolverSgebrd`].
pub unsafe fn hipsolverSgebrd(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tauq: *mut f32,
    taup: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSgebrd(handle, m, n, A, lda, D, E, tauq, taup, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverSgebrd_bufferSize`].
pub unsafe fn hipsolverSgebrd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSgebrd_bufferSize(handle, m, n, lwork) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgelsBatched`].
pub unsafe fn hipsolverSgelsBatched(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    C: *mut *mut f32,
    ldc: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgelsBatched(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            C,
            ldc,
            work,
            lwork,
            hInfo,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgelsBatched_bufferSize`].
pub unsafe fn hipsolverSgelsBatched_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    C: *mut *mut f32,
    ldc: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgelsBatched_bufferSize(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            C,
            ldc,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSgeqrf`].
pub unsafe fn hipsolverSgeqrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSgeqrf(handle, m, n, A, lda, tau, work, lwork, devInfo) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgeqrfBatched`].
pub unsafe fn hipsolverSgeqrfBatched(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut *mut f32,
    work: *mut f32,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgeqrfBatched(handle, m, n, A, lda, tau, work, lwork, hInfo, batch_count)
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgeqrfBatched_bufferSize`].
pub unsafe fn hipsolverSgeqrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSgeqrfBatched_bufferSize(handle, m, n, A, lda, lwork, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverSgeqrf_bufferSize`].
pub unsafe fn hipsolverSgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSgeqrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverSgesvd`].
pub unsafe fn hipsolverSgesvd(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut f32,
    ldu: ::std::os::raw::c_int,
    V: *mut f32,
    ldv: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    rwork: *mut f32,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgesvd(
            handle, jobu, jobv, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, rwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSgesvd_bufferSize`].
pub unsafe fn hipsolverSgesvd_bufferSize(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSgesvd_bufferSize(handle, jobu, jobv, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverSgesvdj`].
pub unsafe fn hipsolverSgesvdj(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut f32,
    ldu: ::std::os::raw::c_int,
    V: *mut f32,
    ldv: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgesvdj(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSgesvdjBatched`].
pub unsafe fn hipsolverSgesvdjBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    S: *mut f32,
    U: *mut f32,
    ldu: ::std::os::raw::c_int,
    V: *mut f32,
    ldv: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgesvdjBatched(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSgesvdjBatched_bufferSize`].
pub unsafe fn hipsolverSgesvdjBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    S: *const f32,
    U: *const f32,
    ldu: ::std::os::raw::c_int,
    V: *const f32,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgesvdjBatched_bufferSize(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSgesvdj_bufferSize`].
pub unsafe fn hipsolverSgesvdj_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    S: *const f32,
    U: *const f32,
    ldu: ::std::os::raw::c_int,
    V: *const f32,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgesvdj_bufferSize(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSgetrf`].
pub unsafe fn hipsolverSgetrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSgetrf(handle, m, n, A, lda, work, lwork, devIpiv, devInfo) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgetrfBatched`].
pub unsafe fn hipsolverSgetrfBatched(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: usize,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgetrfBatched(
            handle,
            m,
            n,
            A,
            lda,
            work,
            lwork,
            devIpiv,
            strideP,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgetrfBatched_bufferSize`].
pub unsafe fn hipsolverSgetrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgetrfBatched_bufferSize(handle, m, n, A, lda, strideP, lwork, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSgetrf_bufferSize`].
pub unsafe fn hipsolverSgetrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSgetrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgetriBatched`].
pub unsafe fn hipsolverSgetriBatched(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    C: *mut *mut f32,
    ldc: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: usize,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgetriBatched(
            handle,
            n,
            A,
            lda,
            devIpiv,
            strideP,
            C,
            ldc,
            work,
            lwork,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgetriBatched_bufferSize`].
pub unsafe fn hipsolverSgetriBatched_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    C: *mut *mut f32,
    ldc: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgetriBatched_bufferSize(
            handle,
            n,
            A,
            lda,
            devIpiv,
            strideP,
            C,
            ldc,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSgetrs`].
pub unsafe fn hipsolverSgetrs(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgetrs(
            handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgetrsBatched`].
pub unsafe fn hipsolverSgetrsBatched(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    B: *mut *mut f32,
    ldb: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgetrsBatched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            devIpiv,
            strideP,
            B,
            ldb,
            work,
            lwork,
            hInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverSgetrsBatched_bufferSize`].
pub unsafe fn hipsolverSgetrsBatched_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    B: *mut *mut f32,
    ldb: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgetrsBatched_bufferSize(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            devIpiv,
            strideP,
            B,
            ldb,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSgetrs_bufferSize`].
pub unsafe fn hipsolverSgetrs_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSgetrs_bufferSize(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSorgbr`].
pub unsafe fn hipsolverSorgbr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSorgbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverSorgbr_bufferSize`].
pub unsafe fn hipsolverSorgbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSorgbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverSorgqr`].
pub unsafe fn hipsolverSorgqr(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSorgqr(handle, m, n, k, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverSorgqr_bufferSize`].
pub unsafe fn hipsolverSorgqr_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSorgqr_bufferSize(handle, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverSorgtr`].
pub unsafe fn hipsolverSorgtr(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSorgtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverSorgtr_bufferSize`].
pub unsafe fn hipsolverSorgtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSorgtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverSormqr`].
pub unsafe fn hipsolverSormqr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSormqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSormqr_bufferSize`].
pub unsafe fn hipsolverSormqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSormqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSormtr`].
pub unsafe fn hipsolverSormtr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSormtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSormtr_bufferSize`].
pub unsafe fn hipsolverSormtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    tau: *mut f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSormtr_bufferSize(handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsreigsHost`].
pub unsafe fn hipsolverSpCcsreigsHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    left_bottom_corner: hipFloatComplex,
    right_upper_corner: hipFloatComplex,
    num_eigs: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsreigsHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            left_bottom_corner,
            right_upper_corner,
            num_eigs,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsreigvsi`].
pub unsafe fn hipsolverSpCcsreigvsi(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    mu0: hipFloatComplex,
    x0: *const hipFloatComplex,
    maxite: ::std::os::raw::c_int,
    tolerance: f32,
    mu: *mut hipFloatComplex,
    x: *mut hipFloatComplex,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsreigvsi(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, mu0, x0, maxite, tolerance, mu,
            x,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsreigvsiHost`].
pub unsafe fn hipsolverSpCcsreigvsiHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    mu0: hipFloatComplex,
    x0: *const hipFloatComplex,
    maxite: ::std::os::raw::c_int,
    tolerance: f32,
    mu: *mut hipFloatComplex,
    x: *mut hipFloatComplex,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsreigvsiHost(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, mu0, x0, maxite, tolerance, mu,
            x,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsrlsqvqrHost`].
pub unsafe fn hipsolverSpCcsrlsqvqrHost(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipFloatComplex,
    tolerance: f32,
    rankA: *mut ::std::os::raw::c_int,
    x: *mut hipFloatComplex,
    p: *mut ::std::os::raw::c_int,
    min_norm: *mut f32,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrlsqvqrHost(
            handle, m, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, b, tolerance, rankA, x, p,
            min_norm,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsrlsvchol`].
pub unsafe fn hipsolverSpCcsrlsvchol(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipFloatComplex,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut hipFloatComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrlsvchol(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsrlsvcholHost`].
pub unsafe fn hipsolverSpCcsrlsvcholHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipFloatComplex,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut hipFloatComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrlsvcholHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsrlsvluHost`].
pub unsafe fn hipsolverSpCcsrlsvluHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipFloatComplex,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut hipFloatComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrlsvluHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverSpCcsrlsvqr`].
pub unsafe fn hipsolverSpCcsrlsvqr(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPts: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipFloatComplex,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut hipFloatComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrlsvqr(
            handle,
            n,
            nnz,
            descrA,
            csrVal,
            csrRowPts,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsrlsvqr`].
pub unsafe fn hipsolverSpCcsrlsvqr(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipFloatComplex,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut hipFloatComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrlsvqr(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsrlsvqrHost`].
pub unsafe fn hipsolverSpCcsrlsvqrHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipFloatComplex,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut hipFloatComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrlsvqrHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsrqrBufferInfoBatched`].
pub unsafe fn hipsolverSpCcsrqrBufferInfoBatched(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    batchSize: ::std::os::raw::c_int,
    info: hipcsrqrInfo_t,
    internalDataInBytes: *mut usize,
    workspaceInBytes: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrqrBufferInfoBatched(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            batchSize,
            info,
            internalDataInBytes,
            workspaceInBytes,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsrqrsvBatched`].
pub unsafe fn hipsolverSpCcsrqrsvBatched(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipFloatComplex,
    x: *mut hipFloatComplex,
    batchSize: ::std::os::raw::c_int,
    info: hipcsrqrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrqrsvBatched(
            handle, m, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, b, x, batchSize, info,
            pBuffer,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCcsrzfdHost`].
pub unsafe fn hipsolverSpCcsrzfdHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipFloatComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    p: *mut ::std::os::raw::c_int,
    numnz: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpCcsrzfdHost(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, p, numnz,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpCreate`].
pub unsafe fn hipsolverSpCreate(handle: *mut hipsolverSpHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpCreate(handle) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpCreateCsrInfo`].
pub unsafe fn hipsolverSpCreateCsrInfo(info: *mut hipcsrqrInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpCreateCsrInfo(info) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDcsreigsHost`].
pub unsafe fn hipsolverSpDcsreigsHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    left_bottom_corner: hipDoubleComplex,
    right_upper_corner: hipDoubleComplex,
    num_eigs: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsreigsHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            left_bottom_corner,
            right_upper_corner,
            num_eigs,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDcsreigvsi`].
pub unsafe fn hipsolverSpDcsreigvsi(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    mu0: f64,
    x0: *const f64,
    maxite: ::std::os::raw::c_int,
    tolerance: f64,
    mu: *mut f64,
    x: *mut f64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsreigvsi(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, mu0, x0, maxite, tolerance, mu,
            x,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDcsreigvsiHost`].
pub unsafe fn hipsolverSpDcsreigvsiHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    mu0: f64,
    x0: *const f64,
    maxite: ::std::os::raw::c_int,
    tolerance: f64,
    mu: *mut f64,
    x: *mut f64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsreigvsiHost(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, mu0, x0, maxite, tolerance, mu,
            x,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDcsrlsqvqrHost`].
pub unsafe fn hipsolverSpDcsrlsqvqrHost(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f64,
    tolerance: f64,
    rankA: *mut ::std::os::raw::c_int,
    x: *mut f64,
    p: *mut ::std::os::raw::c_int,
    min_norm: *mut f64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsrlsqvqrHost(
            handle, m, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, b, tolerance, rankA, x, p,
            min_norm,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpDcsrlsvchol`].
pub unsafe fn hipsolverSpDcsrlsvchol(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f64,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut f64,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsrlsvchol(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpDcsrlsvcholHost`].
pub unsafe fn hipsolverSpDcsrlsvcholHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f64,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut f64,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsrlsvcholHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDcsrlsvluHost`].
pub unsafe fn hipsolverSpDcsrlsvluHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f64,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut f64,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsrlsvluHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpDcsrlsvqr`].
pub unsafe fn hipsolverSpDcsrlsvqr(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f64,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut f64,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsrlsvqr(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDcsrlsvqrHost`].
pub unsafe fn hipsolverSpDcsrlsvqrHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f64,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut f64,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsrlsvqrHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDcsrqrBufferInfoBatched`].
pub unsafe fn hipsolverSpDcsrqrBufferInfoBatched(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    batchSize: ::std::os::raw::c_int,
    info: hipcsrqrInfo_t,
    internalDataInBytes: *mut usize,
    workspaceInBytes: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsrqrBufferInfoBatched(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            batchSize,
            info,
            internalDataInBytes,
            workspaceInBytes,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDcsrqrsvBatched`].
pub unsafe fn hipsolverSpDcsrqrsvBatched(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f64,
    x: *mut f64,
    batchSize: ::std::os::raw::c_int,
    info: hipcsrqrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsrqrsvBatched(
            handle, m, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, b, x, batchSize, info,
            pBuffer,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDcsrzfdHost`].
pub unsafe fn hipsolverSpDcsrzfdHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    p: *mut ::std::os::raw::c_int,
    numnz: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpDcsrzfdHost(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, p, numnz,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpDestroy`].
pub unsafe fn hipsolverSpDestroy(handle: hipsolverSpHandle_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpDestroy(handle) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpDestroyCsrInfo`].
pub unsafe fn hipsolverSpDestroyCsrInfo(info: hipcsrqrInfo_t) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpDestroyCsrInfo(info) }.result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpGetStream`].
pub unsafe fn hipsolverSpGetStream(
    handle: hipsolverSpHandle_t,
    streamId: *mut hipStream_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpGetStream(handle, streamId) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsreigsHost`].
pub unsafe fn hipsolverSpScsreigsHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    left_bottom_corner: hipFloatComplex,
    right_upper_corner: hipFloatComplex,
    num_eigs: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsreigsHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            left_bottom_corner,
            right_upper_corner,
            num_eigs,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsreigvsi`].
pub unsafe fn hipsolverSpScsreigvsi(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    mu0: f32,
    x0: *const f32,
    maxite: ::std::os::raw::c_int,
    tolerance: f32,
    mu: *mut f32,
    x: *mut f32,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsreigvsi(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, mu0, x0, maxite, tolerance, mu,
            x,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsreigvsiHost`].
pub unsafe fn hipsolverSpScsreigvsiHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    mu0: f32,
    x0: *const f32,
    maxite: ::std::os::raw::c_int,
    tolerance: f32,
    mu: *mut f32,
    x: *mut f32,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsreigvsiHost(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, mu0, x0, maxite, tolerance, mu,
            x,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsrlsqvqrHost`].
pub unsafe fn hipsolverSpScsrlsqvqrHost(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f32,
    tolerance: f32,
    rankA: *mut ::std::os::raw::c_int,
    x: *mut f32,
    p: *mut ::std::os::raw::c_int,
    min_norm: *mut f32,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrlsqvqrHost(
            handle, m, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, b, tolerance, rankA, x, p,
            min_norm,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpScsrlsvchol`].
pub unsafe fn hipsolverSpScsrlsvchol(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f32,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut f32,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrlsvchol(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpScsrlsvcholHost`].
pub unsafe fn hipsolverSpScsrlsvcholHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f32,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut f32,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrlsvcholHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsrlsvluHost`].
pub unsafe fn hipsolverSpScsrlsvluHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f32,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut f32,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrlsvluHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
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
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsolverSpScsrlsvqr`].
pub unsafe fn hipsolverSpScsrlsvqr(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPts: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f32,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut f32,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrlsvqr(
            handle,
            n,
            nnz,
            descrA,
            csrVal,
            csrRowPts,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsrlsvqr`].
pub unsafe fn hipsolverSpScsrlsvqr(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f32,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut f32,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrlsvqr(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsrlsvqrHost`].
pub unsafe fn hipsolverSpScsrlsvqrHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f32,
    tolerance: f32,
    reorder: ::std::os::raw::c_int,
    x: *mut f32,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrlsvqrHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsrqrBufferInfoBatched`].
pub unsafe fn hipsolverSpScsrqrBufferInfoBatched(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    batchSize: ::std::os::raw::c_int,
    info: hipcsrqrInfo_t,
    internalDataInBytes: *mut usize,
    workspaceInBytes: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrqrBufferInfoBatched(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            batchSize,
            info,
            internalDataInBytes,
            workspaceInBytes,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsrqrsvBatched`].
pub unsafe fn hipsolverSpScsrqrsvBatched(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const f32,
    x: *mut f32,
    batchSize: ::std::os::raw::c_int,
    info: hipcsrqrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrqrsvBatched(
            handle, m, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, b, x, batchSize, info,
            pBuffer,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpScsrzfdHost`].
pub unsafe fn hipsolverSpScsrzfdHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    p: *mut ::std::os::raw::c_int,
    numnz: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpScsrzfdHost(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, p, numnz,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpSetStream`].
pub unsafe fn hipsolverSpSetStream(
    handle: hipsolverSpHandle_t,
    streamId: hipStream_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpSetStream(handle, streamId) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpXcsrmetisndHost`].
pub unsafe fn hipsolverSpXcsrmetisndHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    options: *const i64,
    p: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpXcsrmetisndHost(handle, n, nnzA, descrA, csrRowPtr, csrColInd, options, p)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpXcsrpermHost`].
pub unsafe fn hipsolverSpXcsrpermHost(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrRowPtr: *mut ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    p: *const ::std::os::raw::c_int,
    q: *const ::std::os::raw::c_int,
    map: *mut ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpXcsrpermHost(
            handle, m, n, nnzA, descrA, csrRowPtr, csrColInd, p, q, map, pBuffer,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpXcsrperm_bufferSizeHost`].
pub unsafe fn hipsolverSpXcsrperm_bufferSizeHost(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrRowPtr: *mut ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    p: *const ::std::os::raw::c_int,
    q: *const ::std::os::raw::c_int,
    bufferSizeInBytes: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpXcsrperm_bufferSizeHost(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrRowPtr,
            csrColInd,
            p,
            q,
            bufferSizeInBytes,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpXcsrqrAnalysisBatched`].
pub unsafe fn hipsolverSpXcsrqrAnalysisBatched(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    info: hipcsrqrInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpXcsrqrAnalysisBatched(
            handle, m, n, nnzA, descrA, csrRowPtr, csrColInd, info,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpXcsrsymamdHost`].
pub unsafe fn hipsolverSpXcsrsymamdHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    p: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpXcsrsymamdHost(handle, n, nnzA, descrA, csrRowPtr, csrColInd, p) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpXcsrsymmdqHost`].
pub unsafe fn hipsolverSpXcsrsymmdqHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    p: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpXcsrsymmdqHost(handle, n, nnzA, descrA, csrRowPtr, csrColInd, p) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpXcsrsymrcmHost`].
pub unsafe fn hipsolverSpXcsrsymrcmHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    p: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpXcsrsymrcmHost(handle, n, nnzA, descrA, csrRowPtr, csrColInd, p) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsreigsHost`].
pub unsafe fn hipsolverSpZcsreigsHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    left_bottom_corner: hipDoubleComplex,
    right_upper_corner: hipDoubleComplex,
    num_eigs: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsreigsHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            left_bottom_corner,
            right_upper_corner,
            num_eigs,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsreigvsi`].
pub unsafe fn hipsolverSpZcsreigvsi(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    mu0: hipDoubleComplex,
    x0: *const hipDoubleComplex,
    maxite: ::std::os::raw::c_int,
    tolerance: f64,
    mu: *mut hipDoubleComplex,
    x: *mut hipDoubleComplex,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsreigvsi(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, mu0, x0, maxite, tolerance, mu,
            x,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsreigvsiHost`].
pub unsafe fn hipsolverSpZcsreigvsiHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    mu0: hipDoubleComplex,
    x0: *const hipDoubleComplex,
    maxite: ::std::os::raw::c_int,
    tolerance: f64,
    mu: *mut hipDoubleComplex,
    x: *mut hipDoubleComplex,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsreigvsiHost(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, mu0, x0, maxite, tolerance, mu,
            x,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsrlsqvqrHost`].
pub unsafe fn hipsolverSpZcsrlsqvqrHost(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipDoubleComplex,
    tolerance: f64,
    rankA: *mut ::std::os::raw::c_int,
    x: *mut hipDoubleComplex,
    p: *mut ::std::os::raw::c_int,
    min_norm: *mut f64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsrlsqvqrHost(
            handle, m, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, b, tolerance, rankA, x, p,
            min_norm,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsrlsvchol`].
pub unsafe fn hipsolverSpZcsrlsvchol(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipDoubleComplex,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut hipDoubleComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsrlsvchol(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsrlsvcholHost`].
pub unsafe fn hipsolverSpZcsrlsvcholHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipDoubleComplex,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut hipDoubleComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsrlsvcholHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsrlsvluHost`].
pub unsafe fn hipsolverSpZcsrlsvluHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipDoubleComplex,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut hipDoubleComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsrlsvluHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-25040",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsolverSpZcsrlsvqr`].
pub unsafe fn hipsolverSpZcsrlsvqr(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipDoubleComplex,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut hipDoubleComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsrlsvqr(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsrlsvqrHost`].
pub unsafe fn hipsolverSpZcsrlsvqrHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipDoubleComplex,
    tolerance: f64,
    reorder: ::std::os::raw::c_int,
    x: *mut hipDoubleComplex,
    singularity: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsrlsvqrHost(
            handle,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            b,
            tolerance,
            reorder,
            x,
            singularity,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsrqrBufferInfoBatched`].
pub unsafe fn hipsolverSpZcsrqrBufferInfoBatched(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    batchSize: ::std::os::raw::c_int,
    info: hipcsrqrInfo_t,
    internalDataInBytes: *mut usize,
    workspaceInBytes: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsrqrBufferInfoBatched(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrVal,
            csrRowPtr,
            csrColInd,
            batchSize,
            info,
            internalDataInBytes,
            workspaceInBytes,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsrqrsvBatched`].
pub unsafe fn hipsolverSpZcsrqrsvBatched(
    handle: hipsolverSpHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    b: *const hipDoubleComplex,
    x: *mut hipDoubleComplex,
    batchSize: ::std::os::raw::c_int,
    info: hipcsrqrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsrqrsvBatched(
            handle, m, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, b, x, batchSize, info,
            pBuffer,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverSpZcsrzfdHost`].
pub unsafe fn hipsolverSpZcsrzfdHost(
    handle: hipsolverSpHandle_t,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    p: *mut ::std::os::raw::c_int,
    numnz: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpZcsrzfdHost(
            handle, n, nnzA, descrA, csrVal, csrRowPtr, csrColInd, p, numnz,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpotrf`].
pub unsafe fn hipsolverSpotrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverSpotrfBatched`].
pub unsafe fn hipsolverSpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpotrfBatched(handle, uplo, n, A, lda, work, lwork, devInfo, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpotrfBatched_bufferSize`].
pub unsafe fn hipsolverSpotrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpotrfBatched_bufferSize(handle, uplo, n, A, lda, lwork, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverSpotrf_bufferSize`].
pub unsafe fn hipsolverSpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverSpotri`].
pub unsafe fn hipsolverSpotri(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverSpotri_bufferSize`].
pub unsafe fn hipsolverSpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverSpotrs`].
pub unsafe fn hipsolverSpotrs(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverSpotrsBatched`].
pub unsafe fn hipsolverSpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut *mut f32,
    ldb: ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpotrsBatched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            B,
            ldb,
            work,
            lwork,
            devInfo,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpotrsBatched_bufferSize`].
pub unsafe fn hipsolverSpotrsBatched_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut *mut f32,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSpotrsBatched_bufferSize(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            B,
            ldb,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSpotrs_bufferSize`].
pub unsafe fn hipsolverSpotrs_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSpotrs_bufferSize(handle, uplo, n, nrhs, A, lda, B, ldb, lwork) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverSsyevd`].
pub unsafe fn hipsolverSsyevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSsyevd(handle, jobz, uplo, n, A, lda, D, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverSsyevd_bufferSize`].
pub unsafe fn hipsolverSsyevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSsyevd_bufferSize(handle, jobz, uplo, n, A, lda, D, lwork) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsolverSsyevdx`].
pub unsafe fn hipsolverSsyevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsyevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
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
/// Thin wrapper over [`sys::hipsolverSsyevdx_bufferSize`].
pub unsafe fn hipsolverSsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsyevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSsyevj`].
pub unsafe fn hipsolverSsyevj(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsyevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSsyevjBatched`].
pub unsafe fn hipsolverSsyevjBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsyevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSsyevjBatched_bufferSize`].
pub unsafe fn hipsolverSsyevjBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsyevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSsyevj_bufferSize`].
pub unsafe fn hipsolverSsyevj_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    W: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSsyevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverSsygvd`].
pub unsafe fn hipsolverSsygvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsygvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSsygvd_bufferSize`].
pub unsafe fn hipsolverSsygvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsygvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsolverSsygvdx`].
pub unsafe fn hipsolverSsygvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsygvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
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
/// Thin wrapper over [`sys::hipsolverSsygvdx_bufferSize`].
pub unsafe fn hipsolverSsygvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    vl: f32,
    vu: f32,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsygvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSsygvj`].
pub unsafe fn hipsolverSsygvj(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsygvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSsygvj_bufferSize`].
pub unsafe fn hipsolverSsygvj_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    W: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverSsygvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverSsytrd`].
pub unsafe fn hipsolverSsytrd(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut f32,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSsytrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverSsytrd_bufferSize`].
pub unsafe fn hipsolverSsytrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    D: *mut f32,
    E: *mut f32,
    tau: *mut f32,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSsytrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverSsytrf`].
pub unsafe fn hipsolverSsytrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut f32,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverSsytrf_bufferSize`].
pub unsafe fn hipsolverSsytrf_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut f32,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverSsytrf_bufferSize(handle, n, A, lda, lwork) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXgeev`].
pub unsafe fn hipsolverXgeev(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobvl: hipsolverEigMode_t,
    jobvr: hipsolverEigMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    dataTypeVL: hipDataType,
    VL: *mut ::std::os::raw::c_void,
    ldvl: i64,
    dataTypeVR: hipDataType,
    VR: *mut ::std::os::raw::c_void,
    ldvr: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgeev(
            handle,
            params,
            jobvl,
            jobvr,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            dataTypeVL,
            VL,
            ldvl,
            dataTypeVR,
            VR,
            ldvr,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXgeev_bufferSize`].
pub unsafe fn hipsolverXgeev_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobvl: hipsolverEigMode_t,
    jobvr: hipsolverEigMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *const ::std::os::raw::c_void,
    dataTypeVL: hipDataType,
    VL: *const ::std::os::raw::c_void,
    ldvl: i64,
    dataTypeVR: hipDataType,
    VR: *const ::std::os::raw::c_void,
    ldvr: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgeev_bufferSize(
            handle,
            params,
            jobvl,
            jobvr,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            dataTypeVL,
            VL,
            ldvl,
            dataTypeVR,
            VR,
            ldvr,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverXgeqrf`].
pub unsafe fn hipsolverXgeqrf(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeTau: hipDataType,
    tau: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    bufferOnDevice: *mut ::std::os::raw::c_void,
    workspaceInBytesOnDevice: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgeqrf(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeTau,
            tau,
            computeType,
            bufferOnDevice,
            workspaceInBytesOnDevice,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverXgeqrf_bufferSize`].
pub unsafe fn hipsolverXgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeTau: hipDataType,
    tau: *const ::std::os::raw::c_void,
    computeType: hipDataType,
    workspaceInBytesOnDevice: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgeqrf_bufferSize(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeTau,
            tau,
            computeType,
            workspaceInBytesOnDevice,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXgesvd`].
pub unsafe fn hipsolverXgesvd(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobu: ::std::os::raw::c_schar,
    jobvt: ::std::os::raw::c_schar,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgesvd(
            handle,
            params,
            jobu,
            jobvt,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXgesvd_bufferSize`].
pub unsafe fn hipsolverXgesvd_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobu: ::std::os::raw::c_schar,
    jobvt: ::std::os::raw::c_schar,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgesvd_bufferSize(
            handle,
            params,
            jobu,
            jobvt,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverXgesvdjGetResidual`].
pub unsafe fn hipsolverXgesvdjGetResidual(
    handle: hipsolverHandle_t,
    info: hipsolverGesvdjInfo_t,
    residual: *mut f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXgesvdjGetResidual(handle, info, residual) }.result()
}
/// Thin wrapper over [`sys::hipsolverXgesvdjGetSweeps`].
pub unsafe fn hipsolverXgesvdjGetSweeps(
    handle: hipsolverHandle_t,
    info: hipsolverGesvdjInfo_t,
    executed_sweeps: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXgesvdjGetSweeps(handle, info, executed_sweeps) }.result()
}
/// Thin wrapper over [`sys::hipsolverXgesvdjSetMaxSweeps`].
pub unsafe fn hipsolverXgesvdjSetMaxSweeps(
    info: hipsolverGesvdjInfo_t,
    max_sweeps: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXgesvdjSetMaxSweeps(info, max_sweeps) }.result()
}
/// Thin wrapper over [`sys::hipsolverXgesvdjSetSortEig`].
pub unsafe fn hipsolverXgesvdjSetSortEig(
    info: hipsolverGesvdjInfo_t,
    sort_eig: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXgesvdjSetSortEig(info, sort_eig) }.result()
}
/// Thin wrapper over [`sys::hipsolverXgesvdjSetTolerance`].
pub unsafe fn hipsolverXgesvdjSetTolerance(
    info: hipsolverGesvdjInfo_t,
    tolerance: f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXgesvdjSetTolerance(info, tolerance) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXgesvdp`].
pub unsafe fn hipsolverXgesvdp(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
    h_err_sigma: *mut f64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgesvdp(
            handle,
            params,
            jobz,
            econ,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
            h_err_sigma,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXgesvdp_bufferSize`].
pub unsafe fn hipsolverXgesvdp_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgesvdp_bufferSize(
            handle,
            params,
            jobz,
            econ,
            m,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXgesvdr`].
pub unsafe fn hipsolverXgesvdr(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: i64,
    n: i64,
    k: i64,
    p: i64,
    niters: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgesvdr(
            handle,
            params,
            jobu,
            jobv,
            m,
            n,
            k,
            p,
            niters,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXgesvdr_bufferSize`].
pub unsafe fn hipsolverXgesvdr_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: i64,
    n: i64,
    k: i64,
    p: i64,
    niters: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeS: hipDataType,
    S: *mut ::std::os::raw::c_void,
    dataTypeU: hipDataType,
    U: *mut ::std::os::raw::c_void,
    ldu: i64,
    dataTypeV: hipDataType,
    V: *mut ::std::os::raw::c_void,
    ldv: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgesvdr_bufferSize(
            handle,
            params,
            jobu,
            jobv,
            m,
            n,
            k,
            p,
            niters,
            dataTypeA,
            A,
            lda,
            dataTypeS,
            S,
            dataTypeU,
            U,
            ldu,
            dataTypeV,
            V,
            ldv,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverXgetrf`].
pub unsafe fn hipsolverXgetrf(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *mut i64,
    computeType: hipDataType,
    bufferOnDevice: *mut ::std::os::raw::c_void,
    workspaceInBytesOnDevice: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgetrf(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            devIpiv,
            computeType,
            bufferOnDevice,
            workspaceInBytesOnDevice,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverXgetrf_bufferSize`].
pub unsafe fn hipsolverXgetrf_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    m: i64,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgetrf_bufferSize(
            handle,
            params,
            m,
            n,
            dataTypeA,
            A,
            lda,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverXgetrs`].
pub unsafe fn hipsolverXgetrs(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    trans: hipsolverOperation_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *mut i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    work: *mut ::std::os::raw::c_void,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgetrs(
            handle, params, trans, n, nrhs, dataTypeA, A, lda, devIpiv, dataTypeB, B, ldb, work,
            lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsolverXgetrs_bufferSize`].
pub unsafe fn hipsolverXgetrs_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    devIpiv: *const i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXgetrs_bufferSize(
            handle, trans, n, nrhs, dataTypeA, A, lda, devIpiv, dataTypeB, B, ldb, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXlarft`].
pub unsafe fn hipsolverXlarft(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    direct: hipsolverDirectMode_t,
    storev: hipsolverStorevMode_t,
    n: i64,
    k: i64,
    dataTypeV: hipDataType,
    V: *const ::std::os::raw::c_void,
    ldv: i64,
    dataTypeTau: hipDataType,
    tau: *const ::std::os::raw::c_void,
    dataTypeT: hipDataType,
    T: *mut ::std::os::raw::c_void,
    ldt: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXlarft(
            handle,
            params,
            direct,
            storev,
            n,
            k,
            dataTypeV,
            V,
            ldv,
            dataTypeTau,
            tau,
            dataTypeT,
            T,
            ldt,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXlarft_bufferSize`].
pub unsafe fn hipsolverXlarft_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    direct: hipsolverDirectMode_t,
    storev: hipsolverStorevMode_t,
    n: i64,
    k: i64,
    dataTypeV: hipDataType,
    V: *const ::std::os::raw::c_void,
    ldv: i64,
    dataTypeTau: hipDataType,
    tau: *const ::std::os::raw::c_void,
    dataTypeT: hipDataType,
    T: *mut ::std::os::raw::c_void,
    ldt: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXlarft_bufferSize(
            handle,
            params,
            direct,
            storev,
            n,
            k,
            dataTypeV,
            V,
            ldv,
            dataTypeTau,
            tau,
            dataTypeT,
            T,
            ldt,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXpotrf`].
pub unsafe fn hipsolverXpotrf(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXpotrf(
            handle,
            params,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXpotrf_bufferSize`].
pub unsafe fn hipsolverXpotrf_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXpotrf_bufferSize(
            handle,
            params,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXpotrs`].
pub unsafe fn hipsolverXpotrs(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    work: *mut ::std::os::raw::c_void,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXpotrs(
            handle, params, uplo, n, nrhs, dataTypeA, A, lda, dataTypeB, B, ldb, work, lwork,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXpotrs_bufferSize`].
pub unsafe fn hipsolverXpotrs_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    lwork: *mut i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXpotrs_bufferSize(
            handle, params, uplo, n, nrhs, dataTypeA, A, lda, dataTypeB, B, ldb, lwork,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXsyevBatched`].
pub unsafe fn hipsolverXsyevBatched(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    info: *mut ::std::os::raw::c_int,
    batch_count: i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXsyevBatched(
            handle,
            params,
            jobz,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            info,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXsyevBatched_bufferSize`].
pub unsafe fn hipsolverXsyevBatched_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *const ::std::os::raw::c_void,
    lda: i64,
    dataTypeW: hipDataType,
    W: *const ::std::os::raw::c_void,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
    batch_count: i64,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXsyevBatched_bufferSize(
            handle,
            params,
            jobz,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeW,
            W,
            computeType,
            lwork,
            workspaceInBytesOnHost,
            batch_count,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXsyevd`].
pub unsafe fn hipsolverXsyevd(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    evect: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeD: hipDataType,
    D: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXsyevd(
            handle,
            params,
            evect,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeD,
            D,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXsyevd_bufferSize`].
pub unsafe fn hipsolverXsyevd_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    evect: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    dataTypeD: hipDataType,
    D: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXsyevd_bufferSize(
            handle,
            params,
            evect,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            dataTypeD,
            D,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXsyevdx`].
pub unsafe fn hipsolverXsyevdx(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    evect: hipsolverEigMode_t,
    erange: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    vl: *mut ::std::os::raw::c_void,
    vu: *mut ::std::os::raw::c_void,
    il: i64,
    iu: i64,
    h_nev: *mut i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXsyevdx(
            handle,
            params,
            evect,
            erange,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            h_nev,
            dataTypeW,
            W,
            computeType,
            work,
            lwork,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXsyevdx_bufferSize`].
pub unsafe fn hipsolverXsyevdx_bufferSize(
    handle: hipsolverHandle_t,
    params: hipsolverDnParams_t,
    evect: hipsolverEigMode_t,
    erange: hipsolverEigRange_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    vl: *mut ::std::os::raw::c_void,
    vu: *mut ::std::os::raw::c_void,
    il: i64,
    iu: i64,
    h_nev: *mut i64,
    dataTypeW: hipDataType,
    W: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    lwork: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXsyevdx_bufferSize(
            handle,
            params,
            evect,
            erange,
            uplo,
            n,
            dataTypeA,
            A,
            lda,
            vl,
            vu,
            il,
            iu,
            h_nev,
            dataTypeW,
            W,
            computeType,
            lwork,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverXsyevjGetResidual`].
pub unsafe fn hipsolverXsyevjGetResidual(
    handle: hipsolverHandle_t,
    info: hipsolverSyevjInfo_t,
    residual: *mut f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXsyevjGetResidual(handle, info, residual) }.result()
}
/// Thin wrapper over [`sys::hipsolverXsyevjGetSweeps`].
pub unsafe fn hipsolverXsyevjGetSweeps(
    handle: hipsolverHandle_t,
    info: hipsolverSyevjInfo_t,
    executed_sweeps: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXsyevjGetSweeps(handle, info, executed_sweeps) }.result()
}
/// Thin wrapper over [`sys::hipsolverXsyevjSetMaxSweeps`].
pub unsafe fn hipsolverXsyevjSetMaxSweeps(
    info: hipsolverSyevjInfo_t,
    max_sweeps: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXsyevjSetMaxSweeps(info, max_sweeps) }.result()
}
/// Thin wrapper over [`sys::hipsolverXsyevjSetSortEig`].
pub unsafe fn hipsolverXsyevjSetSortEig(
    info: hipsolverSyevjInfo_t,
    sort_eig: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXsyevjSetSortEig(info, sort_eig) }.result()
}
/// Thin wrapper over [`sys::hipsolverXsyevjSetTolerance`].
pub unsafe fn hipsolverXsyevjSetTolerance(
    info: hipsolverSyevjInfo_t,
    tolerance: f64,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverXsyevjSetTolerance(info, tolerance) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXsytrs`].
pub unsafe fn hipsolverXsytrs(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    ipiv: *const i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    bufferOnDevice: *mut ::std::os::raw::c_void,
    workspaceInBytesOnDevice: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXsytrs(
            handle,
            uplo,
            n,
            nrhs,
            dataTypeA,
            A,
            lda,
            ipiv,
            dataTypeB,
            B,
            ldb,
            bufferOnDevice,
            workspaceInBytesOnDevice,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXsytrs_bufferSize`].
pub unsafe fn hipsolverXsytrs_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: i64,
    nrhs: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    ipiv: *const i64,
    dataTypeB: hipDataType,
    B: *mut ::std::os::raw::c_void,
    ldb: i64,
    workspaceInBytesOnDevice: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXsytrs_bufferSize(
            handle,
            uplo,
            n,
            nrhs,
            dataTypeA,
            A,
            lda,
            ipiv,
            dataTypeB,
            B,
            ldb,
            workspaceInBytesOnDevice,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXtrtri`].
pub unsafe fn hipsolverXtrtri(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    diag: hipblasDiagType_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    bufferOnDevice: *mut ::std::os::raw::c_void,
    workspaceInBytesOnDevice: usize,
    bufferOnHost: *mut ::std::os::raw::c_void,
    workspaceInBytesOnHost: usize,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXtrtri(
            handle,
            uplo,
            diag,
            n,
            dataTypeA,
            A,
            lda,
            bufferOnDevice,
            workspaceInBytesOnDevice,
            bufferOnHost,
            workspaceInBytesOnHost,
            devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverXtrtri_bufferSize`].
pub unsafe fn hipsolverXtrtri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    diag: hipblasDiagType_t,
    n: i64,
    dataTypeA: hipDataType,
    A: *mut ::std::os::raw::c_void,
    lda: i64,
    workspaceInBytesOnDevice: *mut usize,
    workspaceInBytesOnHost: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverXtrtri_bufferSize(
            handle,
            uplo,
            diag,
            n,
            dataTypeA,
            A,
            lda,
            workspaceInBytesOnDevice,
            workspaceInBytesOnHost,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZCgels`].
pub unsafe fn hipsolverZCgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZCgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZCgels_bufferSize`].
pub unsafe fn hipsolverZCgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZCgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZCgesv`].
pub unsafe fn hipsolverZCgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZCgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZCgesv_bufferSize`].
pub unsafe fn hipsolverZCgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZCgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZEgels`].
pub unsafe fn hipsolverZEgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZEgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZEgels_bufferSize`].
pub unsafe fn hipsolverZEgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZEgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZEgesv`].
pub unsafe fn hipsolverZEgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZEgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZEgesv_bufferSize`].
pub unsafe fn hipsolverZEgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZEgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZKgels`].
pub unsafe fn hipsolverZKgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZKgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZKgels_bufferSize`].
pub unsafe fn hipsolverZKgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZKgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZKgesv`].
pub unsafe fn hipsolverZKgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZKgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZKgesv_bufferSize`].
pub unsafe fn hipsolverZKgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZKgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZYgels`].
pub unsafe fn hipsolverZYgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZYgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZYgels_bufferSize`].
pub unsafe fn hipsolverZYgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZYgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZYgesv`].
pub unsafe fn hipsolverZYgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZYgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsolverZYgesv_bufferSize`].
pub unsafe fn hipsolverZYgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZYgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZZgels`].
pub unsafe fn hipsolverZZgels(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZZgels(
            handle, m, n, nrhs, A, lda, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZZgels_bufferSize`].
pub unsafe fn hipsolverZZgels_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZZgels_bufferSize(handle, m, n, nrhs, A, lda, B, ldb, X, ldx, lwork) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverZZgesv`].
pub unsafe fn hipsolverZZgesv(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    niters: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZZgesv(
            handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, work, lwork, niters, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZZgesv_bufferSize`].
pub unsafe fn hipsolverZZgesv_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    lwork: *mut usize,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZZgesv_bufferSize(handle, n, nrhs, A, lda, devIpiv, B, ldb, X, ldx, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgebrd`].
pub unsafe fn hipsolverZgebrd(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tauq: *mut hipDoubleComplex,
    taup: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZgebrd(handle, m, n, A, lda, D, E, tauq, taup, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverZgebrd_bufferSize`].
pub unsafe fn hipsolverZgebrd_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZgebrd_bufferSize(handle, m, n, lwork) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgelsBatched`].
pub unsafe fn hipsolverZgelsBatched(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    C: *mut *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut ::std::os::raw::c_void,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgelsBatched(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            C,
            ldc,
            work,
            lwork,
            hInfo,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgelsBatched_bufferSize`].
pub unsafe fn hipsolverZgelsBatched_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    C: *mut *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgelsBatched_bufferSize(
            handle,
            trans,
            m,
            n,
            nrhs,
            A,
            lda,
            C,
            ldc,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgeqrf`].
pub unsafe fn hipsolverZgeqrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZgeqrf(handle, m, n, A, lda, tau, work, lwork, devInfo) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgeqrfBatched`].
pub unsafe fn hipsolverZgeqrfBatched(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgeqrfBatched(handle, m, n, A, lda, tau, work, lwork, hInfo, batch_count)
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgeqrfBatched_bufferSize`].
pub unsafe fn hipsolverZgeqrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZgeqrfBatched_bufferSize(handle, m, n, A, lda, lwork, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverZgeqrf_bufferSize`].
pub unsafe fn hipsolverZgeqrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZgeqrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverZgesvd`].
pub unsafe fn hipsolverZgesvd(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    rwork: *mut f64,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgesvd(
            handle, jobu, jobv, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, rwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgesvd_bufferSize`].
pub unsafe fn hipsolverZgesvd_bufferSize(
    handle: hipsolverHandle_t,
    jobu: ::std::os::raw::c_schar,
    jobv: ::std::os::raw::c_schar,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZgesvd_bufferSize(handle, jobu, jobv, m, n, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverZgesvdj`].
pub unsafe fn hipsolverZgesvdj(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgesvdj(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgesvdjBatched`].
pub unsafe fn hipsolverZgesvdjBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *mut f64,
    U: *mut hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *mut hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgesvdjBatched(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgesvdjBatched_bufferSize`].
pub unsafe fn hipsolverZgesvdjBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *const f64,
    U: *const hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *const hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgesvdjBatched_bufferSize(
            handle,
            jobz,
            m,
            n,
            A,
            lda,
            S,
            U,
            ldu,
            V,
            ldv,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgesvdj_bufferSize`].
pub unsafe fn hipsolverZgesvdj_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    econ: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    S: *const f64,
    U: *const hipDoubleComplex,
    ldu: ::std::os::raw::c_int,
    V: *const hipDoubleComplex,
    ldv: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverGesvdjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgesvdj_bufferSize(
            handle, jobz, econ, m, n, A, lda, S, U, ldu, V, ldv, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgetrf`].
pub unsafe fn hipsolverZgetrf(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZgetrf(handle, m, n, A, lda, work, lwork, devIpiv, devInfo) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgetrfBatched`].
pub unsafe fn hipsolverZgetrfBatched(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: usize,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgetrfBatched(
            handle,
            m,
            n,
            A,
            lda,
            work,
            lwork,
            devIpiv,
            strideP,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgetrfBatched_bufferSize`].
pub unsafe fn hipsolverZgetrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgetrfBatched_bufferSize(handle, m, n, A, lda, strideP, lwork, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgetrf_bufferSize`].
pub unsafe fn hipsolverZgetrf_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZgetrf_bufferSize(handle, m, n, A, lda, lwork) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgetriBatched`].
pub unsafe fn hipsolverZgetriBatched(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    C: *mut *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: usize,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgetriBatched(
            handle,
            n,
            A,
            lda,
            devIpiv,
            strideP,
            C,
            ldc,
            work,
            lwork,
            devInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgetriBatched_bufferSize`].
pub unsafe fn hipsolverZgetriBatched_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    C: *mut *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgetriBatched_bufferSize(
            handle,
            n,
            A,
            lda,
            devIpiv,
            strideP,
            C,
            ldc,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgetrs`].
pub unsafe fn hipsolverZgetrs(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgetrs(
            handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, work, lwork, devInfo,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgetrsBatched`].
pub unsafe fn hipsolverZgetrsBatched(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    B: *mut *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: usize,
    hInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgetrsBatched(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            devIpiv,
            strideP,
            B,
            ldb,
            work,
            lwork,
            hInfo,
            batch_count,
        )
    }
    .result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::hipsolverZgetrsBatched_bufferSize`].
pub unsafe fn hipsolverZgetrsBatched_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    strideP: ::std::os::raw::c_int,
    B: *mut *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    lwork: *mut usize,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgetrsBatched_bufferSize(
            handle,
            trans,
            n,
            nrhs,
            A,
            lda,
            devIpiv,
            strideP,
            B,
            ldb,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZgetrs_bufferSize`].
pub unsafe fn hipsolverZgetrs_bufferSize(
    handle: hipsolverHandle_t,
    trans: hipsolverOperation_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    devIpiv: *mut ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZgetrs_bufferSize(handle, trans, n, nrhs, A, lda, devIpiv, B, ldb, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZheevd`].
pub unsafe fn hipsolverZheevd(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZheevd(handle, jobz, uplo, n, A, lda, D, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverZheevd_bufferSize`].
pub unsafe fn hipsolverZheevd_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZheevd_bufferSize(handle, jobz, uplo, n, A, lda, D, lwork) }.result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsolverZheevdx`].
pub unsafe fn hipsolverZheevdx(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZheevdx(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, work, lwork, devInfo,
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
/// Thin wrapper over [`sys::hipsolverZheevdx_bufferSize`].
pub unsafe fn hipsolverZheevdx_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZheevdx_bufferSize(
            handle, jobz, range, uplo, n, A, lda, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZheevj`].
pub unsafe fn hipsolverZheevj(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZheevj(
            handle, jobz, uplo, n, A, lda, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZheevjBatched`].
pub unsafe fn hipsolverZheevjBatched(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZheevjBatched(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            work,
            lwork,
            devInfo,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZheevjBatched_bufferSize`].
pub unsafe fn hipsolverZheevjBatched_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZheevjBatched_bufferSize(
            handle,
            jobz,
            uplo,
            n,
            A,
            lda,
            W,
            lwork,
            params,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZheevj_bufferSize`].
pub unsafe fn hipsolverZheevj_bufferSize(
    handle: hipsolverHandle_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    W: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZheevj_bufferSize(handle, jobz, uplo, n, A, lda, W, lwork, params) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverZhegvd`].
pub unsafe fn hipsolverZhegvd(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZhegvd(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZhegvd_bufferSize`].
pub unsafe fn hipsolverZhegvd_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZhegvd_bufferSize(handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsolverZhegvdx`].
pub unsafe fn hipsolverZhegvdx(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZhegvdx(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, work,
            lwork, devInfo,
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
/// Thin wrapper over [`sys::hipsolverZhegvdx_bufferSize`].
pub unsafe fn hipsolverZhegvdx_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    range: hipsolverEigRange_t,
    uplo: hipblasFillMode_t,
    n: ::std::os::raw::c_int,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    vl: f64,
    vu: f64,
    il: ::std::os::raw::c_int,
    iu: ::std::os::raw::c_int,
    nev: *mut ::std::os::raw::c_int,
    W: *const f64,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZhegvdx_bufferSize(
            handle, itype, jobz, range, uplo, n, A, lda, B, ldb, vl, vu, il, iu, nev, W, lwork,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZhegvj`].
pub unsafe fn hipsolverZhegvj(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZhegvj(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, work, lwork, devInfo, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZhegvj_bufferSize`].
pub unsafe fn hipsolverZhegvj_bufferSize(
    handle: hipsolverHandle_t,
    itype: hipsolverEigType_t,
    jobz: hipsolverEigMode_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    W: *mut f64,
    lwork: *mut ::std::os::raw::c_int,
    params: hipsolverSyevjInfo_t,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZhegvj_bufferSize(
            handle, itype, jobz, uplo, n, A, lda, B, ldb, W, lwork, params,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZhetrd`].
pub unsafe fn hipsolverZhetrd(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZhetrd(handle, uplo, n, A, lda, D, E, tau, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverZhetrd_bufferSize`].
pub unsafe fn hipsolverZhetrd_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    D: *mut f64,
    E: *mut f64,
    tau: *mut hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZhetrd_bufferSize(handle, uplo, n, A, lda, D, E, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverZpotrf`].
pub unsafe fn hipsolverZpotrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZpotrf(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverZpotrfBatched`].
pub unsafe fn hipsolverZpotrfBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZpotrfBatched(handle, uplo, n, A, lda, work, lwork, devInfo, batch_count)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZpotrfBatched_bufferSize`].
pub unsafe fn hipsolverZpotrfBatched_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZpotrfBatched_bufferSize(handle, uplo, n, A, lda, lwork, batch_count) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverZpotrf_bufferSize`].
pub unsafe fn hipsolverZpotrf_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZpotrf_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverZpotri`].
pub unsafe fn hipsolverZpotri(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZpotri(handle, uplo, n, A, lda, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverZpotri_bufferSize`].
pub unsafe fn hipsolverZpotri_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZpotri_bufferSize(handle, uplo, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverZpotrs`].
pub unsafe fn hipsolverZpotrs(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZpotrs(handle, uplo, n, nrhs, A, lda, B, ldb, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverZpotrsBatched`].
pub unsafe fn hipsolverZpotrsBatched(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZpotrsBatched(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            B,
            ldb,
            work,
            lwork,
            devInfo,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZpotrsBatched_bufferSize`].
pub unsafe fn hipsolverZpotrsBatched_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
    batch_count: ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZpotrsBatched_bufferSize(
            handle,
            uplo,
            n,
            nrhs,
            A,
            lda,
            B,
            ldb,
            lwork,
            batch_count,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZpotrs_bufferSize`].
pub unsafe fn hipsolverZpotrs_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZpotrs_bufferSize(handle, uplo, n, nrhs, A, lda, B, ldb, lwork) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverZsytrf`].
pub unsafe fn hipsolverZsytrf(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    ipiv: *mut ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZsytrf(handle, uplo, n, A, lda, ipiv, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverZsytrf_bufferSize`].
pub unsafe fn hipsolverZsytrf_bufferSize(
    handle: hipsolverHandle_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZsytrf_bufferSize(handle, n, A, lda, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverZungbr`].
pub unsafe fn hipsolverZungbr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZungbr(handle, side, m, n, k, A, lda, tau, work, lwork, devInfo) }
        .result()
}
/// Thin wrapper over [`sys::hipsolverZungbr_bufferSize`].
pub unsafe fn hipsolverZungbr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZungbr_bufferSize(handle, side, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverZungqr`].
pub unsafe fn hipsolverZungqr(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZungqr(handle, m, n, k, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverZungqr_bufferSize`].
pub unsafe fn hipsolverZungqr_bufferSize(
    handle: hipsolverHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZungqr_bufferSize(handle, m, n, k, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverZungtr`].
pub unsafe fn hipsolverZungtr(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZungtr(handle, uplo, n, A, lda, tau, work, lwork, devInfo) }.result()
}
/// Thin wrapper over [`sys::hipsolverZungtr_bufferSize`].
pub unsafe fn hipsolverZungtr_bufferSize(
    handle: hipsolverHandle_t,
    uplo: hipsolverFillMode_t,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe { sys::hipsolverZungtr_bufferSize(handle, uplo, n, A, lda, tau, lwork) }.result()
}
/// Thin wrapper over [`sys::hipsolverZunmqr`].
pub unsafe fn hipsolverZunmqr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZunmqr(
            handle, side, trans, m, n, k, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZunmqr_bufferSize`].
pub unsafe fn hipsolverZunmqr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZunmqr_bufferSize(handle, side, trans, m, n, k, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZunmtr`].
pub unsafe fn hipsolverZunmtr(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    work: *mut hipDoubleComplex,
    lwork: ::std::os::raw::c_int,
    devInfo: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZunmtr(
            handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, work, lwork, devInfo,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsolverZunmtr_bufferSize`].
pub unsafe fn hipsolverZunmtr_bufferSize(
    handle: hipsolverHandle_t,
    side: hipsolverSideMode_t,
    uplo: hipsolverFillMode_t,
    trans: hipsolverOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    tau: *mut hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
    lwork: *mut ::std::os::raw::c_int,
) -> HipsolverResult<()> {
    unsafe {
        sys::hipsolverZunmtr_bufferSize(handle, side, uplo, trans, m, n, A, lda, tau, C, ldc, lwork)
    }
    .result()
}
