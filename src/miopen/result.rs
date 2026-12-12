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
pub type MiopenResult<T> = core::result::Result<T, MiopenError>;
/// A status code from the library.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct MiopenError(pub sys::miopenStatus_t);
impl MiopenError {
    /// Treats the success variant as `Ok(())`.
    pub fn result(self) -> MiopenResult<()> {
        if self.0 == sys::miopenStatus_t::miopenStatusSuccess {
            core::result::Result::Ok(())
        } else {
            core::result::Result::Err(self)
        }
    }
    /// The raw status code.
    #[must_use]
    pub fn code(&self) -> sys::miopenStatus_t {
        self.0
    }
    /// The status variant name, in words.
    #[must_use]
    pub fn description(&self) -> &'static str {
        match self.0 {
            sys::miopenStatus_t::miopenStatusSuccess => "miopenstatussuccess",
            sys::miopenStatus_t::miopenStatusNotInitialized => "miopenstatusnotinitialized",
            sys::miopenStatus_t::miopenStatusInvalidValue => "miopenstatusinvalidvalue",
            sys::miopenStatus_t::miopenStatusBadParm => "miopenstatusbadparm",
            sys::miopenStatus_t::miopenStatusAllocFailed => "miopenstatusallocfailed",
            sys::miopenStatus_t::miopenStatusInternalError => "miopenstatusinternalerror",
            sys::miopenStatus_t::miopenStatusNotImplemented => "miopenstatusnotimplemented",
            sys::miopenStatus_t::miopenStatusUnknownError => "miopenstatusunknownerror",
            sys::miopenStatus_t::miopenStatusUnsupportedOp => "miopenstatusunsupportedop",
            sys::miopenStatus_t::miopenStatusGpuOperationsSkipped => {
                "miopenstatusgpuoperationsskipped"
            }
            sys::miopenStatus_t::miopenStatusVersionMismatch => "miopenstatusversionmismatch",
            _ => "unknown status",
        }
    }
}
impl std::fmt::Debug for MiopenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}({:?}: {})",
            stringify!(MiopenError),
            self.0,
            self.description()
        )
    }
}
impl std::fmt::Display for MiopenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.description())
    }
}
impl std::error::Error for MiopenError {}
pub(crate) trait StatusExt {
    fn result(self) -> MiopenResult<()>;
}
impl StatusExt for sys::miopenStatus_t {
    fn result(self) -> MiopenResult<()> {
        MiopenError(self).result()
    }
}
/// Thin wrapper over [`sys::miopenActivationBackward`].
pub unsafe fn miopenActivationBackward(
    handle: miopenHandle_t,
    activDesc: miopenActivationDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenActivationBackward(
            handle, activDesc, alpha, yDesc, y, dyDesc, dy, xDesc, x, beta, dxDesc, dx,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenActivationForward`].
pub unsafe fn miopenActivationForward(
    handle: miopenHandle_t,
    activDesc: miopenActivationDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenActivationForward(handle, activDesc, alpha, xDesc, x, beta, yDesc, y) }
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
/// Thin wrapper over [`sys::miopenBatchNormBackwardActivation`].
pub unsafe fn miopenBatchNormBackwardActivation(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alphaDataDiff: *const ::std::os::raw::c_void,
    betaDataDiff: *const ::std::os::raw::c_void,
    alphaParamDiff: *const ::std::os::raw::c_void,
    betaParamDiff: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasDesc: miopenTensorDescriptor_t,
    savedMeanDesc: miopenTensorDescriptor_t,
    savedVarianceDesc: miopenTensorDescriptor_t,
    bnScale: *const ::std::os::raw::c_void,
    bnBias: *const ::std::os::raw::c_void,
    resultBnScaleDiff: *mut ::std::os::raw::c_void,
    resultBnBiasDiff: *mut ::std::os::raw::c_void,
    epsilon: f64,
    savedMean: *const ::std::os::raw::c_void,
    savedInvVariance: *const ::std::os::raw::c_void,
    activDesc: miopenActivationDescriptor_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormBackwardActivation(
            handle,
            bn_mode,
            alphaDataDiff,
            betaDataDiff,
            alphaParamDiff,
            betaParamDiff,
            xDesc,
            x,
            dyDesc,
            dy,
            dxDesc,
            dx,
            scaleDesc,
            biasDesc,
            savedMeanDesc,
            savedVarianceDesc,
            bnScale,
            bnBias,
            resultBnScaleDiff,
            resultBnBiasDiff,
            epsilon,
            savedMean,
            savedInvVariance,
            activDesc,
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
/// Thin wrapper over [`sys::miopenBatchNormForwardInferenceActivation`].
pub unsafe fn miopenBatchNormForwardInferenceActivation(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasDesc: miopenTensorDescriptor_t,
    estMeanDesc: miopenTensorDescriptor_t,
    estVarianceDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    estimatedMean: *mut ::std::os::raw::c_void,
    estimatedVariance: *mut ::std::os::raw::c_void,
    epsilon: f64,
    activDesc: miopenActivationDescriptor_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormForwardInferenceActivation(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            scaleDesc,
            biasDesc,
            estMeanDesc,
            estVarianceDesc,
            bnScale,
            bnBias,
            estimatedMean,
            estimatedVariance,
            epsilon,
            activDesc,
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
/// Thin wrapper over [`sys::miopenBatchNormForwardInferenceActivationInvVariance`].
pub unsafe fn miopenBatchNormForwardInferenceActivationInvVariance(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasDesc: miopenTensorDescriptor_t,
    estMeanDesc: miopenTensorDescriptor_t,
    estInvVarianceDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    estimatedMean: *mut ::std::os::raw::c_void,
    estimatedInvVariance: *mut ::std::os::raw::c_void,
    activDesc: miopenActivationDescriptor_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormForwardInferenceActivationInvVariance(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            scaleDesc,
            biasDesc,
            estMeanDesc,
            estInvVarianceDesc,
            bnScale,
            bnBias,
            estimatedMean,
            estimatedInvVariance,
            activDesc,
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
/// Thin wrapper over [`sys::miopenBatchNormForwardTrainingActivation`].
pub unsafe fn miopenBatchNormForwardTrainingActivation(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasVarDesc: miopenTensorDescriptor_t,
    savedMeanDesc: miopenTensorDescriptor_t,
    savedVarDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    expAvgFactor: f64,
    resultRunningMean: *mut ::std::os::raw::c_void,
    resultRunningVariance: *mut ::std::os::raw::c_void,
    epsilon: f64,
    resultSaveMean: *mut ::std::os::raw::c_void,
    resultSaveInvVariance: *mut ::std::os::raw::c_void,
    activDesc: miopenActivationDescriptor_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormForwardTrainingActivation(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            scaleDesc,
            biasVarDesc,
            savedMeanDesc,
            savedVarDesc,
            bnScale,
            bnBias,
            expAvgFactor,
            resultRunningMean,
            resultRunningVariance,
            epsilon,
            resultSaveMean,
            resultSaveInvVariance,
            activDesc,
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
/// Thin wrapper over [`sys::miopenBatchNormForwardTrainingActivation_V2`].
pub unsafe fn miopenBatchNormForwardTrainingActivation_V2(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasVarDesc: miopenTensorDescriptor_t,
    savedMeanDesc: miopenTensorDescriptor_t,
    savedVarDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    expAvgFactor: f64,
    prevResultRunningMean: *const ::std::os::raw::c_void,
    prevResultRunningVariance: *const ::std::os::raw::c_void,
    nextResultRunningMean: *mut ::std::os::raw::c_void,
    nextResultRunningVariance: *mut ::std::os::raw::c_void,
    epsilon: f64,
    resultSaveMean: *mut ::std::os::raw::c_void,
    resultSaveInvVariance: *mut ::std::os::raw::c_void,
    activDesc: miopenActivationDescriptor_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormForwardTrainingActivation_V2(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            scaleDesc,
            biasVarDesc,
            savedMeanDesc,
            savedVarDesc,
            bnScale,
            bnBias,
            expAvgFactor,
            prevResultRunningMean,
            prevResultRunningVariance,
            nextResultRunningMean,
            nextResultRunningVariance,
            epsilon,
            resultSaveMean,
            resultSaveInvVariance,
            activDesc,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenBatchNormalizationBackward`].
pub unsafe fn miopenBatchNormalizationBackward(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alphaDataDiff: *const ::std::os::raw::c_void,
    betaDataDiff: *const ::std::os::raw::c_void,
    alphaParamDiff: *const ::std::os::raw::c_void,
    betaParamDiff: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    bnScaleBiasDiffDesc: miopenTensorDescriptor_t,
    bnScale: *const ::std::os::raw::c_void,
    resultBnScaleDiff: *mut ::std::os::raw::c_void,
    resultBnBiasDiff: *mut ::std::os::raw::c_void,
    epsilon: f64,
    savedMean: *const ::std::os::raw::c_void,
    savedInvVariance: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormalizationBackward(
            handle,
            bn_mode,
            alphaDataDiff,
            betaDataDiff,
            alphaParamDiff,
            betaParamDiff,
            xDesc,
            x,
            dyDesc,
            dy,
            dxDesc,
            dx,
            bnScaleBiasDiffDesc,
            bnScale,
            resultBnScaleDiff,
            resultBnBiasDiff,
            epsilon,
            savedMean,
            savedInvVariance,
        )
    }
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
/// Thin wrapper over [`sys::miopenBatchNormalizationBackward_V2`].
pub unsafe fn miopenBatchNormalizationBackward_V2(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alphaDataDiff: *const ::std::os::raw::c_void,
    betaDataDiff: *const ::std::os::raw::c_void,
    alphaParamDiff: *const ::std::os::raw::c_void,
    betaParamDiff: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasDesc: miopenTensorDescriptor_t,
    savedMeanDesc: miopenTensorDescriptor_t,
    savedVarDesc: miopenTensorDescriptor_t,
    bnScale: *const ::std::os::raw::c_void,
    resultBnScaleDiff: *mut ::std::os::raw::c_void,
    resultBnBiasDiff: *mut ::std::os::raw::c_void,
    epsilon: f64,
    savedMean: *const ::std::os::raw::c_void,
    savedInvVariance: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormalizationBackward_V2(
            handle,
            bn_mode,
            alphaDataDiff,
            betaDataDiff,
            alphaParamDiff,
            betaParamDiff,
            xDesc,
            x,
            dyDesc,
            dy,
            dxDesc,
            dx,
            scaleDesc,
            biasDesc,
            savedMeanDesc,
            savedVarDesc,
            bnScale,
            resultBnScaleDiff,
            resultBnBiasDiff,
            epsilon,
            savedMean,
            savedInvVariance,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenBatchNormalizationForwardInference`].
pub unsafe fn miopenBatchNormalizationForwardInference(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    bnScaleBiasMeanVarDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    estimatedMean: *mut ::std::os::raw::c_void,
    estimatedVariance: *mut ::std::os::raw::c_void,
    epsilon: f64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormalizationForwardInference(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            bnScaleBiasMeanVarDesc,
            bnScale,
            bnBias,
            estimatedMean,
            estimatedVariance,
            epsilon,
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
/// Thin wrapper over [`sys::miopenBatchNormalizationForwardInferenceInvVariance`].
pub unsafe fn miopenBatchNormalizationForwardInferenceInvVariance(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasDesc: miopenTensorDescriptor_t,
    estMeanDesc: miopenTensorDescriptor_t,
    estInvVarianceDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    estimatedMean: *mut ::std::os::raw::c_void,
    estimatedInvVariance: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormalizationForwardInferenceInvVariance(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            scaleDesc,
            biasDesc,
            estMeanDesc,
            estInvVarianceDesc,
            bnScale,
            bnBias,
            estimatedMean,
            estimatedInvVariance,
        )
    }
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
/// Thin wrapper over [`sys::miopenBatchNormalizationForwardInference_V2`].
pub unsafe fn miopenBatchNormalizationForwardInference_V2(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasDesc: miopenTensorDescriptor_t,
    estMeanDesc: miopenTensorDescriptor_t,
    estVarianceDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    estimatedMean: *mut ::std::os::raw::c_void,
    estimatedVariance: *mut ::std::os::raw::c_void,
    epsilon: f64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormalizationForwardInference_V2(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            scaleDesc,
            biasDesc,
            estMeanDesc,
            estVarianceDesc,
            bnScale,
            bnBias,
            estimatedMean,
            estimatedVariance,
            epsilon,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenBatchNormalizationForwardTraining`].
pub unsafe fn miopenBatchNormalizationForwardTraining(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    bnScaleBiasMeanVarDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    expAvgFactor: f64,
    resultRunningMean: *mut ::std::os::raw::c_void,
    resultRunningVariance: *mut ::std::os::raw::c_void,
    epsilon: f64,
    resultSaveMean: *mut ::std::os::raw::c_void,
    resultSaveInvVariance: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormalizationForwardTraining(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            bnScaleBiasMeanVarDesc,
            bnScale,
            bnBias,
            expAvgFactor,
            resultRunningMean,
            resultRunningVariance,
            epsilon,
            resultSaveMean,
            resultSaveInvVariance,
        )
    }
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
/// Thin wrapper over [`sys::miopenBatchNormalizationForwardTraining_V2`].
pub unsafe fn miopenBatchNormalizationForwardTraining_V2(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasVarDesc: miopenTensorDescriptor_t,
    savedMeanDesc: miopenTensorDescriptor_t,
    savedVarDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    expAvgFactor: f64,
    resultRunningMean: *mut ::std::os::raw::c_void,
    resultRunningVariance: *mut ::std::os::raw::c_void,
    epsilon: f64,
    resultSaveMean: *mut ::std::os::raw::c_void,
    resultSaveInvVariance: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormalizationForwardTraining_V2(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            scaleDesc,
            biasVarDesc,
            savedMeanDesc,
            savedVarDesc,
            bnScale,
            bnBias,
            expAvgFactor,
            resultRunningMean,
            resultRunningVariance,
            epsilon,
            resultSaveMean,
            resultSaveInvVariance,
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
/// Thin wrapper over [`sys::miopenBatchNormalizationForwardTraining_V3`].
pub unsafe fn miopenBatchNormalizationForwardTraining_V3(
    handle: miopenHandle_t,
    bn_mode: miopenBatchNormMode_t,
    alpha: *mut ::std::os::raw::c_void,
    beta: *mut ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    scaleDesc: miopenTensorDescriptor_t,
    biasVarDesc: miopenTensorDescriptor_t,
    savedMeanDesc: miopenTensorDescriptor_t,
    savedVarDesc: miopenTensorDescriptor_t,
    bnScale: *mut ::std::os::raw::c_void,
    bnBias: *mut ::std::os::raw::c_void,
    expAvgFactor: f64,
    prevResultRunningMean: *const ::std::os::raw::c_void,
    prevResultRunningVariance: *const ::std::os::raw::c_void,
    nextResultRunningMean: *mut ::std::os::raw::c_void,
    nextResultRunningVariance: *mut ::std::os::raw::c_void,
    epsilon: f64,
    resultSaveMean: *mut ::std::os::raw::c_void,
    resultSaveInvVariance: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenBatchNormalizationForwardTraining_V3(
            handle,
            bn_mode,
            alpha,
            beta,
            xDesc,
            x,
            yDesc,
            y,
            scaleDesc,
            biasVarDesc,
            savedMeanDesc,
            savedVarDesc,
            bnScale,
            bnBias,
            expAvgFactor,
            prevResultRunningMean,
            prevResultRunningVariance,
            nextResultRunningMean,
            nextResultRunningVariance,
            epsilon,
            resultSaveMean,
            resultSaveInvVariance,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenCTCLoss`].
pub unsafe fn miopenCTCLoss(
    handle: miopenHandle_t,
    probsDesc: miopenTensorDescriptor_t,
    probs: *const ::std::os::raw::c_void,
    labels: *const ::std::os::raw::c_int,
    labelLengths: *const ::std::os::raw::c_int,
    inputLengths: *const ::std::os::raw::c_int,
    losses: *mut ::std::os::raw::c_void,
    gradientsDesc: miopenTensorDescriptor_t,
    gradients: *mut ::std::os::raw::c_void,
    algo: miopenCTCLossAlgo_t,
    ctcLossDesc: miopenCTCLossDescriptor_t,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenCTCLoss(
            handle,
            probsDesc,
            probs,
            labels,
            labelLengths,
            inputLengths,
            losses,
            gradientsDesc,
            gradients,
            algo,
            ctcLossDesc,
            workSpace,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenCompileFusionPlan`].
pub unsafe fn miopenCompileFusionPlan(
    handle: miopenHandle_t,
    fusePlanDesc: miopenFusionPlanDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCompileFusionPlan(handle, fusePlanDesc) }.result()
}
#[cfg(feature = "dtk-26100")]
/// Thin wrapper over [`sys::miopenConcatConvolutionForward`].
pub unsafe fn miopenConcatConvolutionForward(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    x1Desc: miopenTensorDescriptor_t,
    x1: *const ::std::os::raw::c_void,
    x2Desc: miopenTensorDescriptor_t,
    x2: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    beta: *const ::std::os::raw::c_void,
    workSpaceSize: usize,
    workSpace: *mut ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConcatConvolutionForward(
            handle,
            alpha,
            x1Desc,
            x1,
            x2Desc,
            x2,
            wDesc,
            w,
            convDesc,
            beta,
            workSpaceSize,
            workSpace,
            yDesc,
            y,
        )
    }
    .result()
}
#[cfg(feature = "dtk-26100")]
/// Thin wrapper over [`sys::miopenConcatConvolutionForwardGetWorkSpaceSize`].
pub unsafe fn miopenConcatConvolutionForwardGetWorkSpaceSize(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    x1Desc: miopenTensorDescriptor_t,
    x2Desc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    beta: *const ::std::os::raw::c_void,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConcatConvolutionForwardGetWorkSpaceSize(
            handle,
            alpha,
            x1Desc,
            x2Desc,
            wDesc,
            convDesc,
            yDesc,
            beta,
            workSpaceSize,
        )
    }
    .result()
}
#[cfg(feature = "dtk-26100")]
/// Thin wrapper over [`sys::miopenConvBiasActivForwardGetWorkSpaceSize`].
pub unsafe fn miopenConvBiasActivForwardGetWorkSpaceSize(
    handle: miopenHandle_t,
    alpha1: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    alpha2: *const ::std::os::raw::c_void,
    zDesc: miopenTensorDescriptor_t,
    biasDesc: miopenTensorDescriptor_t,
    activationDesc: miopenActivationDescriptor_t,
    activeTensor: miopenTensorDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvBiasActivForwardGetWorkSpaceSize(
            handle,
            alpha1,
            xDesc,
            wDesc,
            convDesc,
            alpha2,
            zDesc,
            biasDesc,
            activationDesc,
            activeTensor,
            yDesc,
            workSpaceSize,
        )
    }
    .result()
}
#[cfg(feature = "dtk-26100")]
/// Thin wrapper over [`sys::miopenConvDepthToSpaceForwardGetWorkSpaceSize`].
pub unsafe fn miopenConvDepthToSpaceForwardGetWorkSpaceSize(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    beta: *const ::std::os::raw::c_void,
    depthToSpaceMode: miopenDepthToSpaceMode_t,
    blockSize: i32,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvDepthToSpaceForwardGetWorkSpaceSize(
            handle,
            alpha,
            xDesc,
            wDesc,
            convDesc,
            yDesc,
            beta,
            depthToSpaceMode,
            blockSize,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardBias`].
pub unsafe fn miopenConvolutionBackwardBias(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    dbDesc: miopenTensorDescriptor_t,
    db: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenConvolutionBackwardBias(handle, alpha, dyDesc, dy, beta, dbDesc, db) }
        .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardData`].
pub unsafe fn miopenConvolutionBackwardData(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    algo: miopenConvBwdDataAlgorithm_t,
    beta: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardData(
            handle,
            alpha,
            dyDesc,
            dy,
            wDesc,
            w,
            convDesc,
            algo,
            beta,
            dxDesc,
            dx,
            workSpace,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardDataCompileSolution`].
pub unsafe fn miopenConvolutionBackwardDataCompileSolution(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    solution_id: u64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardDataCompileSolution(
            handle,
            dyDesc,
            wDesc,
            convDesc,
            dxDesc,
            solution_id,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardDataGetSolution`].
pub unsafe fn miopenConvolutionBackwardDataGetSolution(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    maxSolutionCount: usize,
    solutionCount: *mut usize,
    solutions: *mut miopenConvSolution_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardDataGetSolution(
            handle,
            dyDesc,
            wDesc,
            convDesc,
            dxDesc,
            maxSolutionCount,
            solutionCount,
            solutions,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardDataGetSolutionCount`].
pub unsafe fn miopenConvolutionBackwardDataGetSolutionCount(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    solutionCount: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardDataGetSolutionCount(
            handle,
            dyDesc,
            wDesc,
            convDesc,
            dxDesc,
            solutionCount,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardDataGetSolutionWorkspaceSize`].
pub unsafe fn miopenConvolutionBackwardDataGetSolutionWorkspaceSize(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    solution_id: u64,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardDataGetSolutionWorkspaceSize(
            handle,
            dyDesc,
            wDesc,
            convDesc,
            dxDesc,
            solution_id,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardDataGetWorkSpaceSize`].
pub unsafe fn miopenConvolutionBackwardDataGetWorkSpaceSize(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardDataGetWorkSpaceSize(
            handle,
            dyDesc,
            wDesc,
            convDesc,
            dxDesc,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardDataImmediate`].
pub unsafe fn miopenConvolutionBackwardDataImmediate(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
    solution_id: u64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardDataImmediate(
            handle,
            dyDesc,
            dy,
            wDesc,
            w,
            convDesc,
            dxDesc,
            dx,
            workSpace,
            workSpaceSize,
            solution_id,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardWeights`].
pub unsafe fn miopenConvolutionBackwardWeights(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    algo: miopenConvBwdWeightsAlgorithm_t,
    beta: *const ::std::os::raw::c_void,
    dwDesc: miopenTensorDescriptor_t,
    dw: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardWeights(
            handle,
            alpha,
            dyDesc,
            dy,
            xDesc,
            x,
            convDesc,
            algo,
            beta,
            dwDesc,
            dw,
            workSpace,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardWeightsCompileSolution`].
pub unsafe fn miopenConvolutionBackwardWeightsCompileSolution(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    solution_id: u64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardWeightsCompileSolution(
            handle,
            dyDesc,
            xDesc,
            convDesc,
            dwDesc,
            solution_id,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardWeightsGetSolution`].
pub unsafe fn miopenConvolutionBackwardWeightsGetSolution(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    maxSolutionCount: usize,
    solutionCount: *mut usize,
    solutions: *mut miopenConvSolution_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardWeightsGetSolution(
            handle,
            dyDesc,
            xDesc,
            convDesc,
            dwDesc,
            maxSolutionCount,
            solutionCount,
            solutions,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardWeightsGetSolutionCount`].
pub unsafe fn miopenConvolutionBackwardWeightsGetSolutionCount(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    solutionCount: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardWeightsGetSolutionCount(
            handle,
            dyDesc,
            xDesc,
            convDesc,
            dwDesc,
            solutionCount,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardWeightsGetSolutionWorkspaceSize`].
pub unsafe fn miopenConvolutionBackwardWeightsGetSolutionWorkspaceSize(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    solution_id: u64,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardWeightsGetSolutionWorkspaceSize(
            handle,
            dyDesc,
            xDesc,
            convDesc,
            dwDesc,
            solution_id,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardWeightsGetWorkSpaceSize`].
pub unsafe fn miopenConvolutionBackwardWeightsGetWorkSpaceSize(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardWeightsGetWorkSpaceSize(
            handle,
            dyDesc,
            xDesc,
            convDesc,
            dwDesc,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBackwardWeightsImmediate`].
pub unsafe fn miopenConvolutionBackwardWeightsImmediate(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    dw: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
    solution_id: u64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBackwardWeightsImmediate(
            handle,
            dyDesc,
            dy,
            xDesc,
            x,
            convDesc,
            dwDesc,
            dw,
            workSpace,
            workSpaceSize,
            solution_id,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionBiasActivationForward`].
pub unsafe fn miopenConvolutionBiasActivationForward(
    handle: miopenHandle_t,
    alpha1: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    algo: miopenConvFwdAlgorithm_t,
    workspace: *mut ::std::os::raw::c_void,
    workspaceSizeInBytes: usize,
    alpha2: *const ::std::os::raw::c_void,
    zDesc: miopenTensorDescriptor_t,
    z: *const ::std::os::raw::c_void,
    biasDesc: miopenTensorDescriptor_t,
    bias: *const ::std::os::raw::c_void,
    activationDesc: miopenActivationDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBiasActivationForward(
            handle,
            alpha1,
            xDesc,
            x,
            wDesc,
            w,
            convDesc,
            algo,
            workspace,
            workspaceSizeInBytes,
            alpha2,
            zDesc,
            z,
            biasDesc,
            bias,
            activationDesc,
            yDesc,
            y,
        )
    }
    .result()
}
#[cfg(feature = "dtk-26100")]
/// Thin wrapper over [`sys::miopenConvolutionBiasActivationForwardV2`].
pub unsafe fn miopenConvolutionBiasActivationForwardV2(
    handle: miopenHandle_t,
    alpha1: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    workSpaceSize: usize,
    workSpace: *mut ::std::os::raw::c_void,
    alpha2: *const ::std::os::raw::c_void,
    zDesc: miopenTensorDescriptor_t,
    z: *const ::std::os::raw::c_void,
    biasDesc: miopenTensorDescriptor_t,
    bias: *const ::std::os::raw::c_void,
    activationDesc: miopenActivationDescriptor_t,
    activeTensor: miopenTensorDescriptor_t,
    active: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionBiasActivationForwardV2(
            handle,
            alpha1,
            xDesc,
            x,
            wDesc,
            w,
            convDesc,
            workSpaceSize,
            workSpace,
            alpha2,
            zDesc,
            z,
            biasDesc,
            bias,
            activationDesc,
            activeTensor,
            active,
            yDesc,
            y,
        )
    }
    .result()
}
#[cfg(feature = "dtk-26100")]
/// Thin wrapper over [`sys::miopenConvolutionDepthToSpaceForward`].
pub unsafe fn miopenConvolutionDepthToSpaceForward(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    beta: *const ::std::os::raw::c_void,
    workSpaceSize: usize,
    workSpace: *mut ::std::os::raw::c_void,
    depthToSpaceMode: miopenDepthToSpaceMode_t,
    blockSize: i32,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionDepthToSpaceForward(
            handle,
            alpha,
            xDesc,
            x,
            wDesc,
            w,
            convDesc,
            beta,
            workSpaceSize,
            workSpace,
            depthToSpaceMode,
            blockSize,
            yDesc,
            y,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionForward`].
pub unsafe fn miopenConvolutionForward(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    algo: miopenConvFwdAlgorithm_t,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionForward(
            handle,
            alpha,
            xDesc,
            x,
            wDesc,
            w,
            convDesc,
            algo,
            beta,
            yDesc,
            y,
            workSpace,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionForwardBias`].
pub unsafe fn miopenConvolutionForwardBias(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    bDesc: miopenTensorDescriptor_t,
    b: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenConvolutionForwardBias(handle, alpha, bDesc, b, beta, yDesc, y) }.result()
}
/// Thin wrapper over [`sys::miopenConvolutionForwardCompileSolution`].
pub unsafe fn miopenConvolutionForwardCompileSolution(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    solution_id: u64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionForwardCompileSolution(
            handle,
            wDesc,
            xDesc,
            convDesc,
            yDesc,
            solution_id,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionForwardGetSolution`].
pub unsafe fn miopenConvolutionForwardGetSolution(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    maxSolutionCount: usize,
    solutionCount: *mut usize,
    solutions: *mut miopenConvSolution_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionForwardGetSolution(
            handle,
            wDesc,
            xDesc,
            convDesc,
            yDesc,
            maxSolutionCount,
            solutionCount,
            solutions,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionForwardGetSolutionCount`].
pub unsafe fn miopenConvolutionForwardGetSolutionCount(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    solutionCount: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionForwardGetSolutionCount(
            handle,
            wDesc,
            xDesc,
            convDesc,
            yDesc,
            solutionCount,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionForwardGetSolutionWorkspaceSize`].
pub unsafe fn miopenConvolutionForwardGetSolutionWorkspaceSize(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    solution_id: u64,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionForwardGetSolutionWorkspaceSize(
            handle,
            wDesc,
            xDesc,
            convDesc,
            yDesc,
            solution_id,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionForwardGetWorkSpaceSize`].
pub unsafe fn miopenConvolutionForwardGetWorkSpaceSize(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionForwardGetWorkSpaceSize(
            handle,
            wDesc,
            xDesc,
            convDesc,
            yDesc,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenConvolutionForwardImmediate`].
pub unsafe fn miopenConvolutionForwardImmediate(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
    solution_id: u64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenConvolutionForwardImmediate(
            handle,
            wDesc,
            w,
            xDesc,
            x,
            convDesc,
            yDesc,
            y,
            workSpace,
            workSpaceSize,
            solution_id,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenCreate`].
pub unsafe fn miopenCreate(handle: *mut miopenHandle_t) -> MiopenResult<()> {
    unsafe { sys::miopenCreate(handle) }.result()
}
/// Thin wrapper over [`sys::miopenCreateActivationDescriptor`].
pub unsafe fn miopenCreateActivationDescriptor(
    activDesc: *mut miopenActivationDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateActivationDescriptor(activDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateCTCLossDescriptor`].
pub unsafe fn miopenCreateCTCLossDescriptor(
    ctcLossDesc: *mut miopenCTCLossDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateCTCLossDescriptor(ctcLossDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateConvProblem`].
pub unsafe fn miopenCreateConvProblem(
    problem: *mut miopenProblem_t,
    operatorDesc: miopenConvolutionDescriptor_t,
    direction: miopenProblemDirection_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateConvProblem(problem, operatorDesc, direction) }.result()
}
/// Thin wrapper over [`sys::miopenCreateConvolutionDescriptor`].
pub unsafe fn miopenCreateConvolutionDescriptor(
    convDesc: *mut miopenConvolutionDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateConvolutionDescriptor(convDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateDropoutDescriptor`].
pub unsafe fn miopenCreateDropoutDescriptor(
    dropoutDesc: *mut miopenDropoutDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateDropoutDescriptor(dropoutDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateFindOptions`].
pub unsafe fn miopenCreateFindOptions(options: *mut miopenFindOptions_t) -> MiopenResult<()> {
    unsafe { sys::miopenCreateFindOptions(options) }.result()
}
/// Thin wrapper over [`sys::miopenCreateFusionPlan`].
pub unsafe fn miopenCreateFusionPlan(
    fusePlanDesc: *mut miopenFusionPlanDescriptor_t,
    fuseDirection: miopenFusionDirection_t,
    inputDesc: miopenTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateFusionPlan(fusePlanDesc, fuseDirection, inputDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateLRNDescriptor`].
pub unsafe fn miopenCreateLRNDescriptor(lrnDesc: *mut miopenLRNDescriptor_t) -> MiopenResult<()> {
    unsafe { sys::miopenCreateLRNDescriptor(lrnDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateMhaDescriptor`].
pub unsafe fn miopenCreateMhaDescriptor(mhaDesc: *mut miopenMhaDescriptor_t) -> MiopenResult<()> {
    unsafe { sys::miopenCreateMhaDescriptor(mhaDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateMhaProblem`].
pub unsafe fn miopenCreateMhaProblem(
    problem: *mut miopenProblem_t,
    operatorDesc: miopenMhaDescriptor_t,
    direction: miopenProblemDirection_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateMhaProblem(problem, operatorDesc, direction) }.result()
}
/// Thin wrapper over [`sys::miopenCreateOpActivationBackward`].
pub unsafe fn miopenCreateOpActivationBackward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    activBwdOp: *mut miopenFusionOpDescriptor_t,
    mode: miopenActivationMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateOpActivationBackward(fusePlanDesc, activBwdOp, mode) }.result()
}
/// Thin wrapper over [`sys::miopenCreateOpActivationForward`].
pub unsafe fn miopenCreateOpActivationForward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    activFwdOp: *mut miopenFusionOpDescriptor_t,
    mode: miopenActivationMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateOpActivationForward(fusePlanDesc, activFwdOp, mode) }.result()
}
/// Thin wrapper over [`sys::miopenCreateOpBatchNormBackward`].
pub unsafe fn miopenCreateOpBatchNormBackward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    bnBwdOp: *mut miopenFusionOpDescriptor_t,
    bn_mode: miopenBatchNormMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateOpBatchNormBackward(fusePlanDesc, bnBwdOp, bn_mode) }.result()
}
/// Thin wrapper over [`sys::miopenCreateOpBatchNormForward`].
pub unsafe fn miopenCreateOpBatchNormForward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    bnFwdOp: *mut miopenFusionOpDescriptor_t,
    bn_mode: miopenBatchNormMode_t,
    runningMeanVariance: bool,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenCreateOpBatchNormForward(fusePlanDesc, bnFwdOp, bn_mode, runningMeanVariance)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenCreateOpBatchNormInference`].
pub unsafe fn miopenCreateOpBatchNormInference(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    bnOp: *mut miopenFusionOpDescriptor_t,
    bn_mode: miopenBatchNormMode_t,
    bnScaleBiasMeanVarDesc: miopenTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenCreateOpBatchNormInference(fusePlanDesc, bnOp, bn_mode, bnScaleBiasMeanVarDesc)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenCreateOpBiasForward`].
pub unsafe fn miopenCreateOpBiasForward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    biasOp: *mut miopenFusionOpDescriptor_t,
    bDesc: miopenTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateOpBiasForward(fusePlanDesc, biasOp, bDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateOpConvForward`].
pub unsafe fn miopenCreateOpConvForward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    convOp: *mut miopenFusionOpDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateOpConvForward(fusePlanDesc, convOp, convDesc, wDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateOperatorArgs`].
pub unsafe fn miopenCreateOperatorArgs(args: *mut miopenOperatorArgs_t) -> MiopenResult<()> {
    unsafe { sys::miopenCreateOperatorArgs(args) }.result()
}
/// Thin wrapper over [`sys::miopenCreatePoolingDescriptor`].
pub unsafe fn miopenCreatePoolingDescriptor(
    poolDesc: *mut miopenPoolingDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreatePoolingDescriptor(poolDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateRNNDescriptor`].
pub unsafe fn miopenCreateRNNDescriptor(rnnDesc: *mut miopenRNNDescriptor_t) -> MiopenResult<()> {
    unsafe { sys::miopenCreateRNNDescriptor(rnnDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateReduceTensorDescriptor`].
pub unsafe fn miopenCreateReduceTensorDescriptor(
    reduceTensorDesc: *mut miopenReduceTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateReduceTensorDescriptor(reduceTensorDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateSeqTensorDescriptor`].
pub unsafe fn miopenCreateSeqTensorDescriptor(
    tensorDesc: *mut miopenSeqTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateSeqTensorDescriptor(tensorDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateSoftmaxDescriptor`].
pub unsafe fn miopenCreateSoftmaxDescriptor(
    softmaxDesc: *mut miopenSoftmaxDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateSoftmaxDescriptor(softmaxDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateTensorDescriptor`].
pub unsafe fn miopenCreateTensorDescriptor(
    tensorDesc: *mut miopenTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateTensorDescriptor(tensorDesc) }.result()
}
/// Thin wrapper over [`sys::miopenCreateWithStream`].
pub unsafe fn miopenCreateWithStream(
    handle: *mut miopenHandle_t,
    stream: miopenAcceleratorQueue_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenCreateWithStream(handle, stream) }.result()
}
#[cfg(feature = "dtk-26100")]
/// Thin wrapper over [`sys::miopenDeformAttBackward`].
pub unsafe fn miopenDeformAttBackward(
    handle: miopenHandle_t,
    valueDesc: miopenTensorDescriptor_t,
    value: *const ::std::os::raw::c_void,
    spatialShapesDesc: miopenTensorDescriptor_t,
    spatialShapes: *const ::std::os::raw::c_void,
    levelStartIndexDesc: miopenTensorDescriptor_t,
    levelStartIndex: *const ::std::os::raw::c_void,
    samplingLocationsDesc: miopenTensorDescriptor_t,
    samplingLocations: *const ::std::os::raw::c_void,
    attentionWeightsDesc: miopenTensorDescriptor_t,
    attentionWeights: *const ::std::os::raw::c_void,
    doutputDesc: miopenTensorDescriptor_t,
    doutput: *mut ::std::os::raw::c_void,
    dvalueDesc: miopenTensorDescriptor_t,
    dvalue: *mut ::std::os::raw::c_void,
    dsamplingLocationsDesc: miopenTensorDescriptor_t,
    dsamplingLocations: *mut ::std::os::raw::c_void,
    dattentionWeightsDesc: miopenTensorDescriptor_t,
    dattentionWeights: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenDeformAttBackward(
            handle,
            valueDesc,
            value,
            spatialShapesDesc,
            spatialShapes,
            levelStartIndexDesc,
            levelStartIndex,
            samplingLocationsDesc,
            samplingLocations,
            attentionWeightsDesc,
            attentionWeights,
            doutputDesc,
            doutput,
            dvalueDesc,
            dvalue,
            dsamplingLocationsDesc,
            dsamplingLocations,
            dattentionWeightsDesc,
            dattentionWeights,
            workSpace,
        )
    }
    .result()
}
#[cfg(feature = "dtk-26100")]
/// Thin wrapper over [`sys::miopenDeformAttBackwardGetWorkSpaceSize`].
pub unsafe fn miopenDeformAttBackwardGetWorkSpaceSize(
    handle: miopenHandle_t,
    valueDesc: miopenTensorDescriptor_t,
    spatialShapesDesc: miopenTensorDescriptor_t,
    levelStartIndexDesc: miopenTensorDescriptor_t,
    samplingLocationsDesc: miopenTensorDescriptor_t,
    attentionWeightsDesc: miopenTensorDescriptor_t,
    doutputDesc: miopenTensorDescriptor_t,
    dvalueDesc: miopenTensorDescriptor_t,
    dsamplingLocationsDesc: miopenTensorDescriptor_t,
    dattentionWeightsDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenDeformAttBackwardGetWorkSpaceSize(
            handle,
            valueDesc,
            spatialShapesDesc,
            levelStartIndexDesc,
            samplingLocationsDesc,
            attentionWeightsDesc,
            doutputDesc,
            dvalueDesc,
            dsamplingLocationsDesc,
            dattentionWeightsDesc,
            workSpaceSize,
        )
    }
    .result()
}
#[cfg(feature = "dtk-26100")]
/// Thin wrapper over [`sys::miopenDeformAttForward`].
pub unsafe fn miopenDeformAttForward(
    handle: miopenHandle_t,
    valueDesc: miopenTensorDescriptor_t,
    value: *const ::std::os::raw::c_void,
    spatialShapesDesc: miopenTensorDescriptor_t,
    spatialShapes: *const ::std::os::raw::c_void,
    levelStartIndexDesc: miopenTensorDescriptor_t,
    levelStartIndex: *const ::std::os::raw::c_void,
    samplingLocationsDesc: miopenTensorDescriptor_t,
    samplingLocations: *const ::std::os::raw::c_void,
    attentionWeightsDesc: miopenTensorDescriptor_t,
    attentionWeights: *const ::std::os::raw::c_void,
    outputDesc: miopenTensorDescriptor_t,
    output: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenDeformAttForward(
            handle,
            valueDesc,
            value,
            spatialShapesDesc,
            spatialShapes,
            levelStartIndexDesc,
            levelStartIndex,
            samplingLocationsDesc,
            samplingLocations,
            attentionWeightsDesc,
            attentionWeights,
            outputDesc,
            output,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenDeriveBNTensorDescriptor`].
pub unsafe fn miopenDeriveBNTensorDescriptor(
    derivedBnDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    bn_mode: miopenBatchNormMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDeriveBNTensorDescriptor(derivedBnDesc, xDesc, bn_mode) }.result()
}
/// Thin wrapper over [`sys::miopenDestroy`].
pub unsafe fn miopenDestroy(handle: miopenHandle_t) -> MiopenResult<()> {
    unsafe { sys::miopenDestroy(handle) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyActivationDescriptor`].
pub unsafe fn miopenDestroyActivationDescriptor(
    activDesc: miopenActivationDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyActivationDescriptor(activDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyCTCLossDescriptor`].
pub unsafe fn miopenDestroyCTCLossDescriptor(
    ctcLossDesc: miopenCTCLossDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyCTCLossDescriptor(ctcLossDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyConvolutionDescriptor`].
pub unsafe fn miopenDestroyConvolutionDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyConvolutionDescriptor(convDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyDropoutDescriptor`].
pub unsafe fn miopenDestroyDropoutDescriptor(
    dropoutDesc: miopenDropoutDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyDropoutDescriptor(dropoutDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyFindOptions`].
pub unsafe fn miopenDestroyFindOptions(options: miopenFindOptions_t) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyFindOptions(options) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyFusionPlan`].
pub unsafe fn miopenDestroyFusionPlan(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyFusionPlan(fusePlanDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyLRNDescriptor`].
pub unsafe fn miopenDestroyLRNDescriptor(lrnDesc: miopenLRNDescriptor_t) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyLRNDescriptor(lrnDesc) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::miopenDestroyMhaDescriptor`].
pub unsafe fn miopenDestroyMhaDescriptor(mhaDesc: miopenMhaDescriptor_t) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyMhaDescriptor(mhaDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyOperatorArgs`].
pub unsafe fn miopenDestroyOperatorArgs(args: miopenOperatorArgs_t) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyOperatorArgs(args) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyPoolingDescriptor`].
pub unsafe fn miopenDestroyPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyPoolingDescriptor(poolDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyProblem`].
pub unsafe fn miopenDestroyProblem(problem: miopenProblem_t) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyProblem(problem) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyRNNDescriptor`].
pub unsafe fn miopenDestroyRNNDescriptor(rnnDesc: miopenRNNDescriptor_t) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyRNNDescriptor(rnnDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyReduceTensorDescriptor`].
pub unsafe fn miopenDestroyReduceTensorDescriptor(
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyReduceTensorDescriptor(reduceTensorDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroySeqTensorDescriptor`].
pub unsafe fn miopenDestroySeqTensorDescriptor(
    tensorDesc: miopenSeqTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDestroySeqTensorDescriptor(tensorDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDestroySolution`].
pub unsafe fn miopenDestroySolution(solution: miopenSolution_t) -> MiopenResult<()> {
    unsafe { sys::miopenDestroySolution(solution) }.result()
}
/// Thin wrapper over [`sys::miopenDestroyTensorDescriptor`].
pub unsafe fn miopenDestroyTensorDescriptor(
    tensorDesc: miopenTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenDestroyTensorDescriptor(tensorDesc) }.result()
}
/// Thin wrapper over [`sys::miopenDropoutBackward`].
pub unsafe fn miopenDropoutBackward(
    handle: miopenHandle_t,
    dropoutDesc: miopenDropoutDescriptor_t,
    noise_shape: miopenTensorDescriptor_t,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    reserveSpace: *mut ::std::os::raw::c_void,
    reserveSpaceSizeInBytes: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenDropoutBackward(
            handle,
            dropoutDesc,
            noise_shape,
            dyDesc,
            dy,
            dxDesc,
            dx,
            reserveSpace,
            reserveSpaceSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenDropoutForward`].
pub unsafe fn miopenDropoutForward(
    handle: miopenHandle_t,
    dropoutDesc: miopenDropoutDescriptor_t,
    noise_shape: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    reserveSpace: *mut ::std::os::raw::c_void,
    reserveSpaceSizeInBytes: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenDropoutForward(
            handle,
            dropoutDesc,
            noise_shape,
            xDesc,
            x,
            yDesc,
            y,
            reserveSpace,
            reserveSpaceSizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenDropoutGetReserveSpaceSize`].
pub unsafe fn miopenDropoutGetReserveSpaceSize(
    xDesc: miopenTensorDescriptor_t,
    reserveSpaceSizeInBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenDropoutGetReserveSpaceSize(xDesc, reserveSpaceSizeInBytes) }.result()
}
/// Thin wrapper over [`sys::miopenDropoutGetStatesSize`].
pub unsafe fn miopenDropoutGetStatesSize(
    handle: miopenHandle_t,
    stateSizeInBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenDropoutGetStatesSize(handle, stateSizeInBytes) }.result()
}
/// Thin wrapper over [`sys::miopenEnableProfiling`].
pub unsafe fn miopenEnableProfiling(handle: miopenHandle_t, enable: bool) -> MiopenResult<()> {
    unsafe { sys::miopenEnableProfiling(handle, enable) }.result()
}
/// Thin wrapper over [`sys::miopenExecuteFusionPlan`].
pub unsafe fn miopenExecuteFusionPlan(
    handle: miopenHandle_t,
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    inputDesc: miopenTensorDescriptor_t,
    input: *const ::std::os::raw::c_void,
    outputDesc: miopenTensorDescriptor_t,
    output: *mut ::std::os::raw::c_void,
    args: miopenOperatorArgs_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenExecuteFusionPlan(
            handle,
            fusePlanDesc,
            inputDesc,
            input,
            outputDesc,
            output,
            args,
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
/// Thin wrapper over [`sys::miopenExecuteFusionPlan_v2`].
pub unsafe fn miopenExecuteFusionPlan_v2(
    handle: miopenHandle_t,
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    inputDesc: miopenTensorDescriptor_t,
    input: *const ::std::os::raw::c_void,
    outputDesc: miopenTensorDescriptor_t,
    output: *mut ::std::os::raw::c_void,
    args: miopenOperatorArgs_t,
    workspace: *mut ::std::os::raw::c_void,
    workspaceSize: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenExecuteFusionPlan_v2(
            handle,
            fusePlanDesc,
            inputDesc,
            input,
            outputDesc,
            output,
            args,
            workspace,
            workspaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenFindConvolutionBackwardDataAlgorithm`].
pub unsafe fn miopenFindConvolutionBackwardDataAlgorithm(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    requestAlgoCount: ::std::os::raw::c_int,
    returnedAlgoCount: *mut ::std::os::raw::c_int,
    perfResults: *mut miopenConvAlgoPerf_t,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
    exhaustiveSearch: bool,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenFindConvolutionBackwardDataAlgorithm(
            handle,
            dyDesc,
            dy,
            wDesc,
            w,
            convDesc,
            dxDesc,
            dx,
            requestAlgoCount,
            returnedAlgoCount,
            perfResults,
            workSpace,
            workSpaceSize,
            exhaustiveSearch,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenFindConvolutionBackwardWeightsAlgorithm`].
pub unsafe fn miopenFindConvolutionBackwardWeightsAlgorithm(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    dw: *mut ::std::os::raw::c_void,
    requestAlgoCount: ::std::os::raw::c_int,
    returnedAlgoCount: *mut ::std::os::raw::c_int,
    perfResults: *mut miopenConvAlgoPerf_t,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
    exhaustiveSearch: bool,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenFindConvolutionBackwardWeightsAlgorithm(
            handle,
            dyDesc,
            dy,
            xDesc,
            x,
            convDesc,
            dwDesc,
            dw,
            requestAlgoCount,
            returnedAlgoCount,
            perfResults,
            workSpace,
            workSpaceSize,
            exhaustiveSearch,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenFindConvolutionForwardAlgorithm`].
pub unsafe fn miopenFindConvolutionForwardAlgorithm(
    handle: miopenHandle_t,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    requestAlgoCount: ::std::os::raw::c_int,
    returnedAlgoCount: *mut ::std::os::raw::c_int,
    perfResults: *mut miopenConvAlgoPerf_t,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
    exhaustiveSearch: bool,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenFindConvolutionForwardAlgorithm(
            handle,
            xDesc,
            x,
            wDesc,
            w,
            convDesc,
            yDesc,
            y,
            requestAlgoCount,
            returnedAlgoCount,
            perfResults,
            workSpace,
            workSpaceSize,
            exhaustiveSearch,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenFindSolutions`].
pub unsafe fn miopenFindSolutions(
    handle: miopenHandle_t,
    problem: miopenProblem_t,
    options: miopenFindOptions_t,
    solutions: *mut miopenSolution_t,
    numSolutions: *mut usize,
    maxSolutions: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenFindSolutions(
            handle,
            problem,
            options,
            solutions,
            numSolutions,
            maxSolutions,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenFusionPlanConvolutionGetAlgo`].
pub unsafe fn miopenFusionPlanConvolutionGetAlgo(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    requestAlgoCount: ::std::os::raw::c_int,
    returnedAlgoCount: *mut ::std::os::raw::c_int,
    returnedAlgos: *mut miopenConvFwdAlgorithm_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenFusionPlanConvolutionGetAlgo(
            fusePlanDesc,
            requestAlgoCount,
            returnedAlgoCount,
            returnedAlgos,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenFusionPlanConvolutionSetAlgo`].
pub unsafe fn miopenFusionPlanConvolutionSetAlgo(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    algo: miopenConvFwdAlgorithm_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenFusionPlanConvolutionSetAlgo(fusePlanDesc, algo) }.result()
}
/// Thin wrapper over [`sys::miopenFusionPlanGetOp`].
pub unsafe fn miopenFusionPlanGetOp(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    op_idx: ::std::os::raw::c_int,
    op: *mut miopenFusionOpDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenFusionPlanGetOp(fusePlanDesc, op_idx, op) }.result()
}
/// Thin wrapper over [`sys::miopenFusionPlanGetWorkSpaceSize`].
pub unsafe fn miopenFusionPlanGetWorkSpaceSize(
    handle: miopenHandle_t,
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    workSpaceSize: *mut usize,
    algo: miopenConvFwdAlgorithm_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenFusionPlanGetWorkSpaceSize(handle, fusePlanDesc, workSpaceSize, algo) }
        .result()
}
/// Thin wrapper over [`sys::miopenGet2dPoolingDescriptor`].
pub unsafe fn miopenGet2dPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
    mode: *mut miopenPoolingMode_t,
    windowHeight: *mut ::std::os::raw::c_int,
    windowWidth: *mut ::std::os::raw::c_int,
    pad_h: *mut ::std::os::raw::c_int,
    pad_w: *mut ::std::os::raw::c_int,
    stride_h: *mut ::std::os::raw::c_int,
    stride_w: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGet2dPoolingDescriptor(
            poolDesc,
            mode,
            windowHeight,
            windowWidth,
            pad_h,
            pad_w,
            stride_h,
            stride_w,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGet4dTensorDescriptor`].
pub unsafe fn miopenGet4dTensorDescriptor(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: *mut miopenDataType_t,
    n: *mut ::std::os::raw::c_int,
    c: *mut ::std::os::raw::c_int,
    h: *mut ::std::os::raw::c_int,
    w: *mut ::std::os::raw::c_int,
    nStride: *mut ::std::os::raw::c_int,
    cStride: *mut ::std::os::raw::c_int,
    hStride: *mut ::std::os::raw::c_int,
    wStride: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGet4dTensorDescriptor(
            tensorDesc, dataType, n, c, h, w, nStride, cStride, hStride, wStride,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetActivationDescriptor`].
pub unsafe fn miopenGetActivationDescriptor(
    activDesc: miopenActivationDescriptor_t,
    mode: *mut miopenActivationMode_t,
    activAlpha: *mut f64,
    activBeta: *mut f64,
    activGamma: *mut f64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetActivationDescriptor(activDesc, mode, activAlpha, activBeta, activGamma)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetCTCLossDescriptor`].
pub unsafe fn miopenGetCTCLossDescriptor(
    ctcLossDesc: miopenCTCLossDescriptor_t,
    dataType: *mut miopenDataType_t,
    blank_label_id: *mut ::std::os::raw::c_int,
    apply_softmax_layer: *mut bool,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetCTCLossDescriptor(ctcLossDesc, dataType, blank_label_id, apply_softmax_layer)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetCTCLossWorkspaceSize`].
pub unsafe fn miopenGetCTCLossWorkspaceSize(
    handle: miopenHandle_t,
    probsDesc: miopenTensorDescriptor_t,
    gradientsDesc: miopenTensorDescriptor_t,
    labels: *const ::std::os::raw::c_int,
    labelLengths: *const ::std::os::raw::c_int,
    inputLengths: *const ::std::os::raw::c_int,
    algo: miopenCTCLossAlgo_t,
    ctcLossDesc: miopenCTCLossDescriptor_t,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetCTCLossWorkspaceSize(
            handle,
            probsDesc,
            gradientsDesc,
            labels,
            labelLengths,
            inputLengths,
            algo,
            ctcLossDesc,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetConvolutionAttribute`].
pub unsafe fn miopenGetConvolutionAttribute(
    convDesc: miopenConvolutionDescriptor_t,
    attr: miopenConvolutionAttrib_t,
    value: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetConvolutionAttribute(convDesc, attr, value) }.result()
}
/// Thin wrapper over [`sys::miopenGetConvolutionDescriptor`].
pub unsafe fn miopenGetConvolutionDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
    c_mode: *mut miopenConvolutionMode_t,
    pad_h: *mut ::std::os::raw::c_int,
    pad_w: *mut ::std::os::raw::c_int,
    stride_h: *mut ::std::os::raw::c_int,
    stride_w: *mut ::std::os::raw::c_int,
    dilation_h: *mut ::std::os::raw::c_int,
    dilation_w: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetConvolutionDescriptor(
            convDesc, c_mode, pad_h, pad_w, stride_h, stride_w, dilation_h, dilation_w,
        )
    }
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
/// Thin wrapper over [`sys::miopenGetConvolutionFindMode`].
pub unsafe fn miopenGetConvolutionFindMode(
    convDesc: miopenConvolutionDescriptor_t,
    findMode: *mut miopenConvolutionFindMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetConvolutionFindMode(convDesc, findMode) }.result()
}
/// Thin wrapper over [`sys::miopenGetConvolutionForwardOutputDim`].
pub unsafe fn miopenGetConvolutionForwardOutputDim(
    convDesc: miopenConvolutionDescriptor_t,
    inputTensorDesc: miopenTensorDescriptor_t,
    filterDesc: miopenTensorDescriptor_t,
    n: *mut ::std::os::raw::c_int,
    c: *mut ::std::os::raw::c_int,
    h: *mut ::std::os::raw::c_int,
    w: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetConvolutionForwardOutputDim(convDesc, inputTensorDesc, filterDesc, n, c, h, w)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetConvolutionGroupCount`].
pub unsafe fn miopenGetConvolutionGroupCount(
    convDesc: miopenConvolutionDescriptor_t,
    groupCount: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetConvolutionGroupCount(convDesc, groupCount) }.result()
}
/// Thin wrapper over [`sys::miopenGetConvolutionNdDescriptor`].
pub unsafe fn miopenGetConvolutionNdDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
    requestedSpatialDim: ::std::os::raw::c_int,
    spatialDim: *mut ::std::os::raw::c_int,
    padA: *mut ::std::os::raw::c_int,
    strideA: *mut ::std::os::raw::c_int,
    dilationA: *mut ::std::os::raw::c_int,
    c_mode: *mut miopenConvolutionMode_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetConvolutionNdDescriptor(
            convDesc,
            requestedSpatialDim,
            spatialDim,
            padA,
            strideA,
            dilationA,
            c_mode,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetConvolutionNdForwardOutputDim`].
pub unsafe fn miopenGetConvolutionNdForwardOutputDim(
    convDesc: miopenConvolutionDescriptor_t,
    inputTensorDesc: miopenTensorDescriptor_t,
    filterDesc: miopenTensorDescriptor_t,
    nDim: *mut ::std::os::raw::c_int,
    outputTensorDimA: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetConvolutionNdForwardOutputDim(
            convDesc,
            inputTensorDesc,
            filterDesc,
            nDim,
            outputTensorDimA,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetConvolutionSpatialDim`].
pub unsafe fn miopenGetConvolutionSpatialDim(
    convDesc: miopenConvolutionDescriptor_t,
    spatialDim: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetConvolutionSpatialDim(convDesc, spatialDim) }.result()
}
/// Thin wrapper over [`sys::miopenGetDropoutDescriptor`].
pub unsafe fn miopenGetDropoutDescriptor(
    dropoutDesc: miopenDropoutDescriptor_t,
    handle: miopenHandle_t,
    dropout: *mut f32,
    states: *mut *mut ::std::os::raw::c_void,
    seed: *mut ::std::os::raw::c_ulonglong,
    use_mask: *mut bool,
    state_evo: *mut bool,
    rng_mode: *mut miopenRNGType_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetDropoutDescriptor(
            dropoutDesc,
            handle,
            dropout,
            states,
            seed,
            use_mask,
            state_evo,
            rng_mode,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetErrorString`].
pub unsafe fn miopenGetErrorString(error: miopenStatus_t) -> *const ::std::os::raw::c_char {
    unsafe { sys::miopenGetErrorString(error) }
}
/// Thin wrapper over [`sys::miopenGetKernelTime`].
pub unsafe fn miopenGetKernelTime(handle: miopenHandle_t, time: *mut f32) -> MiopenResult<()> {
    unsafe { sys::miopenGetKernelTime(handle, time) }.result()
}
/// Thin wrapper over [`sys::miopenGetLRNDescriptor`].
pub unsafe fn miopenGetLRNDescriptor(
    lrnDesc: miopenLRNDescriptor_t,
    mode: *mut miopenLRNMode_t,
    lrnN: *mut ::std::os::raw::c_uint,
    lrnAlpha: *mut f64,
    lrnBeta: *mut f64,
    lrnK: *mut f64,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetLRNDescriptor(lrnDesc, mode, lrnN, lrnAlpha, lrnBeta, lrnK) }.result()
}
/// Thin wrapper over [`sys::miopenGetMhaDescriptor`].
pub unsafe fn miopenGetMhaDescriptor(
    mhaDesc: miopenMhaDescriptor_t,
    scale: *mut f32,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetMhaDescriptor(mhaDesc, scale) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::miopenGetMoeScatterDynamicQuantForwardWorkspaceSize`].
pub unsafe fn miopenGetMoeScatterDynamicQuantForwardWorkspaceSize(
    handle: miopenHandle_t,
    hiddenStatesDesc: miopenTensorDescriptor_t,
    selectExpertsDesc: miopenTensorDescriptor_t,
    moeWeightsDesc: miopenTensorDescriptor_t,
    smoothScaleDesc: miopenTensorDescriptor_t,
    associateTokenIdsDesc: miopenTensorDescriptor_t,
    scatterTokensDesc: miopenTensorDescriptor_t,
    tokenScaleDesc: miopenTensorDescriptor_t,
    expertTokensDesc: miopenTensorDescriptor_t,
    expertTokenStartDesc: miopenTensorDescriptor_t,
    tokenOffsetDesc: miopenTensorDescriptor_t,
    expert_start_idx: ::std::os::raw::c_int,
    expert_end_idx: ::std::os::raw::c_int,
    num_shared_experts: ::std::os::raw::c_int,
    shared_tokens_offset: ::std::os::raw::c_int,
    shared_tokens_per_rank: ::std::os::raw::c_int,
    num_tokens: ::std::os::raw::c_int,
    sizeInBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetMoeScatterDynamicQuantForwardWorkspaceSize(
            handle,
            hiddenStatesDesc,
            selectExpertsDesc,
            moeWeightsDesc,
            smoothScaleDesc,
            associateTokenIdsDesc,
            scatterTokensDesc,
            tokenScaleDesc,
            expertTokensDesc,
            expertTokenStartDesc,
            tokenOffsetDesc,
            expert_start_idx,
            expert_end_idx,
            num_shared_experts,
            shared_tokens_offset,
            shared_tokens_per_rank,
            num_tokens,
            sizeInBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetNdPoolingDescriptor`].
pub unsafe fn miopenGetNdPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
    nbDimsRequested: ::std::os::raw::c_int,
    mode: *mut miopenPoolingMode_t,
    nbDims: *mut ::std::os::raw::c_int,
    windowDimA: *mut ::std::os::raw::c_int,
    padA: *mut ::std::os::raw::c_int,
    stridesA: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetNdPoolingDescriptor(
            poolDesc,
            nbDimsRequested,
            mode,
            nbDims,
            windowDimA,
            padA,
            stridesA,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetPoolingForwardOutputDim`].
pub unsafe fn miopenGetPoolingForwardOutputDim(
    poolDesc: miopenPoolingDescriptor_t,
    tensorDesc: miopenTensorDescriptor_t,
    n: *mut ::std::os::raw::c_int,
    c: *mut ::std::os::raw::c_int,
    h: *mut ::std::os::raw::c_int,
    w: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetPoolingForwardOutputDim(poolDesc, tensorDesc, n, c, h, w) }.result()
}
/// Thin wrapper over [`sys::miopenGetPoolingIndexType`].
pub unsafe fn miopenGetPoolingIndexType(
    poolDesc: miopenPoolingDescriptor_t,
    index_type: *mut miopenIndexType_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetPoolingIndexType(poolDesc, index_type) }.result()
}
/// Thin wrapper over [`sys::miopenGetPoolingNdForwardOutputDim`].
pub unsafe fn miopenGetPoolingNdForwardOutputDim(
    poolDesc: miopenPoolingDescriptor_t,
    tensorDesc: miopenTensorDescriptor_t,
    dims: ::std::os::raw::c_int,
    tensorDimArr: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetPoolingNdForwardOutputDim(poolDesc, tensorDesc, dims, tensorDimArr) }
        .result()
}
/// Thin wrapper over [`sys::miopenGetPoolingWorkSpaceIndexMode`].
pub unsafe fn miopenGetPoolingWorkSpaceIndexMode(
    poolDesc: miopenPoolingDescriptor_t,
    workspace_index: *mut miopenPoolingWorkspaceIndexMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetPoolingWorkSpaceIndexMode(poolDesc, workspace_index) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::miopenGetRNNCalculationStyle`].
pub unsafe fn miopenGetRNNCalculationStyle(
    rnnDesc: miopenRNNDescriptor_t,
    calMode: *mut miopenRNNCalculationStyle_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNCalculationStyle(rnnDesc, calMode) }.result()
}
/// Thin wrapper over [`sys::miopenGetRNNDataSeqTensorDescriptor`].
pub unsafe fn miopenGetRNNDataSeqTensorDescriptor(
    seqTensorDesc: miopenSeqTensorDescriptor_t,
    dataType: *mut miopenDataType_t,
    layout: *mut miopenRNNBaseLayout_t,
    maxSequenceLen: *mut ::std::os::raw::c_int,
    batchSize: *mut ::std::os::raw::c_int,
    vectorSize: *mut ::std::os::raw::c_int,
    sequenceLenArrayLimit: ::std::os::raw::c_int,
    sequenceLenArray: *mut ::std::os::raw::c_int,
    paddingMarker: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetRNNDataSeqTensorDescriptor(
            seqTensorDesc,
            dataType,
            layout,
            maxSequenceLen,
            batchSize,
            vectorSize,
            sequenceLenArrayLimit,
            sequenceLenArray,
            paddingMarker,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetRNNDescriptor`].
pub unsafe fn miopenGetRNNDescriptor(
    rnnDesc: miopenRNNDescriptor_t,
    rnnMode: *mut miopenRNNMode_t,
    algoMode: *mut miopenRNNAlgo_t,
    inputMode: *mut miopenRNNInputMode_t,
    dirMode: *mut miopenRNNDirectionMode_t,
    biasMode: *mut miopenRNNBiasMode_t,
    hiddenSize: *mut ::std::os::raw::c_int,
    layer: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetRNNDescriptor(
            rnnDesc, rnnMode, algoMode, inputMode, dirMode, biasMode, hiddenSize, layer,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetRNNDescriptor_V2`].
pub unsafe fn miopenGetRNNDescriptor_V2(
    rnnDesc: miopenRNNDescriptor_t,
    hiddenSize: *mut ::std::os::raw::c_int,
    layer: *mut ::std::os::raw::c_int,
    dropoutDesc: *mut miopenDropoutDescriptor_t,
    inputMode: *mut miopenRNNInputMode_t,
    dirMode: *mut miopenRNNDirectionMode_t,
    rnnMode: *mut miopenRNNMode_t,
    biasMode: *mut miopenRNNBiasMode_t,
    algoMode: *mut miopenRNNAlgo_t,
    dataType: *mut miopenDataType_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetRNNDescriptor_V2(
            rnnDesc,
            hiddenSize,
            layer,
            dropoutDesc,
            inputMode,
            dirMode,
            rnnMode,
            biasMode,
            algoMode,
            dataType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetRNNHiddenTensorSize`].
pub unsafe fn miopenGetRNNHiddenTensorSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    seqLen: ::std::os::raw::c_int,
    xDesc: *mut miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNHiddenTensorSize(handle, rnnDesc, seqLen, xDesc, numBytes) }.result()
}
/// Thin wrapper over [`sys::miopenGetRNNInputTensorSize`].
pub unsafe fn miopenGetRNNInputTensorSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    seqLen: ::std::os::raw::c_int,
    xDesc: *mut miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNInputTensorSize(handle, rnnDesc, seqLen, xDesc, numBytes) }.result()
}
/// Thin wrapper over [`sys::miopenGetRNNLayerBias`].
pub unsafe fn miopenGetRNNLayerBias(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    biasID: ::std::os::raw::c_int,
    biasDesc: miopenTensorDescriptor_t,
    layerBias: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetRNNLayerBias(
            handle, rnnDesc, layer, xDesc, wDesc, w, biasID, biasDesc, layerBias,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetRNNLayerBiasOffset`].
pub unsafe fn miopenGetRNNLayerBiasOffset(
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    biasID: ::std::os::raw::c_int,
    biasDesc: miopenTensorDescriptor_t,
    layerBiasOffset: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetRNNLayerBiasOffset(rnnDesc, layer, xDesc, biasID, biasDesc, layerBiasOffset)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetRNNLayerBiasSize`].
pub unsafe fn miopenGetRNNLayerBiasSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    biasID: ::std::os::raw::c_int,
    numBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNLayerBiasSize(handle, rnnDesc, layer, biasID, numBytes) }.result()
}
/// Thin wrapper over [`sys::miopenGetRNNLayerParam`].
pub unsafe fn miopenGetRNNLayerParam(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    paramID: ::std::os::raw::c_int,
    paramDesc: miopenTensorDescriptor_t,
    layerParam: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetRNNLayerParam(
            handle, rnnDesc, layer, xDesc, wDesc, w, paramID, paramDesc, layerParam,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetRNNLayerParamOffset`].
pub unsafe fn miopenGetRNNLayerParamOffset(
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    paramID: ::std::os::raw::c_int,
    paramDesc: miopenTensorDescriptor_t,
    layerParamOffset: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetRNNLayerParamOffset(
            rnnDesc,
            layer,
            xDesc,
            paramID,
            paramDesc,
            layerParamOffset,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetRNNLayerParamSize`].
pub unsafe fn miopenGetRNNLayerParamSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    paramID: ::std::os::raw::c_int,
    numBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNLayerParamSize(handle, rnnDesc, layer, xDesc, paramID, numBytes) }
        .result()
}
/// Thin wrapper over [`sys::miopenGetRNNPaddingMode`].
pub unsafe fn miopenGetRNNPaddingMode(
    rnnDesc: miopenRNNDescriptor_t,
    paddingMode: *mut miopenRNNPaddingMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNPaddingMode(rnnDesc, paddingMode) }.result()
}
/// Thin wrapper over [`sys::miopenGetRNNParamsDescriptor`].
pub unsafe fn miopenGetRNNParamsDescriptor(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    dtype: miopenDataType_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNParamsDescriptor(handle, rnnDesc, xDesc, wDesc, dtype) }.result()
}
/// Thin wrapper over [`sys::miopenGetRNNParamsSize`].
pub unsafe fn miopenGetRNNParamsSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    numBytes: *mut usize,
    dtype: miopenDataType_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNParamsSize(handle, rnnDesc, xDesc, numBytes, dtype) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::miopenGetRNNProjectionLayers`].
pub unsafe fn miopenGetRNNProjectionLayers(
    rnnDesc: miopenRNNDescriptor_t,
    recProjSize: *mut ::std::os::raw::c_int,
    outProjSize: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNProjectionLayers(rnnDesc, recProjSize, outProjSize) }.result()
}
/// Thin wrapper over [`sys::miopenGetRNNTempSpaceSizes`].
pub unsafe fn miopenGetRNNTempSpaceSizes(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    xDesc: miopenSeqTensorDescriptor_t,
    fwdMode: miopenRNNFWDMode_t,
    workSpaceSize: *mut usize,
    reserveSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetRNNTempSpaceSizes(
            handle,
            rnnDesc,
            xDesc,
            fwdMode,
            workSpaceSize,
            reserveSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetRNNTrainingReserveSize`].
pub unsafe fn miopenGetRNNTrainingReserveSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    sequenceLen: ::std::os::raw::c_int,
    xDesc: *const miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNTrainingReserveSize(handle, rnnDesc, sequenceLen, xDesc, numBytes) }
        .result()
}
/// Thin wrapper over [`sys::miopenGetRNNWorkspaceSize`].
pub unsafe fn miopenGetRNNWorkspaceSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    sequenceLen: ::std::os::raw::c_int,
    xDesc: *const miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetRNNWorkspaceSize(handle, rnnDesc, sequenceLen, xDesc, numBytes) }
        .result()
}
/// Thin wrapper over [`sys::miopenGetReduceTensorDescriptor`].
pub unsafe fn miopenGetReduceTensorDescriptor(
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
    reduceTensorOp: *mut miopenReduceTensorOp_t,
    reduceTensorCompType: *mut miopenDataType_t,
    reduceTensorNanOpt: *mut miopenNanPropagation_t,
    reduceTensorIndices: *mut miopenReduceTensorIndices_t,
    reduceTensorIndicesType: *mut miopenIndicesType_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetReduceTensorDescriptor(
            reduceTensorDesc,
            reduceTensorOp,
            reduceTensorCompType,
            reduceTensorNanOpt,
            reduceTensorIndices,
            reduceTensorIndicesType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetReductionIndicesSize`].
pub unsafe fn miopenGetReductionIndicesSize(
    handle: miopenHandle_t,
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
    aDesc: miopenTensorDescriptor_t,
    cDesc: miopenTensorDescriptor_t,
    sizeInBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetReductionIndicesSize(handle, reduceTensorDesc, aDesc, cDesc, sizeInBytes)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetReductionWorkspaceSize`].
pub unsafe fn miopenGetReductionWorkspaceSize(
    handle: miopenHandle_t,
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
    aDesc: miopenTensorDescriptor_t,
    cDesc: miopenTensorDescriptor_t,
    sizeInBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenGetReductionWorkspaceSize(handle, reduceTensorDesc, aDesc, cDesc, sizeInBytes)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenGetSoftmaxDescriptor`].
pub unsafe fn miopenGetSoftmaxDescriptor(
    softmaxDesc: miopenSoftmaxDescriptor_t,
    alpha: *mut f32,
    beta: *mut f32,
    algorithm: *mut miopenSoftmaxAlgorithm_t,
    mode: *mut miopenSoftmaxMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetSoftmaxDescriptor(softmaxDesc, alpha, beta, algorithm, mode) }.result()
}
/// Thin wrapper over [`sys::miopenGetSolutionSize`].
pub unsafe fn miopenGetSolutionSize(
    solution: miopenSolution_t,
    size: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetSolutionSize(solution, size) }.result()
}
/// Thin wrapper over [`sys::miopenGetSolutionSolverId`].
pub unsafe fn miopenGetSolutionSolverId(
    solution: miopenSolution_t,
    solverId: *mut u64,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetSolutionSolverId(solution, solverId) }.result()
}
/// Thin wrapper over [`sys::miopenGetSolutionTime`].
pub unsafe fn miopenGetSolutionTime(
    solution: miopenSolution_t,
    time: *mut f32,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetSolutionTime(solution, time) }.result()
}
/// Thin wrapper over [`sys::miopenGetSolutionWorkspaceSize`].
pub unsafe fn miopenGetSolutionWorkspaceSize(
    solution: miopenSolution_t,
    workspaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetSolutionWorkspaceSize(solution, workspaceSize) }.result()
}
/// Thin wrapper over [`sys::miopenGetSolverIdConvAlgorithm`].
pub unsafe fn miopenGetSolverIdConvAlgorithm(
    solverId: u64,
    result: *mut miopenConvAlgorithm_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetSolverIdConvAlgorithm(solverId, result) }.result()
}
/// Thin wrapper over [`sys::miopenGetStream`].
pub unsafe fn miopenGetStream(
    handle: miopenHandle_t,
    streamID: *mut miopenAcceleratorQueue_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetStream(handle, streamID) }.result()
}
/// Thin wrapper over [`sys::miopenGetTensorDescriptor`].
pub unsafe fn miopenGetTensorDescriptor(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: *mut miopenDataType_t,
    dimsA: *mut ::std::os::raw::c_int,
    stridesA: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetTensorDescriptor(tensorDesc, dataType, dimsA, stridesA) }.result()
}
/// Thin wrapper over [`sys::miopenGetTensorDescriptorSize`].
pub unsafe fn miopenGetTensorDescriptorSize(
    tensorDesc: miopenTensorDescriptor_t,
    size: *mut ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetTensorDescriptorSize(tensorDesc, size) }.result()
}
/// Thin wrapper over [`sys::miopenGetTensorNumBytes`].
pub unsafe fn miopenGetTensorNumBytes(
    tensorDesc: miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetTensorNumBytes(tensorDesc, numBytes) }.result()
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::miopenGetTuningPolicy`].
pub unsafe fn miopenGetTuningPolicy(
    handle: miopenHandle_t,
    value: *mut miopenTuningPolicy_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetTuningPolicy(handle, value) }.result()
}
/// Thin wrapper over [`sys::miopenGetVersion`].
pub unsafe fn miopenGetVersion(
    major: *mut usize,
    minor: *mut usize,
    patch: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenGetVersion(major, minor, patch) }.result()
}
/// Thin wrapper over [`sys::miopenInitConvolutionDescriptor`].
pub unsafe fn miopenInitConvolutionDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
    c_mode: miopenConvolutionMode_t,
    pad_h: ::std::os::raw::c_int,
    pad_w: ::std::os::raw::c_int,
    stride_h: ::std::os::raw::c_int,
    stride_w: ::std::os::raw::c_int,
    dilation_h: ::std::os::raw::c_int,
    dilation_w: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenInitConvolutionDescriptor(
            convDesc, c_mode, pad_h, pad_w, stride_h, stride_w, dilation_h, dilation_w,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenInitConvolutionNdDescriptor`].
pub unsafe fn miopenInitConvolutionNdDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
    spatialDim: ::std::os::raw::c_int,
    padA: *const ::std::os::raw::c_int,
    strideA: *const ::std::os::raw::c_int,
    dilationA: *const ::std::os::raw::c_int,
    c_mode: miopenConvolutionMode_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenInitConvolutionNdDescriptor(
            convDesc, spatialDim, padA, strideA, dilationA, c_mode,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenLRNBackward`].
pub unsafe fn miopenLRNBackward(
    handle: miopenHandle_t,
    lrnDesc: miopenLRNDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    workSpace: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenLRNBackward(
            handle, lrnDesc, alpha, yDesc, y, dyDesc, dy, xDesc, x, beta, dxDesc, dx, workSpace,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenLRNForward`].
pub unsafe fn miopenLRNForward(
    handle: miopenHandle_t,
    lrnDesc: miopenLRNDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    do_backward: bool,
    workSpace: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenLRNForward(
            handle,
            lrnDesc,
            alpha,
            xDesc,
            x,
            beta,
            yDesc,
            y,
            do_backward,
            workSpace,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenLRNGetWorkSpaceSize`].
pub unsafe fn miopenLRNGetWorkSpaceSize(
    yDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenLRNGetWorkSpaceSize(yDesc, workSpaceSize) }.result()
}
/// Thin wrapper over [`sys::miopenLoadSolution`].
pub unsafe fn miopenLoadSolution(
    solution: *mut miopenSolution_t,
    data: *const ::std::os::raw::c_char,
    size: usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenLoadSolution(solution, data, size) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::miopenMoeScatterDynamicQuantForward`].
pub unsafe fn miopenMoeScatterDynamicQuantForward(
    handle: miopenHandle_t,
    hiddenStatesDesc: miopenTensorDescriptor_t,
    hiddenStates: *const ::std::os::raw::c_void,
    selectExpertsDesc: miopenTensorDescriptor_t,
    selectExperts: *const ::std::os::raw::c_void,
    moeWeightsDesc: miopenTensorDescriptor_t,
    moeWeights: *const ::std::os::raw::c_void,
    smoothScaleDesc: miopenTensorDescriptor_t,
    smoothScale: *const ::std::os::raw::c_void,
    associateTokenIdsDesc: miopenTensorDescriptor_t,
    associateTokenIds: *const ::std::os::raw::c_void,
    scatterTokensDesc: miopenTensorDescriptor_t,
    scatterTokens: *mut ::std::os::raw::c_void,
    tokenScaleDesc: miopenTensorDescriptor_t,
    tokenScale: *mut ::std::os::raw::c_void,
    expertTokensDesc: miopenTensorDescriptor_t,
    expertTokens: *mut ::std::os::raw::c_void,
    expertTokenStartDesc: miopenTensorDescriptor_t,
    expertTokenStart: *mut ::std::os::raw::c_void,
    tokenOffsetDesc: miopenTensorDescriptor_t,
    tokenOffset: *mut ::std::os::raw::c_void,
    expert_start_idx: ::std::os::raw::c_int,
    expert_end_idx: ::std::os::raw::c_int,
    num_shared_experts: ::std::os::raw::c_int,
    shared_tokens_offset: ::std::os::raw::c_int,
    shared_tokens_per_rank: ::std::os::raw::c_int,
    num_tokens: ::std::os::raw::c_int,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenMoeScatterDynamicQuantForward(
            handle,
            hiddenStatesDesc,
            hiddenStates,
            selectExpertsDesc,
            selectExperts,
            moeWeightsDesc,
            moeWeights,
            smoothScaleDesc,
            smoothScale,
            associateTokenIdsDesc,
            associateTokenIds,
            scatterTokensDesc,
            scatterTokens,
            tokenScaleDesc,
            tokenScale,
            expertTokensDesc,
            expertTokens,
            expertTokenStartDesc,
            expertTokenStart,
            tokenOffsetDesc,
            tokenOffset,
            expert_start_idx,
            expert_end_idx,
            num_shared_experts,
            shared_tokens_offset,
            shared_tokens_per_rank,
            num_tokens,
            workSpace,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenOpTensor`].
pub unsafe fn miopenOpTensor(
    handle: miopenHandle_t,
    tensorOp: miopenTensorOp_t,
    alpha1: *const ::std::os::raw::c_void,
    aDesc: miopenTensorDescriptor_t,
    A: *const ::std::os::raw::c_void,
    alpha2: *const ::std::os::raw::c_void,
    bDesc: miopenTensorDescriptor_t,
    B: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    cDesc: miopenTensorDescriptor_t,
    C: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenOpTensor(
            handle, tensorOp, alpha1, aDesc, A, alpha2, bDesc, B, beta, cDesc, C,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenPoolingBackward`].
pub unsafe fn miopenPoolingBackward(
    handle: miopenHandle_t,
    poolDesc: miopenPoolingDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenPoolingBackward(
            handle, poolDesc, alpha, yDesc, y, dyDesc, dy, xDesc, x, beta, dxDesc, dx, workSpace,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenPoolingForward`].
pub unsafe fn miopenPoolingForward(
    handle: miopenHandle_t,
    poolDesc: miopenPoolingDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    do_backward: bool,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceSize: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenPoolingForward(
            handle,
            poolDesc,
            alpha,
            xDesc,
            x,
            beta,
            yDesc,
            y,
            do_backward,
            workSpace,
            workSpaceSize,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenPoolingGetWorkSpaceSize`].
pub unsafe fn miopenPoolingGetWorkSpaceSize(
    yDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenPoolingGetWorkSpaceSize(yDesc, workSpaceSize) }.result()
}
/// Thin wrapper over [`sys::miopenPoolingGetWorkSpaceSizeV2`].
pub unsafe fn miopenPoolingGetWorkSpaceSizeV2(
    poolDesc: miopenPoolingDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenPoolingGetWorkSpaceSizeV2(poolDesc, yDesc, workSpaceSize) }.result()
}
/// Thin wrapper over [`sys::miopenRNNBackwardData`].
pub unsafe fn miopenRNNBackwardData(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    sequenceLen: ::std::os::raw::c_int,
    yDesc: *const miopenTensorDescriptor_t,
    y: *const ::std::os::raw::c_void,
    dyDesc: *const miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    dhyDesc: miopenTensorDescriptor_t,
    dhy: *const ::std::os::raw::c_void,
    dcyDesc: miopenTensorDescriptor_t,
    dcy: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    hxDesc: miopenTensorDescriptor_t,
    hx: *const ::std::os::raw::c_void,
    cxDesc: miopenTensorDescriptor_t,
    cx: *const ::std::os::raw::c_void,
    dxDesc: *const miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    dhxDesc: miopenTensorDescriptor_t,
    dhx: *mut ::std::os::raw::c_void,
    dcxDesc: miopenTensorDescriptor_t,
    dcx: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceNumBytes: usize,
    reserveSpace: *mut ::std::os::raw::c_void,
    reserveSpaceNumBytes: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenRNNBackwardData(
            handle,
            rnnDesc,
            sequenceLen,
            yDesc,
            y,
            dyDesc,
            dy,
            dhyDesc,
            dhy,
            dcyDesc,
            dcy,
            wDesc,
            w,
            hxDesc,
            hx,
            cxDesc,
            cx,
            dxDesc,
            dx,
            dhxDesc,
            dhx,
            dcxDesc,
            dcx,
            workSpace,
            workSpaceNumBytes,
            reserveSpace,
            reserveSpaceNumBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenRNNBackwardSeqData`].
pub unsafe fn miopenRNNBackwardSeqData(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    yDesc: miopenSeqTensorDescriptor_t,
    y: *const ::std::os::raw::c_void,
    dy: *const ::std::os::raw::c_void,
    hDesc: miopenTensorDescriptor_t,
    hx: *const ::std::os::raw::c_void,
    dhy: *const ::std::os::raw::c_void,
    dhx: *mut ::std::os::raw::c_void,
    cDesc: miopenTensorDescriptor_t,
    cx: *const ::std::os::raw::c_void,
    dcy: *const ::std::os::raw::c_void,
    dcx: *mut ::std::os::raw::c_void,
    xDesc: miopenSeqTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    w: *const ::std::os::raw::c_void,
    weightSpaceSize: usize,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceNumBytes: usize,
    reserveSpace: *mut ::std::os::raw::c_void,
    reserveSpaceNumBytes: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenRNNBackwardSeqData(
            handle,
            rnnDesc,
            yDesc,
            y,
            dy,
            hDesc,
            hx,
            dhy,
            dhx,
            cDesc,
            cx,
            dcy,
            dcx,
            xDesc,
            dx,
            w,
            weightSpaceSize,
            workSpace,
            workSpaceNumBytes,
            reserveSpace,
            reserveSpaceNumBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenRNNBackwardWeights`].
pub unsafe fn miopenRNNBackwardWeights(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    sequenceLen: ::std::os::raw::c_int,
    xDesc: *const miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    hxDesc: miopenTensorDescriptor_t,
    hx: *const ::std::os::raw::c_void,
    yDesc: *const miopenTensorDescriptor_t,
    y: *const ::std::os::raw::c_void,
    dwDesc: miopenTensorDescriptor_t,
    dw: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceNumBytes: usize,
    reserveSpace: *const ::std::os::raw::c_void,
    reserveSpaceNumBytes: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenRNNBackwardWeights(
            handle,
            rnnDesc,
            sequenceLen,
            xDesc,
            x,
            hxDesc,
            hx,
            yDesc,
            y,
            dwDesc,
            dw,
            workSpace,
            workSpaceNumBytes,
            reserveSpace,
            reserveSpaceNumBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenRNNBackwardWeightsSeqTensor`].
pub unsafe fn miopenRNNBackwardWeightsSeqTensor(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    xDesc: miopenSeqTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    hDesc: miopenTensorDescriptor_t,
    hx: *const ::std::os::raw::c_void,
    yDesc: miopenSeqTensorDescriptor_t,
    y: *const ::std::os::raw::c_void,
    dw: *mut ::std::os::raw::c_void,
    weightSpaceSize: usize,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceNumBytes: usize,
    reserveSpace: *const ::std::os::raw::c_void,
    reserveSpaceNumBytes: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenRNNBackwardWeightsSeqTensor(
            handle,
            rnnDesc,
            xDesc,
            x,
            hDesc,
            hx,
            yDesc,
            y,
            dw,
            weightSpaceSize,
            workSpace,
            workSpaceNumBytes,
            reserveSpace,
            reserveSpaceNumBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenRNNForward`].
pub unsafe fn miopenRNNForward(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    fwdMode: miopenRNNFWDMode_t,
    xDesc: miopenSeqTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    hDesc: miopenTensorDescriptor_t,
    hx: *const ::std::os::raw::c_void,
    hy: *mut ::std::os::raw::c_void,
    cDesc: miopenTensorDescriptor_t,
    cx: *const ::std::os::raw::c_void,
    cy: *mut ::std::os::raw::c_void,
    yDesc: miopenSeqTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    w: *const ::std::os::raw::c_void,
    weightSpaceSize: usize,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceNumBytes: usize,
    reserveSpace: *mut ::std::os::raw::c_void,
    reserveSpaceNumBytes: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenRNNForward(
            handle,
            rnnDesc,
            fwdMode,
            xDesc,
            x,
            hDesc,
            hx,
            hy,
            cDesc,
            cx,
            cy,
            yDesc,
            y,
            w,
            weightSpaceSize,
            workSpace,
            workSpaceNumBytes,
            reserveSpace,
            reserveSpaceNumBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenRNNForwardInference`].
pub unsafe fn miopenRNNForwardInference(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    sequenceLen: ::std::os::raw::c_int,
    xDesc: *const miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    hxDesc: miopenTensorDescriptor_t,
    hx: *const ::std::os::raw::c_void,
    cxDesc: miopenTensorDescriptor_t,
    cx: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    yDesc: *const miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    hyDesc: miopenTensorDescriptor_t,
    hy: *mut ::std::os::raw::c_void,
    cyDesc: miopenTensorDescriptor_t,
    cy: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceNumBytes: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenRNNForwardInference(
            handle,
            rnnDesc,
            sequenceLen,
            xDesc,
            x,
            hxDesc,
            hx,
            cxDesc,
            cx,
            wDesc,
            w,
            yDesc,
            y,
            hyDesc,
            hy,
            cyDesc,
            cy,
            workSpace,
            workSpaceNumBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenRNNForwardTraining`].
pub unsafe fn miopenRNNForwardTraining(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    sequenceLen: ::std::os::raw::c_int,
    xDesc: *const miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    hxDesc: miopenTensorDescriptor_t,
    hx: *const ::std::os::raw::c_void,
    cxDesc: miopenTensorDescriptor_t,
    cx: *const ::std::os::raw::c_void,
    wDesc: miopenTensorDescriptor_t,
    w: *const ::std::os::raw::c_void,
    yDesc: *const miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    hyDesc: miopenTensorDescriptor_t,
    hy: *mut ::std::os::raw::c_void,
    cyDesc: miopenTensorDescriptor_t,
    cy: *mut ::std::os::raw::c_void,
    workSpace: *mut ::std::os::raw::c_void,
    workSpaceNumBytes: usize,
    reserveSpace: *mut ::std::os::raw::c_void,
    reserveSpaceNumBytes: usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenRNNForwardTraining(
            handle,
            rnnDesc,
            sequenceLen,
            xDesc,
            x,
            hxDesc,
            hx,
            cxDesc,
            cx,
            wDesc,
            w,
            yDesc,
            y,
            hyDesc,
            hy,
            cyDesc,
            cy,
            workSpace,
            workSpaceNumBytes,
            reserveSpace,
            reserveSpaceNumBytes,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenReduceTensor`].
pub unsafe fn miopenReduceTensor(
    handle: miopenHandle_t,
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
    indices: *mut ::std::os::raw::c_void,
    indicesSizeInBytes: usize,
    workspace: *mut ::std::os::raw::c_void,
    workspaceSizeInBytes: usize,
    alpha: *const ::std::os::raw::c_void,
    aDesc: miopenTensorDescriptor_t,
    A: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    cDesc: miopenTensorDescriptor_t,
    C: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenReduceTensor(
            handle,
            reduceTensorDesc,
            indices,
            indicesSizeInBytes,
            workspace,
            workspaceSizeInBytes,
            alpha,
            aDesc,
            A,
            beta,
            cDesc,
            C,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenRestoreDropoutDescriptor`].
pub unsafe fn miopenRestoreDropoutDescriptor(
    dropoutDesc: miopenDropoutDescriptor_t,
    handle: miopenHandle_t,
    dropout: f32,
    states: *mut ::std::os::raw::c_void,
    stateSizeInBytes: usize,
    seed: ::std::os::raw::c_ulonglong,
    use_mask: bool,
    state_evo: bool,
    rng_mode: miopenRNGType_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenRestoreDropoutDescriptor(
            dropoutDesc,
            handle,
            dropout,
            states,
            stateSizeInBytes,
            seed,
            use_mask,
            state_evo,
            rng_mode,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenRunSolution`].
pub unsafe fn miopenRunSolution(
    handle: miopenHandle_t,
    solution: miopenSolution_t,
    nInputs: usize,
    tensors: *const miopenTensorArgument_t,
    workspace: *mut ::std::os::raw::c_void,
    workspaceSize: usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenRunSolution(handle, solution, nInputs, tensors, workspace, workspaceSize) }
        .result()
}
/// Thin wrapper over [`sys::miopenSaveSolution`].
pub unsafe fn miopenSaveSolution(
    solution: miopenSolution_t,
    data: *mut ::std::os::raw::c_char,
) -> MiopenResult<()> {
    unsafe { sys::miopenSaveSolution(solution, data) }.result()
}
/// Thin wrapper over [`sys::miopenScaleTensor`].
pub unsafe fn miopenScaleTensor(
    handle: miopenHandle_t,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    alpha: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenScaleTensor(handle, yDesc, y, alpha) }.result()
}
/// Thin wrapper over [`sys::miopenSet2dPoolingDescriptor`].
pub unsafe fn miopenSet2dPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
    mode: miopenPoolingMode_t,
    windowHeight: ::std::os::raw::c_int,
    windowWidth: ::std::os::raw::c_int,
    pad_h: ::std::os::raw::c_int,
    pad_w: ::std::os::raw::c_int,
    stride_h: ::std::os::raw::c_int,
    stride_w: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSet2dPoolingDescriptor(
            poolDesc,
            mode,
            windowHeight,
            windowWidth,
            pad_h,
            pad_w,
            stride_h,
            stride_w,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSet4dTensorDescriptor`].
pub unsafe fn miopenSet4dTensorDescriptor(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: miopenDataType_t,
    n: ::std::os::raw::c_int,
    c: ::std::os::raw::c_int,
    h: ::std::os::raw::c_int,
    w: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenSet4dTensorDescriptor(tensorDesc, dataType, n, c, h, w) }.result()
}
/// Thin wrapper over [`sys::miopenSet4dTensorDescriptorEx`].
pub unsafe fn miopenSet4dTensorDescriptorEx(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: miopenDataType_t,
    n: ::std::os::raw::c_int,
    c: ::std::os::raw::c_int,
    h: ::std::os::raw::c_int,
    w: ::std::os::raw::c_int,
    nStride: ::std::os::raw::c_int,
    cStride: ::std::os::raw::c_int,
    hStride: ::std::os::raw::c_int,
    wStride: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSet4dTensorDescriptorEx(
            tensorDesc, dataType, n, c, h, w, nStride, cStride, hStride, wStride,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetActivationDescriptor`].
pub unsafe fn miopenSetActivationDescriptor(
    activDesc: miopenActivationDescriptor_t,
    mode: miopenActivationMode_t,
    activAlpha: f64,
    activBeta: f64,
    activGamma: f64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetActivationDescriptor(activDesc, mode, activAlpha, activBeta, activGamma)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetAllocator`].
pub unsafe fn miopenSetAllocator(
    handle: miopenHandle_t,
    allocator: miopenAllocatorFunction,
    deallocator: miopenDeallocatorFunction,
    allocatorContext: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetAllocator(handle, allocator, deallocator, allocatorContext) }.result()
}
/// Thin wrapper over [`sys::miopenSetCTCLossDescriptor`].
pub unsafe fn miopenSetCTCLossDescriptor(
    ctcLossDesc: miopenCTCLossDescriptor_t,
    dataType: miopenDataType_t,
    blank_label_id: ::std::os::raw::c_int,
    apply_softmax_layer: bool,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetCTCLossDescriptor(ctcLossDesc, dataType, blank_label_id, apply_softmax_layer)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetConvolutionAttribute`].
pub unsafe fn miopenSetConvolutionAttribute(
    convDesc: miopenConvolutionDescriptor_t,
    attr: miopenConvolutionAttrib_t,
    value: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetConvolutionAttribute(convDesc, attr, value) }.result()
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
/// Thin wrapper over [`sys::miopenSetConvolutionFindMode`].
pub unsafe fn miopenSetConvolutionFindMode(
    convDesc: miopenConvolutionDescriptor_t,
    findMode: miopenConvolutionFindMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetConvolutionFindMode(convDesc, findMode) }.result()
}
/// Thin wrapper over [`sys::miopenSetConvolutionGroupCount`].
pub unsafe fn miopenSetConvolutionGroupCount(
    convDesc: miopenConvolutionDescriptor_t,
    groupCount: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetConvolutionGroupCount(convDesc, groupCount) }.result()
}
/// Thin wrapper over [`sys::miopenSetDropoutDescriptor`].
pub unsafe fn miopenSetDropoutDescriptor(
    dropoutDesc: miopenDropoutDescriptor_t,
    handle: miopenHandle_t,
    dropout: f32,
    states: *mut ::std::os::raw::c_void,
    stateSizeInBytes: usize,
    seed: ::std::os::raw::c_ulonglong,
    use_mask: bool,
    state_evo: bool,
    rng_mode: miopenRNGType_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetDropoutDescriptor(
            dropoutDesc,
            handle,
            dropout,
            states,
            stateSizeInBytes,
            seed,
            use_mask,
            state_evo,
            rng_mode,
        )
    }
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
/// Thin wrapper over [`sys::miopenSetFindOptionAttachBinaries`].
pub unsafe fn miopenSetFindOptionAttachBinaries(
    options: miopenFindOptions_t,
    attach: ::std::os::raw::c_uint,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetFindOptionAttachBinaries(options, attach) }.result()
}
/// Thin wrapper over [`sys::miopenSetFindOptionPreallocatedTensor`].
pub unsafe fn miopenSetFindOptionPreallocatedTensor(
    options: miopenFindOptions_t,
    id: miopenTensorArgumentId_t,
    buffer: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetFindOptionPreallocatedTensor(options, id, buffer) }.result()
}
/// Thin wrapper over [`sys::miopenSetFindOptionPreallocatedWorkspace`].
pub unsafe fn miopenSetFindOptionPreallocatedWorkspace(
    options: miopenFindOptions_t,
    buffer: *mut ::std::os::raw::c_void,
    size: usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetFindOptionPreallocatedWorkspace(options, buffer, size) }.result()
}
/// Thin wrapper over [`sys::miopenSetFindOptionResultsOrder`].
pub unsafe fn miopenSetFindOptionResultsOrder(
    options: miopenFindOptions_t,
    value: miopenFindResultsOrder_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetFindOptionResultsOrder(options, value) }.result()
}
/// Thin wrapper over [`sys::miopenSetFindOptionTuning`].
pub unsafe fn miopenSetFindOptionTuning(
    options: miopenFindOptions_t,
    value: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetFindOptionTuning(options, value) }.result()
}
/// Thin wrapper over [`sys::miopenSetFindOptionWorkspaceLimit`].
pub unsafe fn miopenSetFindOptionWorkspaceLimit(
    options: miopenFindOptions_t,
    value: usize,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetFindOptionWorkspaceLimit(options, value) }.result()
}
/// Thin wrapper over [`sys::miopenSetLRNDescriptor`].
pub unsafe fn miopenSetLRNDescriptor(
    lrnDesc: miopenLRNDescriptor_t,
    mode: miopenLRNMode_t,
    lrnN: ::std::os::raw::c_uint,
    lrnAlpha: f64,
    lrnBeta: f64,
    lrnK: f64,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetLRNDescriptor(lrnDesc, mode, lrnN, lrnAlpha, lrnBeta, lrnK) }.result()
}
/// Thin wrapper over [`sys::miopenSetMhaDescriptor`].
pub unsafe fn miopenSetMhaDescriptor(
    mhaDesc: miopenMhaDescriptor_t,
    scale: f32,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetMhaDescriptor(mhaDesc, scale) }.result()
}
/// Thin wrapper over [`sys::miopenSetNdPoolingDescriptor`].
pub unsafe fn miopenSetNdPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
    mode: miopenPoolingMode_t,
    nbDims: ::std::os::raw::c_int,
    windowDimA: *const ::std::os::raw::c_int,
    padA: *const ::std::os::raw::c_int,
    stridesA: *const ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetNdPoolingDescriptor(poolDesc, mode, nbDims, windowDimA, padA, stridesA) }
        .result()
}
/// Thin wrapper over [`sys::miopenSetNdTensorDescriptorWithLayout`].
pub unsafe fn miopenSetNdTensorDescriptorWithLayout(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: miopenDataType_t,
    tensorLayout: miopenTensorLayout_t,
    lens: *const ::std::os::raw::c_int,
    num_lens: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetNdTensorDescriptorWithLayout(
            tensorDesc,
            dataType,
            tensorLayout,
            lens,
            num_lens,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetOpArgsActivBackward`].
pub unsafe fn miopenSetOpArgsActivBackward(
    args: miopenOperatorArgs_t,
    activBwdOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    y: *const ::std::os::raw::c_void,
    reserved: *const ::std::os::raw::c_void,
    activAlpha: f64,
    activBeta: f64,
    activGamma: f64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetOpArgsActivBackward(
            args, activBwdOp, alpha, beta, y, reserved, activAlpha, activBeta, activGamma,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetOpArgsActivForward`].
pub unsafe fn miopenSetOpArgsActivForward(
    args: miopenOperatorArgs_t,
    activFwdOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    activAlpha: f64,
    activBeta: f64,
    activGamma: f64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetOpArgsActivForward(
            args, activFwdOp, alpha, beta, activAlpha, activBeta, activGamma,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetOpArgsBatchNormBackward`].
pub unsafe fn miopenSetOpArgsBatchNormBackward(
    args: miopenOperatorArgs_t,
    bnOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    x: *const ::std::os::raw::c_void,
    bnScale: *const ::std::os::raw::c_void,
    bnBias: *const ::std::os::raw::c_void,
    resultBnScaleDiff: *mut ::std::os::raw::c_void,
    resultBnBiasDiff: *mut ::std::os::raw::c_void,
    savedMean: *const ::std::os::raw::c_void,
    savedInvVariance: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetOpArgsBatchNormBackward(
            args,
            bnOp,
            alpha,
            beta,
            x,
            bnScale,
            bnBias,
            resultBnScaleDiff,
            resultBnBiasDiff,
            savedMean,
            savedInvVariance,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetOpArgsBatchNormForward`].
pub unsafe fn miopenSetOpArgsBatchNormForward(
    args: miopenOperatorArgs_t,
    bnOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    bnScale: *const ::std::os::raw::c_void,
    bnBias: *const ::std::os::raw::c_void,
    savedMean: *mut ::std::os::raw::c_void,
    savedInvVariance: *mut ::std::os::raw::c_void,
    runningMean: *mut ::std::os::raw::c_void,
    runningVariance: *mut ::std::os::raw::c_void,
    expAvgFactor: f64,
    epsilon: f64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetOpArgsBatchNormForward(
            args,
            bnOp,
            alpha,
            beta,
            bnScale,
            bnBias,
            savedMean,
            savedInvVariance,
            runningMean,
            runningVariance,
            expAvgFactor,
            epsilon,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetOpArgsBatchNormInference`].
pub unsafe fn miopenSetOpArgsBatchNormInference(
    args: miopenOperatorArgs_t,
    bnOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    bnScale: *const ::std::os::raw::c_void,
    bnBias: *const ::std::os::raw::c_void,
    estimatedMean: *const ::std::os::raw::c_void,
    estimatedVariance: *const ::std::os::raw::c_void,
    epsilon: f64,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetOpArgsBatchNormInference(
            args,
            bnOp,
            alpha,
            beta,
            bnScale,
            bnBias,
            estimatedMean,
            estimatedVariance,
            epsilon,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetOpArgsBiasForward`].
pub unsafe fn miopenSetOpArgsBiasForward(
    args: miopenOperatorArgs_t,
    biasOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    bias: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetOpArgsBiasForward(args, biasOp, alpha, beta, bias) }.result()
}
/// Thin wrapper over [`sys::miopenSetOpArgsConvForward`].
pub unsafe fn miopenSetOpArgsConvForward(
    args: miopenOperatorArgs_t,
    convOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    w: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetOpArgsConvForward(args, convOp, alpha, beta, w) }.result()
}
/// Thin wrapper over [`sys::miopenSetPoolingIndexType`].
pub unsafe fn miopenSetPoolingIndexType(
    poolDesc: miopenPoolingDescriptor_t,
    index_type: miopenIndexType_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetPoolingIndexType(poolDesc, index_type) }.result()
}
/// Thin wrapper over [`sys::miopenSetPoolingWorkSpaceIndexMode`].
pub unsafe fn miopenSetPoolingWorkSpaceIndexMode(
    poolDesc: miopenPoolingDescriptor_t,
    workspace_index: miopenPoolingWorkspaceIndexMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetPoolingWorkSpaceIndexMode(poolDesc, workspace_index) }.result()
}
/// Thin wrapper over [`sys::miopenSetProblemTensorDescriptor`].
pub unsafe fn miopenSetProblemTensorDescriptor(
    problem: miopenProblem_t,
    id: miopenTensorArgumentId_t,
    descriptor: miopenTensorDescriptor_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetProblemTensorDescriptor(problem, id, descriptor) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::miopenSetRNNCalculationStyle`].
pub unsafe fn miopenSetRNNCalculationStyle(
    rnnDesc: miopenRNNDescriptor_t,
    calMode: miopenRNNCalculationStyle_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetRNNCalculationStyle(rnnDesc, calMode) }.result()
}
/// Thin wrapper over [`sys::miopenSetRNNDataSeqTensorDescriptor`].
pub unsafe fn miopenSetRNNDataSeqTensorDescriptor(
    seqTensorDesc: miopenSeqTensorDescriptor_t,
    dataType: miopenDataType_t,
    layout: miopenRNNBaseLayout_t,
    maxSequenceLen: ::std::os::raw::c_int,
    batchSize: ::std::os::raw::c_int,
    vectorSize: ::std::os::raw::c_int,
    sequenceLenArray: *const ::std::os::raw::c_int,
    paddingMarker: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetRNNDataSeqTensorDescriptor(
            seqTensorDesc,
            dataType,
            layout,
            maxSequenceLen,
            batchSize,
            vectorSize,
            sequenceLenArray,
            paddingMarker,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetRNNDescriptor`].
pub unsafe fn miopenSetRNNDescriptor(
    rnnDesc: miopenRNNDescriptor_t,
    hsize: ::std::os::raw::c_int,
    nlayers: ::std::os::raw::c_int,
    inMode: miopenRNNInputMode_t,
    direction: miopenRNNDirectionMode_t,
    rnnMode: miopenRNNMode_t,
    biasMode: miopenRNNBiasMode_t,
    algo: miopenRNNAlgo_t,
    dataType: miopenDataType_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetRNNDescriptor(
            rnnDesc, hsize, nlayers, inMode, direction, rnnMode, biasMode, algo, dataType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetRNNDescriptor_V2`].
pub unsafe fn miopenSetRNNDescriptor_V2(
    rnnDesc: miopenRNNDescriptor_t,
    hsize: ::std::os::raw::c_int,
    nlayers: ::std::os::raw::c_int,
    dropoutDesc: miopenDropoutDescriptor_t,
    inMode: miopenRNNInputMode_t,
    direction: miopenRNNDirectionMode_t,
    rnnMode: miopenRNNMode_t,
    biasMode: miopenRNNBiasMode_t,
    algo: miopenRNNAlgo_t,
    dataType: miopenDataType_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetRNNDescriptor_V2(
            rnnDesc,
            hsize,
            nlayers,
            dropoutDesc,
            inMode,
            direction,
            rnnMode,
            biasMode,
            algo,
            dataType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetRNNLayerBias`].
pub unsafe fn miopenSetRNNLayerBias(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    w: *mut ::std::os::raw::c_void,
    biasID: ::std::os::raw::c_int,
    biasDesc: miopenTensorDescriptor_t,
    layerBias: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetRNNLayerBias(
            handle, rnnDesc, layer, xDesc, wDesc, w, biasID, biasDesc, layerBias,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetRNNLayerParam`].
pub unsafe fn miopenSetRNNLayerParam(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    w: *mut ::std::os::raw::c_void,
    paramID: ::std::os::raw::c_int,
    paramDesc: miopenTensorDescriptor_t,
    layerParam: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetRNNLayerParam(
            handle, rnnDesc, layer, xDesc, wDesc, w, paramID, paramDesc, layerParam,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetRNNPaddingMode`].
pub unsafe fn miopenSetRNNPaddingMode(
    rnnDesc: miopenRNNDescriptor_t,
    paddingMode: miopenRNNPaddingMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetRNNPaddingMode(rnnDesc, paddingMode) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::miopenSetRNNProjectionLayers`].
pub unsafe fn miopenSetRNNProjectionLayers(
    rnnDesc: miopenRNNDescriptor_t,
    recProjSize: ::std::os::raw::c_int,
    outProjSize: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetRNNProjectionLayers(rnnDesc, recProjSize, outProjSize) }.result()
}
/// Thin wrapper over [`sys::miopenSetReduceTensorDescriptor`].
pub unsafe fn miopenSetReduceTensorDescriptor(
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
    reduceTensorOp: miopenReduceTensorOp_t,
    reduceTensorCompType: miopenDataType_t,
    reduceTensorNanOpt: miopenNanPropagation_t,
    reduceTensorIndices: miopenReduceTensorIndices_t,
    reduceTensorIndicesType: miopenIndicesType_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetReduceTensorDescriptor(
            reduceTensorDesc,
            reduceTensorOp,
            reduceTensorCompType,
            reduceTensorNanOpt,
            reduceTensorIndices,
            reduceTensorIndicesType,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetSoftmaxDescriptor`].
pub unsafe fn miopenSetSoftmaxDescriptor(
    softmaxDesc: miopenSoftmaxDescriptor_t,
    alpha: f32,
    beta: f32,
    algorithm: miopenSoftmaxAlgorithm_t,
    mode: miopenSoftmaxMode_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetSoftmaxDescriptor(softmaxDesc, alpha, beta, algorithm, mode) }.result()
}
/// Thin wrapper over [`sys::miopenSetStream`].
pub unsafe fn miopenSetStream(
    handle: miopenHandle_t,
    streamID: miopenAcceleratorQueue_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetStream(handle, streamID) }.result()
}
/// Thin wrapper over [`sys::miopenSetTensor`].
pub unsafe fn miopenSetTensor(
    handle: miopenHandle_t,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    alpha: *const ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetTensor(handle, yDesc, y, alpha) }.result()
}
/// Thin wrapper over [`sys::miopenSetTensorDescriptor`].
pub unsafe fn miopenSetTensorDescriptor(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: miopenDataType_t,
    nbDims: ::std::os::raw::c_int,
    dimsA: *const ::std::os::raw::c_int,
    stridesA: *const ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetTensorDescriptor(tensorDesc, dataType, nbDims, dimsA, stridesA) }
        .result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::miopenSetTensorDescriptorWithLayout`].
pub unsafe fn miopenSetTensorDescriptorWithLayout(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: miopenDataType_t,
    tensorLayout: miopenTensorLayout_t,
    nbDims: ::std::os::raw::c_int,
    dimsA: *mut usize,
    stridesA: *mut usize,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSetTensorDescriptorWithLayout(
            tensorDesc,
            dataType,
            tensorLayout,
            nbDims,
            dimsA,
            stridesA,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSetTransposeConvNdOutputPadding`].
pub unsafe fn miopenSetTransposeConvNdOutputPadding(
    convDesc: miopenConvolutionDescriptor_t,
    spatialDim: ::std::os::raw::c_int,
    adjA: *const ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetTransposeConvNdOutputPadding(convDesc, spatialDim, adjA) }.result()
}
/// Thin wrapper over [`sys::miopenSetTransposeConvOutputPadding`].
pub unsafe fn miopenSetTransposeConvOutputPadding(
    convDesc: miopenConvolutionDescriptor_t,
    adj_h: ::std::os::raw::c_int,
    adj_w: ::std::os::raw::c_int,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetTransposeConvOutputPadding(convDesc, adj_h, adj_w) }.result()
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::miopenSetTuningPolicy`].
pub unsafe fn miopenSetTuningPolicy(
    handle: miopenHandle_t,
    newValue: miopenTuningPolicy_t,
) -> MiopenResult<()> {
    unsafe { sys::miopenSetTuningPolicy(handle, newValue) }.result()
}
/// Thin wrapper over [`sys::miopenSoftmaxBackward`].
pub unsafe fn miopenSoftmaxBackward(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenSoftmaxBackward(handle, alpha, yDesc, y, dyDesc, dy, beta, dxDesc, dx) }
        .result()
}
/// Thin wrapper over [`sys::miopenSoftmaxBackward_V2`].
pub unsafe fn miopenSoftmaxBackward_V2(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    dxDesc: miopenTensorDescriptor_t,
    dx: *mut ::std::os::raw::c_void,
    algorithm: miopenSoftmaxAlgorithm_t,
    mode: miopenSoftmaxMode_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSoftmaxBackward_V2(
            handle, alpha, yDesc, y, dyDesc, dy, beta, dxDesc, dx, algorithm, mode,
        )
    }
    .result()
}
/// Thin wrapper over [`sys::miopenSoftmaxForward`].
pub unsafe fn miopenSoftmaxForward(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenSoftmaxForward(handle, alpha, xDesc, x, beta, yDesc, y) }.result()
}
/// Thin wrapper over [`sys::miopenSoftmaxForward_V2`].
pub unsafe fn miopenSoftmaxForward_V2(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    algorithm: miopenSoftmaxAlgorithm_t,
    mode: miopenSoftmaxMode_t,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenSoftmaxForward_V2(handle, alpha, xDesc, x, beta, yDesc, y, algorithm, mode)
    }
    .result()
}
/// Thin wrapper over [`sys::miopenTransformTensor`].
pub unsafe fn miopenTransformTensor(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe { sys::miopenTransformTensor(handle, alpha, xDesc, x, beta, yDesc, y) }.result()
}
#[cfg(any(feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
/// Thin wrapper over [`sys::miopenZoomTensor`].
pub unsafe fn miopenZoomTensor(
    handle: miopenHandle_t,
    mode: miopenZoomMode_t,
    nearestMode: miopenZoomNearestMode_t,
    coordinateTransformationMode: miopenZoomCoordinateTransformationMode_t,
    scaleH: *const ::std::os::raw::c_void,
    scaleW: *const ::std::os::raw::c_void,
    scaleD: *const ::std::os::raw::c_void,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> MiopenResult<()> {
    unsafe {
        sys::miopenZoomTensor(
            handle,
            mode,
            nearestMode,
            coordinateTransformationMode,
            scaleH,
            scaleW,
            scaleD,
            alpha,
            xDesc,
            x,
            beta,
            yDesc,
            y,
        )
    }
    .result()
}
