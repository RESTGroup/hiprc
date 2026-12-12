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
pub type HipsparseResult<T> = core::result::Result<T, HipsparseError>;
/// A status code from the library.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HipsparseError(pub sys::hipsparseStatus_t);
impl HipsparseError {
    /// Treats the success variant as `Ok(())`.
    pub fn result(self) -> HipsparseResult<()> {
        if self.0 == sys::hipsparseStatus_t::HIPSPARSE_STATUS_SUCCESS {
            core::result::Result::Ok(())
        } else {
            core::result::Result::Err(self)
        }
    }
    /// The raw status code.
    #[must_use]
    pub fn code(&self) -> sys::hipsparseStatus_t {
        self.0
    }
    /// The status variant name, in words.
    #[must_use]
    pub fn description(&self) -> &'static str {
        match self.0 {
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_SUCCESS => "hipsparse success",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_NOT_INITIALIZED => "hipsparse not initialized",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_ALLOC_FAILED => "hipsparse alloc failed",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_INVALID_VALUE => "hipsparse invalid value",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_ARCH_MISMATCH => "hipsparse arch mismatch",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_MAPPING_ERROR => "hipsparse mapping error",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_EXECUTION_FAILED => {
                "hipsparse execution failed"
            }
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_INTERNAL_ERROR => "hipsparse internal error",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_MATRIX_TYPE_NOT_SUPPORTED => {
                "hipsparse matrix type not supported"
            }
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_ZERO_PIVOT => "hipsparse zero pivot",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_NOT_SUPPORTED => "hipsparse not supported",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_INSUFFICIENT_RESOURCES => {
                "hipsparse insufficient resources"
            }
            _ => "unknown status",
        }
    }
}
impl std::fmt::Debug for HipsparseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}({:?}: {})",
            stringify!(HipsparseError),
            self.0,
            self.description()
        )
    }
}
impl std::fmt::Display for HipsparseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.description())
    }
}
impl std::error::Error for HipsparseError {}
pub(crate) trait StatusExt {
    fn result(self) -> HipsparseResult<()>;
}
impl StatusExt for sys::hipsparseStatus_t {
    fn result(self) -> HipsparseResult<()> {
        HipsparseError(self).result()
    }
}
/// Thin wrapper over [`sys::hipsparseAxpby`].
pub unsafe fn hipsparseAxpby(
    handle: hipsparseHandle_t,
    alpha: *const ::std::os::raw::c_void,
    vecX: hipsparseConstSpVecDescr_t,
    beta: *const ::std::os::raw::c_void,
    vecY: hipsparseDnVecDescr_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseAxpby(handle, alpha, vecX, beta, vecY) }.result()
}
/// Thin wrapper over [`sys::hipsparseBlockedEllGet`].
pub unsafe fn hipsparseBlockedEllGet(
    spMatDescr: hipsparseSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    ellBlockSize: *mut i64,
    ellCols: *mut i64,
    ellColInd: *mut *mut ::std::os::raw::c_void,
    ellValue: *mut *mut ::std::os::raw::c_void,
    ellIdxType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseBlockedEllGet(
            spMatDescr,
            rows,
            cols,
            ellBlockSize,
            ellCols,
            ellColInd,
            ellValue,
            ellIdxType,
            idxBase,
            valueType,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::hipsparseBlockedEllSetPointers`].
pub unsafe fn hipsparseBlockedEllSetPointers(
    spMatDescr: hipsparseSpMatDescr_t,
    ellColInd: *mut ::std::os::raw::c_void,
    ellValue: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseBlockedEllSetPointers(spMatDescr, ellColInd, ellValue) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseBsrSetStridedBatch`].
pub unsafe fn hipsparseBsrSetStridedBatch(
    spMatDescr: hipsparseSpMatDescr_t,
    batchCount: ::std::os::raw::c_int,
    offsetsBatchStride: i64,
    columnsValuesBatchStride: i64,
    valuesBatchStride: i64,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseBsrSetStridedBatch(
            spMatDescr,
            batchCount,
            offsetsBatchStride,
            columnsValuesBatchStride,
            valuesBatchStride,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCaxpyi`].
pub unsafe fn hipsparseCaxpyi(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    xVal: *const hipComplex,
    xInd: *const ::std::os::raw::c_int,
    y: *mut hipComplex,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCaxpyi(handle, nnz, alpha, xVal, xInd, y, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseCbsr2csr`].
pub unsafe fn hipsparseCbsr2csr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipComplex,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsr2csr(
            handle, dirA, mb, nb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, descrC,
            csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsric02`].
pub unsafe fn hipsparseCbsric02(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *mut hipComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsric02(
            handle, dirA, mb, nnzb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, info,
            policy, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsric02_analysis`].
pub unsafe fn hipsparseCbsric02_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsric02_analysis(
            handle, dirA, mb, nnzb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, info,
            policy, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsric02_bufferSize`].
pub unsafe fn hipsparseCbsric02_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *mut hipComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsric02_bufferSize(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrilu02`].
pub unsafe fn hipsparseCbsrilu02(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA_valM: *mut hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrilu02(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA_valM,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrilu02_analysis`].
pub unsafe fn hipsparseCbsrilu02_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrilu02_analysis(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrilu02_bufferSize`].
pub unsafe fn hipsparseCbsrilu02_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrilu02_bufferSize(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrilu02_numericBoost`].
pub unsafe fn hipsparseCbsrilu02_numericBoost(
    handle: hipsparseHandle_t,
    info: bsrilu02Info_t,
    enable_boost: ::std::os::raw::c_int,
    tol: *mut f64,
    boost_val: *mut hipComplex,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCbsrilu02_numericBoost(handle, info, enable_boost, tol, boost_val) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrmm`].
pub unsafe fn hipsparseCbsrmm(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    kb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    B: *const hipComplex,
    ldb: ::std::os::raw::c_int,
    beta: *const hipComplex,
    C: *mut hipComplex,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrmm(
            handle, dirA, transA, transB, mb, n, kb, nnzb, alpha, descrA, bsrValA, bsrRowPtrA,
            bsrColIndA, blockDim, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrmv`].
pub unsafe fn hipsparseCbsrmv(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    x: *const hipComplex,
    beta: *const hipComplex,
    y: *mut hipComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrmv(
            handle,
            dirA,
            transA,
            mb,
            nb,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            x,
            beta,
            y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrsm2_analysis`].
pub unsafe fn hipsparseCbsrsm2_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrsm2_analysis(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrsm2_bufferSize`].
pub unsafe fn hipsparseCbsrsm2_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrsm2_bufferSize(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrsm2_solve`].
pub unsafe fn hipsparseCbsrsm2_solve(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    B: *const hipComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipComplex,
    ldx: ::std::os::raw::c_int,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrsm2_solve(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            B,
            ldb,
            X,
            ldx,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrsv2_analysis`].
pub unsafe fn hipsparseCbsrsv2_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrsv2_analysis(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrsv2_bufferSize`].
pub unsafe fn hipsparseCbsrsv2_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrsv2_bufferSize(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrsv2_bufferSizeExt`].
pub unsafe fn hipsparseCbsrsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrsv2_bufferSizeExt(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrsv2_solve`].
pub unsafe fn hipsparseCbsrsv2_solve(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    f: *const hipComplex,
    x: *mut hipComplex,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrsv2_solve(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            f,
            x,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCbsrxmv`].
pub unsafe fn hipsparseCbsrxmv(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    trans: hipsparseOperation_t,
    sizeOfMask: ::std::os::raw::c_int,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descr: hipsparseMatDescr_t,
    bsrVal: *const hipComplex,
    bsrMaskPtr: *const ::std::os::raw::c_int,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrEndPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    x: *const hipComplex,
    beta: *const hipComplex,
    y: *mut hipComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCbsrxmv(
            handle, dir, trans, sizeOfMask, mb, nb, nnzb, alpha, descr, bsrVal, bsrMaskPtr,
            bsrRowPtr, bsrEndPtr, bsrColInd, blockDim, x, beta, y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsc2dense`].
pub unsafe fn hipsparseCcsc2dense(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    cscVal: *const hipComplex,
    cscRowInd: *const ::std::os::raw::c_int,
    cscColPtr: *const ::std::os::raw::c_int,
    A: *mut hipComplex,
    ld: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCcsc2dense(handle, m, n, descr, cscVal, cscRowInd, cscColPtr, A, ld) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseCcsr2bsr`].
pub unsafe fn hipsparseCcsr2bsr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const hipComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrValC: *mut hipComplex,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    bsrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsr2bsr(
            handle, dirA, m, n, descrA, csrValA, csrRowPtrA, csrColIndA, blockDim, descrC, bsrValC,
            bsrRowPtrC, bsrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsr2csc`].
pub unsafe fn hipsparseCcsr2csc(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrSortedVal: *const hipComplex,
    csrSortedRowPtr: *const ::std::os::raw::c_int,
    csrSortedColInd: *const ::std::os::raw::c_int,
    cscSortedVal: *mut hipComplex,
    cscSortedRowInd: *mut ::std::os::raw::c_int,
    cscSortedColPtr: *mut ::std::os::raw::c_int,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsr2csc(
            handle,
            m,
            n,
            nnz,
            csrSortedVal,
            csrSortedRowPtr,
            csrSortedColInd,
            cscSortedVal,
            cscSortedRowInd,
            cscSortedColPtr,
            copyValues,
            idxBase,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsr2csr_compress`].
pub unsafe fn hipsparseCcsr2csr_compress(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const hipComplex,
    csrColIndA: *const ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    nnzPerRow: *const ::std::os::raw::c_int,
    csrValC: *mut hipComplex,
    csrColIndC: *mut ::std::os::raw::c_int,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    tol: hipComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsr2csr_compress(
            handle, m, n, descrA, csrValA, csrColIndA, csrRowPtrA, nnzA, nnzPerRow, csrValC,
            csrColIndC, csrRowPtrC, tol,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsr2csru`].
pub unsafe fn hipsparseCcsr2csru(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *mut hipComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsr2csru(
            handle, m, n, nnz, descrA, csrVal, csrRowPtr, csrColInd, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsr2dense`].
pub unsafe fn hipsparseCcsr2dense(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    csrVal: *const hipComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    A: *mut hipComplex,
    ld: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCcsr2dense(handle, m, n, descr, csrVal, csrRowPtr, csrColInd, A, ld) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseCcsr2gebsr`].
pub unsafe fn hipsparseCcsr2gebsr(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    csr_descr: hipsparseMatDescr_t,
    csrVal: *const hipComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    bsr_descr: hipsparseMatDescr_t,
    bsrVal: *mut hipComplex,
    bsrRowPtr: *mut ::std::os::raw::c_int,
    bsrColInd: *mut ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pbuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsr2gebsr(
            handle,
            dir,
            m,
            n,
            csr_descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            bsr_descr,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            pbuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsr2gebsr_bufferSize`].
pub unsafe fn hipsparseCcsr2gebsr_bufferSize(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    csr_descr: hipsparseMatDescr_t,
    csrVal: *const hipComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsr2gebsr_bufferSize(
            handle,
            dir,
            m,
            n,
            csr_descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            rowBlockDim,
            colBlockDim,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsr2hyb`].
pub unsafe fn hipsparseCcsr2hyb(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    hybA: hipsparseHybMat_t,
    userEllWidth: ::std::os::raw::c_int,
    partitionType: hipsparseHybPartition_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsr2hyb(
            handle,
            m,
            n,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            hybA,
            userEllWidth,
            partitionType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrcolor`].
pub unsafe fn hipsparseCcsrcolor(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const hipComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    fractionToColor: *const f32,
    ncolors: *mut ::std::os::raw::c_int,
    coloring: *mut ::std::os::raw::c_int,
    reordering: *mut ::std::os::raw::c_int,
    info: hipsparseColorInfo_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrcolor(
            handle,
            m,
            nnz,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            fractionToColor,
            ncolors,
            coloring,
            reordering,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrgeam`].
pub unsafe fn hipsparseCcsrgeam(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const hipComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    beta: *const hipComplex,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const hipComplex,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipComplex,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrgeam(
            handle, m, n, alpha, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, beta, descrB, nnzB,
            csrValB, csrRowPtrB, csrColIndB, descrC, csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrgeam2`].
pub unsafe fn hipsparseCcsrgeam2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    beta: *const hipComplex,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrSortedValB: *const hipComplex,
    csrSortedRowPtrB: *const ::std::os::raw::c_int,
    csrSortedColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrSortedValC: *mut hipComplex,
    csrSortedRowPtrC: *mut ::std::os::raw::c_int,
    csrSortedColIndC: *mut ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrgeam2(
            handle,
            m,
            n,
            alpha,
            descrA,
            nnzA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            beta,
            descrB,
            nnzB,
            csrSortedValB,
            csrSortedRowPtrB,
            csrSortedColIndB,
            descrC,
            csrSortedValC,
            csrSortedRowPtrC,
            csrSortedColIndC,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrgeam2_bufferSizeExt`].
pub unsafe fn hipsparseCcsrgeam2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    beta: *const hipComplex,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrSortedValB: *const hipComplex,
    csrSortedRowPtrB: *const ::std::os::raw::c_int,
    csrSortedColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrSortedValC: *const hipComplex,
    csrSortedRowPtrC: *const ::std::os::raw::c_int,
    csrSortedColIndC: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrgeam2_bufferSizeExt(
            handle,
            m,
            n,
            alpha,
            descrA,
            nnzA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            beta,
            descrB,
            nnzB,
            csrSortedValB,
            csrSortedRowPtrB,
            csrSortedColIndB,
            descrC,
            csrSortedValC,
            csrSortedRowPtrC,
            csrSortedColIndC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrgemm`].
pub unsafe fn hipsparseCcsrgemm(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const hipComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const hipComplex,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipComplex,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrgemm(
            handle, transA, transB, m, n, k, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, descrB,
            nnzB, csrValB, csrRowPtrB, csrColIndB, descrC, csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrgemm2`].
pub unsafe fn hipsparseCcsrgemm2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const hipComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const hipComplex,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    beta: *const hipComplex,
    descrD: hipsparseMatDescr_t,
    nnzD: ::std::os::raw::c_int,
    csrValD: *const hipComplex,
    csrRowPtrD: *const ::std::os::raw::c_int,
    csrColIndD: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipComplex,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
    info: csrgemm2Info_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrgemm2(
            handle, m, n, k, alpha, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, descrB, nnzB,
            csrValB, csrRowPtrB, csrColIndB, beta, descrD, nnzD, csrValD, csrRowPtrD, csrColIndD,
            descrC, csrValC, csrRowPtrC, csrColIndC, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrgemm2_bufferSizeExt`].
pub unsafe fn hipsparseCcsrgemm2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    beta: *const hipComplex,
    descrD: hipsparseMatDescr_t,
    nnzD: ::std::os::raw::c_int,
    csrRowPtrD: *const ::std::os::raw::c_int,
    csrColIndD: *const ::std::os::raw::c_int,
    info: csrgemm2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrgemm2_bufferSizeExt(
            handle,
            m,
            n,
            k,
            alpha,
            descrA,
            nnzA,
            csrRowPtrA,
            csrColIndA,
            descrB,
            nnzB,
            csrRowPtrB,
            csrColIndB,
            beta,
            descrD,
            nnzD,
            csrRowPtrD,
            csrColIndD,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsric02`].
pub unsafe fn hipsparseCcsric02(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA_valM: *mut hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsric02(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA_valM,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsric02_analysis`].
pub unsafe fn hipsparseCcsric02_analysis(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsric02_analysis(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsric02_bufferSize`].
pub unsafe fn hipsparseCcsric02_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsric02_bufferSize(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsric02_bufferSizeExt`].
pub unsafe fn hipsparseCcsric02_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsric02_bufferSizeExt(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrilu02`].
pub unsafe fn hipsparseCcsrilu02(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA_valM: *mut hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrilu02(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA_valM,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrilu02_analysis`].
pub unsafe fn hipsparseCcsrilu02_analysis(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrilu02_analysis(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrilu02_bufferSize`].
pub unsafe fn hipsparseCcsrilu02_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrilu02_bufferSize(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrilu02_bufferSizeExt`].
pub unsafe fn hipsparseCcsrilu02_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrilu02_bufferSizeExt(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrilu02_numericBoost`].
pub unsafe fn hipsparseCcsrilu02_numericBoost(
    handle: hipsparseHandle_t,
    info: csrilu02Info_t,
    enable_boost: ::std::os::raw::c_int,
    tol: *mut f64,
    boost_val: *mut hipComplex,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCcsrilu02_numericBoost(handle, info, enable_boost, tol, boost_val) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrmm`].
pub unsafe fn hipsparseCcsrmm(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const hipComplex,
    ldb: ::std::os::raw::c_int,
    beta: *const hipComplex,
    C: *mut hipComplex,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrmm(
            handle,
            transA,
            m,
            n,
            k,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            beta,
            C,
            ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrmm2`].
pub unsafe fn hipsparseCcsrmm2(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const hipComplex,
    ldb: ::std::os::raw::c_int,
    beta: *const hipComplex,
    C: *mut hipComplex,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrmm2(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            beta,
            C,
            ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrmv`].
pub unsafe fn hipsparseCcsrmv(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    x: *const hipComplex,
    beta: *const hipComplex,
    y: *mut hipComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrmv(
            handle,
            transA,
            m,
            n,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            x,
            beta,
            y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrsm2_analysis`].
pub unsafe fn hipsparseCcsrsm2_analysis(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const hipComplex,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrsm2_analysis(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrsm2_bufferSizeExt`].
pub unsafe fn hipsparseCcsrsm2_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const hipComplex,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrsm2_bufferSizeExt(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrsm2_solve`].
pub unsafe fn hipsparseCcsrsm2_solve(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *mut hipComplex,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrsm2_solve(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrsv2_analysis`].
pub unsafe fn hipsparseCcsrsv2_analysis(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrsv2_analysis(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrsv2_bufferSize`].
pub unsafe fn hipsparseCcsrsv2_bufferSize(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrsv2_bufferSize(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrsv2_bufferSizeExt`].
pub unsafe fn hipsparseCcsrsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrsv2_bufferSizeExt(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsrsv2_solve`].
pub unsafe fn hipsparseCcsrsv2_solve(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    f: *const hipComplex,
    x: *mut hipComplex,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsrsv2_solve(
            handle,
            transA,
            m,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            f,
            x,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsru2csr`].
pub unsafe fn hipsparseCcsru2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *mut hipComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsru2csr(
            handle, m, n, nnz, descrA, csrVal, csrRowPtr, csrColInd, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCcsru2csr_bufferSizeExt`].
pub unsafe fn hipsparseCcsru2csr_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrVal: *mut hipComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCcsru2csr_bufferSizeExt(
            handle,
            m,
            n,
            nnz,
            csrVal,
            csrRowPtr,
            csrColInd,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCdense2csc`].
pub unsafe fn hipsparseCdense2csc(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    A: *const hipComplex,
    ld: ::std::os::raw::c_int,
    nnzPerColumn: *const ::std::os::raw::c_int,
    cscVal: *mut hipComplex,
    cscRowInd: *mut ::std::os::raw::c_int,
    cscColPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCdense2csc(
            handle,
            m,
            n,
            descr,
            A,
            ld,
            nnzPerColumn,
            cscVal,
            cscRowInd,
            cscColPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCdense2csr`].
pub unsafe fn hipsparseCdense2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    A: *const hipComplex,
    ld: ::std::os::raw::c_int,
    nnzPerRow: *const ::std::os::raw::c_int,
    csrVal: *mut hipComplex,
    csrRowPtr: *mut ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCdense2csr(
            handle, m, n, descr, A, ld, nnzPerRow, csrVal, csrRowPtr, csrColInd,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCdotci`].
pub unsafe fn hipsparseCdotci(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const hipComplex,
    xInd: *const ::std::os::raw::c_int,
    y: *const hipComplex,
    result: *mut hipComplex,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCdotci(handle, nnz, xVal, xInd, y, result, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseCdoti`].
pub unsafe fn hipsparseCdoti(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const hipComplex,
    xInd: *const ::std::os::raw::c_int,
    y: *const hipComplex,
    result: *mut hipComplex,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCdoti(handle, nnz, xVal, xInd, y, result, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseCgebsr2csr`].
pub unsafe fn hipsparseCgebsr2csr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipComplex,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgebsr2csr(
            handle,
            dirA,
            mb,
            nb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDim,
            colBlockDim,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgebsr2gebsc`].
pub unsafe fn hipsparseCgebsr2gebsc(
    handle: hipsparseHandle_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    bsrVal: *const hipComplex,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    bscVal: *mut hipComplex,
    bscRowInd: *mut ::std::os::raw::c_int,
    bscColPtr: *mut ::std::os::raw::c_int,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
    temp_buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgebsr2gebsc(
            handle,
            mb,
            nb,
            nnzb,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            bscVal,
            bscRowInd,
            bscColPtr,
            copyValues,
            idxBase,
            temp_buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgebsr2gebsc_bufferSize`].
pub unsafe fn hipsparseCgebsr2gebsc_bufferSize(
    handle: hipsparseHandle_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    bsrVal: *const hipComplex,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgebsr2gebsc_bufferSize(
            handle,
            mb,
            nb,
            nnzb,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgebsr2gebsr`].
pub unsafe fn hipsparseCgebsr2gebsr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDimA: ::std::os::raw::c_int,
    colBlockDimA: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrValC: *mut hipComplex,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    bsrColIndC: *mut ::std::os::raw::c_int,
    rowBlockDimC: ::std::os::raw::c_int,
    colBlockDimC: ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgebsr2gebsr(
            handle,
            dirA,
            mb,
            nb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDimA,
            colBlockDimA,
            descrC,
            bsrValC,
            bsrRowPtrC,
            bsrColIndC,
            rowBlockDimC,
            colBlockDimC,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgebsr2gebsr_bufferSize`].
pub unsafe fn hipsparseCgebsr2gebsr_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDimA: ::std::os::raw::c_int,
    colBlockDimA: ::std::os::raw::c_int,
    rowBlockDimC: ::std::os::raw::c_int,
    colBlockDimC: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgebsr2gebsr_bufferSize(
            handle,
            dirA,
            mb,
            nb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDimA,
            colBlockDimA,
            rowBlockDimC,
            colBlockDimC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgemmi`].
pub unsafe fn hipsparseCgemmi(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    A: *const hipComplex,
    lda: ::std::os::raw::c_int,
    cscValB: *const hipComplex,
    cscColPtrB: *const ::std::os::raw::c_int,
    cscRowIndB: *const ::std::os::raw::c_int,
    beta: *const hipComplex,
    C: *mut hipComplex,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgemmi(
            handle, m, n, k, nnz, alpha, A, lda, cscValB, cscColPtrB, cscRowIndB, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgemvi`].
pub unsafe fn hipsparseCgemvi(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const hipComplex,
    A: *const hipComplex,
    lda: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    x: *const hipComplex,
    xInd: *const ::std::os::raw::c_int,
    beta: *const hipComplex,
    y: *mut hipComplex,
    idxBase: hipsparseIndexBase_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgemvi(
            handle, transA, m, n, alpha, A, lda, nnz, x, xInd, beta, y, idxBase, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgemvi_bufferSize`].
pub unsafe fn hipsparseCgemvi_bufferSize(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCgemvi_bufferSize(handle, transA, m, n, nnz, pBufferSizeInBytes) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseCgpsvInterleavedBatch`].
pub unsafe fn hipsparseCgpsvInterleavedBatch(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    ds: *mut hipComplex,
    dl: *mut hipComplex,
    d: *mut hipComplex,
    du: *mut hipComplex,
    dw: *mut hipComplex,
    x: *mut hipComplex,
    batchCount: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgpsvInterleavedBatch(
            handle, algo, m, ds, dl, d, du, dw, x, batchCount, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgpsvInterleavedBatch_bufferSizeExt`].
pub unsafe fn hipsparseCgpsvInterleavedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    ds: *const hipComplex,
    dl: *const hipComplex,
    d: *const hipComplex,
    du: *const hipComplex,
    dw: *const hipComplex,
    x: *const hipComplex,
    batchCount: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgpsvInterleavedBatch_bufferSizeExt(
            handle,
            algo,
            m,
            ds,
            dl,
            d,
            du,
            dw,
            x,
            batchCount,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgthr`].
pub unsafe fn hipsparseCgthr(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    y: *const hipComplex,
    xVal: *mut hipComplex,
    xInd: *const ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCgthr(handle, nnz, y, xVal, xInd, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseCgthrz`].
pub unsafe fn hipsparseCgthrz(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    y: *mut hipComplex,
    xVal: *mut hipComplex,
    xInd: *const ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCgthrz(handle, nnz, y, xVal, xInd, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseCgtsv2`].
pub unsafe fn hipsparseCgtsv2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const hipComplex,
    d: *const hipComplex,
    du: *const hipComplex,
    B: *mut hipComplex,
    ldb: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCgtsv2(handle, m, n, dl, d, du, B, ldb, pBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseCgtsv2StridedBatch`].
pub unsafe fn hipsparseCgtsv2StridedBatch(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    dl: *const hipComplex,
    d: *const hipComplex,
    du: *const hipComplex,
    x: *mut hipComplex,
    batchCount: ::std::os::raw::c_int,
    batchStride: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgtsv2StridedBatch(handle, m, dl, d, du, x, batchCount, batchStride, pBuffer)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgtsv2StridedBatch_bufferSizeExt`].
pub unsafe fn hipsparseCgtsv2StridedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    dl: *const hipComplex,
    d: *const hipComplex,
    du: *const hipComplex,
    x: *const hipComplex,
    batchCount: ::std::os::raw::c_int,
    batchStride: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgtsv2StridedBatch_bufferSizeExt(
            handle,
            m,
            dl,
            d,
            du,
            x,
            batchCount,
            batchStride,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgtsv2_bufferSizeExt`].
pub unsafe fn hipsparseCgtsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const hipComplex,
    d: *const hipComplex,
    du: *const hipComplex,
    B: *const hipComplex,
    ldb: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgtsv2_bufferSizeExt(handle, m, n, dl, d, du, B, ldb, pBufferSizeInBytes)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgtsv2_nopivot`].
pub unsafe fn hipsparseCgtsv2_nopivot(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const hipComplex,
    d: *const hipComplex,
    du: *const hipComplex,
    B: *mut hipComplex,
    ldb: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCgtsv2_nopivot(handle, m, n, dl, d, du, B, ldb, pBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseCgtsv2_nopivot_bufferSizeExt`].
pub unsafe fn hipsparseCgtsv2_nopivot_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const hipComplex,
    d: *const hipComplex,
    du: *const hipComplex,
    B: *const hipComplex,
    ldb: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgtsv2_nopivot_bufferSizeExt(
            handle,
            m,
            n,
            dl,
            d,
            du,
            B,
            ldb,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgtsvInterleavedBatch`].
pub unsafe fn hipsparseCgtsvInterleavedBatch(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    dl: *mut hipComplex,
    d: *mut hipComplex,
    du: *mut hipComplex,
    x: *mut hipComplex,
    batchCount: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgtsvInterleavedBatch(handle, algo, m, dl, d, du, x, batchCount, pBuffer)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCgtsvInterleavedBatch_bufferSizeExt`].
pub unsafe fn hipsparseCgtsvInterleavedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    dl: *const hipComplex,
    d: *const hipComplex,
    du: *const hipComplex,
    x: *const hipComplex,
    batchCount: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCgtsvInterleavedBatch_bufferSizeExt(
            handle,
            algo,
            m,
            dl,
            d,
            du,
            x,
            batchCount,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseChyb2csr`].
pub unsafe fn hipsparseChyb2csr(
    handle: hipsparseHandle_t,
    descrA: hipsparseMatDescr_t,
    hybA: hipsparseHybMat_t,
    csrSortedValA: *mut hipComplex,
    csrSortedRowPtrA: *mut ::std::os::raw::c_int,
    csrSortedColIndA: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseChyb2csr(
            handle,
            descrA,
            hybA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseChybmv`].
pub unsafe fn hipsparseChybmv(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    alpha: *const hipComplex,
    descrA: hipsparseMatDescr_t,
    hybA: hipsparseHybMat_t,
    x: *const hipComplex,
    beta: *const hipComplex,
    y: *mut hipComplex,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseChybmv(handle, transA, alpha, descrA, hybA, x, beta, y) }.result()
}
/// Thin wrapper over [`sys::hipsparseCnnz`].
pub unsafe fn hipsparseCnnz(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    A: *const hipComplex,
    lda: ::std::os::raw::c_int,
    nnzPerRowColumn: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCnnz(
            handle,
            dirA,
            m,
            n,
            descrA,
            A,
            lda,
            nnzPerRowColumn,
            nnzTotalDevHostPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCnnz_compress`].
pub unsafe fn hipsparseCnnz_compress(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const hipComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    nnzPerRow: *mut ::std::os::raw::c_int,
    nnzC: *mut ::std::os::raw::c_int,
    tol: hipComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCnnz_compress(handle, m, descrA, csrValA, csrRowPtrA, nnzPerRow, nnzC, tol)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseConstBlockedEllGet`].
pub unsafe fn hipsparseConstBlockedEllGet(
    spMatDescr: hipsparseConstSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    ellBlockSize: *mut i64,
    ellCols: *mut i64,
    ellColInd: *mut *const ::std::os::raw::c_void,
    ellValue: *mut *const ::std::os::raw::c_void,
    ellIdxType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseConstBlockedEllGet(
            spMatDescr,
            rows,
            cols,
            ellBlockSize,
            ellCols,
            ellColInd,
            ellValue,
            ellIdxType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseConstCooGet`].
pub unsafe fn hipsparseConstCooGet(
    spMatDescr: hipsparseConstSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    nnz: *mut i64,
    cooRowInd: *mut *const ::std::os::raw::c_void,
    cooColInd: *mut *const ::std::os::raw::c_void,
    cooValues: *mut *const ::std::os::raw::c_void,
    idxType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseConstCooGet(
            spMatDescr, rows, cols, nnz, cooRowInd, cooColInd, cooValues, idxType, idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseConstCscGet`].
pub unsafe fn hipsparseConstCscGet(
    spMatDescr: hipsparseConstSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    nnz: *mut i64,
    cscColOffsets: *mut *const ::std::os::raw::c_void,
    cscRowInd: *mut *const ::std::os::raw::c_void,
    cscValues: *mut *const ::std::os::raw::c_void,
    cscColOffsetsType: *mut hipsparseIndexType_t,
    cscRowIndType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseConstCscGet(
            spMatDescr,
            rows,
            cols,
            nnz,
            cscColOffsets,
            cscRowInd,
            cscValues,
            cscColOffsetsType,
            cscRowIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseConstCsrGet`].
pub unsafe fn hipsparseConstCsrGet(
    spMatDescr: hipsparseConstSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    nnz: *mut i64,
    csrRowOffsets: *mut *const ::std::os::raw::c_void,
    csrColInd: *mut *const ::std::os::raw::c_void,
    csrValues: *mut *const ::std::os::raw::c_void,
    csrRowOffsetsType: *mut hipsparseIndexType_t,
    csrColIndType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseConstCsrGet(
            spMatDescr,
            rows,
            cols,
            nnz,
            csrRowOffsets,
            csrColInd,
            csrValues,
            csrRowOffsetsType,
            csrColIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseConstDnMatGet`].
pub unsafe fn hipsparseConstDnMatGet(
    dnMatDescr: hipsparseConstDnMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    ld: *mut i64,
    values: *mut *const ::std::os::raw::c_void,
    valueType: *mut hipDataType,
    order: *mut hipsparseOrder_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseConstDnMatGet(dnMatDescr, rows, cols, ld, values, valueType, order) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseConstDnMatGetValues`].
pub unsafe fn hipsparseConstDnMatGetValues(
    dnMatDescr: hipsparseConstDnMatDescr_t,
    values: *mut *const ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseConstDnMatGetValues(dnMatDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseConstDnVecGet`].
pub unsafe fn hipsparseConstDnVecGet(
    dnVecDescr: hipsparseConstDnVecDescr_t,
    size: *mut i64,
    values: *mut *const ::std::os::raw::c_void,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseConstDnVecGet(dnVecDescr, size, values, valueType) }.result()
}
/// Thin wrapper over [`sys::hipsparseConstDnVecGetValues`].
pub unsafe fn hipsparseConstDnVecGetValues(
    dnVecDescr: hipsparseConstDnVecDescr_t,
    values: *mut *const ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseConstDnVecGetValues(dnVecDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseConstSpMatGetValues`].
pub unsafe fn hipsparseConstSpMatGetValues(
    spMatDescr: hipsparseConstSpMatDescr_t,
    values: *mut *const ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseConstSpMatGetValues(spMatDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseConstSpVecGet`].
pub unsafe fn hipsparseConstSpVecGet(
    spVecDescr: hipsparseConstSpVecDescr_t,
    size: *mut i64,
    nnz: *mut i64,
    indices: *mut *const ::std::os::raw::c_void,
    values: *mut *const ::std::os::raw::c_void,
    idxType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseConstSpVecGet(
            spVecDescr, size, nnz, indices, values, idxType, idxBase, valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseConstSpVecGetValues`].
pub unsafe fn hipsparseConstSpVecGetValues(
    spVecDescr: hipsparseConstSpVecDescr_t,
    values: *mut *const ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseConstSpVecGetValues(spVecDescr, values) }.result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsparseConstrainedGeMM`].
pub unsafe fn hipsparseConstrainedGeMM(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    A: hipsparseDnMatDescr_t,
    B: hipsparseDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    C: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    tempBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseConstrainedGeMM(
            handle,
            opA,
            opB,
            alpha,
            A,
            B,
            beta,
            C,
            computeType,
            tempBuffer,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseConstrainedGeMM`].
pub unsafe fn hipsparseConstrainedGeMM(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    A: hipsparseConstDnMatDescr_t,
    B: hipsparseConstDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    C: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    tempBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseConstrainedGeMM(
            handle,
            opA,
            opB,
            alpha,
            A,
            B,
            beta,
            C,
            computeType,
            tempBuffer,
        )
    }
    .result()
}
#[cfg(feature = "dtk-25040")]
/// Thin wrapper over [`sys::hipsparseConstrainedGeMM_bufferSize`].
pub unsafe fn hipsparseConstrainedGeMM_bufferSize(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    A: hipsparseDnMatDescr_t,
    B: hipsparseDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    C: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    bufferSize: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseConstrainedGeMM_bufferSize(
            handle,
            opA,
            opB,
            alpha,
            A,
            B,
            beta,
            C,
            computeType,
            bufferSize,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseConstrainedGeMM_bufferSize`].
pub unsafe fn hipsparseConstrainedGeMM_bufferSize(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    A: hipsparseConstDnMatDescr_t,
    B: hipsparseConstDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    C: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    bufferSize: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseConstrainedGeMM_bufferSize(
            handle,
            opA,
            opB,
            alpha,
            A,
            B,
            beta,
            C,
            computeType,
            bufferSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCooAoSGet`].
pub unsafe fn hipsparseCooAoSGet(
    spMatDescr: hipsparseSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    nnz: *mut i64,
    cooInd: *mut *mut ::std::os::raw::c_void,
    cooValues: *mut *mut ::std::os::raw::c_void,
    idxType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCooAoSGet(
            spMatDescr, rows, cols, nnz, cooInd, cooValues, idxType, idxBase, valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCooGet`].
pub unsafe fn hipsparseCooGet(
    spMatDescr: hipsparseSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    nnz: *mut i64,
    cooRowInd: *mut *mut ::std::os::raw::c_void,
    cooColInd: *mut *mut ::std::os::raw::c_void,
    cooValues: *mut *mut ::std::os::raw::c_void,
    idxType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCooGet(
            spMatDescr, rows, cols, nnz, cooRowInd, cooColInd, cooValues, idxType, idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCooSetPointers`].
pub unsafe fn hipsparseCooSetPointers(
    spMatDescr: hipsparseSpMatDescr_t,
    cooRowInd: *mut ::std::os::raw::c_void,
    cooColInd: *mut ::std::os::raw::c_void,
    cooValues: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCooSetPointers(spMatDescr, cooRowInd, cooColInd, cooValues) }.result()
}
/// Thin wrapper over [`sys::hipsparseCooSetStridedBatch`].
pub unsafe fn hipsparseCooSetStridedBatch(
    spMatDescr: hipsparseSpMatDescr_t,
    batchCount: ::std::os::raw::c_int,
    batchStride: i64,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCooSetStridedBatch(spMatDescr, batchCount, batchStride) }.result()
}
/// Thin wrapper over [`sys::hipsparseCopyMatDescr`].
pub unsafe fn hipsparseCopyMatDescr(
    dest: hipsparseMatDescr_t,
    src: hipsparseMatDescr_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCopyMatDescr(dest, src) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreate`].
pub unsafe fn hipsparseCreate(handle: *mut hipsparseHandle_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreate(handle) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateBlockedEll`].
pub unsafe fn hipsparseCreateBlockedEll(
    spMatDescr: *mut hipsparseSpMatDescr_t,
    rows: i64,
    cols: i64,
    ellBlockSize: i64,
    ellCols: i64,
    ellColInd: *mut ::std::os::raw::c_void,
    ellValue: *mut ::std::os::raw::c_void,
    ellIdxType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateBlockedEll(
            spMatDescr,
            rows,
            cols,
            ellBlockSize,
            ellCols,
            ellColInd,
            ellValue,
            ellIdxType,
            idxBase,
            valueType,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-25040",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsparseCreateBsr`].
pub unsafe fn hipsparseCreateBsr(
    spMatDescr: *mut hipsparseSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    rowBlockSize: i64,
    colBlockSize: i64,
    bsrRowOffsets: *mut ::std::os::raw::c_void,
    bsrColInd: *mut ::std::os::raw::c_void,
    bsrValues: *mut ::std::os::raw::c_void,
    bsrRowOffsetsType: hipsparseIndexType_t,
    bsrColIndType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
    order: hipsparseOrder_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateBsr(
            spMatDescr,
            rows,
            cols,
            nnz,
            rowBlockSize,
            colBlockSize,
            bsrRowOffsets,
            bsrColInd,
            bsrValues,
            bsrRowOffsetsType,
            bsrColIndType,
            idxBase,
            valueType,
            order,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateBsric02Info`].
pub unsafe fn hipsparseCreateBsric02Info(info: *mut bsric02Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateBsric02Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateBsrilu02Info`].
pub unsafe fn hipsparseCreateBsrilu02Info(info: *mut bsrilu02Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateBsrilu02Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateBsrsm2Info`].
pub unsafe fn hipsparseCreateBsrsm2Info(info: *mut bsrsm2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateBsrsm2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateBsrsv2Info`].
pub unsafe fn hipsparseCreateBsrsv2Info(info: *mut bsrsv2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateBsrsv2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateColorInfo`].
pub unsafe fn hipsparseCreateColorInfo(info: *mut hipsparseColorInfo_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateColorInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateConstBlockedEll`].
pub unsafe fn hipsparseCreateConstBlockedEll(
    spMatDescr: *mut hipsparseConstSpMatDescr_t,
    rows: i64,
    cols: i64,
    ellBlockSize: i64,
    ellCols: i64,
    ellColInd: *const ::std::os::raw::c_void,
    ellValue: *const ::std::os::raw::c_void,
    ellIdxType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateConstBlockedEll(
            spMatDescr,
            rows,
            cols,
            ellBlockSize,
            ellCols,
            ellColInd,
            ellValue,
            ellIdxType,
            idxBase,
            valueType,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-25040",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsparseCreateConstBsr`].
pub unsafe fn hipsparseCreateConstBsr(
    spMatDescr: *mut hipsparseConstSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    rowBlockSize: i64,
    colBlockSize: i64,
    bsrRowOffsets: *const ::std::os::raw::c_void,
    bsrColInd: *const ::std::os::raw::c_void,
    bsrValues: *const ::std::os::raw::c_void,
    bsrRowOffsetsType: hipsparseIndexType_t,
    bsrColIndType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
    order: hipsparseOrder_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateConstBsr(
            spMatDescr,
            rows,
            cols,
            nnz,
            rowBlockSize,
            colBlockSize,
            bsrRowOffsets,
            bsrColInd,
            bsrValues,
            bsrRowOffsetsType,
            bsrColIndType,
            idxBase,
            valueType,
            order,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateConstCoo`].
pub unsafe fn hipsparseCreateConstCoo(
    spMatDescr: *mut hipsparseConstSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    cooRowInd: *const ::std::os::raw::c_void,
    cooColInd: *const ::std::os::raw::c_void,
    cooValues: *const ::std::os::raw::c_void,
    cooIdxType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateConstCoo(
            spMatDescr, rows, cols, nnz, cooRowInd, cooColInd, cooValues, cooIdxType, idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateConstCsc`].
pub unsafe fn hipsparseCreateConstCsc(
    spMatDescr: *mut hipsparseConstSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    cscColOffsets: *const ::std::os::raw::c_void,
    cscRowInd: *const ::std::os::raw::c_void,
    cscValues: *const ::std::os::raw::c_void,
    cscColOffsetsType: hipsparseIndexType_t,
    cscRowIndType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateConstCsc(
            spMatDescr,
            rows,
            cols,
            nnz,
            cscColOffsets,
            cscRowInd,
            cscValues,
            cscColOffsetsType,
            cscRowIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateConstCsr`].
pub unsafe fn hipsparseCreateConstCsr(
    spMatDescr: *mut hipsparseConstSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    csrRowOffsets: *const ::std::os::raw::c_void,
    csrColInd: *const ::std::os::raw::c_void,
    csrValues: *const ::std::os::raw::c_void,
    csrRowOffsetsType: hipsparseIndexType_t,
    csrColIndType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateConstCsr(
            spMatDescr,
            rows,
            cols,
            nnz,
            csrRowOffsets,
            csrColInd,
            csrValues,
            csrRowOffsetsType,
            csrColIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateConstDnMat`].
pub unsafe fn hipsparseCreateConstDnMat(
    dnMatDescr: *mut hipsparseConstDnMatDescr_t,
    rows: i64,
    cols: i64,
    ld: i64,
    values: *const ::std::os::raw::c_void,
    valueType: hipDataType,
    order: hipsparseOrder_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateConstDnMat(dnMatDescr, rows, cols, ld, values, valueType, order) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseCreateConstDnVec`].
pub unsafe fn hipsparseCreateConstDnVec(
    dnVecDescr: *mut hipsparseConstDnVecDescr_t,
    size: i64,
    values: *const ::std::os::raw::c_void,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateConstDnVec(dnVecDescr, size, values, valueType) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::hipsparseCreateConstSlicedEll`].
pub unsafe fn hipsparseCreateConstSlicedEll(
    spMatDescr: *mut hipsparseConstSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    sellValuesSize: i64,
    sliceSize: i64,
    sellSliceOffsets: *const ::std::os::raw::c_void,
    sellColInd: *const ::std::os::raw::c_void,
    sellValues: *const ::std::os::raw::c_void,
    sellSliceOffsetsType: hipsparseIndexType_t,
    sellColIndType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateConstSlicedEll(
            spMatDescr,
            rows,
            cols,
            nnz,
            sellValuesSize,
            sliceSize,
            sellSliceOffsets,
            sellColInd,
            sellValues,
            sellSliceOffsetsType,
            sellColIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseCreateConstSlicedEll`].
pub unsafe fn hipsparseCreateConstSlicedEll(
    spMatDescr: *mut hipsparseSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    sellValuesSize: i64,
    sliceSize: i64,
    sellSliceOffsets: *const ::std::os::raw::c_void,
    sellColInd: *const ::std::os::raw::c_void,
    sellValues: *const ::std::os::raw::c_void,
    sellSliceOffsetsType: hipsparseIndexType_t,
    sellColIndType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateConstSlicedEll(
            spMatDescr,
            rows,
            cols,
            nnz,
            sellValuesSize,
            sliceSize,
            sellSliceOffsets,
            sellColInd,
            sellValues,
            sellSliceOffsetsType,
            sellColIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateConstSpVec`].
pub unsafe fn hipsparseCreateConstSpVec(
    spVecDescr: *mut hipsparseConstSpVecDescr_t,
    size: i64,
    nnz: i64,
    indices: *const ::std::os::raw::c_void,
    values: *const ::std::os::raw::c_void,
    idxType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateConstSpVec(
            spVecDescr, size, nnz, indices, values, idxType, idxBase, valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateCoo`].
pub unsafe fn hipsparseCreateCoo(
    spMatDescr: *mut hipsparseSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    cooRowInd: *mut ::std::os::raw::c_void,
    cooColInd: *mut ::std::os::raw::c_void,
    cooValues: *mut ::std::os::raw::c_void,
    cooIdxType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateCoo(
            spMatDescr, rows, cols, nnz, cooRowInd, cooColInd, cooValues, cooIdxType, idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateCooAoS`].
pub unsafe fn hipsparseCreateCooAoS(
    spMatDescr: *mut hipsparseSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    cooInd: *mut ::std::os::raw::c_void,
    cooValues: *mut ::std::os::raw::c_void,
    cooIdxType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateCooAoS(
            spMatDescr, rows, cols, nnz, cooInd, cooValues, cooIdxType, idxBase, valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateCsc`].
pub unsafe fn hipsparseCreateCsc(
    spMatDescr: *mut hipsparseSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    cscColOffsets: *mut ::std::os::raw::c_void,
    cscRowInd: *mut ::std::os::raw::c_void,
    cscValues: *mut ::std::os::raw::c_void,
    cscColOffsetsType: hipsparseIndexType_t,
    cscRowIndType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateCsc(
            spMatDescr,
            rows,
            cols,
            nnz,
            cscColOffsets,
            cscRowInd,
            cscValues,
            cscColOffsetsType,
            cscRowIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateCsr`].
pub unsafe fn hipsparseCreateCsr(
    spMatDescr: *mut hipsparseSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    csrRowOffsets: *mut ::std::os::raw::c_void,
    csrColInd: *mut ::std::os::raw::c_void,
    csrValues: *mut ::std::os::raw::c_void,
    csrRowOffsetsType: hipsparseIndexType_t,
    csrColIndType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateCsr(
            spMatDescr,
            rows,
            cols,
            nnz,
            csrRowOffsets,
            csrColInd,
            csrValues,
            csrRowOffsetsType,
            csrColIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateCsrgemm2Info`].
pub unsafe fn hipsparseCreateCsrgemm2Info(info: *mut csrgemm2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateCsrgemm2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateCsric02Info`].
pub unsafe fn hipsparseCreateCsric02Info(info: *mut csric02Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateCsric02Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateCsrilu02Info`].
pub unsafe fn hipsparseCreateCsrilu02Info(info: *mut csrilu02Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateCsrilu02Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateCsrsm2Info`].
pub unsafe fn hipsparseCreateCsrsm2Info(info: *mut csrsm2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateCsrsm2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateCsrsv2Info`].
pub unsafe fn hipsparseCreateCsrsv2Info(info: *mut csrsv2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateCsrsv2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateCsru2csrInfo`].
pub unsafe fn hipsparseCreateCsru2csrInfo(info: *mut csru2csrInfo_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateCsru2csrInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateDnMat`].
pub unsafe fn hipsparseCreateDnMat(
    dnMatDescr: *mut hipsparseDnMatDescr_t,
    rows: i64,
    cols: i64,
    ld: i64,
    values: *mut ::std::os::raw::c_void,
    valueType: hipDataType,
    order: hipsparseOrder_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateDnMat(dnMatDescr, rows, cols, ld, values, valueType, order) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseCreateDnVec`].
pub unsafe fn hipsparseCreateDnVec(
    dnVecDescr: *mut hipsparseDnVecDescr_t,
    size: i64,
    values: *mut ::std::os::raw::c_void,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateDnVec(dnVecDescr, size, values, valueType) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateHybMat`].
pub unsafe fn hipsparseCreateHybMat(hybA: *mut hipsparseHybMat_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateHybMat(hybA) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateIdentityPermutation`].
pub unsafe fn hipsparseCreateIdentityPermutation(
    handle: hipsparseHandle_t,
    n: ::std::os::raw::c_int,
    p: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateIdentityPermutation(handle, n, p) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreateMatDescr`].
pub unsafe fn hipsparseCreateMatDescr(descrA: *mut hipsparseMatDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreateMatDescr(descrA) }.result()
}
/// Thin wrapper over [`sys::hipsparseCreatePruneInfo`].
pub unsafe fn hipsparseCreatePruneInfo(info: *mut pruneInfo_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCreatePruneInfo(info) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-25040",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsparseCreateSlicedEll`].
pub unsafe fn hipsparseCreateSlicedEll(
    spMatDescr: *mut hipsparseSpMatDescr_t,
    rows: i64,
    cols: i64,
    nnz: i64,
    sellValuesSize: i64,
    sliceSize: i64,
    sellSliceOffsets: *mut ::std::os::raw::c_void,
    sellColInd: *mut ::std::os::raw::c_void,
    sellValues: *mut ::std::os::raw::c_void,
    sellSliceOffsetsType: hipsparseIndexType_t,
    sellColIndType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateSlicedEll(
            spMatDescr,
            rows,
            cols,
            nnz,
            sellValuesSize,
            sliceSize,
            sellSliceOffsets,
            sellColInd,
            sellValues,
            sellSliceOffsetsType,
            sellColIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCreateSpVec`].
pub unsafe fn hipsparseCreateSpVec(
    spVecDescr: *mut hipsparseSpVecDescr_t,
    size: i64,
    nnz: i64,
    indices: *mut ::std::os::raw::c_void,
    values: *mut ::std::os::raw::c_void,
    idxType: hipsparseIndexType_t,
    idxBase: hipsparseIndexBase_t,
    valueType: hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCreateSpVec(
            spVecDescr, size, nnz, indices, values, idxType, idxBase, valueType,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
/// Thin wrapper over [`sys::hipsparseCscGet`].
pub unsafe fn hipsparseCscGet(
    spMatDescr: hipsparseSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    nnz: *mut i64,
    cscColOffsets: *mut *mut ::std::os::raw::c_void,
    cscRowInd: *mut *mut ::std::os::raw::c_void,
    cscValues: *mut *mut ::std::os::raw::c_void,
    cscColOffsetsType: *mut hipsparseIndexType_t,
    cscRowIndType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCscGet(
            spMatDescr,
            rows,
            cols,
            nnz,
            cscColOffsets,
            cscRowInd,
            cscValues,
            cscColOffsetsType,
            cscRowIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCscSetPointers`].
pub unsafe fn hipsparseCscSetPointers(
    spMatDescr: hipsparseSpMatDescr_t,
    cscColOffsets: *mut ::std::os::raw::c_void,
    cscRowInd: *mut ::std::os::raw::c_void,
    cscValues: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCscSetPointers(spMatDescr, cscColOffsets, cscRowInd, cscValues) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseCsctr`].
pub unsafe fn hipsparseCsctr(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const hipComplex,
    xInd: *const ::std::os::raw::c_int,
    y: *mut hipComplex,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCsctr(handle, nnz, xVal, xInd, y, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseCsr2cscEx2`].
pub unsafe fn hipsparseCsr2cscEx2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrVal: *const ::std::os::raw::c_void,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    cscVal: *mut ::std::os::raw::c_void,
    cscColPtr: *mut ::std::os::raw::c_int,
    cscRowInd: *mut ::std::os::raw::c_int,
    valType: hipDataType,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
    alg: hipsparseCsr2CscAlg_t,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCsr2cscEx2(
            handle, m, n, nnz, csrVal, csrRowPtr, csrColInd, cscVal, cscColPtr, cscRowInd, valType,
            copyValues, idxBase, alg, buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCsr2cscEx2_bufferSize`].
pub unsafe fn hipsparseCsr2cscEx2_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrVal: *const ::std::os::raw::c_void,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    cscVal: *mut ::std::os::raw::c_void,
    cscColPtr: *mut ::std::os::raw::c_int,
    cscRowInd: *mut ::std::os::raw::c_int,
    valType: hipDataType,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
    alg: hipsparseCsr2CscAlg_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCsr2cscEx2_bufferSize(
            handle,
            m,
            n,
            nnz,
            csrVal,
            csrRowPtr,
            csrColInd,
            cscVal,
            cscColPtr,
            cscRowInd,
            valType,
            copyValues,
            idxBase,
            alg,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCsrGet`].
pub unsafe fn hipsparseCsrGet(
    spMatDescr: hipsparseSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    nnz: *mut i64,
    csrRowOffsets: *mut *mut ::std::os::raw::c_void,
    csrColInd: *mut *mut ::std::os::raw::c_void,
    csrValues: *mut *mut ::std::os::raw::c_void,
    csrRowOffsetsType: *mut hipsparseIndexType_t,
    csrColIndType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCsrGet(
            spMatDescr,
            rows,
            cols,
            nnz,
            csrRowOffsets,
            csrColInd,
            csrValues,
            csrRowOffsetsType,
            csrColIndType,
            idxBase,
            valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseCsrSetPointers`].
pub unsafe fn hipsparseCsrSetPointers(
    spMatDescr: hipsparseSpMatDescr_t,
    csrRowOffsets: *mut ::std::os::raw::c_void,
    csrColInd: *mut ::std::os::raw::c_void,
    csrValues: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseCsrSetPointers(spMatDescr, csrRowOffsets, csrColInd, csrValues) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseCsrSetStridedBatch`].
pub unsafe fn hipsparseCsrSetStridedBatch(
    spMatDescr: hipsparseSpMatDescr_t,
    batchCount: ::std::os::raw::c_int,
    offsetsBatchStride: i64,
    columnsValuesBatchStride: i64,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCsrSetStridedBatch(
            spMatDescr,
            batchCount,
            offsetsBatchStride,
            columnsValuesBatchStride,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseCsrmvEx`].
pub unsafe fn hipsparseCsrmvEx(
    handle: hipsparseHandle_t,
    alg: hipsparseAlgMode_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const ::std::os::raw::c_void,
    alphatype: hipDataType,
    descrA: hipsparseMatDescr_t,
    csrValA: *const ::std::os::raw::c_void,
    csrValAtype: hipDataType,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    x: *const ::std::os::raw::c_void,
    xtype: hipDataType,
    beta: *const ::std::os::raw::c_void,
    betatype: hipDataType,
    y: *mut ::std::os::raw::c_void,
    ytype: hipDataType,
    executiontype: hipDataType,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCsrmvEx(
            handle,
            alg,
            transA,
            m,
            n,
            nnz,
            alpha,
            alphatype,
            descrA,
            csrValA,
            csrValAtype,
            csrRowPtrA,
            csrColIndA,
            x,
            xtype,
            beta,
            betatype,
            y,
            ytype,
            executiontype,
            buffer,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseCsrmvEx_bufferSize`].
pub unsafe fn hipsparseCsrmvEx_bufferSize(
    handle: hipsparseHandle_t,
    alg: hipsparseAlgMode_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const ::std::os::raw::c_void,
    alphatype: hipDataType,
    descrA: hipsparseMatDescr_t,
    csrValA: *const ::std::os::raw::c_void,
    csrValAtype: hipDataType,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    x: *const ::std::os::raw::c_void,
    xtype: hipDataType,
    beta: *const ::std::os::raw::c_void,
    betatype: hipDataType,
    y: *mut ::std::os::raw::c_void,
    ytype: hipDataType,
    executiontype: hipDataType,
    bufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseCsrmvEx_bufferSize(
            handle,
            alg,
            transA,
            m,
            n,
            nnz,
            alpha,
            alphatype,
            descrA,
            csrValA,
            csrValAtype,
            csrRowPtrA,
            csrColIndA,
            x,
            xtype,
            beta,
            betatype,
            y,
            ytype,
            executiontype,
            bufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDaxpyi`].
pub unsafe fn hipsparseDaxpyi(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    alpha: *const f64,
    xVal: *const f64,
    xInd: *const ::std::os::raw::c_int,
    y: *mut f64,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDaxpyi(handle, nnz, alpha, xVal, xInd, y, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseDbsr2csr`].
pub unsafe fn hipsparseDbsr2csr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f64,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f64,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsr2csr(
            handle, dirA, mb, nb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, descrC,
            csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsric02`].
pub unsafe fn hipsparseDbsric02(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *mut f64,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsric02(
            handle, dirA, mb, nnzb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, info,
            policy, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsric02_analysis`].
pub unsafe fn hipsparseDbsric02_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f64,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsric02_analysis(
            handle, dirA, mb, nnzb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, info,
            policy, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsric02_bufferSize`].
pub unsafe fn hipsparseDbsric02_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *mut f64,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsric02_bufferSize(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrilu02`].
pub unsafe fn hipsparseDbsrilu02(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA_valM: *mut f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrilu02(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA_valM,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrilu02_analysis`].
pub unsafe fn hipsparseDbsrilu02_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrilu02_analysis(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrilu02_bufferSize`].
pub unsafe fn hipsparseDbsrilu02_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrilu02_bufferSize(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrilu02_numericBoost`].
pub unsafe fn hipsparseDbsrilu02_numericBoost(
    handle: hipsparseHandle_t,
    info: bsrilu02Info_t,
    enable_boost: ::std::os::raw::c_int,
    tol: *mut f64,
    boost_val: *mut f64,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDbsrilu02_numericBoost(handle, info, enable_boost, tol, boost_val) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrmm`].
pub unsafe fn hipsparseDbsrmm(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    kb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f64,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    beta: *const f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrmm(
            handle, dirA, transA, transB, mb, n, kb, nnzb, alpha, descrA, bsrValA, bsrRowPtrA,
            bsrColIndA, blockDim, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrmv`].
pub unsafe fn hipsparseDbsrmv(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    x: *const f64,
    beta: *const f64,
    y: *mut f64,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrmv(
            handle,
            dirA,
            transA,
            mb,
            nb,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            x,
            beta,
            y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrsm2_analysis`].
pub unsafe fn hipsparseDbsrsm2_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrsm2_analysis(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrsm2_bufferSize`].
pub unsafe fn hipsparseDbsrsm2_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrsm2_bufferSize(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrsm2_solve`].
pub unsafe fn hipsparseDbsrsm2_solve(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    X: *mut f64,
    ldx: ::std::os::raw::c_int,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrsm2_solve(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            B,
            ldb,
            X,
            ldx,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrsv2_analysis`].
pub unsafe fn hipsparseDbsrsv2_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrsv2_analysis(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrsv2_bufferSize`].
pub unsafe fn hipsparseDbsrsv2_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrsv2_bufferSize(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrsv2_bufferSizeExt`].
pub unsafe fn hipsparseDbsrsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrsv2_bufferSizeExt(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrsv2_solve`].
pub unsafe fn hipsparseDbsrsv2_solve(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f64,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    f: *const f64,
    x: *mut f64,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrsv2_solve(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            f,
            x,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDbsrxmv`].
pub unsafe fn hipsparseDbsrxmv(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    trans: hipsparseOperation_t,
    sizeOfMask: ::std::os::raw::c_int,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f64,
    descr: hipsparseMatDescr_t,
    bsrVal: *const f64,
    bsrMaskPtr: *const ::std::os::raw::c_int,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrEndPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    x: *const f64,
    beta: *const f64,
    y: *mut f64,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDbsrxmv(
            handle, dir, trans, sizeOfMask, mb, nb, nnzb, alpha, descr, bsrVal, bsrMaskPtr,
            bsrRowPtr, bsrEndPtr, bsrColInd, blockDim, x, beta, y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsc2dense`].
pub unsafe fn hipsparseDcsc2dense(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    cscVal: *const f64,
    cscRowInd: *const ::std::os::raw::c_int,
    cscColPtr: *const ::std::os::raw::c_int,
    A: *mut f64,
    ld: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDcsc2dense(handle, m, n, descr, cscVal, cscRowInd, cscColPtr, A, ld) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseDcsr2bsr`].
pub unsafe fn hipsparseDcsr2bsr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrValC: *mut f64,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    bsrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsr2bsr(
            handle, dirA, m, n, descrA, csrValA, csrRowPtrA, csrColIndA, blockDim, descrC, bsrValC,
            bsrRowPtrC, bsrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsr2csc`].
pub unsafe fn hipsparseDcsr2csc(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrSortedVal: *const f64,
    csrSortedRowPtr: *const ::std::os::raw::c_int,
    csrSortedColInd: *const ::std::os::raw::c_int,
    cscSortedVal: *mut f64,
    cscSortedRowInd: *mut ::std::os::raw::c_int,
    cscSortedColPtr: *mut ::std::os::raw::c_int,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsr2csc(
            handle,
            m,
            n,
            nnz,
            csrSortedVal,
            csrSortedRowPtr,
            csrSortedColInd,
            cscSortedVal,
            cscSortedRowInd,
            cscSortedColPtr,
            copyValues,
            idxBase,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsr2csr_compress`].
pub unsafe fn hipsparseDcsr2csr_compress(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrColIndA: *const ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    nnzPerRow: *const ::std::os::raw::c_int,
    csrValC: *mut f64,
    csrColIndC: *mut ::std::os::raw::c_int,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    tol: f64,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsr2csr_compress(
            handle, m, n, descrA, csrValA, csrColIndA, csrRowPtrA, nnzA, nnzPerRow, csrValC,
            csrColIndC, csrRowPtrC, tol,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsr2csru`].
pub unsafe fn hipsparseDcsr2csru(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *mut f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsr2csru(
            handle, m, n, nnz, descrA, csrVal, csrRowPtr, csrColInd, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsr2dense`].
pub unsafe fn hipsparseDcsr2dense(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    A: *mut f64,
    ld: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDcsr2dense(handle, m, n, descr, csrVal, csrRowPtr, csrColInd, A, ld) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseDcsr2gebsr`].
pub unsafe fn hipsparseDcsr2gebsr(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    csr_descr: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    bsr_descr: hipsparseMatDescr_t,
    bsrVal: *mut f64,
    bsrRowPtr: *mut ::std::os::raw::c_int,
    bsrColInd: *mut ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pbuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsr2gebsr(
            handle,
            dir,
            m,
            n,
            csr_descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            bsr_descr,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            pbuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsr2gebsr_bufferSize`].
pub unsafe fn hipsparseDcsr2gebsr_bufferSize(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    csr_descr: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsr2gebsr_bufferSize(
            handle,
            dir,
            m,
            n,
            csr_descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            rowBlockDim,
            colBlockDim,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsr2hyb`].
pub unsafe fn hipsparseDcsr2hyb(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    hybA: hipsparseHybMat_t,
    userEllWidth: ::std::os::raw::c_int,
    partitionType: hipsparseHybPartition_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsr2hyb(
            handle,
            m,
            n,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            hybA,
            userEllWidth,
            partitionType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrcolor`].
pub unsafe fn hipsparseDcsrcolor(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    fractionToColor: *const f64,
    ncolors: *mut ::std::os::raw::c_int,
    coloring: *mut ::std::os::raw::c_int,
    reordering: *mut ::std::os::raw::c_int,
    info: hipsparseColorInfo_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrcolor(
            handle,
            m,
            nnz,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            fractionToColor,
            ncolors,
            coloring,
            reordering,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrgeam`].
pub unsafe fn hipsparseDcsrgeam(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    beta: *const f64,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const f64,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f64,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrgeam(
            handle, m, n, alpha, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, beta, descrB, nnzB,
            csrValB, csrRowPtrB, csrColIndB, descrC, csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrgeam2`].
pub unsafe fn hipsparseDcsrgeam2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    beta: *const f64,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrSortedValB: *const f64,
    csrSortedRowPtrB: *const ::std::os::raw::c_int,
    csrSortedColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrSortedValC: *mut f64,
    csrSortedRowPtrC: *mut ::std::os::raw::c_int,
    csrSortedColIndC: *mut ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrgeam2(
            handle,
            m,
            n,
            alpha,
            descrA,
            nnzA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            beta,
            descrB,
            nnzB,
            csrSortedValB,
            csrSortedRowPtrB,
            csrSortedColIndB,
            descrC,
            csrSortedValC,
            csrSortedRowPtrC,
            csrSortedColIndC,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrgeam2_bufferSizeExt`].
pub unsafe fn hipsparseDcsrgeam2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    beta: *const f64,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrSortedValB: *const f64,
    csrSortedRowPtrB: *const ::std::os::raw::c_int,
    csrSortedColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrSortedValC: *const f64,
    csrSortedRowPtrC: *const ::std::os::raw::c_int,
    csrSortedColIndC: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrgeam2_bufferSizeExt(
            handle,
            m,
            n,
            alpha,
            descrA,
            nnzA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            beta,
            descrB,
            nnzB,
            csrSortedValB,
            csrSortedRowPtrB,
            csrSortedColIndB,
            descrC,
            csrSortedValC,
            csrSortedRowPtrC,
            csrSortedColIndC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrgemm`].
pub unsafe fn hipsparseDcsrgemm(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const f64,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f64,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrgemm(
            handle, transA, transB, m, n, k, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, descrB,
            nnzB, csrValB, csrRowPtrB, csrColIndB, descrC, csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrgemm2`].
pub unsafe fn hipsparseDcsrgemm2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const f64,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    beta: *const f64,
    descrD: hipsparseMatDescr_t,
    nnzD: ::std::os::raw::c_int,
    csrValD: *const f64,
    csrRowPtrD: *const ::std::os::raw::c_int,
    csrColIndD: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f64,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
    info: csrgemm2Info_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrgemm2(
            handle, m, n, k, alpha, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, descrB, nnzB,
            csrValB, csrRowPtrB, csrColIndB, beta, descrD, nnzD, csrValD, csrRowPtrD, csrColIndD,
            descrC, csrValC, csrRowPtrC, csrColIndC, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrgemm2_bufferSizeExt`].
pub unsafe fn hipsparseDcsrgemm2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    beta: *const f64,
    descrD: hipsparseMatDescr_t,
    nnzD: ::std::os::raw::c_int,
    csrRowPtrD: *const ::std::os::raw::c_int,
    csrColIndD: *const ::std::os::raw::c_int,
    info: csrgemm2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrgemm2_bufferSizeExt(
            handle,
            m,
            n,
            k,
            alpha,
            descrA,
            nnzA,
            csrRowPtrA,
            csrColIndA,
            descrB,
            nnzB,
            csrRowPtrB,
            csrColIndB,
            beta,
            descrD,
            nnzD,
            csrRowPtrD,
            csrColIndD,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsric02`].
pub unsafe fn hipsparseDcsric02(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA_valM: *mut f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsric02(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA_valM,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsric02_analysis`].
pub unsafe fn hipsparseDcsric02_analysis(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsric02_analysis(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsric02_bufferSize`].
pub unsafe fn hipsparseDcsric02_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsric02_bufferSize(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsric02_bufferSizeExt`].
pub unsafe fn hipsparseDcsric02_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsric02_bufferSizeExt(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrilu02`].
pub unsafe fn hipsparseDcsrilu02(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA_valM: *mut f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrilu02(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA_valM,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrilu02_analysis`].
pub unsafe fn hipsparseDcsrilu02_analysis(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrilu02_analysis(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrilu02_bufferSize`].
pub unsafe fn hipsparseDcsrilu02_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrilu02_bufferSize(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrilu02_bufferSizeExt`].
pub unsafe fn hipsparseDcsrilu02_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrilu02_bufferSizeExt(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrilu02_numericBoost`].
pub unsafe fn hipsparseDcsrilu02_numericBoost(
    handle: hipsparseHandle_t,
    info: csrilu02Info_t,
    enable_boost: ::std::os::raw::c_int,
    tol: *mut f64,
    boost_val: *mut f64,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDcsrilu02_numericBoost(handle, info, enable_boost, tol, boost_val) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrmm`].
pub unsafe fn hipsparseDcsrmm(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    beta: *const f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrmm(
            handle,
            transA,
            m,
            n,
            k,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            beta,
            C,
            ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrmm2`].
pub unsafe fn hipsparseDcsrmm2(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    beta: *const f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrmm2(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            beta,
            C,
            ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrmv`].
pub unsafe fn hipsparseDcsrmv(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    x: *const f64,
    beta: *const f64,
    y: *mut f64,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrmv(
            handle,
            transA,
            m,
            n,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            x,
            beta,
            y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrsm2_analysis`].
pub unsafe fn hipsparseDcsrsm2_analysis(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrsm2_analysis(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrsm2_bufferSizeExt`].
pub unsafe fn hipsparseDcsrsm2_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrsm2_bufferSizeExt(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrsm2_solve`].
pub unsafe fn hipsparseDcsrsm2_solve(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrsm2_solve(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrsv2_analysis`].
pub unsafe fn hipsparseDcsrsv2_analysis(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrsv2_analysis(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrsv2_bufferSize`].
pub unsafe fn hipsparseDcsrsv2_bufferSize(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrsv2_bufferSize(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrsv2_bufferSizeExt`].
pub unsafe fn hipsparseDcsrsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrsv2_bufferSizeExt(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsrsv2_solve`].
pub unsafe fn hipsparseDcsrsv2_solve(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f64,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    f: *const f64,
    x: *mut f64,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsrsv2_solve(
            handle,
            transA,
            m,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            f,
            x,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsru2csr`].
pub unsafe fn hipsparseDcsru2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *mut f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsru2csr(
            handle, m, n, nnz, descrA, csrVal, csrRowPtr, csrColInd, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDcsru2csr_bufferSizeExt`].
pub unsafe fn hipsparseDcsru2csr_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrVal: *mut f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDcsru2csr_bufferSizeExt(
            handle,
            m,
            n,
            nnz,
            csrVal,
            csrRowPtr,
            csrColInd,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDdense2csc`].
pub unsafe fn hipsparseDdense2csc(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    A: *const f64,
    ld: ::std::os::raw::c_int,
    nnzPerColumn: *const ::std::os::raw::c_int,
    cscVal: *mut f64,
    cscRowInd: *mut ::std::os::raw::c_int,
    cscColPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDdense2csc(
            handle,
            m,
            n,
            descr,
            A,
            ld,
            nnzPerColumn,
            cscVal,
            cscRowInd,
            cscColPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDdense2csr`].
pub unsafe fn hipsparseDdense2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    A: *const f64,
    ld: ::std::os::raw::c_int,
    nnzPerRow: *const ::std::os::raw::c_int,
    csrVal: *mut f64,
    csrRowPtr: *mut ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDdense2csr(
            handle, m, n, descr, A, ld, nnzPerRow, csrVal, csrRowPtr, csrColInd,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDdoti`].
pub unsafe fn hipsparseDdoti(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const f64,
    xInd: *const ::std::os::raw::c_int,
    y: *const f64,
    result: *mut f64,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDdoti(handle, nnz, xVal, xInd, y, result, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseDenseToSparse_analysis`].
pub unsafe fn hipsparseDenseToSparse_analysis(
    handle: hipsparseHandle_t,
    matA: hipsparseConstDnMatDescr_t,
    matB: hipsparseSpMatDescr_t,
    alg: hipsparseDenseToSparseAlg_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDenseToSparse_analysis(handle, matA, matB, alg, externalBuffer) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseDenseToSparse_bufferSize`].
pub unsafe fn hipsparseDenseToSparse_bufferSize(
    handle: hipsparseHandle_t,
    matA: hipsparseConstDnMatDescr_t,
    matB: hipsparseSpMatDescr_t,
    alg: hipsparseDenseToSparseAlg_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDenseToSparse_bufferSize(handle, matA, matB, alg, pBufferSizeInBytes) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseDenseToSparse_convert`].
pub unsafe fn hipsparseDenseToSparse_convert(
    handle: hipsparseHandle_t,
    matA: hipsparseConstDnMatDescr_t,
    matB: hipsparseSpMatDescr_t,
    alg: hipsparseDenseToSparseAlg_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDenseToSparse_convert(handle, matA, matB, alg, externalBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroy`].
pub unsafe fn hipsparseDestroy(handle: hipsparseHandle_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroy(handle) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyBsric02Info`].
pub unsafe fn hipsparseDestroyBsric02Info(info: bsric02Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyBsric02Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyBsrilu02Info`].
pub unsafe fn hipsparseDestroyBsrilu02Info(info: bsrilu02Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyBsrilu02Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyBsrsm2Info`].
pub unsafe fn hipsparseDestroyBsrsm2Info(info: bsrsm2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyBsrsm2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyBsrsv2Info`].
pub unsafe fn hipsparseDestroyBsrsv2Info(info: bsrsv2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyBsrsv2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyColorInfo`].
pub unsafe fn hipsparseDestroyColorInfo(info: hipsparseColorInfo_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyColorInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyCsrgemm2Info`].
pub unsafe fn hipsparseDestroyCsrgemm2Info(info: csrgemm2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyCsrgemm2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyCsric02Info`].
pub unsafe fn hipsparseDestroyCsric02Info(info: csric02Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyCsric02Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyCsrilu02Info`].
pub unsafe fn hipsparseDestroyCsrilu02Info(info: csrilu02Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyCsrilu02Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyCsrsm2Info`].
pub unsafe fn hipsparseDestroyCsrsm2Info(info: csrsm2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyCsrsm2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyCsrsv2Info`].
pub unsafe fn hipsparseDestroyCsrsv2Info(info: csrsv2Info_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyCsrsv2Info(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyCsru2csrInfo`].
pub unsafe fn hipsparseDestroyCsru2csrInfo(info: csru2csrInfo_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyCsru2csrInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyDnMat`].
pub unsafe fn hipsparseDestroyDnMat(dnMatDescr: hipsparseConstDnMatDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyDnMat(dnMatDescr) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyDnVec`].
pub unsafe fn hipsparseDestroyDnVec(dnVecDescr: hipsparseConstDnVecDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyDnVec(dnVecDescr) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyHybMat`].
pub unsafe fn hipsparseDestroyHybMat(hybA: hipsparseHybMat_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyHybMat(hybA) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyMatDescr`].
pub unsafe fn hipsparseDestroyMatDescr(descrA: hipsparseMatDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyMatDescr(descrA) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroyPruneInfo`].
pub unsafe fn hipsparseDestroyPruneInfo(info: pruneInfo_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroyPruneInfo(info) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroySpMat`].
pub unsafe fn hipsparseDestroySpMat(spMatDescr: hipsparseConstSpMatDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroySpMat(spMatDescr) }.result()
}
/// Thin wrapper over [`sys::hipsparseDestroySpVec`].
pub unsafe fn hipsparseDestroySpVec(spVecDescr: hipsparseConstSpVecDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDestroySpVec(spVecDescr) }.result()
}
/// Thin wrapper over [`sys::hipsparseDgebsr2csr`].
pub unsafe fn hipsparseDgebsr2csr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f64,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f64,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgebsr2csr(
            handle,
            dirA,
            mb,
            nb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDim,
            colBlockDim,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgebsr2gebsc`].
pub unsafe fn hipsparseDgebsr2gebsc(
    handle: hipsparseHandle_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    bsrVal: *const f64,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    bscVal: *mut f64,
    bscRowInd: *mut ::std::os::raw::c_int,
    bscColPtr: *mut ::std::os::raw::c_int,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
    temp_buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgebsr2gebsc(
            handle,
            mb,
            nb,
            nnzb,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            bscVal,
            bscRowInd,
            bscColPtr,
            copyValues,
            idxBase,
            temp_buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgebsr2gebsc_bufferSize`].
pub unsafe fn hipsparseDgebsr2gebsc_bufferSize(
    handle: hipsparseHandle_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    bsrVal: *const f64,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgebsr2gebsc_bufferSize(
            handle,
            mb,
            nb,
            nnzb,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgebsr2gebsr`].
pub unsafe fn hipsparseDgebsr2gebsr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f64,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDimA: ::std::os::raw::c_int,
    colBlockDimA: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrValC: *mut f64,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    bsrColIndC: *mut ::std::os::raw::c_int,
    rowBlockDimC: ::std::os::raw::c_int,
    colBlockDimC: ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgebsr2gebsr(
            handle,
            dirA,
            mb,
            nb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDimA,
            colBlockDimA,
            descrC,
            bsrValC,
            bsrRowPtrC,
            bsrColIndC,
            rowBlockDimC,
            colBlockDimC,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgebsr2gebsr_bufferSize`].
pub unsafe fn hipsparseDgebsr2gebsr_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f64,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDimA: ::std::os::raw::c_int,
    colBlockDimA: ::std::os::raw::c_int,
    rowBlockDimC: ::std::os::raw::c_int,
    colBlockDimC: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgebsr2gebsr_bufferSize(
            handle,
            dirA,
            mb,
            nb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDimA,
            colBlockDimA,
            rowBlockDimC,
            colBlockDimC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgemmi`].
pub unsafe fn hipsparseDgemmi(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f64,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    cscValB: *const f64,
    cscColPtrB: *const ::std::os::raw::c_int,
    cscRowIndB: *const ::std::os::raw::c_int,
    beta: *const f64,
    C: *mut f64,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgemmi(
            handle, m, n, k, nnz, alpha, A, lda, cscValB, cscColPtrB, cscRowIndB, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgemvi`].
pub unsafe fn hipsparseDgemvi(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const f64,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    x: *const f64,
    xInd: *const ::std::os::raw::c_int,
    beta: *const f64,
    y: *mut f64,
    idxBase: hipsparseIndexBase_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgemvi(
            handle, transA, m, n, alpha, A, lda, nnz, x, xInd, beta, y, idxBase, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgemvi_bufferSize`].
pub unsafe fn hipsparseDgemvi_bufferSize(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDgemvi_bufferSize(handle, transA, m, n, nnz, pBufferSizeInBytes) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseDgpsvInterleavedBatch`].
pub unsafe fn hipsparseDgpsvInterleavedBatch(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    ds: *mut f64,
    dl: *mut f64,
    d: *mut f64,
    du: *mut f64,
    dw: *mut f64,
    x: *mut f64,
    batchCount: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgpsvInterleavedBatch(
            handle, algo, m, ds, dl, d, du, dw, x, batchCount, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgpsvInterleavedBatch_bufferSizeExt`].
pub unsafe fn hipsparseDgpsvInterleavedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    ds: *const f64,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    dw: *const f64,
    x: *const f64,
    batchCount: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgpsvInterleavedBatch_bufferSizeExt(
            handle,
            algo,
            m,
            ds,
            dl,
            d,
            du,
            dw,
            x,
            batchCount,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgthr`].
pub unsafe fn hipsparseDgthr(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    y: *const f64,
    xVal: *mut f64,
    xInd: *const ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDgthr(handle, nnz, y, xVal, xInd, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseDgthrz`].
pub unsafe fn hipsparseDgthrz(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    y: *mut f64,
    xVal: *mut f64,
    xInd: *const ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDgthrz(handle, nnz, y, xVal, xInd, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseDgtsv2`].
pub unsafe fn hipsparseDgtsv2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDgtsv2(handle, m, n, dl, d, du, B, ldb, pBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseDgtsv2StridedBatch`].
pub unsafe fn hipsparseDgtsv2StridedBatch(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    x: *mut f64,
    batchCount: ::std::os::raw::c_int,
    batchStride: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgtsv2StridedBatch(handle, m, dl, d, du, x, batchCount, batchStride, pBuffer)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgtsv2StridedBatch_bufferSizeExt`].
pub unsafe fn hipsparseDgtsv2StridedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    x: *const f64,
    batchCount: ::std::os::raw::c_int,
    batchStride: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgtsv2StridedBatch_bufferSizeExt(
            handle,
            m,
            dl,
            d,
            du,
            x,
            batchCount,
            batchStride,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgtsv2_bufferSizeExt`].
pub unsafe fn hipsparseDgtsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgtsv2_bufferSizeExt(handle, m, n, dl, d, du, B, ldb, pBufferSizeInBytes)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgtsv2_nopivot`].
pub unsafe fn hipsparseDgtsv2_nopivot(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    B: *mut f64,
    ldb: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDgtsv2_nopivot(handle, m, n, dl, d, du, B, ldb, pBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseDgtsv2_nopivot_bufferSizeExt`].
pub unsafe fn hipsparseDgtsv2_nopivot_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    B: *const f64,
    ldb: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgtsv2_nopivot_bufferSizeExt(
            handle,
            m,
            n,
            dl,
            d,
            du,
            B,
            ldb,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgtsvInterleavedBatch`].
pub unsafe fn hipsparseDgtsvInterleavedBatch(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    dl: *mut f64,
    d: *mut f64,
    du: *mut f64,
    x: *mut f64,
    batchCount: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgtsvInterleavedBatch(handle, algo, m, dl, d, du, x, batchCount, pBuffer)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDgtsvInterleavedBatch_bufferSizeExt`].
pub unsafe fn hipsparseDgtsvInterleavedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    x: *const f64,
    batchCount: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDgtsvInterleavedBatch_bufferSizeExt(
            handle,
            algo,
            m,
            dl,
            d,
            du,
            x,
            batchCount,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDhyb2csr`].
pub unsafe fn hipsparseDhyb2csr(
    handle: hipsparseHandle_t,
    descrA: hipsparseMatDescr_t,
    hybA: hipsparseHybMat_t,
    csrSortedValA: *mut f64,
    csrSortedRowPtrA: *mut ::std::os::raw::c_int,
    csrSortedColIndA: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDhyb2csr(
            handle,
            descrA,
            hybA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDhybmv`].
pub unsafe fn hipsparseDhybmv(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    alpha: *const f64,
    descrA: hipsparseMatDescr_t,
    hybA: hipsparseHybMat_t,
    x: *const f64,
    beta: *const f64,
    y: *mut f64,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDhybmv(handle, transA, alpha, descrA, hybA, x, beta, y) }.result()
}
/// Thin wrapper over [`sys::hipsparseDnMatGet`].
pub unsafe fn hipsparseDnMatGet(
    dnMatDescr: hipsparseDnMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    ld: *mut i64,
    values: *mut *mut ::std::os::raw::c_void,
    valueType: *mut hipDataType,
    order: *mut hipsparseOrder_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDnMatGet(dnMatDescr, rows, cols, ld, values, valueType, order) }.result()
}
/// Thin wrapper over [`sys::hipsparseDnMatGetStridedBatch`].
pub unsafe fn hipsparseDnMatGetStridedBatch(
    dnMatDescr: hipsparseConstDnMatDescr_t,
    batchCount: *mut ::std::os::raw::c_int,
    batchStride: *mut i64,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDnMatGetStridedBatch(dnMatDescr, batchCount, batchStride) }.result()
}
/// Thin wrapper over [`sys::hipsparseDnMatGetValues`].
pub unsafe fn hipsparseDnMatGetValues(
    dnMatDescr: hipsparseDnMatDescr_t,
    values: *mut *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDnMatGetValues(dnMatDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseDnMatSetStridedBatch`].
pub unsafe fn hipsparseDnMatSetStridedBatch(
    dnMatDescr: hipsparseDnMatDescr_t,
    batchCount: ::std::os::raw::c_int,
    batchStride: i64,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDnMatSetStridedBatch(dnMatDescr, batchCount, batchStride) }.result()
}
/// Thin wrapper over [`sys::hipsparseDnMatSetValues`].
pub unsafe fn hipsparseDnMatSetValues(
    dnMatDescr: hipsparseDnMatDescr_t,
    values: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDnMatSetValues(dnMatDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseDnVecGet`].
pub unsafe fn hipsparseDnVecGet(
    dnVecDescr: hipsparseDnVecDescr_t,
    size: *mut i64,
    values: *mut *mut ::std::os::raw::c_void,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDnVecGet(dnVecDescr, size, values, valueType) }.result()
}
/// Thin wrapper over [`sys::hipsparseDnVecGetValues`].
pub unsafe fn hipsparseDnVecGetValues(
    dnVecDescr: hipsparseDnVecDescr_t,
    values: *mut *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDnVecGetValues(dnVecDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseDnVecSetValues`].
pub unsafe fn hipsparseDnVecSetValues(
    dnVecDescr: hipsparseDnVecDescr_t,
    values: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDnVecSetValues(dnVecDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseDnnz`].
pub unsafe fn hipsparseDnnz(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    nnzPerRowColumn: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDnnz(
            handle,
            dirA,
            m,
            n,
            descrA,
            A,
            lda,
            nnzPerRowColumn,
            nnzTotalDevHostPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDnnz_compress`].
pub unsafe fn hipsparseDnnz_compress(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    nnzPerRow: *mut ::std::os::raw::c_int,
    nnzC: *mut ::std::os::raw::c_int,
    tol: f64,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDnnz_compress(handle, m, descrA, csrValA, csrRowPtrA, nnzPerRow, nnzC, tol)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneCsr2csr`].
pub unsafe fn hipsparseDpruneCsr2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    threshold: *const f64,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f64,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneCsr2csr(
            handle, m, n, nnzA, descrA, csrValA, csrRowPtrA, csrColIndA, threshold, descrC,
            csrValC, csrRowPtrC, csrColIndC, buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneCsr2csrByPercentage`].
pub unsafe fn hipsparseDpruneCsr2csrByPercentage(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    percentage: f64,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f64,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
    info: pruneInfo_t,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneCsr2csrByPercentage(
            handle, m, n, nnzA, descrA, csrValA, csrRowPtrA, csrColIndA, percentage, descrC,
            csrValC, csrRowPtrC, csrColIndC, info, buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneCsr2csrByPercentage_bufferSize`].
pub unsafe fn hipsparseDpruneCsr2csrByPercentage_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    percentage: f64,
    descrC: hipsparseMatDescr_t,
    csrValC: *const f64,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *const ::std::os::raw::c_int,
    info: pruneInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneCsr2csrByPercentage_bufferSize(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            percentage,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneCsr2csrByPercentage_bufferSizeExt`].
pub unsafe fn hipsparseDpruneCsr2csrByPercentage_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    percentage: f64,
    descrC: hipsparseMatDescr_t,
    csrValC: *const f64,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *const ::std::os::raw::c_int,
    info: pruneInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneCsr2csrByPercentage_bufferSizeExt(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            percentage,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneCsr2csrNnz`].
pub unsafe fn hipsparseDpruneCsr2csrNnz(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    threshold: *const f64,
    descrC: hipsparseMatDescr_t,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneCsr2csrNnz(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            threshold,
            descrC,
            csrRowPtrC,
            nnzTotalDevHostPtr,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneCsr2csrNnzByPercentage`].
pub unsafe fn hipsparseDpruneCsr2csrNnzByPercentage(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    percentage: f64,
    descrC: hipsparseMatDescr_t,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    info: pruneInfo_t,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneCsr2csrNnzByPercentage(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            percentage,
            descrC,
            csrRowPtrC,
            nnzTotalDevHostPtr,
            info,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneCsr2csr_bufferSize`].
pub unsafe fn hipsparseDpruneCsr2csr_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    threshold: *const f64,
    descrC: hipsparseMatDescr_t,
    csrValC: *const f64,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneCsr2csr_bufferSize(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            threshold,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneCsr2csr_bufferSizeExt`].
pub unsafe fn hipsparseDpruneCsr2csr_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f64,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    threshold: *const f64,
    descrC: hipsparseMatDescr_t,
    csrValC: *const f64,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneCsr2csr_bufferSizeExt(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            threshold,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneDense2csr`].
pub unsafe fn hipsparseDpruneDense2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    threshold: *const f64,
    descr: hipsparseMatDescr_t,
    csrVal: *mut f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneDense2csr(
            handle, m, n, A, lda, threshold, descr, csrVal, csrRowPtr, csrColInd, buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneDense2csrByPercentage`].
pub unsafe fn hipsparseDpruneDense2csrByPercentage(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    percentage: f64,
    descr: hipsparseMatDescr_t,
    csrVal: *mut f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: pruneInfo_t,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneDense2csrByPercentage(
            handle, m, n, A, lda, percentage, descr, csrVal, csrRowPtr, csrColInd, info, buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneDense2csrByPercentage_bufferSize`].
pub unsafe fn hipsparseDpruneDense2csrByPercentage_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    percentage: f64,
    descr: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    info: pruneInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneDense2csrByPercentage_bufferSize(
            handle,
            m,
            n,
            A,
            lda,
            percentage,
            descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneDense2csrByPercentage_bufferSizeExt`].
pub unsafe fn hipsparseDpruneDense2csrByPercentage_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    percentage: f64,
    descr: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    info: pruneInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneDense2csrByPercentage_bufferSizeExt(
            handle,
            m,
            n,
            A,
            lda,
            percentage,
            descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneDense2csrNnz`].
pub unsafe fn hipsparseDpruneDense2csrNnz(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    threshold: *const f64,
    descr: hipsparseMatDescr_t,
    csrRowPtr: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneDense2csrNnz(
            handle,
            m,
            n,
            A,
            lda,
            threshold,
            descr,
            csrRowPtr,
            nnzTotalDevHostPtr,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneDense2csrNnzByPercentage`].
pub unsafe fn hipsparseDpruneDense2csrNnzByPercentage(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    percentage: f64,
    descr: hipsparseMatDescr_t,
    csrRowPtr: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    info: pruneInfo_t,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneDense2csrNnzByPercentage(
            handle,
            m,
            n,
            A,
            lda,
            percentage,
            descr,
            csrRowPtr,
            nnzTotalDevHostPtr,
            info,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneDense2csr_bufferSize`].
pub unsafe fn hipsparseDpruneDense2csr_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    threshold: *const f64,
    descr: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneDense2csr_bufferSize(
            handle,
            m,
            n,
            A,
            lda,
            threshold,
            descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDpruneDense2csr_bufferSizeExt`].
pub unsafe fn hipsparseDpruneDense2csr_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f64,
    lda: ::std::os::raw::c_int,
    threshold: *const f64,
    descr: hipsparseMatDescr_t,
    csrVal: *const f64,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseDpruneDense2csr_bufferSizeExt(
            handle,
            m,
            n,
            A,
            lda,
            threshold,
            descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseDroti`].
pub unsafe fn hipsparseDroti(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *mut f64,
    xInd: *const ::std::os::raw::c_int,
    y: *mut f64,
    c: *const f64,
    s: *const f64,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDroti(handle, nnz, xVal, xInd, y, c, s, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseDsctr`].
pub unsafe fn hipsparseDsctr(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const f64,
    xInd: *const ::std::os::raw::c_int,
    y: *mut f64,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseDsctr(handle, nnz, xVal, xInd, y, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseGather`].
pub unsafe fn hipsparseGather(
    handle: hipsparseHandle_t,
    vecY: hipsparseConstDnVecDescr_t,
    vecX: hipsparseSpVecDescr_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseGather(handle, vecY, vecX) }.result()
}
/// Thin wrapper over [`sys::hipsparseGetErrorName`].
pub unsafe fn hipsparseGetErrorName(status: hipsparseStatus_t) -> *const ::std::os::raw::c_char {
    unsafe { sys::hipsparseGetErrorName(status) }
}
/// Thin wrapper over [`sys::hipsparseGetErrorString`].
pub unsafe fn hipsparseGetErrorString(status: hipsparseStatus_t) -> *const ::std::os::raw::c_char {
    unsafe { sys::hipsparseGetErrorString(status) }
}
/// Thin wrapper over [`sys::hipsparseGetGitRevision`].
pub unsafe fn hipsparseGetGitRevision(
    handle: hipsparseHandle_t,
    rev: *mut ::std::os::raw::c_char,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseGetGitRevision(handle, rev) }.result()
}
/// Thin wrapper over [`sys::hipsparseGetMatDiagType`].
pub unsafe fn hipsparseGetMatDiagType(descrA: hipsparseMatDescr_t) -> hipsparseDiagType_t {
    unsafe { sys::hipsparseGetMatDiagType(descrA) }
}
/// Thin wrapper over [`sys::hipsparseGetMatFillMode`].
pub unsafe fn hipsparseGetMatFillMode(descrA: hipsparseMatDescr_t) -> hipsparseFillMode_t {
    unsafe { sys::hipsparseGetMatFillMode(descrA) }
}
/// Thin wrapper over [`sys::hipsparseGetMatIndexBase`].
pub unsafe fn hipsparseGetMatIndexBase(descrA: hipsparseMatDescr_t) -> hipsparseIndexBase_t {
    unsafe { sys::hipsparseGetMatIndexBase(descrA) }
}
/// Thin wrapper over [`sys::hipsparseGetMatType`].
pub unsafe fn hipsparseGetMatType(descrA: hipsparseMatDescr_t) -> hipsparseMatrixType_t {
    unsafe { sys::hipsparseGetMatType(descrA) }
}
/// Thin wrapper over [`sys::hipsparseGetPointerMode`].
pub unsafe fn hipsparseGetPointerMode(
    handle: hipsparseHandle_t,
    mode: *mut hipsparsePointerMode_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseGetPointerMode(handle, mode) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseGetProperty`].
pub unsafe fn hipsparseGetProperty(
    type_: hipLibraryPropertyType,
    value: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseGetProperty(type_, value) }.result()
}
/// Thin wrapper over [`sys::hipsparseGetStream`].
pub unsafe fn hipsparseGetStream(
    handle: hipsparseHandle_t,
    streamId: *mut hipStream_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseGetStream(handle, streamId) }.result()
}
/// Thin wrapper over [`sys::hipsparseGetVersion`].
pub unsafe fn hipsparseGetVersion(
    handle: hipsparseHandle_t,
    version: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseGetVersion(handle, version) }.result()
}
/// Thin wrapper over [`sys::hipsparseRot`].
pub unsafe fn hipsparseRot(
    handle: hipsparseHandle_t,
    c_coeff: *const ::std::os::raw::c_void,
    s_coeff: *const ::std::os::raw::c_void,
    vecX: hipsparseSpVecDescr_t,
    vecY: hipsparseDnVecDescr_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseRot(handle, c_coeff, s_coeff, vecX, vecY) }.result()
}
/// Thin wrapper over [`sys::hipsparseSDDMM`].
pub unsafe fn hipsparseSDDMM(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    A: hipsparseConstDnMatDescr_t,
    B: hipsparseConstDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    C: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSDDMMAlg_t,
    tempBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSDDMM(
            handle,
            opA,
            opB,
            alpha,
            A,
            B,
            beta,
            C,
            computeType,
            alg,
            tempBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSDDMM_bufferSize`].
pub unsafe fn hipsparseSDDMM_bufferSize(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    A: hipsparseConstDnMatDescr_t,
    B: hipsparseConstDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    C: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSDDMMAlg_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSDDMM_bufferSize(
            handle,
            opA,
            opB,
            alpha,
            A,
            B,
            beta,
            C,
            computeType,
            alg,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSDDMM_preprocess`].
pub unsafe fn hipsparseSDDMM_preprocess(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    A: hipsparseConstDnMatDescr_t,
    B: hipsparseConstDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    C: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSDDMMAlg_t,
    tempBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSDDMM_preprocess(
            handle,
            opA,
            opB,
            alpha,
            A,
            B,
            beta,
            C,
            computeType,
            alg,
            tempBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSaxpyi`].
pub unsafe fn hipsparseSaxpyi(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    alpha: *const f32,
    xVal: *const f32,
    xInd: *const ::std::os::raw::c_int,
    y: *mut f32,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSaxpyi(handle, nnz, alpha, xVal, xInd, y, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseSbsr2csr`].
pub unsafe fn hipsparseSbsr2csr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f32,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f32,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsr2csr(
            handle, dirA, mb, nb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, descrC,
            csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsric02`].
pub unsafe fn hipsparseSbsric02(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *mut f32,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsric02(
            handle, dirA, mb, nnzb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, info,
            policy, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsric02_analysis`].
pub unsafe fn hipsparseSbsric02_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f32,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsric02_analysis(
            handle, dirA, mb, nnzb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, info,
            policy, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsric02_bufferSize`].
pub unsafe fn hipsparseSbsric02_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *mut f32,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsric02_bufferSize(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrilu02`].
pub unsafe fn hipsparseSbsrilu02(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA_valM: *mut f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrilu02(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA_valM,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrilu02_analysis`].
pub unsafe fn hipsparseSbsrilu02_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrilu02_analysis(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrilu02_bufferSize`].
pub unsafe fn hipsparseSbsrilu02_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrilu02_bufferSize(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrilu02_numericBoost`].
pub unsafe fn hipsparseSbsrilu02_numericBoost(
    handle: hipsparseHandle_t,
    info: bsrilu02Info_t,
    enable_boost: ::std::os::raw::c_int,
    tol: *mut f64,
    boost_val: *mut f32,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSbsrilu02_numericBoost(handle, info, enable_boost, tol, boost_val) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrmm`].
pub unsafe fn hipsparseSbsrmm(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    kb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f32,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    beta: *const f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrmm(
            handle, dirA, transA, transB, mb, n, kb, nnzb, alpha, descrA, bsrValA, bsrRowPtrA,
            bsrColIndA, blockDim, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrmv`].
pub unsafe fn hipsparseSbsrmv(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    x: *const f32,
    beta: *const f32,
    y: *mut f32,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrmv(
            handle,
            dirA,
            transA,
            mb,
            nb,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            x,
            beta,
            y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrsm2_analysis`].
pub unsafe fn hipsparseSbsrsm2_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrsm2_analysis(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrsm2_bufferSize`].
pub unsafe fn hipsparseSbsrsm2_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrsm2_bufferSize(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrsm2_solve`].
pub unsafe fn hipsparseSbsrsm2_solve(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    X: *mut f32,
    ldx: ::std::os::raw::c_int,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrsm2_solve(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            B,
            ldb,
            X,
            ldx,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrsv2_analysis`].
pub unsafe fn hipsparseSbsrsv2_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrsv2_analysis(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrsv2_bufferSize`].
pub unsafe fn hipsparseSbsrsv2_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrsv2_bufferSize(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrsv2_bufferSizeExt`].
pub unsafe fn hipsparseSbsrsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrsv2_bufferSizeExt(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrsv2_solve`].
pub unsafe fn hipsparseSbsrsv2_solve(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const f32,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    f: *const f32,
    x: *mut f32,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrsv2_solve(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            f,
            x,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSbsrxmv`].
pub unsafe fn hipsparseSbsrxmv(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    trans: hipsparseOperation_t,
    sizeOfMask: ::std::os::raw::c_int,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const f32,
    descr: hipsparseMatDescr_t,
    bsrVal: *const f32,
    bsrMaskPtr: *const ::std::os::raw::c_int,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrEndPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    x: *const f32,
    beta: *const f32,
    y: *mut f32,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSbsrxmv(
            handle, dir, trans, sizeOfMask, mb, nb, nnzb, alpha, descr, bsrVal, bsrMaskPtr,
            bsrRowPtr, bsrEndPtr, bsrColInd, blockDim, x, beta, y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScatter`].
pub unsafe fn hipsparseScatter(
    handle: hipsparseHandle_t,
    vecX: hipsparseConstSpVecDescr_t,
    vecY: hipsparseDnVecDescr_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseScatter(handle, vecX, vecY) }.result()
}
/// Thin wrapper over [`sys::hipsparseScsc2dense`].
pub unsafe fn hipsparseScsc2dense(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    cscVal: *const f32,
    cscRowInd: *const ::std::os::raw::c_int,
    cscColPtr: *const ::std::os::raw::c_int,
    A: *mut f32,
    ld: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseScsc2dense(handle, m, n, descr, cscVal, cscRowInd, cscColPtr, A, ld) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseScsr2bsr`].
pub unsafe fn hipsparseScsr2bsr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrValC: *mut f32,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    bsrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsr2bsr(
            handle, dirA, m, n, descrA, csrValA, csrRowPtrA, csrColIndA, blockDim, descrC, bsrValC,
            bsrRowPtrC, bsrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsr2csc`].
pub unsafe fn hipsparseScsr2csc(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrSortedVal: *const f32,
    csrSortedRowPtr: *const ::std::os::raw::c_int,
    csrSortedColInd: *const ::std::os::raw::c_int,
    cscSortedVal: *mut f32,
    cscSortedRowInd: *mut ::std::os::raw::c_int,
    cscSortedColPtr: *mut ::std::os::raw::c_int,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsr2csc(
            handle,
            m,
            n,
            nnz,
            csrSortedVal,
            csrSortedRowPtr,
            csrSortedColInd,
            cscSortedVal,
            cscSortedRowInd,
            cscSortedColPtr,
            copyValues,
            idxBase,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsr2csr_compress`].
pub unsafe fn hipsparseScsr2csr_compress(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrColIndA: *const ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    nnzPerRow: *const ::std::os::raw::c_int,
    csrValC: *mut f32,
    csrColIndC: *mut ::std::os::raw::c_int,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    tol: f32,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsr2csr_compress(
            handle, m, n, descrA, csrValA, csrColIndA, csrRowPtrA, nnzA, nnzPerRow, csrValC,
            csrColIndC, csrRowPtrC, tol,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsr2csru`].
pub unsafe fn hipsparseScsr2csru(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *mut f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsr2csru(
            handle, m, n, nnz, descrA, csrVal, csrRowPtr, csrColInd, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsr2dense`].
pub unsafe fn hipsparseScsr2dense(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    A: *mut f32,
    ld: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseScsr2dense(handle, m, n, descr, csrVal, csrRowPtr, csrColInd, A, ld) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseScsr2gebsr`].
pub unsafe fn hipsparseScsr2gebsr(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    csr_descr: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    bsr_descr: hipsparseMatDescr_t,
    bsrVal: *mut f32,
    bsrRowPtr: *mut ::std::os::raw::c_int,
    bsrColInd: *mut ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pbuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsr2gebsr(
            handle,
            dir,
            m,
            n,
            csr_descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            bsr_descr,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            pbuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsr2gebsr_bufferSize`].
pub unsafe fn hipsparseScsr2gebsr_bufferSize(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    csr_descr: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsr2gebsr_bufferSize(
            handle,
            dir,
            m,
            n,
            csr_descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            rowBlockDim,
            colBlockDim,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsr2hyb`].
pub unsafe fn hipsparseScsr2hyb(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    hybA: hipsparseHybMat_t,
    userEllWidth: ::std::os::raw::c_int,
    partitionType: hipsparseHybPartition_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsr2hyb(
            handle,
            m,
            n,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            hybA,
            userEllWidth,
            partitionType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrcolor`].
pub unsafe fn hipsparseScsrcolor(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    fractionToColor: *const f32,
    ncolors: *mut ::std::os::raw::c_int,
    coloring: *mut ::std::os::raw::c_int,
    reordering: *mut ::std::os::raw::c_int,
    info: hipsparseColorInfo_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrcolor(
            handle,
            m,
            nnz,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            fractionToColor,
            ncolors,
            coloring,
            reordering,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrgeam`].
pub unsafe fn hipsparseScsrgeam(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    beta: *const f32,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const f32,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f32,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrgeam(
            handle, m, n, alpha, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, beta, descrB, nnzB,
            csrValB, csrRowPtrB, csrColIndB, descrC, csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrgeam2`].
pub unsafe fn hipsparseScsrgeam2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    beta: *const f32,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrSortedValB: *const f32,
    csrSortedRowPtrB: *const ::std::os::raw::c_int,
    csrSortedColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrSortedValC: *mut f32,
    csrSortedRowPtrC: *mut ::std::os::raw::c_int,
    csrSortedColIndC: *mut ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrgeam2(
            handle,
            m,
            n,
            alpha,
            descrA,
            nnzA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            beta,
            descrB,
            nnzB,
            csrSortedValB,
            csrSortedRowPtrB,
            csrSortedColIndB,
            descrC,
            csrSortedValC,
            csrSortedRowPtrC,
            csrSortedColIndC,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrgeam2_bufferSizeExt`].
pub unsafe fn hipsparseScsrgeam2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    beta: *const f32,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrSortedValB: *const f32,
    csrSortedRowPtrB: *const ::std::os::raw::c_int,
    csrSortedColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrSortedValC: *const f32,
    csrSortedRowPtrC: *const ::std::os::raw::c_int,
    csrSortedColIndC: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrgeam2_bufferSizeExt(
            handle,
            m,
            n,
            alpha,
            descrA,
            nnzA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            beta,
            descrB,
            nnzB,
            csrSortedValB,
            csrSortedRowPtrB,
            csrSortedColIndB,
            descrC,
            csrSortedValC,
            csrSortedRowPtrC,
            csrSortedColIndC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrgemm`].
pub unsafe fn hipsparseScsrgemm(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const f32,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f32,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrgemm(
            handle, transA, transB, m, n, k, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, descrB,
            nnzB, csrValB, csrRowPtrB, csrColIndB, descrC, csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrgemm2`].
pub unsafe fn hipsparseScsrgemm2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const f32,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    beta: *const f32,
    descrD: hipsparseMatDescr_t,
    nnzD: ::std::os::raw::c_int,
    csrValD: *const f32,
    csrRowPtrD: *const ::std::os::raw::c_int,
    csrColIndD: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f32,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
    info: csrgemm2Info_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrgemm2(
            handle, m, n, k, alpha, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, descrB, nnzB,
            csrValB, csrRowPtrB, csrColIndB, beta, descrD, nnzD, csrValD, csrRowPtrD, csrColIndD,
            descrC, csrValC, csrRowPtrC, csrColIndC, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrgemm2_bufferSizeExt`].
pub unsafe fn hipsparseScsrgemm2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    beta: *const f32,
    descrD: hipsparseMatDescr_t,
    nnzD: ::std::os::raw::c_int,
    csrRowPtrD: *const ::std::os::raw::c_int,
    csrColIndD: *const ::std::os::raw::c_int,
    info: csrgemm2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrgemm2_bufferSizeExt(
            handle,
            m,
            n,
            k,
            alpha,
            descrA,
            nnzA,
            csrRowPtrA,
            csrColIndA,
            descrB,
            nnzB,
            csrRowPtrB,
            csrColIndB,
            beta,
            descrD,
            nnzD,
            csrRowPtrD,
            csrColIndD,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsric02`].
pub unsafe fn hipsparseScsric02(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA_valM: *mut f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsric02(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA_valM,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsric02_analysis`].
pub unsafe fn hipsparseScsric02_analysis(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsric02_analysis(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsric02_bufferSize`].
pub unsafe fn hipsparseScsric02_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsric02_bufferSize(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsric02_bufferSizeExt`].
pub unsafe fn hipsparseScsric02_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsric02_bufferSizeExt(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrilu02`].
pub unsafe fn hipsparseScsrilu02(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA_valM: *mut f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrilu02(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA_valM,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrilu02_analysis`].
pub unsafe fn hipsparseScsrilu02_analysis(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrilu02_analysis(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrilu02_bufferSize`].
pub unsafe fn hipsparseScsrilu02_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrilu02_bufferSize(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrilu02_bufferSizeExt`].
pub unsafe fn hipsparseScsrilu02_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrilu02_bufferSizeExt(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrilu02_numericBoost`].
pub unsafe fn hipsparseScsrilu02_numericBoost(
    handle: hipsparseHandle_t,
    info: csrilu02Info_t,
    enable_boost: ::std::os::raw::c_int,
    tol: *mut f64,
    boost_val: *mut f32,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseScsrilu02_numericBoost(handle, info, enable_boost, tol, boost_val) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseScsrmm`].
pub unsafe fn hipsparseScsrmm(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    beta: *const f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrmm(
            handle,
            transA,
            m,
            n,
            k,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            beta,
            C,
            ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrmm2`].
pub unsafe fn hipsparseScsrmm2(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    beta: *const f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrmm2(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            beta,
            C,
            ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrmv`].
pub unsafe fn hipsparseScsrmv(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    x: *const f32,
    beta: *const f32,
    y: *mut f32,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrmv(
            handle,
            transA,
            m,
            n,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            x,
            beta,
            y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrsm2_analysis`].
pub unsafe fn hipsparseScsrsm2_analysis(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrsm2_analysis(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrsm2_bufferSizeExt`].
pub unsafe fn hipsparseScsrsm2_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrsm2_bufferSizeExt(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrsm2_solve`].
pub unsafe fn hipsparseScsrsm2_solve(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrsm2_solve(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrsv2_analysis`].
pub unsafe fn hipsparseScsrsv2_analysis(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrsv2_analysis(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrsv2_bufferSize`].
pub unsafe fn hipsparseScsrsv2_bufferSize(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrsv2_bufferSize(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrsv2_bufferSizeExt`].
pub unsafe fn hipsparseScsrsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrsv2_bufferSizeExt(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsrsv2_solve`].
pub unsafe fn hipsparseScsrsv2_solve(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const f32,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    f: *const f32,
    x: *mut f32,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsrsv2_solve(
            handle,
            transA,
            m,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            f,
            x,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsru2csr`].
pub unsafe fn hipsparseScsru2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *mut f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsru2csr(
            handle, m, n, nnz, descrA, csrVal, csrRowPtr, csrColInd, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseScsru2csr_bufferSizeExt`].
pub unsafe fn hipsparseScsru2csr_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrVal: *mut f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseScsru2csr_bufferSizeExt(
            handle,
            m,
            n,
            nnz,
            csrVal,
            csrRowPtr,
            csrColInd,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSdense2csc`].
pub unsafe fn hipsparseSdense2csc(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    A: *const f32,
    ld: ::std::os::raw::c_int,
    nnzPerColumn: *const ::std::os::raw::c_int,
    cscVal: *mut f32,
    cscRowInd: *mut ::std::os::raw::c_int,
    cscColPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSdense2csc(
            handle,
            m,
            n,
            descr,
            A,
            ld,
            nnzPerColumn,
            cscVal,
            cscRowInd,
            cscColPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSdense2csr`].
pub unsafe fn hipsparseSdense2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    A: *const f32,
    ld: ::std::os::raw::c_int,
    nnzPerRow: *const ::std::os::raw::c_int,
    csrVal: *mut f32,
    csrRowPtr: *mut ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSdense2csr(
            handle, m, n, descr, A, ld, nnzPerRow, csrVal, csrRowPtr, csrColInd,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSdoti`].
pub unsafe fn hipsparseSdoti(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const f32,
    xInd: *const ::std::os::raw::c_int,
    y: *const f32,
    result: *mut f32,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSdoti(handle, nnz, xVal, xInd, y, result, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseSetMatDiagType`].
pub unsafe fn hipsparseSetMatDiagType(
    descrA: hipsparseMatDescr_t,
    diagType: hipsparseDiagType_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSetMatDiagType(descrA, diagType) }.result()
}
/// Thin wrapper over [`sys::hipsparseSetMatFillMode`].
pub unsafe fn hipsparseSetMatFillMode(
    descrA: hipsparseMatDescr_t,
    fillMode: hipsparseFillMode_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSetMatFillMode(descrA, fillMode) }.result()
}
/// Thin wrapper over [`sys::hipsparseSetMatIndexBase`].
pub unsafe fn hipsparseSetMatIndexBase(
    descrA: hipsparseMatDescr_t,
    base: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSetMatIndexBase(descrA, base) }.result()
}
/// Thin wrapper over [`sys::hipsparseSetMatType`].
pub unsafe fn hipsparseSetMatType(
    descrA: hipsparseMatDescr_t,
    type_: hipsparseMatrixType_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSetMatType(descrA, type_) }.result()
}
/// Thin wrapper over [`sys::hipsparseSetPointerMode`].
pub unsafe fn hipsparseSetPointerMode(
    handle: hipsparseHandle_t,
    mode: hipsparsePointerMode_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSetPointerMode(handle, mode) }.result()
}
/// Thin wrapper over [`sys::hipsparseSetStream`].
pub unsafe fn hipsparseSetStream(
    handle: hipsparseHandle_t,
    streamId: hipStream_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSetStream(handle, streamId) }.result()
}
/// Thin wrapper over [`sys::hipsparseSgebsr2csr`].
pub unsafe fn hipsparseSgebsr2csr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f32,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f32,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgebsr2csr(
            handle,
            dirA,
            mb,
            nb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDim,
            colBlockDim,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgebsr2gebsc`].
pub unsafe fn hipsparseSgebsr2gebsc(
    handle: hipsparseHandle_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    bsrVal: *const f32,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    bscVal: *mut f32,
    bscRowInd: *mut ::std::os::raw::c_int,
    bscColPtr: *mut ::std::os::raw::c_int,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
    temp_buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgebsr2gebsc(
            handle,
            mb,
            nb,
            nnzb,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            bscVal,
            bscRowInd,
            bscColPtr,
            copyValues,
            idxBase,
            temp_buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgebsr2gebsc_bufferSize`].
pub unsafe fn hipsparseSgebsr2gebsc_bufferSize(
    handle: hipsparseHandle_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    bsrVal: *const f32,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgebsr2gebsc_bufferSize(
            handle,
            mb,
            nb,
            nnzb,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgebsr2gebsr`].
pub unsafe fn hipsparseSgebsr2gebsr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f32,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDimA: ::std::os::raw::c_int,
    colBlockDimA: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrValC: *mut f32,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    bsrColIndC: *mut ::std::os::raw::c_int,
    rowBlockDimC: ::std::os::raw::c_int,
    colBlockDimC: ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgebsr2gebsr(
            handle,
            dirA,
            mb,
            nb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDimA,
            colBlockDimA,
            descrC,
            bsrValC,
            bsrRowPtrC,
            bsrColIndC,
            rowBlockDimC,
            colBlockDimC,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgebsr2gebsr_bufferSize`].
pub unsafe fn hipsparseSgebsr2gebsr_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const f32,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDimA: ::std::os::raw::c_int,
    colBlockDimA: ::std::os::raw::c_int,
    rowBlockDimC: ::std::os::raw::c_int,
    colBlockDimC: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgebsr2gebsr_bufferSize(
            handle,
            dirA,
            mb,
            nb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDimA,
            colBlockDimA,
            rowBlockDimC,
            colBlockDimC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgemmi`].
pub unsafe fn hipsparseSgemmi(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const f32,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    cscValB: *const f32,
    cscColPtrB: *const ::std::os::raw::c_int,
    cscRowIndB: *const ::std::os::raw::c_int,
    beta: *const f32,
    C: *mut f32,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgemmi(
            handle, m, n, k, nnz, alpha, A, lda, cscValB, cscColPtrB, cscRowIndB, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgemvi`].
pub unsafe fn hipsparseSgemvi(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const f32,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    x: *const f32,
    xInd: *const ::std::os::raw::c_int,
    beta: *const f32,
    y: *mut f32,
    idxBase: hipsparseIndexBase_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgemvi(
            handle, transA, m, n, alpha, A, lda, nnz, x, xInd, beta, y, idxBase, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgemvi_bufferSize`].
pub unsafe fn hipsparseSgemvi_bufferSize(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSgemvi_bufferSize(handle, transA, m, n, nnz, pBufferSizeInBytes) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseSgpsvInterleavedBatch`].
pub unsafe fn hipsparseSgpsvInterleavedBatch(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    ds: *mut f32,
    dl: *mut f32,
    d: *mut f32,
    du: *mut f32,
    dw: *mut f32,
    x: *mut f32,
    batchCount: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgpsvInterleavedBatch(
            handle, algo, m, ds, dl, d, du, dw, x, batchCount, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgpsvInterleavedBatch_bufferSizeExt`].
pub unsafe fn hipsparseSgpsvInterleavedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    ds: *const f32,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    dw: *const f32,
    x: *const f32,
    batchCount: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgpsvInterleavedBatch_bufferSizeExt(
            handle,
            algo,
            m,
            ds,
            dl,
            d,
            du,
            dw,
            x,
            batchCount,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgthr`].
pub unsafe fn hipsparseSgthr(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    y: *const f32,
    xVal: *mut f32,
    xInd: *const ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSgthr(handle, nnz, y, xVal, xInd, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseSgthrz`].
pub unsafe fn hipsparseSgthrz(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    y: *mut f32,
    xVal: *mut f32,
    xInd: *const ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSgthrz(handle, nnz, y, xVal, xInd, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseSgtsv2`].
pub unsafe fn hipsparseSgtsv2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSgtsv2(handle, m, n, dl, d, du, B, ldb, pBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseSgtsv2StridedBatch`].
pub unsafe fn hipsparseSgtsv2StridedBatch(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    x: *mut f32,
    batchCount: ::std::os::raw::c_int,
    batchStride: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgtsv2StridedBatch(handle, m, dl, d, du, x, batchCount, batchStride, pBuffer)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgtsv2StridedBatch_bufferSizeExt`].
pub unsafe fn hipsparseSgtsv2StridedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    x: *const f32,
    batchCount: ::std::os::raw::c_int,
    batchStride: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgtsv2StridedBatch_bufferSizeExt(
            handle,
            m,
            dl,
            d,
            du,
            x,
            batchCount,
            batchStride,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgtsv2_bufferSizeExt`].
pub unsafe fn hipsparseSgtsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgtsv2_bufferSizeExt(handle, m, n, dl, d, du, B, ldb, pBufferSizeInBytes)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgtsv2_nopivot`].
pub unsafe fn hipsparseSgtsv2_nopivot(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    B: *mut f32,
    ldb: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSgtsv2_nopivot(handle, m, n, dl, d, du, B, ldb, pBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseSgtsv2_nopivot_bufferSizeExt`].
pub unsafe fn hipsparseSgtsv2_nopivot_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    B: *const f32,
    ldb: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgtsv2_nopivot_bufferSizeExt(
            handle,
            m,
            n,
            dl,
            d,
            du,
            B,
            ldb,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgtsvInterleavedBatch`].
pub unsafe fn hipsparseSgtsvInterleavedBatch(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    dl: *mut f32,
    d: *mut f32,
    du: *mut f32,
    x: *mut f32,
    batchCount: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgtsvInterleavedBatch(handle, algo, m, dl, d, du, x, batchCount, pBuffer)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSgtsvInterleavedBatch_bufferSizeExt`].
pub unsafe fn hipsparseSgtsvInterleavedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    x: *const f32,
    batchCount: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSgtsvInterleavedBatch_bufferSizeExt(
            handle,
            algo,
            m,
            dl,
            d,
            du,
            x,
            batchCount,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseShyb2csr`].
pub unsafe fn hipsparseShyb2csr(
    handle: hipsparseHandle_t,
    descrA: hipsparseMatDescr_t,
    hybA: hipsparseHybMat_t,
    csrSortedValA: *mut f32,
    csrSortedRowPtrA: *mut ::std::os::raw::c_int,
    csrSortedColIndA: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseShyb2csr(
            handle,
            descrA,
            hybA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseShybmv`].
pub unsafe fn hipsparseShybmv(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    alpha: *const f32,
    descrA: hipsparseMatDescr_t,
    hybA: hipsparseHybMat_t,
    x: *const f32,
    beta: *const f32,
    y: *mut f32,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseShybmv(handle, transA, alpha, descrA, hybA, x, beta, y) }.result()
}
/// Thin wrapper over [`sys::hipsparseSnnz`].
pub unsafe fn hipsparseSnnz(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    nnzPerRowColumn: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSnnz(
            handle,
            dirA,
            m,
            n,
            descrA,
            A,
            lda,
            nnzPerRowColumn,
            nnzTotalDevHostPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSnnz_compress`].
pub unsafe fn hipsparseSnnz_compress(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    nnzPerRow: *mut ::std::os::raw::c_int,
    nnzC: *mut ::std::os::raw::c_int,
    tol: f32,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSnnz_compress(handle, m, descrA, csrValA, csrRowPtrA, nnzPerRow, nnzC, tol)
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::hipsparseSpGEAM`].
pub unsafe fn hipsparseSpGEAM(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matB: hipsparseConstSpMatDescr_t,
    matC: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpGEAMAlg_t,
    spgeamDescr: hipsparseSpGEAMDescr_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEAM(
            handle,
            opA,
            opB,
            alpha,
            matA,
            beta,
            matB,
            matC,
            computeType,
            alg,
            spgeamDescr,
            externalBuffer,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::hipsparseSpGEAM_bufferSize`].
pub unsafe fn hipsparseSpGEAM_bufferSize(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matB: hipsparseConstSpMatDescr_t,
    matC: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpGEAMAlg_t,
    spgeamDescr: hipsparseSpGEAMDescr_t,
    bufferSize: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEAM_bufferSize(
            handle,
            opA,
            opB,
            alpha,
            matA,
            beta,
            matB,
            matC,
            computeType,
            alg,
            spgeamDescr,
            bufferSize,
        )
    }
    .result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::hipsparseSpGEAM_createDescr`].
pub unsafe fn hipsparseSpGEAM_createDescr(
    descr: *mut hipsparseSpGEAMDescr_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpGEAM_createDescr(descr) }.result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::hipsparseSpGEAM_destroyDescr`].
pub unsafe fn hipsparseSpGEAM_destroyDescr(descr: hipsparseSpGEAMDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpGEAM_destroyDescr(descr) }.result()
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
/// Thin wrapper over [`sys::hipsparseSpGEAM_nnz`].
pub unsafe fn hipsparseSpGEAM_nnz(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matB: hipsparseConstSpMatDescr_t,
    matC: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpGEAMAlg_t,
    spgeamDescr: hipsparseSpGEAMDescr_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEAM_nnz(
            handle,
            opA,
            opB,
            alpha,
            matA,
            beta,
            matB,
            matC,
            computeType,
            alg,
            spgeamDescr,
            externalBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpGEMM_compute`].
pub unsafe fn hipsparseSpGEMM_compute(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstSpMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matC: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpGEMMAlg_t,
    spgemmDescr: hipsparseSpGEMMDescr_t,
    bufferSize2: *mut usize,
    externalBuffer2: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEMM_compute(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            beta,
            matC,
            computeType,
            alg,
            spgemmDescr,
            bufferSize2,
            externalBuffer2,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpGEMM_copy`].
pub unsafe fn hipsparseSpGEMM_copy(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstSpMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matC: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpGEMMAlg_t,
    spgemmDescr: hipsparseSpGEMMDescr_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEMM_copy(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            beta,
            matC,
            computeType,
            alg,
            spgemmDescr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpGEMM_createDescr`].
pub unsafe fn hipsparseSpGEMM_createDescr(
    descr: *mut hipsparseSpGEMMDescr_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpGEMM_createDescr(descr) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpGEMM_destroyDescr`].
pub unsafe fn hipsparseSpGEMM_destroyDescr(descr: hipsparseSpGEMMDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpGEMM_destroyDescr(descr) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseSpGEMM_estimateMemory`].
pub unsafe fn hipsparseSpGEMM_estimateMemory(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstSpMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matC: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpGEMMAlg_t,
    spgemmDescr: hipsparseSpGEMMDescr_t,
    chunk_fraction: f32,
    bufferSize3: *mut usize,
    externalBuffer3: *mut ::std::os::raw::c_void,
    bufferSize2: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEMM_estimateMemory(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            beta,
            matC,
            computeType,
            alg,
            spgemmDescr,
            chunk_fraction,
            bufferSize3,
            externalBuffer3,
            bufferSize2,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseSpGEMM_getNumProducts`].
pub unsafe fn hipsparseSpGEMM_getNumProducts(
    spgemmDescr: hipsparseSpGEMMDescr_t,
    num_prods: *mut i64,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpGEMM_getNumProducts(spgemmDescr, num_prods) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpGEMM_workEstimation`].
pub unsafe fn hipsparseSpGEMM_workEstimation(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstSpMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matC: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpGEMMAlg_t,
    spgemmDescr: hipsparseSpGEMMDescr_t,
    bufferSize1: *mut usize,
    externalBuffer1: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEMM_workEstimation(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            beta,
            matC,
            computeType,
            alg,
            spgemmDescr,
            bufferSize1,
            externalBuffer1,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpGEMMreuse_compute`].
pub unsafe fn hipsparseSpGEMMreuse_compute(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstSpMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matC: hipsparseSpMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpGEMMAlg_t,
    spgemmDescr: hipsparseSpGEMMDescr_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEMMreuse_compute(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            beta,
            matC,
            computeType,
            alg,
            spgemmDescr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpGEMMreuse_copy`].
pub unsafe fn hipsparseSpGEMMreuse_copy(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstSpMatDescr_t,
    matC: hipsparseSpMatDescr_t,
    alg: hipsparseSpGEMMAlg_t,
    spgemmDescr: hipsparseSpGEMMDescr_t,
    bufferSize5: *mut usize,
    externalBuffer5: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEMMreuse_copy(
            handle,
            opA,
            opB,
            matA,
            matB,
            matC,
            alg,
            spgemmDescr,
            bufferSize5,
            externalBuffer5,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpGEMMreuse_nnz`].
pub unsafe fn hipsparseSpGEMMreuse_nnz(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstSpMatDescr_t,
    matC: hipsparseSpMatDescr_t,
    alg: hipsparseSpGEMMAlg_t,
    spgemmDescr: hipsparseSpGEMMDescr_t,
    bufferSize2: *mut usize,
    externalBuffer2: *mut ::std::os::raw::c_void,
    bufferSize3: *mut usize,
    externalBuffer3: *mut ::std::os::raw::c_void,
    bufferSize4: *mut usize,
    externalBuffer4: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEMMreuse_nnz(
            handle,
            opA,
            opB,
            matA,
            matB,
            matC,
            alg,
            spgemmDescr,
            bufferSize2,
            externalBuffer2,
            bufferSize3,
            externalBuffer3,
            bufferSize4,
            externalBuffer4,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpGEMMreuse_workEstimation`].
pub unsafe fn hipsparseSpGEMMreuse_workEstimation(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstSpMatDescr_t,
    matC: hipsparseSpMatDescr_t,
    alg: hipsparseSpGEMMAlg_t,
    spgemmDescr: hipsparseSpGEMMDescr_t,
    bufferSize1: *mut usize,
    externalBuffer1: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpGEMMreuse_workEstimation(
            handle,
            opA,
            opB,
            matA,
            matB,
            matC,
            alg,
            spgemmDescr,
            bufferSize1,
            externalBuffer1,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpMM`].
pub unsafe fn hipsparseSpMM(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matC: hipsparseDnMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpMMAlg_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpMM(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            beta,
            matC,
            computeType,
            alg,
            externalBuffer,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseSpMMOp`].
pub unsafe fn hipsparseSpMMOp(
    plan: hipsparseSpMMOpPlan_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMMOp(plan, externalBuffer) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseSpMMOp_createPlan`].
pub unsafe fn hipsparseSpMMOp_createPlan(
    handle: hipsparseHandle_t,
    plan: *mut hipsparseSpMMOpPlan_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstDnMatDescr_t,
    matC: hipsparseDnMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpMMOpAlg_t,
    addOperationNvvmBuffer: *const ::std::os::raw::c_void,
    addOperationBufferSize: usize,
    mulOperationNvvmBuffer: *const ::std::os::raw::c_void,
    mulOperationBufferSize: usize,
    epilogueNvvmBuffer: *const ::std::os::raw::c_void,
    epilogueBufferSize: usize,
    SpMMWorkspaceSize: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpMMOp_createPlan(
            handle,
            plan,
            opA,
            opB,
            matA,
            matB,
            matC,
            computeType,
            alg,
            addOperationNvvmBuffer,
            addOperationBufferSize,
            mulOperationNvvmBuffer,
            mulOperationBufferSize,
            epilogueNvvmBuffer,
            epilogueBufferSize,
            SpMMWorkspaceSize,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseSpMMOp_destroyPlan`].
pub unsafe fn hipsparseSpMMOp_destroyPlan(plan: hipsparseSpMMOpPlan_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMMOp_destroyPlan(plan) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpMM_bufferSize`].
pub unsafe fn hipsparseSpMM_bufferSize(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matC: hipsparseDnMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpMMAlg_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpMM_bufferSize(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            beta,
            matC,
            computeType,
            alg,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpMM_preprocess`].
pub unsafe fn hipsparseSpMM_preprocess(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstDnMatDescr_t,
    beta: *const ::std::os::raw::c_void,
    matC: hipsparseDnMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpMMAlg_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpMM_preprocess(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            beta,
            matC,
            computeType,
            alg,
            externalBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpMV`].
pub unsafe fn hipsparseSpMV(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    vecX: hipsparseConstDnVecDescr_t,
    beta: *const ::std::os::raw::c_void,
    vecY: hipsparseDnVecDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpMVAlg_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpMV(
            handle,
            opA,
            alpha,
            matA,
            vecX,
            beta,
            vecY,
            computeType,
            alg,
            externalBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpMV_bufferSize`].
pub unsafe fn hipsparseSpMV_bufferSize(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    vecX: hipsparseConstDnVecDescr_t,
    beta: *const ::std::os::raw::c_void,
    vecY: hipsparseDnVecDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpMVAlg_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpMV_bufferSize(
            handle,
            opA,
            alpha,
            matA,
            vecX,
            beta,
            vecY,
            computeType,
            alg,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpMV_preprocess`].
pub unsafe fn hipsparseSpMV_preprocess(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    vecX: hipsparseConstDnVecDescr_t,
    beta: *const ::std::os::raw::c_void,
    vecY: hipsparseDnVecDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpMVAlg_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpMV_preprocess(
            handle,
            opA,
            alpha,
            matA,
            vecX,
            beta,
            vecY,
            computeType,
            alg,
            externalBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpMatGetAttribute`].
pub unsafe fn hipsparseSpMatGetAttribute(
    spMatDescr: hipsparseConstSpMatDescr_t,
    attribute: hipsparseSpMatAttribute_t,
    data: *mut ::std::os::raw::c_void,
    dataSize: usize,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMatGetAttribute(spMatDescr, attribute, data, dataSize) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpMatGetFormat`].
pub unsafe fn hipsparseSpMatGetFormat(
    spMatDescr: hipsparseConstSpMatDescr_t,
    format: *mut hipsparseFormat_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMatGetFormat(spMatDescr, format) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpMatGetIndexBase`].
pub unsafe fn hipsparseSpMatGetIndexBase(
    spMatDescr: hipsparseConstSpMatDescr_t,
    idxBase: *mut hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMatGetIndexBase(spMatDescr, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpMatGetSize`].
pub unsafe fn hipsparseSpMatGetSize(
    spMatDescr: hipsparseConstSpMatDescr_t,
    rows: *mut i64,
    cols: *mut i64,
    nnz: *mut i64,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMatGetSize(spMatDescr, rows, cols, nnz) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpMatGetStridedBatch`].
pub unsafe fn hipsparseSpMatGetStridedBatch(
    spMatDescr: hipsparseConstSpMatDescr_t,
    batchCount: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMatGetStridedBatch(spMatDescr, batchCount) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpMatGetValues`].
pub unsafe fn hipsparseSpMatGetValues(
    spMatDescr: hipsparseSpMatDescr_t,
    values: *mut *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMatGetValues(spMatDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpMatSetAttribute`].
pub unsafe fn hipsparseSpMatSetAttribute(
    spMatDescr: hipsparseSpMatDescr_t,
    attribute: hipsparseSpMatAttribute_t,
    data: *const ::std::os::raw::c_void,
    dataSize: usize,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMatSetAttribute(spMatDescr, attribute, data, dataSize) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpMatSetStridedBatch`].
pub unsafe fn hipsparseSpMatSetStridedBatch(
    spMatDescr: hipsparseSpMatDescr_t,
    batchCount: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMatSetStridedBatch(spMatDescr, batchCount) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpMatSetValues`].
pub unsafe fn hipsparseSpMatSetValues(
    spMatDescr: hipsparseSpMatDescr_t,
    values: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpMatSetValues(spMatDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpSM_analysis`].
pub unsafe fn hipsparseSpSM_analysis(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstDnMatDescr_t,
    matC: hipsparseDnMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpSMAlg_t,
    spsmDescr: hipsparseSpSMDescr_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpSM_analysis(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            matC,
            computeType,
            alg,
            spsmDescr,
            externalBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpSM_bufferSize`].
pub unsafe fn hipsparseSpSM_bufferSize(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstDnMatDescr_t,
    matC: hipsparseDnMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpSMAlg_t,
    spsmDescr: hipsparseSpSMDescr_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpSM_bufferSize(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            matC,
            computeType,
            alg,
            spsmDescr,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpSM_createDescr`].
pub unsafe fn hipsparseSpSM_createDescr(descr: *mut hipsparseSpSMDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpSM_createDescr(descr) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpSM_destroyDescr`].
pub unsafe fn hipsparseSpSM_destroyDescr(descr: hipsparseSpSMDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpSM_destroyDescr(descr) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpSM_solve`].
pub unsafe fn hipsparseSpSM_solve(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstDnMatDescr_t,
    matC: hipsparseDnMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpSMAlg_t,
    spsmDescr: hipsparseSpSMDescr_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpSM_solve(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            matC,
            computeType,
            alg,
            spsmDescr,
            externalBuffer,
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
/// Thin wrapper over [`sys::hipsparseSpSM_solve_ex`].
pub unsafe fn hipsparseSpSM_solve_ex(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseConstDnMatDescr_t,
    matC: hipsparseDnMatDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpSMAlg_t,
    spsmDescr: hipsparseSpSMDescr_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpSM_solve_ex(
            handle,
            opA,
            opB,
            alpha,
            matA,
            matB,
            matC,
            computeType,
            alg,
            spsmDescr,
        )
    }
    .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseSpSM_updateMatrix`].
pub unsafe fn hipsparseSpSM_updateMatrix(
    handle: hipsparseHandle_t,
    spsmDescr: hipsparseSpSMDescr_t,
    newValues: *mut ::std::os::raw::c_void,
    updatePart: hipsparseSpSMUpdate_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpSM_updateMatrix(handle, spsmDescr, newValues, updatePart) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpSV_analysis`].
pub unsafe fn hipsparseSpSV_analysis(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    x: hipsparseConstDnVecDescr_t,
    y: hipsparseDnVecDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpSVAlg_t,
    spsvDescr: hipsparseSpSVDescr_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpSV_analysis(
            handle,
            opA,
            alpha,
            matA,
            x,
            y,
            computeType,
            alg,
            spsvDescr,
            externalBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpSV_bufferSize`].
pub unsafe fn hipsparseSpSV_bufferSize(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    x: hipsparseConstDnVecDescr_t,
    y: hipsparseDnVecDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpSVAlg_t,
    spsvDescr: hipsparseSpSVDescr_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpSV_bufferSize(
            handle,
            opA,
            alpha,
            matA,
            x,
            y,
            computeType,
            alg,
            spsvDescr,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpSV_createDescr`].
pub unsafe fn hipsparseSpSV_createDescr(descr: *mut hipsparseSpSVDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpSV_createDescr(descr) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpSV_destroyDescr`].
pub unsafe fn hipsparseSpSV_destroyDescr(descr: hipsparseSpSVDescr_t) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpSV_destroyDescr(descr) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpSV_solve`].
pub unsafe fn hipsparseSpSV_solve(
    handle: hipsparseHandle_t,
    opA: hipsparseOperation_t,
    alpha: *const ::std::os::raw::c_void,
    matA: hipsparseConstSpMatDescr_t,
    x: hipsparseConstDnVecDescr_t,
    y: hipsparseDnVecDescr_t,
    computeType: hipDataType,
    alg: hipsparseSpSVAlg_t,
    spsvDescr: hipsparseSpSVDescr_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpSV_solve(handle, opA, alpha, matA, x, y, computeType, alg, spsvDescr) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::hipsparseSpSV_updateMatrix`].
pub unsafe fn hipsparseSpSV_updateMatrix(
    handle: hipsparseHandle_t,
    spsvDescr: hipsparseSpSVDescr_t,
    newValues: *mut ::std::os::raw::c_void,
    updatePart: hipsparseSpSVUpdate_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpSV_updateMatrix(handle, spsvDescr, newValues, updatePart) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpVV`].
pub unsafe fn hipsparseSpVV(
    handle: hipsparseHandle_t,
    opX: hipsparseOperation_t,
    vecX: hipsparseConstSpVecDescr_t,
    vecY: hipsparseConstDnVecDescr_t,
    result: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpVV(handle, opX, vecX, vecY, result, computeType, externalBuffer) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseSpVV_bufferSize`].
pub unsafe fn hipsparseSpVV_bufferSize(
    handle: hipsparseHandle_t,
    opX: hipsparseOperation_t,
    vecX: hipsparseConstSpVecDescr_t,
    vecY: hipsparseConstDnVecDescr_t,
    result: *mut ::std::os::raw::c_void,
    computeType: hipDataType,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpVV_bufferSize(
            handle,
            opX,
            vecX,
            vecY,
            result,
            computeType,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpVecGet`].
pub unsafe fn hipsparseSpVecGet(
    spVecDescr: hipsparseSpVecDescr_t,
    size: *mut i64,
    nnz: *mut i64,
    indices: *mut *mut ::std::os::raw::c_void,
    values: *mut *mut ::std::os::raw::c_void,
    idxType: *mut hipsparseIndexType_t,
    idxBase: *mut hipsparseIndexBase_t,
    valueType: *mut hipDataType,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpVecGet(
            spVecDescr, size, nnz, indices, values, idxType, idxBase, valueType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpVecGetIndexBase`].
pub unsafe fn hipsparseSpVecGetIndexBase(
    spVecDescr: hipsparseConstSpVecDescr_t,
    idxBase: *mut hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpVecGetIndexBase(spVecDescr, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpVecGetValues`].
pub unsafe fn hipsparseSpVecGetValues(
    spVecDescr: hipsparseSpVecDescr_t,
    values: *mut *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpVecGetValues(spVecDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseSpVecSetValues`].
pub unsafe fn hipsparseSpVecSetValues(
    spVecDescr: hipsparseSpVecDescr_t,
    values: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSpVecSetValues(spVecDescr, values) }.result()
}
/// Thin wrapper over [`sys::hipsparseSparseToDense`].
pub unsafe fn hipsparseSparseToDense(
    handle: hipsparseHandle_t,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseDnMatDescr_t,
    alg: hipsparseSparseToDenseAlg_t,
    externalBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSparseToDense(handle, matA, matB, alg, externalBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseSparseToDense_bufferSize`].
pub unsafe fn hipsparseSparseToDense_bufferSize(
    handle: hipsparseHandle_t,
    matA: hipsparseConstSpMatDescr_t,
    matB: hipsparseDnMatDescr_t,
    alg: hipsparseSparseToDenseAlg_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSparseToDense_bufferSize(handle, matA, matB, alg, pBufferSizeInBytes) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneCsr2csr`].
pub unsafe fn hipsparseSpruneCsr2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    threshold: *const f32,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f32,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneCsr2csr(
            handle, m, n, nnzA, descrA, csrValA, csrRowPtrA, csrColIndA, threshold, descrC,
            csrValC, csrRowPtrC, csrColIndC, buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneCsr2csrByPercentage`].
pub unsafe fn hipsparseSpruneCsr2csrByPercentage(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    percentage: f32,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut f32,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
    info: pruneInfo_t,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneCsr2csrByPercentage(
            handle, m, n, nnzA, descrA, csrValA, csrRowPtrA, csrColIndA, percentage, descrC,
            csrValC, csrRowPtrC, csrColIndC, info, buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneCsr2csrByPercentage_bufferSize`].
pub unsafe fn hipsparseSpruneCsr2csrByPercentage_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    percentage: f32,
    descrC: hipsparseMatDescr_t,
    csrValC: *const f32,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *const ::std::os::raw::c_int,
    info: pruneInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneCsr2csrByPercentage_bufferSize(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            percentage,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneCsr2csrByPercentage_bufferSizeExt`].
pub unsafe fn hipsparseSpruneCsr2csrByPercentage_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    percentage: f32,
    descrC: hipsparseMatDescr_t,
    csrValC: *const f32,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *const ::std::os::raw::c_int,
    info: pruneInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneCsr2csrByPercentage_bufferSizeExt(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            percentage,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneCsr2csrNnz`].
pub unsafe fn hipsparseSpruneCsr2csrNnz(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    threshold: *const f32,
    descrC: hipsparseMatDescr_t,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneCsr2csrNnz(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            threshold,
            descrC,
            csrRowPtrC,
            nnzTotalDevHostPtr,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneCsr2csrNnzByPercentage`].
pub unsafe fn hipsparseSpruneCsr2csrNnzByPercentage(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    percentage: f32,
    descrC: hipsparseMatDescr_t,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    info: pruneInfo_t,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneCsr2csrNnzByPercentage(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            percentage,
            descrC,
            csrRowPtrC,
            nnzTotalDevHostPtr,
            info,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneCsr2csr_bufferSize`].
pub unsafe fn hipsparseSpruneCsr2csr_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    threshold: *const f32,
    descrC: hipsparseMatDescr_t,
    csrValC: *const f32,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneCsr2csr_bufferSize(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            threshold,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneCsr2csr_bufferSizeExt`].
pub unsafe fn hipsparseSpruneCsr2csr_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const f32,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    threshold: *const f32,
    descrC: hipsparseMatDescr_t,
    csrValC: *const f32,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneCsr2csr_bufferSizeExt(
            handle,
            m,
            n,
            nnzA,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            threshold,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneDense2csr`].
pub unsafe fn hipsparseSpruneDense2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    threshold: *const f32,
    descr: hipsparseMatDescr_t,
    csrVal: *mut f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneDense2csr(
            handle, m, n, A, lda, threshold, descr, csrVal, csrRowPtr, csrColInd, buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneDense2csrByPercentage`].
pub unsafe fn hipsparseSpruneDense2csrByPercentage(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    percentage: f32,
    descr: hipsparseMatDescr_t,
    csrVal: *mut f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: pruneInfo_t,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneDense2csrByPercentage(
            handle, m, n, A, lda, percentage, descr, csrVal, csrRowPtr, csrColInd, info, buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneDense2csrByPercentage_bufferSize`].
pub unsafe fn hipsparseSpruneDense2csrByPercentage_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    percentage: f32,
    descr: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    info: pruneInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneDense2csrByPercentage_bufferSize(
            handle,
            m,
            n,
            A,
            lda,
            percentage,
            descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneDense2csrByPercentage_bufferSizeExt`].
pub unsafe fn hipsparseSpruneDense2csrByPercentage_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    percentage: f32,
    descr: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    info: pruneInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneDense2csrByPercentage_bufferSizeExt(
            handle,
            m,
            n,
            A,
            lda,
            percentage,
            descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneDense2csrNnz`].
pub unsafe fn hipsparseSpruneDense2csrNnz(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    threshold: *const f32,
    descr: hipsparseMatDescr_t,
    csrRowPtr: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneDense2csrNnz(
            handle,
            m,
            n,
            A,
            lda,
            threshold,
            descr,
            csrRowPtr,
            nnzTotalDevHostPtr,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneDense2csrNnzByPercentage`].
pub unsafe fn hipsparseSpruneDense2csrNnzByPercentage(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    percentage: f32,
    descr: hipsparseMatDescr_t,
    csrRowPtr: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    info: pruneInfo_t,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneDense2csrNnzByPercentage(
            handle,
            m,
            n,
            A,
            lda,
            percentage,
            descr,
            csrRowPtr,
            nnzTotalDevHostPtr,
            info,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneDense2csr_bufferSize`].
pub unsafe fn hipsparseSpruneDense2csr_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    threshold: *const f32,
    descr: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneDense2csr_bufferSize(
            handle,
            m,
            n,
            A,
            lda,
            threshold,
            descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSpruneDense2csr_bufferSizeExt`].
pub unsafe fn hipsparseSpruneDense2csr_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    A: *const f32,
    lda: ::std::os::raw::c_int,
    threshold: *const f32,
    descr: hipsparseMatDescr_t,
    csrVal: *const f32,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseSpruneDense2csr_bufferSizeExt(
            handle,
            m,
            n,
            A,
            lda,
            threshold,
            descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseSroti`].
pub unsafe fn hipsparseSroti(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *mut f32,
    xInd: *const ::std::os::raw::c_int,
    y: *mut f32,
    c: *const f32,
    s: *const f32,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSroti(handle, nnz, xVal, xInd, y, c, s, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseSsctr`].
pub unsafe fn hipsparseSsctr(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const f32,
    xInd: *const ::std::os::raw::c_int,
    y: *mut f32,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseSsctr(handle, nnz, xVal, xInd, y, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseXbsric02_zeroPivot`].
pub unsafe fn hipsparseXbsric02_zeroPivot(
    handle: hipsparseHandle_t,
    info: bsric02Info_t,
    position: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXbsric02_zeroPivot(handle, info, position) }.result()
}
/// Thin wrapper over [`sys::hipsparseXbsrilu02_zeroPivot`].
pub unsafe fn hipsparseXbsrilu02_zeroPivot(
    handle: hipsparseHandle_t,
    info: bsrilu02Info_t,
    position: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXbsrilu02_zeroPivot(handle, info, position) }.result()
}
/// Thin wrapper over [`sys::hipsparseXbsrsm2_zeroPivot`].
pub unsafe fn hipsparseXbsrsm2_zeroPivot(
    handle: hipsparseHandle_t,
    info: bsrsm2Info_t,
    position: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXbsrsm2_zeroPivot(handle, info, position) }.result()
}
/// Thin wrapper over [`sys::hipsparseXbsrsv2_zeroPivot`].
pub unsafe fn hipsparseXbsrsv2_zeroPivot(
    handle: hipsparseHandle_t,
    info: bsrsv2Info_t,
    position: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXbsrsv2_zeroPivot(handle, info, position) }.result()
}
/// Thin wrapper over [`sys::hipsparseXcoo2csr`].
pub unsafe fn hipsparseXcoo2csr(
    handle: hipsparseHandle_t,
    cooRowInd: *const ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    csrRowPtr: *mut ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcoo2csr(handle, cooRowInd, nnz, m, csrRowPtr, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseXcoosortByColumn`].
pub unsafe fn hipsparseXcoosortByColumn(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    cooRows: *mut ::std::os::raw::c_int,
    cooCols: *mut ::std::os::raw::c_int,
    P: *mut ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcoosortByColumn(handle, m, n, nnz, cooRows, cooCols, P, pBuffer) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseXcoosortByRow`].
pub unsafe fn hipsparseXcoosortByRow(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    cooRows: *mut ::std::os::raw::c_int,
    cooCols: *mut ::std::os::raw::c_int,
    P: *mut ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcoosortByRow(handle, m, n, nnz, cooRows, cooCols, P, pBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseXcoosort_bufferSizeExt`].
pub unsafe fn hipsparseXcoosort_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    cooRows: *const ::std::os::raw::c_int,
    cooCols: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXcoosort_bufferSizeExt(
            handle,
            m,
            n,
            nnz,
            cooRows,
            cooCols,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseXcscsort`].
pub unsafe fn hipsparseXcscsort(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    cscColPtr: *const ::std::os::raw::c_int,
    cscRowInd: *mut ::std::os::raw::c_int,
    P: *mut ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcscsort(handle, m, n, nnz, descrA, cscColPtr, cscRowInd, P, pBuffer) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseXcscsort_bufferSizeExt`].
pub unsafe fn hipsparseXcscsort_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    cscColPtr: *const ::std::os::raw::c_int,
    cscRowInd: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXcscsort_bufferSizeExt(
            handle,
            m,
            n,
            nnz,
            cscColPtr,
            cscRowInd,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseXcsr2bsrNnz`].
pub unsafe fn hipsparseXcsr2bsrNnz(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    bsrNnzb: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXcsr2bsrNnz(
            handle, dirA, m, n, descrA, csrRowPtrA, csrColIndA, blockDim, descrC, bsrRowPtrC,
            bsrNnzb,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseXcsr2coo`].
pub unsafe fn hipsparseXcsr2coo(
    handle: hipsparseHandle_t,
    csrRowPtr: *const ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    cooRowInd: *mut ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcsr2coo(handle, csrRowPtr, nnz, m, cooRowInd, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseXcsr2gebsrNnz`].
pub unsafe fn hipsparseXcsr2gebsrNnz(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    csr_descr: hipsparseMatDescr_t,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    bsr_descr: hipsparseMatDescr_t,
    bsrRowPtr: *mut ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    bsrNnzDevhost: *mut ::std::os::raw::c_int,
    pbuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXcsr2gebsrNnz(
            handle,
            dir,
            m,
            n,
            csr_descr,
            csrRowPtr,
            csrColInd,
            bsr_descr,
            bsrRowPtr,
            rowBlockDim,
            colBlockDim,
            bsrNnzDevhost,
            pbuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseXcsrgeam2Nnz`].
pub unsafe fn hipsparseXcsrgeam2Nnz(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrSortedRowPtrB: *const ::std::os::raw::c_int,
    csrSortedColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrSortedRowPtrC: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    workspace: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXcsrgeam2Nnz(
            handle,
            m,
            n,
            descrA,
            nnzA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            descrB,
            nnzB,
            csrSortedRowPtrB,
            csrSortedColIndB,
            descrC,
            csrSortedRowPtrC,
            nnzTotalDevHostPtr,
            workspace,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseXcsrgeamNnz`].
pub unsafe fn hipsparseXcsrgeamNnz(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXcsrgeamNnz(
            handle,
            m,
            n,
            descrA,
            nnzA,
            csrRowPtrA,
            csrColIndA,
            descrB,
            nnzB,
            csrRowPtrB,
            csrColIndB,
            descrC,
            csrRowPtrC,
            nnzTotalDevHostPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseXcsrgemm2Nnz`].
pub unsafe fn hipsparseXcsrgemm2Nnz(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrD: hipsparseMatDescr_t,
    nnzD: ::std::os::raw::c_int,
    csrRowPtrD: *const ::std::os::raw::c_int,
    csrColIndD: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    info: csrgemm2Info_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXcsrgemm2Nnz(
            handle,
            m,
            n,
            k,
            descrA,
            nnzA,
            csrRowPtrA,
            csrColIndA,
            descrB,
            nnzB,
            csrRowPtrB,
            csrColIndB,
            descrD,
            nnzD,
            csrRowPtrD,
            csrColIndD,
            descrC,
            csrRowPtrC,
            nnzTotalDevHostPtr,
            info,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseXcsrgemmNnz`].
pub unsafe fn hipsparseXcsrgemmNnz(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXcsrgemmNnz(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            descrA,
            nnzA,
            csrRowPtrA,
            csrColIndA,
            descrB,
            nnzB,
            csrRowPtrB,
            csrColIndB,
            descrC,
            csrRowPtrC,
            nnzTotalDevHostPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseXcsric02_zeroPivot`].
pub unsafe fn hipsparseXcsric02_zeroPivot(
    handle: hipsparseHandle_t,
    info: csric02Info_t,
    position: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcsric02_zeroPivot(handle, info, position) }.result()
}
/// Thin wrapper over [`sys::hipsparseXcsrilu02_zeroPivot`].
pub unsafe fn hipsparseXcsrilu02_zeroPivot(
    handle: hipsparseHandle_t,
    info: csrilu02Info_t,
    position: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcsrilu02_zeroPivot(handle, info, position) }.result()
}
/// Thin wrapper over [`sys::hipsparseXcsrsm2_zeroPivot`].
pub unsafe fn hipsparseXcsrsm2_zeroPivot(
    handle: hipsparseHandle_t,
    info: csrsm2Info_t,
    position: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcsrsm2_zeroPivot(handle, info, position) }.result()
}
/// Thin wrapper over [`sys::hipsparseXcsrsort`].
pub unsafe fn hipsparseXcsrsort(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    P: *mut ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcsrsort(handle, m, n, nnz, descrA, csrRowPtr, csrColInd, P, pBuffer) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseXcsrsort_bufferSizeExt`].
pub unsafe fn hipsparseXcsrsort_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXcsrsort_bufferSizeExt(
            handle,
            m,
            n,
            nnz,
            csrRowPtr,
            csrColInd,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseXcsrsv2_zeroPivot`].
pub unsafe fn hipsparseXcsrsv2_zeroPivot(
    handle: hipsparseHandle_t,
    info: csrsv2Info_t,
    position: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseXcsrsv2_zeroPivot(handle, info, position) }.result()
}
/// Thin wrapper over [`sys::hipsparseXgebsr2gebsrNnz`].
pub unsafe fn hipsparseXgebsr2gebsrNnz(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDimA: ::std::os::raw::c_int,
    colBlockDimA: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    rowBlockDimC: ::std::os::raw::c_int,
    colBlockDimC: ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseXgebsr2gebsrNnz(
            handle,
            dirA,
            mb,
            nb,
            nnzb,
            descrA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDimA,
            colBlockDimA,
            descrC,
            bsrRowPtrC,
            rowBlockDimC,
            colBlockDimC,
            nnzTotalDevHostPtr,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZaxpyi`].
pub unsafe fn hipsparseZaxpyi(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    xVal: *const hipDoubleComplex,
    xInd: *const ::std::os::raw::c_int,
    y: *mut hipDoubleComplex,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZaxpyi(handle, nnz, alpha, xVal, xInd, y, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseZbsr2csr`].
pub unsafe fn hipsparseZbsr2csr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipDoubleComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipDoubleComplex,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsr2csr(
            handle, dirA, mb, nb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, descrC,
            csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsric02`].
pub unsafe fn hipsparseZbsric02(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *mut hipDoubleComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsric02(
            handle, dirA, mb, nnzb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, info,
            policy, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsric02_analysis`].
pub unsafe fn hipsparseZbsric02_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipDoubleComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsric02_analysis(
            handle, dirA, mb, nnzb, descrA, bsrValA, bsrRowPtrA, bsrColIndA, blockDim, info,
            policy, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsric02_bufferSize`].
pub unsafe fn hipsparseZbsric02_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *mut hipDoubleComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsric02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsric02_bufferSize(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrilu02`].
pub unsafe fn hipsparseZbsrilu02(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA_valM: *mut hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrilu02(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA_valM,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrilu02_analysis`].
pub unsafe fn hipsparseZbsrilu02_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrilu02_analysis(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrilu02_bufferSize`].
pub unsafe fn hipsparseZbsrilu02_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrilu02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrilu02_bufferSize(
            handle,
            dirA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrilu02_numericBoost`].
pub unsafe fn hipsparseZbsrilu02_numericBoost(
    handle: hipsparseHandle_t,
    info: bsrilu02Info_t,
    enable_boost: ::std::os::raw::c_int,
    tol: *mut f64,
    boost_val: *mut hipDoubleComplex,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZbsrilu02_numericBoost(handle, info, enable_boost, tol, boost_val) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrmm`].
pub unsafe fn hipsparseZbsrmm(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    kb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipDoubleComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrmm(
            handle, dirA, transA, transB, mb, n, kb, nnzb, alpha, descrA, bsrValA, bsrRowPtrA,
            bsrColIndA, blockDim, B, ldb, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrmv`].
pub unsafe fn hipsparseZbsrmv(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    x: *const hipDoubleComplex,
    beta: *const hipDoubleComplex,
    y: *mut hipDoubleComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrmv(
            handle,
            dirA,
            transA,
            mb,
            nb,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            x,
            beta,
            y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrsm2_analysis`].
pub unsafe fn hipsparseZbsrsm2_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrsm2_analysis(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrsm2_bufferSize`].
pub unsafe fn hipsparseZbsrsm2_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrsm2_bufferSize(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrsm2_solve`].
pub unsafe fn hipsparseZbsrsm2_solve(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    transX: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsm2Info_t,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    X: *mut hipDoubleComplex,
    ldx: ::std::os::raw::c_int,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrsm2_solve(
            handle,
            dirA,
            transA,
            transX,
            mb,
            nrhs,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            B,
            ldb,
            X,
            ldx,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrsv2_analysis`].
pub unsafe fn hipsparseZbsrsv2_analysis(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrsv2_analysis(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrsv2_bufferSize`].
pub unsafe fn hipsparseZbsrsv2_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrsv2_bufferSize(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrsv2_bufferSizeExt`].
pub unsafe fn hipsparseZbsrsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *mut hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrsv2_bufferSizeExt(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrsv2_solve`].
pub unsafe fn hipsparseZbsrsv2_solve(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    transA: hipsparseOperation_t,
    mb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    bsrSortedValA: *const hipDoubleComplex,
    bsrSortedRowPtrA: *const ::std::os::raw::c_int,
    bsrSortedColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    info: bsrsv2Info_t,
    f: *const hipDoubleComplex,
    x: *mut hipDoubleComplex,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrsv2_solve(
            handle,
            dirA,
            transA,
            mb,
            nnzb,
            alpha,
            descrA,
            bsrSortedValA,
            bsrSortedRowPtrA,
            bsrSortedColIndA,
            blockDim,
            info,
            f,
            x,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZbsrxmv`].
pub unsafe fn hipsparseZbsrxmv(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    trans: hipsparseOperation_t,
    sizeOfMask: ::std::os::raw::c_int,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descr: hipsparseMatDescr_t,
    bsrVal: *const hipDoubleComplex,
    bsrMaskPtr: *const ::std::os::raw::c_int,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrEndPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    x: *const hipDoubleComplex,
    beta: *const hipDoubleComplex,
    y: *mut hipDoubleComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZbsrxmv(
            handle, dir, trans, sizeOfMask, mb, nb, nnzb, alpha, descr, bsrVal, bsrMaskPtr,
            bsrRowPtr, bsrEndPtr, bsrColInd, blockDim, x, beta, y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsc2dense`].
pub unsafe fn hipsparseZcsc2dense(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    cscVal: *const hipDoubleComplex,
    cscRowInd: *const ::std::os::raw::c_int,
    cscColPtr: *const ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    ld: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZcsc2dense(handle, m, n, descr, cscVal, cscRowInd, cscColPtr, A, ld) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseZcsr2bsr`].
pub unsafe fn hipsparseZcsr2bsr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const hipDoubleComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    blockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrValC: *mut hipDoubleComplex,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    bsrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsr2bsr(
            handle, dirA, m, n, descrA, csrValA, csrRowPtrA, csrColIndA, blockDim, descrC, bsrValC,
            bsrRowPtrC, bsrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsr2csc`].
pub unsafe fn hipsparseZcsr2csc(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrSortedVal: *const hipDoubleComplex,
    csrSortedRowPtr: *const ::std::os::raw::c_int,
    csrSortedColInd: *const ::std::os::raw::c_int,
    cscSortedVal: *mut hipDoubleComplex,
    cscSortedRowInd: *mut ::std::os::raw::c_int,
    cscSortedColPtr: *mut ::std::os::raw::c_int,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsr2csc(
            handle,
            m,
            n,
            nnz,
            csrSortedVal,
            csrSortedRowPtr,
            csrSortedColInd,
            cscSortedVal,
            cscSortedRowInd,
            cscSortedColPtr,
            copyValues,
            idxBase,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsr2csr_compress`].
pub unsafe fn hipsparseZcsr2csr_compress(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const hipDoubleComplex,
    csrColIndA: *const ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    nnzA: ::std::os::raw::c_int,
    nnzPerRow: *const ::std::os::raw::c_int,
    csrValC: *mut hipDoubleComplex,
    csrColIndC: *mut ::std::os::raw::c_int,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    tol: hipDoubleComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsr2csr_compress(
            handle, m, n, descrA, csrValA, csrColIndA, csrRowPtrA, nnzA, nnzPerRow, csrValC,
            csrColIndC, csrRowPtrC, tol,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsr2csru`].
pub unsafe fn hipsparseZcsr2csru(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *mut hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsr2csru(
            handle, m, n, nnz, descrA, csrVal, csrRowPtr, csrColInd, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsr2dense`].
pub unsafe fn hipsparseZcsr2dense(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    A: *mut hipDoubleComplex,
    ld: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZcsr2dense(handle, m, n, descr, csrVal, csrRowPtr, csrColInd, A, ld) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseZcsr2gebsr`].
pub unsafe fn hipsparseZcsr2gebsr(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    csr_descr: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    bsr_descr: hipsparseMatDescr_t,
    bsrVal: *mut hipDoubleComplex,
    bsrRowPtr: *mut ::std::os::raw::c_int,
    bsrColInd: *mut ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pbuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsr2gebsr(
            handle,
            dir,
            m,
            n,
            csr_descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            bsr_descr,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            pbuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsr2gebsr_bufferSize`].
pub unsafe fn hipsparseZcsr2gebsr_bufferSize(
    handle: hipsparseHandle_t,
    dir: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    csr_descr: hipsparseMatDescr_t,
    csrVal: *const hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsr2gebsr_bufferSize(
            handle,
            dir,
            m,
            n,
            csr_descr,
            csrVal,
            csrRowPtr,
            csrColInd,
            rowBlockDim,
            colBlockDim,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsr2hyb`].
pub unsafe fn hipsparseZcsr2hyb(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    hybA: hipsparseHybMat_t,
    userEllWidth: ::std::os::raw::c_int,
    partitionType: hipsparseHybPartition_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsr2hyb(
            handle,
            m,
            n,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            hybA,
            userEllWidth,
            partitionType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrcolor`].
pub unsafe fn hipsparseZcsrcolor(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const hipDoubleComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    fractionToColor: *const f64,
    ncolors: *mut ::std::os::raw::c_int,
    coloring: *mut ::std::os::raw::c_int,
    reordering: *mut ::std::os::raw::c_int,
    info: hipsparseColorInfo_t,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrcolor(
            handle,
            m,
            nnz,
            descrA,
            csrValA,
            csrRowPtrA,
            csrColIndA,
            fractionToColor,
            ncolors,
            coloring,
            reordering,
            info,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrgeam`].
pub unsafe fn hipsparseZcsrgeam(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const hipDoubleComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const hipDoubleComplex,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipDoubleComplex,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrgeam(
            handle, m, n, alpha, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, beta, descrB, nnzB,
            csrValB, csrRowPtrB, csrColIndB, descrC, csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrgeam2`].
pub unsafe fn hipsparseZcsrgeam2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrSortedValB: *const hipDoubleComplex,
    csrSortedRowPtrB: *const ::std::os::raw::c_int,
    csrSortedColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrSortedValC: *mut hipDoubleComplex,
    csrSortedRowPtrC: *mut ::std::os::raw::c_int,
    csrSortedColIndC: *mut ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrgeam2(
            handle,
            m,
            n,
            alpha,
            descrA,
            nnzA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            beta,
            descrB,
            nnzB,
            csrSortedValB,
            csrSortedRowPtrB,
            csrSortedColIndB,
            descrC,
            csrSortedValC,
            csrSortedRowPtrC,
            csrSortedColIndC,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrgeam2_bufferSizeExt`].
pub unsafe fn hipsparseZcsrgeam2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrSortedValB: *const hipDoubleComplex,
    csrSortedRowPtrB: *const ::std::os::raw::c_int,
    csrSortedColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrSortedValC: *const hipDoubleComplex,
    csrSortedRowPtrC: *const ::std::os::raw::c_int,
    csrSortedColIndC: *const ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrgeam2_bufferSizeExt(
            handle,
            m,
            n,
            alpha,
            descrA,
            nnzA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            beta,
            descrB,
            nnzB,
            csrSortedValB,
            csrSortedRowPtrB,
            csrSortedColIndB,
            descrC,
            csrSortedValC,
            csrSortedRowPtrC,
            csrSortedColIndC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrgemm`].
pub unsafe fn hipsparseZcsrgemm(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const hipDoubleComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const hipDoubleComplex,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipDoubleComplex,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrgemm(
            handle, transA, transB, m, n, k, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, descrB,
            nnzB, csrValB, csrRowPtrB, csrColIndB, descrC, csrValC, csrRowPtrC, csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrgemm2`].
pub unsafe fn hipsparseZcsrgemm2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrValA: *const hipDoubleComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrValB: *const hipDoubleComplex,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    descrD: hipsparseMatDescr_t,
    nnzD: ::std::os::raw::c_int,
    csrValD: *const hipDoubleComplex,
    csrRowPtrD: *const ::std::os::raw::c_int,
    csrColIndD: *const ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipDoubleComplex,
    csrRowPtrC: *const ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
    info: csrgemm2Info_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrgemm2(
            handle, m, n, k, alpha, descrA, nnzA, csrValA, csrRowPtrA, csrColIndA, descrB, nnzB,
            csrValB, csrRowPtrB, csrColIndB, beta, descrD, nnzD, csrValD, csrRowPtrD, csrColIndD,
            descrC, csrValC, csrRowPtrC, csrColIndC, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrgemm2_bufferSizeExt`].
pub unsafe fn hipsparseZcsrgemm2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    nnzA: ::std::os::raw::c_int,
    csrRowPtrA: *const ::std::os::raw::c_int,
    csrColIndA: *const ::std::os::raw::c_int,
    descrB: hipsparseMatDescr_t,
    nnzB: ::std::os::raw::c_int,
    csrRowPtrB: *const ::std::os::raw::c_int,
    csrColIndB: *const ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    descrD: hipsparseMatDescr_t,
    nnzD: ::std::os::raw::c_int,
    csrRowPtrD: *const ::std::os::raw::c_int,
    csrColIndD: *const ::std::os::raw::c_int,
    info: csrgemm2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrgemm2_bufferSizeExt(
            handle,
            m,
            n,
            k,
            alpha,
            descrA,
            nnzA,
            csrRowPtrA,
            csrColIndA,
            descrB,
            nnzB,
            csrRowPtrB,
            csrColIndB,
            beta,
            descrD,
            nnzD,
            csrRowPtrD,
            csrColIndD,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsric02`].
pub unsafe fn hipsparseZcsric02(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA_valM: *mut hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsric02(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA_valM,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsric02_analysis`].
pub unsafe fn hipsparseZcsric02_analysis(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsric02_analysis(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsric02_bufferSize`].
pub unsafe fn hipsparseZcsric02_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsric02_bufferSize(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsric02_bufferSizeExt`].
pub unsafe fn hipsparseZcsric02_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csric02Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsric02_bufferSizeExt(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrilu02`].
pub unsafe fn hipsparseZcsrilu02(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA_valM: *mut hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrilu02(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA_valM,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrilu02_analysis`].
pub unsafe fn hipsparseZcsrilu02_analysis(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrilu02_analysis(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrilu02_bufferSize`].
pub unsafe fn hipsparseZcsrilu02_bufferSize(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrilu02_bufferSize(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrilu02_bufferSizeExt`].
pub unsafe fn hipsparseZcsrilu02_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrilu02Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrilu02_bufferSizeExt(
            handle,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrilu02_numericBoost`].
pub unsafe fn hipsparseZcsrilu02_numericBoost(
    handle: hipsparseHandle_t,
    info: csrilu02Info_t,
    enable_boost: ::std::os::raw::c_int,
    tol: *mut f64,
    boost_val: *mut hipDoubleComplex,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZcsrilu02_numericBoost(handle, info, enable_boost, tol, boost_val) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrmm`].
pub unsafe fn hipsparseZcsrmm(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrmm(
            handle,
            transA,
            m,
            n,
            k,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            beta,
            C,
            ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrmm2`].
pub unsafe fn hipsparseZcsrmm2(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrmm2(
            handle,
            transA,
            transB,
            m,
            n,
            k,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            beta,
            C,
            ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrmv`].
pub unsafe fn hipsparseZcsrmv(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    x: *const hipDoubleComplex,
    beta: *const hipDoubleComplex,
    y: *mut hipDoubleComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrmv(
            handle,
            transA,
            m,
            n,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            x,
            beta,
            y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrsm2_analysis`].
pub unsafe fn hipsparseZcsrsm2_analysis(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrsm2_analysis(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrsm2_bufferSizeExt`].
pub unsafe fn hipsparseZcsrsm2_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrsm2_bufferSizeExt(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrsm2_solve`].
pub unsafe fn hipsparseZcsrsm2_solve(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    transA: hipsparseOperation_t,
    transB: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nrhs: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    info: csrsm2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrsm2_solve(
            handle,
            algo,
            transA,
            transB,
            m,
            nrhs,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            B,
            ldb,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrsv2_analysis`].
pub unsafe fn hipsparseZcsrsv2_analysis(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrsv2_analysis(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrsv2_bufferSize`].
pub unsafe fn hipsparseZcsrsv2_bufferSize(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrsv2_bufferSize(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrsv2_bufferSizeExt`].
pub unsafe fn hipsparseZcsrsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *mut hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrsv2_bufferSizeExt(
            handle,
            transA,
            m,
            nnz,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsrsv2_solve`].
pub unsafe fn hipsparseZcsrsv2_solve(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    csrSortedValA: *const hipDoubleComplex,
    csrSortedRowPtrA: *const ::std::os::raw::c_int,
    csrSortedColIndA: *const ::std::os::raw::c_int,
    info: csrsv2Info_t,
    f: *const hipDoubleComplex,
    x: *mut hipDoubleComplex,
    policy: hipsparseSolvePolicy_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsrsv2_solve(
            handle,
            transA,
            m,
            nnz,
            alpha,
            descrA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
            info,
            f,
            x,
            policy,
            pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsru2csr`].
pub unsafe fn hipsparseZcsru2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrVal: *mut hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsru2csr(
            handle, m, n, nnz, descrA, csrVal, csrRowPtr, csrColInd, info, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZcsru2csr_bufferSizeExt`].
pub unsafe fn hipsparseZcsru2csr_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    csrVal: *mut hipDoubleComplex,
    csrRowPtr: *const ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
    info: csru2csrInfo_t,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZcsru2csr_bufferSizeExt(
            handle,
            m,
            n,
            nnz,
            csrVal,
            csrRowPtr,
            csrColInd,
            info,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZdense2csc`].
pub unsafe fn hipsparseZdense2csc(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    A: *const hipDoubleComplex,
    ld: ::std::os::raw::c_int,
    nnzPerColumn: *const ::std::os::raw::c_int,
    cscVal: *mut hipDoubleComplex,
    cscRowInd: *mut ::std::os::raw::c_int,
    cscColPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZdense2csc(
            handle,
            m,
            n,
            descr,
            A,
            ld,
            nnzPerColumn,
            cscVal,
            cscRowInd,
            cscColPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZdense2csr`].
pub unsafe fn hipsparseZdense2csr(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descr: hipsparseMatDescr_t,
    A: *const hipDoubleComplex,
    ld: ::std::os::raw::c_int,
    nnzPerRow: *const ::std::os::raw::c_int,
    csrVal: *mut hipDoubleComplex,
    csrRowPtr: *mut ::std::os::raw::c_int,
    csrColInd: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZdense2csr(
            handle, m, n, descr, A, ld, nnzPerRow, csrVal, csrRowPtr, csrColInd,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZdotci`].
pub unsafe fn hipsparseZdotci(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const hipDoubleComplex,
    xInd: *const ::std::os::raw::c_int,
    y: *const hipDoubleComplex,
    result: *mut hipDoubleComplex,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZdotci(handle, nnz, xVal, xInd, y, result, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseZdoti`].
pub unsafe fn hipsparseZdoti(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const hipDoubleComplex,
    xInd: *const ::std::os::raw::c_int,
    y: *const hipDoubleComplex,
    result: *mut hipDoubleComplex,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZdoti(handle, nnz, xVal, xInd, y, result, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseZgebsr2csr`].
pub unsafe fn hipsparseZgebsr2csr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipDoubleComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    csrValC: *mut hipDoubleComplex,
    csrRowPtrC: *mut ::std::os::raw::c_int,
    csrColIndC: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgebsr2csr(
            handle,
            dirA,
            mb,
            nb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDim,
            colBlockDim,
            descrC,
            csrValC,
            csrRowPtrC,
            csrColIndC,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgebsr2gebsc`].
pub unsafe fn hipsparseZgebsr2gebsc(
    handle: hipsparseHandle_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    bsrVal: *const hipDoubleComplex,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    bscVal: *mut hipDoubleComplex,
    bscRowInd: *mut ::std::os::raw::c_int,
    bscColPtr: *mut ::std::os::raw::c_int,
    copyValues: hipsparseAction_t,
    idxBase: hipsparseIndexBase_t,
    temp_buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgebsr2gebsc(
            handle,
            mb,
            nb,
            nnzb,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            bscVal,
            bscRowInd,
            bscColPtr,
            copyValues,
            idxBase,
            temp_buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgebsr2gebsc_bufferSize`].
pub unsafe fn hipsparseZgebsr2gebsc_bufferSize(
    handle: hipsparseHandle_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    bsrVal: *const hipDoubleComplex,
    bsrRowPtr: *const ::std::os::raw::c_int,
    bsrColInd: *const ::std::os::raw::c_int,
    rowBlockDim: ::std::os::raw::c_int,
    colBlockDim: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgebsr2gebsc_bufferSize(
            handle,
            mb,
            nb,
            nnzb,
            bsrVal,
            bsrRowPtr,
            bsrColInd,
            rowBlockDim,
            colBlockDim,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgebsr2gebsr`].
pub unsafe fn hipsparseZgebsr2gebsr(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipDoubleComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDimA: ::std::os::raw::c_int,
    colBlockDimA: ::std::os::raw::c_int,
    descrC: hipsparseMatDescr_t,
    bsrValC: *mut hipDoubleComplex,
    bsrRowPtrC: *mut ::std::os::raw::c_int,
    bsrColIndC: *mut ::std::os::raw::c_int,
    rowBlockDimC: ::std::os::raw::c_int,
    colBlockDimC: ::std::os::raw::c_int,
    buffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgebsr2gebsr(
            handle,
            dirA,
            mb,
            nb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDimA,
            colBlockDimA,
            descrC,
            bsrValC,
            bsrRowPtrC,
            bsrColIndC,
            rowBlockDimC,
            colBlockDimC,
            buffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgebsr2gebsr_bufferSize`].
pub unsafe fn hipsparseZgebsr2gebsr_bufferSize(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    mb: ::std::os::raw::c_int,
    nb: ::std::os::raw::c_int,
    nnzb: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    bsrValA: *const hipDoubleComplex,
    bsrRowPtrA: *const ::std::os::raw::c_int,
    bsrColIndA: *const ::std::os::raw::c_int,
    rowBlockDimA: ::std::os::raw::c_int,
    colBlockDimA: ::std::os::raw::c_int,
    rowBlockDimC: ::std::os::raw::c_int,
    colBlockDimC: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgebsr2gebsr_bufferSize(
            handle,
            dirA,
            mb,
            nb,
            nnzb,
            descrA,
            bsrValA,
            bsrRowPtrA,
            bsrColIndA,
            rowBlockDimA,
            colBlockDimA,
            rowBlockDimC,
            colBlockDimC,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgemmi`].
pub unsafe fn hipsparseZgemmi(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    k: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    cscValB: *const hipDoubleComplex,
    cscColPtrB: *const ::std::os::raw::c_int,
    cscRowIndB: *const ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    C: *mut hipDoubleComplex,
    ldc: ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgemmi(
            handle, m, n, k, nnz, alpha, A, lda, cscValB, cscColPtrB, cscRowIndB, beta, C, ldc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgemvi`].
pub unsafe fn hipsparseZgemvi(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    alpha: *const hipDoubleComplex,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    x: *const hipDoubleComplex,
    xInd: *const ::std::os::raw::c_int,
    beta: *const hipDoubleComplex,
    y: *mut hipDoubleComplex,
    idxBase: hipsparseIndexBase_t,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgemvi(
            handle, transA, m, n, alpha, A, lda, nnz, x, xInd, beta, y, idxBase, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgemvi_bufferSize`].
pub unsafe fn hipsparseZgemvi_bufferSize(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    nnz: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZgemvi_bufferSize(handle, transA, m, n, nnz, pBufferSizeInBytes) }
        .result()
}
/// Thin wrapper over [`sys::hipsparseZgpsvInterleavedBatch`].
pub unsafe fn hipsparseZgpsvInterleavedBatch(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    ds: *mut hipDoubleComplex,
    dl: *mut hipDoubleComplex,
    d: *mut hipDoubleComplex,
    du: *mut hipDoubleComplex,
    dw: *mut hipDoubleComplex,
    x: *mut hipDoubleComplex,
    batchCount: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgpsvInterleavedBatch(
            handle, algo, m, ds, dl, d, du, dw, x, batchCount, pBuffer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgpsvInterleavedBatch_bufferSizeExt`].
pub unsafe fn hipsparseZgpsvInterleavedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    ds: *const hipDoubleComplex,
    dl: *const hipDoubleComplex,
    d: *const hipDoubleComplex,
    du: *const hipDoubleComplex,
    dw: *const hipDoubleComplex,
    x: *const hipDoubleComplex,
    batchCount: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgpsvInterleavedBatch_bufferSizeExt(
            handle,
            algo,
            m,
            ds,
            dl,
            d,
            du,
            dw,
            x,
            batchCount,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgthr`].
pub unsafe fn hipsparseZgthr(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    y: *const hipDoubleComplex,
    xVal: *mut hipDoubleComplex,
    xInd: *const ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZgthr(handle, nnz, y, xVal, xInd, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseZgthrz`].
pub unsafe fn hipsparseZgthrz(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    y: *mut hipDoubleComplex,
    xVal: *mut hipDoubleComplex,
    xInd: *const ::std::os::raw::c_int,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZgthrz(handle, nnz, y, xVal, xInd, idxBase) }.result()
}
/// Thin wrapper over [`sys::hipsparseZgtsv2`].
pub unsafe fn hipsparseZgtsv2(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const hipDoubleComplex,
    d: *const hipDoubleComplex,
    du: *const hipDoubleComplex,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZgtsv2(handle, m, n, dl, d, du, B, ldb, pBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseZgtsv2StridedBatch`].
pub unsafe fn hipsparseZgtsv2StridedBatch(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    dl: *const hipDoubleComplex,
    d: *const hipDoubleComplex,
    du: *const hipDoubleComplex,
    x: *mut hipDoubleComplex,
    batchCount: ::std::os::raw::c_int,
    batchStride: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgtsv2StridedBatch(handle, m, dl, d, du, x, batchCount, batchStride, pBuffer)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgtsv2StridedBatch_bufferSizeExt`].
pub unsafe fn hipsparseZgtsv2StridedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    dl: *const hipDoubleComplex,
    d: *const hipDoubleComplex,
    du: *const hipDoubleComplex,
    x: *const hipDoubleComplex,
    batchCount: ::std::os::raw::c_int,
    batchStride: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgtsv2StridedBatch_bufferSizeExt(
            handle,
            m,
            dl,
            d,
            du,
            x,
            batchCount,
            batchStride,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgtsv2_bufferSizeExt`].
pub unsafe fn hipsparseZgtsv2_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const hipDoubleComplex,
    d: *const hipDoubleComplex,
    du: *const hipDoubleComplex,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgtsv2_bufferSizeExt(handle, m, n, dl, d, du, B, ldb, pBufferSizeInBytes)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgtsv2_nopivot`].
pub unsafe fn hipsparseZgtsv2_nopivot(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const hipDoubleComplex,
    d: *const hipDoubleComplex,
    du: *const hipDoubleComplex,
    B: *mut hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZgtsv2_nopivot(handle, m, n, dl, d, du, B, ldb, pBuffer) }.result()
}
/// Thin wrapper over [`sys::hipsparseZgtsv2_nopivot_bufferSizeExt`].
pub unsafe fn hipsparseZgtsv2_nopivot_bufferSizeExt(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    dl: *const hipDoubleComplex,
    d: *const hipDoubleComplex,
    du: *const hipDoubleComplex,
    B: *const hipDoubleComplex,
    ldb: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgtsv2_nopivot_bufferSizeExt(
            handle,
            m,
            n,
            dl,
            d,
            du,
            B,
            ldb,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgtsvInterleavedBatch`].
pub unsafe fn hipsparseZgtsvInterleavedBatch(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    dl: *mut hipDoubleComplex,
    d: *mut hipDoubleComplex,
    du: *mut hipDoubleComplex,
    x: *mut hipDoubleComplex,
    batchCount: ::std::os::raw::c_int,
    pBuffer: *mut ::std::os::raw::c_void,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgtsvInterleavedBatch(handle, algo, m, dl, d, du, x, batchCount, pBuffer)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZgtsvInterleavedBatch_bufferSizeExt`].
pub unsafe fn hipsparseZgtsvInterleavedBatch_bufferSizeExt(
    handle: hipsparseHandle_t,
    algo: ::std::os::raw::c_int,
    m: ::std::os::raw::c_int,
    dl: *const hipDoubleComplex,
    d: *const hipDoubleComplex,
    du: *const hipDoubleComplex,
    x: *const hipDoubleComplex,
    batchCount: ::std::os::raw::c_int,
    pBufferSizeInBytes: *mut usize,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZgtsvInterleavedBatch_bufferSizeExt(
            handle,
            algo,
            m,
            dl,
            d,
            du,
            x,
            batchCount,
            pBufferSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZhyb2csr`].
pub unsafe fn hipsparseZhyb2csr(
    handle: hipsparseHandle_t,
    descrA: hipsparseMatDescr_t,
    hybA: hipsparseHybMat_t,
    csrSortedValA: *mut hipDoubleComplex,
    csrSortedRowPtrA: *mut ::std::os::raw::c_int,
    csrSortedColIndA: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZhyb2csr(
            handle,
            descrA,
            hybA,
            csrSortedValA,
            csrSortedRowPtrA,
            csrSortedColIndA,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZhybmv`].
pub unsafe fn hipsparseZhybmv(
    handle: hipsparseHandle_t,
    transA: hipsparseOperation_t,
    alpha: *const hipDoubleComplex,
    descrA: hipsparseMatDescr_t,
    hybA: hipsparseHybMat_t,
    x: *const hipDoubleComplex,
    beta: *const hipDoubleComplex,
    y: *mut hipDoubleComplex,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZhybmv(handle, transA, alpha, descrA, hybA, x, beta, y) }.result()
}
/// Thin wrapper over [`sys::hipsparseZnnz`].
pub unsafe fn hipsparseZnnz(
    handle: hipsparseHandle_t,
    dirA: hipsparseDirection_t,
    m: ::std::os::raw::c_int,
    n: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    A: *const hipDoubleComplex,
    lda: ::std::os::raw::c_int,
    nnzPerRowColumn: *mut ::std::os::raw::c_int,
    nnzTotalDevHostPtr: *mut ::std::os::raw::c_int,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZnnz(
            handle,
            dirA,
            m,
            n,
            descrA,
            A,
            lda,
            nnzPerRowColumn,
            nnzTotalDevHostPtr,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZnnz_compress`].
pub unsafe fn hipsparseZnnz_compress(
    handle: hipsparseHandle_t,
    m: ::std::os::raw::c_int,
    descrA: hipsparseMatDescr_t,
    csrValA: *const hipDoubleComplex,
    csrRowPtrA: *const ::std::os::raw::c_int,
    nnzPerRow: *mut ::std::os::raw::c_int,
    nnzC: *mut ::std::os::raw::c_int,
    tol: hipDoubleComplex,
) -> HipsparseResult<()> {
    unsafe {
        sys::hipsparseZnnz_compress(handle, m, descrA, csrValA, csrRowPtrA, nnzPerRow, nnzC, tol)
    }
    .result()
}
/// Thin wrapper over [`sys::hipsparseZsctr`].
pub unsafe fn hipsparseZsctr(
    handle: hipsparseHandle_t,
    nnz: ::std::os::raw::c_int,
    xVal: *const hipDoubleComplex,
    xInd: *const ::std::os::raw::c_int,
    y: *mut hipDoubleComplex,
    idxBase: hipsparseIndexBase_t,
) -> HipsparseResult<()> {
    unsafe { sys::hipsparseZsctr(handle, nnz, xVal, xInd, y, idxBase) }.result()
}
