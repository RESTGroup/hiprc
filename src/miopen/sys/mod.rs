#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(improper_ctypes)]
#[doc = r" Newest ROCm version these bindings were generated from."]
pub const BINDINGS_ROCM_VERSION: &str = "10.2.0";
#[doc = r" ROCm header snapshots these bindings were generated from."]
pub const BINDINGS_ROCM_VERSIONS: &str = "6.4.4, 7.0.2, 7.2.4, 7.14.0, 10.0.0, 10.1.0, 10.2.0";
#[doc = r" Header these bindings were generated from."]
pub const BINDINGS_HEADER: &str = "miopen/miopen.h";
#[cfg(feature = "dynamic-loading")]
use std::sync::OnceLock;
#[cfg(feature = "dynamic-loading")]
fn load<F: Copy>(name: &str) -> F {
    unsafe {
        *lib()
            .get::<F>(name.as_bytes())
            .unwrap_or_else(|e| panic!("Missing symbol {name}: {e}"))
    }
}
pub use crate::hip::sys::hipStream_t;
pub use crate::hip::sys::ihipStream_t;
pub const MIOPEN_ALLOC_BUFFERS: u32 = 0;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const MIOPEN_AMDGCN_ASSEMBLER: &[u8; 69] =
    b"/__w/rockrel/rockrel/build/compiler/amd-llvm/dist/lib/llvm/bin/clang\0";
pub const MIOPEN_AMD_COMGR_VERSION_MAJOR: u32 = 3;
#[cfg(any(feature = "rocm-06040", feature = "rocm-07000", feature = "rocm-07020"))]
pub const MIOPEN_AMD_COMGR_VERSION_MINOR: u32 = 0;
#[cfg(any(feature = "rocm-07140", feature = "rocm-10000"))]
pub const MIOPEN_AMD_COMGR_VERSION_MINOR: u32 = 3;
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub const MIOPEN_AMD_COMGR_VERSION_MINOR: u32 = 5;
pub const MIOPEN_AMD_COMGR_VERSION_PATCH: u32 = 0;
pub const MIOPEN_API_VERSION_REDUCE_TENSOR: u32 = 1;
pub const MIOPEN_BACKEND_HIP: u32 = 1;
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140"
))]
pub const MIOPEN_BACKEND_OPENCL: u32 = 0;
pub const MIOPEN_BUILD_DEV: u32 = 0;
pub const MIOPEN_BUILD_DRIVER: u32 = 1;
pub const MIOPEN_CACHE_DIR: &[u8; 17] = b"~/.cache/miopen/\0";
pub const MIOPEN_DEBUG_FIND_DB_CACHING: u32 = 1;
pub const MIOPEN_DISABLE_SYSDB: u32 = 0;
pub const MIOPEN_DISABLE_USERDB: u32 = 0;
pub const MIOPEN_EMBED_DB: u32 = 0;
pub const MIOPEN_ENABLE_AI_IMMED_MODE_FALLBACK: u32 = 1;
pub const MIOPEN_ENABLE_AI_KERNEL_TUNING: u32 = 1;
pub const MIOPEN_ENABLE_FIN_INTERFACE: u32 = 0;
pub const MIOPEN_ENABLE_SQLITE: u32 = 1;
pub const MIOPEN_ENABLE_SQLITE_BACKOFF: u32 = 1;
pub const MIOPEN_ENABLE_SQLITE_KERN_CACHE: u32 = 1;
pub const MIOPEN_GOLDEN_DB_VERSION: u32 = 21;
pub const MIOPEN_GPU_SYNC: u32 = 0;
#[cfg(any(feature = "rocm-06040"))]
pub const MIOPEN_HIPBLASLT_VERSION_FLAT: u32 = 12001;
#[cfg(any(feature = "rocm-07000"))]
pub const MIOPEN_HIPBLASLT_VERSION_FLAT: u32 = 1000000;
#[cfg(any(feature = "rocm-07020"))]
pub const MIOPEN_HIPBLASLT_VERSION_FLAT: u32 = 1002002;
#[cfg(any(feature = "rocm-07140", feature = "rocm-10000", feature = "rocm-10010"))]
pub const MIOPEN_HIPBLASLT_VERSION_FLAT: u32 = 1004001;
#[cfg(any(feature = "rocm-10020"))]
pub const MIOPEN_HIPBLASLT_VERSION_FLAT: u32 = 1005000;
#[cfg(any(feature = "rocm-06040"))]
pub const MIOPEN_HIPBLASLT_VERSION_MAJOR: u32 = 0;
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const MIOPEN_HIPBLASLT_VERSION_MAJOR: u32 = 1;
#[cfg(any(feature = "rocm-06040"))]
pub const MIOPEN_HIPBLASLT_VERSION_MINOR: u32 = 12;
#[cfg(any(feature = "rocm-07000"))]
pub const MIOPEN_HIPBLASLT_VERSION_MINOR: u32 = 0;
#[cfg(any(feature = "rocm-07020"))]
pub const MIOPEN_HIPBLASLT_VERSION_MINOR: u32 = 2;
#[cfg(any(feature = "rocm-07140", feature = "rocm-10000", feature = "rocm-10010"))]
pub const MIOPEN_HIPBLASLT_VERSION_MINOR: u32 = 4;
#[cfg(any(feature = "rocm-10020"))]
pub const MIOPEN_HIPBLASLT_VERSION_MINOR: u32 = 5;
#[cfg(any(feature = "rocm-06040"))]
pub const MIOPEN_HIPBLASLT_VERSION_PATCH: u32 = 1;
#[cfg(any(feature = "rocm-07000"))]
pub const MIOPEN_HIPBLASLT_VERSION_PATCH: u32 = 0;
#[cfg(any(feature = "rocm-07020"))]
pub const MIOPEN_HIPBLASLT_VERSION_PATCH: u32 = 2;
#[cfg(any(feature = "rocm-07140", feature = "rocm-10000", feature = "rocm-10010"))]
pub const MIOPEN_HIPBLASLT_VERSION_PATCH: u32 = 1;
#[cfg(any(feature = "rocm-10020"))]
pub const MIOPEN_HIPBLASLT_VERSION_PATCH: u32 = 0;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const MIOPEN_HIP_COMPILER: &[u8; 62] =
    b"/__w/rockrel/rockrel/build/core/clr/dist/lib/llvm/bin/clang++\0";
pub const MIOPEN_HIP_COMPILER_HAS_OPTION_OFFLOAD_UNIFORM_BLOCK: u32 = 1;
pub const MIOPEN_LOG_FUNC_TIME_ENABLE: u32 = 0;
pub const MIOPEN_MODE_NOGPU: u32 = 0;
pub const MIOPEN_NDEBUG: u32 = 0;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const MIOPEN_OFFLOADBUNDLER_BIN: &[u8; 85] =
    b"/__w/rockrel/rockrel/build/compiler/amd-llvm/dist/lib/llvm/bin/clang-offload-bundler\0";
#[cfg(any(feature = "rocm-06040"))]
pub const MIOPEN_ROCBLAS_VERSION_FLAT: u32 = 4004001;
#[cfg(any(feature = "rocm-07000"))]
pub const MIOPEN_ROCBLAS_VERSION_FLAT: u32 = 5000002;
#[cfg(any(feature = "rocm-07020"))]
pub const MIOPEN_ROCBLAS_VERSION_FLAT: u32 = 5002000;
#[cfg(any(feature = "rocm-07140"))]
pub const MIOPEN_ROCBLAS_VERSION_FLAT: u32 = 5005000;
#[cfg(any(feature = "rocm-10000"))]
pub const MIOPEN_ROCBLAS_VERSION_FLAT: u32 = 5006000;
#[cfg(any(feature = "rocm-10010"))]
pub const MIOPEN_ROCBLAS_VERSION_FLAT: u32 = 5007000;
#[cfg(any(feature = "rocm-10020"))]
pub const MIOPEN_ROCBLAS_VERSION_FLAT: u32 = 5008000;
#[cfg(any(feature = "rocm-06040"))]
pub const MIOPEN_ROCBLAS_VERSION_MAJOR: u32 = 4;
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const MIOPEN_ROCBLAS_VERSION_MAJOR: u32 = 5;
#[cfg(any(feature = "rocm-06040"))]
pub const MIOPEN_ROCBLAS_VERSION_MINOR: u32 = 4;
#[cfg(any(feature = "rocm-07000"))]
pub const MIOPEN_ROCBLAS_VERSION_MINOR: u32 = 0;
#[cfg(any(feature = "rocm-07020"))]
pub const MIOPEN_ROCBLAS_VERSION_MINOR: u32 = 2;
#[cfg(any(feature = "rocm-07140"))]
pub const MIOPEN_ROCBLAS_VERSION_MINOR: u32 = 5;
#[cfg(any(feature = "rocm-10000"))]
pub const MIOPEN_ROCBLAS_VERSION_MINOR: u32 = 6;
#[cfg(any(feature = "rocm-10010"))]
pub const MIOPEN_ROCBLAS_VERSION_MINOR: u32 = 7;
#[cfg(any(feature = "rocm-10020"))]
pub const MIOPEN_ROCBLAS_VERSION_MINOR: u32 = 8;
#[cfg(any(feature = "rocm-06040"))]
pub const MIOPEN_ROCBLAS_VERSION_PATCH: u32 = 1;
#[cfg(any(feature = "rocm-07000"))]
pub const MIOPEN_ROCBLAS_VERSION_PATCH: u32 = 2;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const MIOPEN_ROCBLAS_VERSION_PATCH: u32 = 0;
pub const MIOPEN_USE_COMGR: u32 = 1;
#[cfg(any(feature = "rocm-06040", feature = "rocm-07000", feature = "rocm-07020"))]
pub const MIOPEN_USE_COMPOSABLEKERNEL: u32 = 1;
#[cfg(any(feature = "rocm-07140"))]
pub const MIOPEN_USE_COMPOSABLEKERNEL: u32 = 0;
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
pub const MIOPEN_USE_COMPOSABLEKERNEL: u32 = 1;
pub const MIOPEN_USE_HIPBLASLT: u32 = 1;
pub const MIOPEN_USE_HIPRTC: u32 = 1;
pub const MIOPEN_USE_HIP_KERNELS: u32 = 1;
#[cfg(any(feature = "rocm-06040", feature = "rocm-07000", feature = "rocm-07020"))]
pub const MIOPEN_USE_MLIR: u32 = 1;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const MIOPEN_USE_MLIR: u32 = 0;
pub const MIOPEN_USE_ROCBLAS: u32 = 1;
pub const MIOPEN_USE_ROCTRACER: u32 = 1;
pub const MIOPEN_USE_SQLITE_PERFDB: u32 = 0;
#[cfg(any(feature = "rocm-06040", feature = "rocm-07000", feature = "rocm-07020"))]
pub const MIOPEN_WORKAROUND_USE_BOOST_FILESYSTEM: u32 = 0;
pub type miopenAcceleratorQueue_t = hipStream_t;
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenActivationDescriptor {
    pub _address: u8,
}
pub type miopenActivationDescriptor_t = *mut miopenActivationDescriptor;
#[cfg(any(feature = "rocm-06040"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenActivationMode_t {
    miopenActivationPASTHRU = 0,
    miopenActivationLOGISTIC = 1,
    miopenActivationTANH = 2,
    miopenActivationRELU = 3,
    miopenActivationSOFTRELU = 4,
    miopenActivationABS = 5,
    miopenActivationPOWER = 6,
    miopenActivationCLIPPEDRELU = 7,
    miopenActivationLEAKYRELU = 8,
    miopenActivationELU = 9,
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenActivationMode_t {
    miopenActivationPASTHRU = 0,
    miopenActivationLOGISTIC = 1,
    miopenActivationTANH = 2,
    miopenActivationRELU = 3,
    miopenActivationSOFTRELU = 4,
    miopenActivationABS = 5,
    miopenActivationPOWER = 6,
    miopenActivationCLIPPEDRELU = 7,
    miopenActivationLEAKYRELU = 8,
    miopenActivationELU = 9,
    miopenActivationCLAMP = 10,
}
pub type miopenAllocatorFunction = ::std::option::Option<
    unsafe extern "C" fn(
        context: *mut ::std::os::raw::c_void,
        sizeBytes: usize,
    ) -> *mut ::std::os::raw::c_void,
>;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenAlphaBetaCase_t {
    DEFAULT = 0,
    SCALE = 1,
    BILINEAR = 2,
    ERROR_STATE = 3,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenBatchNormMode_t {
    miopenBNPerActivation = 0,
    miopenBNSpatial = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenCTCLossAlgo_t {
    MIOPEN_CTC_LOSS_ALGO_DETERMINISTIC = 0,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenCTCLossDescriptor {
    pub _address: u8,
}
pub type miopenCTCLossDescriptor_t = *mut miopenCTCLossDescriptor;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct miopenConvAlgoPerf_t {
    pub __bindgen_anon_1: miopenConvAlgoPerf_t__bindgen_ty_1,
    pub time: f32,
    pub memory: usize,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union miopenConvAlgoPerf_t__bindgen_ty_1 {
    pub fwd_algo: miopenConvFwdAlgorithm_t,
    pub bwd_weights_algo: miopenConvBwdWeightsAlgorithm_t,
    pub bwd_data_algo: miopenConvBwdDataAlgorithm_t,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenConvAlgorithm_t {
    miopenConvolutionAlgoGEMM = 0,
    miopenConvolutionAlgoDirect = 1,
    miopenConvolutionAlgoFFT = 2,
    miopenConvolutionAlgoWinograd = 3,
    miopenConvolutionAlgoImplicitGEMM = 5,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenConvBwdDataAlgorithm_t {
    miopenConvolutionBwdDataAlgoGEMM = 0,
    miopenConvolutionBwdDataAlgoDirect = 1,
    miopenConvolutionBwdDataAlgoFFT = 2,
    miopenConvolutionBwdDataAlgoWinograd = 3,
    miopenTransposeBwdDataAlgoGEMM = 4,
    miopenConvolutionBwdDataAlgoImplicitGEMM = 5,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenConvBwdWeightsAlgorithm_t {
    miopenConvolutionBwdWeightsAlgoGEMM = 0,
    miopenConvolutionBwdWeightsAlgoDirect = 1,
    miopenConvolutionBwdWeightsAlgoWinograd = 3,
    miopenConvolutionBwdWeightsAlgoImplicitGEMM = 5,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenConvFwdAlgorithm_t {
    miopenConvolutionFwdAlgoGEMM = 0,
    miopenConvolutionFwdAlgoDirect = 1,
    miopenConvolutionFwdAlgoFFT = 2,
    miopenConvolutionFwdAlgoWinograd = 3,
    miopenConvolutionFwdAlgoImplicitGEMM = 5,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialOrd, PartialEq)]
pub struct miopenConvSolution_t {
    pub time: f32,
    pub workspace_size: usize,
    pub solution_id: u64,
    pub algorithm: miopenConvAlgorithm_t,
}
#[cfg(any(feature = "rocm-06040", feature = "rocm-07000", feature = "rocm-07020"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenConvolutionAttrib_t {
    MIOPEN_CONVOLUTION_ATTRIB_FP16_ALT_IMPL = 0,
    MIOPEN_CONVOLUTION_ATTRIB_DETERMINISTIC = 1,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenConvolutionAttrib_t {
    MIOPEN_CONVOLUTION_ATTRIB_FP16_ALT_IMPL = 0,
    MIOPEN_CONVOLUTION_ATTRIB_DETERMINISTIC = 1,
    MIOPEN_CONVOLUTION_ATTRIB_MATH_TYPE = 3,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenConvolutionDescriptor {
    pub _address: u8,
}
pub type miopenConvolutionDescriptor_t = *mut miopenConvolutionDescriptor;
#[cfg(any(feature = "rocm-06040", feature = "rocm-07000"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenConvolutionFindMode_t {
    miopenConvolutionFindModeNormal = 1,
    miopenConvolutionFindModeFast = 2,
    miopenConvolutionFindModeHybrid = 3,
    miopenConvolutionFindModeDynamicHybrid = 5,
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenConvolutionFindMode_t {
    miopenConvolutionFindModeNormal = 1,
    miopenConvolutionFindModeFast = 2,
    miopenConvolutionFindModeHybrid = 3,
    miopenConvolutionFindModeDynamicHybrid = 5,
    miopenConvolutionFindModeTrustVerify = 6,
    miopenConvolutionFindModeTrustVerifyFull = 7,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenConvolutionMode_t {
    miopenConvolution = 0,
    miopenTranspose = 1,
    miopenGroupConv = 2,
    miopenDepthwise = 3,
}
#[cfg(any(feature = "rocm-06040"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenDataType_t {
    miopenHalf = 0,
    miopenFloat = 1,
    miopenInt32 = 2,
    miopenInt8 = 3,
    miopenBFloat16 = 5,
    miopenDouble = 6,
    miopenInt64 = 9,
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenDataType_t {
    miopenHalf = 0,
    miopenFloat = 1,
    miopenInt32 = 2,
    miopenInt8 = 3,
    miopenBFloat16 = 5,
    miopenDouble = 6,
    miopenFloat8_fnuz = 7,
    miopenBFloat8_fnuz = 8,
    miopenInt64 = 9,
}
pub type miopenDeallocatorFunction = ::std::option::Option<
    unsafe extern "C" fn(context: *mut ::std::os::raw::c_void, memory: *mut ::std::os::raw::c_void),
>;
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenDropoutDescriptor {
    pub _address: u8,
}
pub type miopenDropoutDescriptor_t = *mut miopenDropoutDescriptor;
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenFindOptions {
    pub _address: u8,
}
pub type miopenFindOptions_t = *mut miopenFindOptions;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenFindResultsOrder_t {
    miopenFindResultsOrderByTime = 0,
    miopenFindResultsOrderByWorkspaceSize = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenFusionDirection_t {
    miopenVerticalFusion = 0,
    miopenHorizontalFusion = 1,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenFusionOpDescriptor {
    pub _address: u8,
}
pub type miopenFusionOpDescriptor_t = *mut miopenFusionOpDescriptor;
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenFusionPlanDescriptor {
    pub _address: u8,
}
pub type miopenFusionPlanDescriptor_t = *mut miopenFusionPlanDescriptor;
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenHandle {
    pub _address: u8,
}
pub type miopenHandle_t = *mut miopenHandle;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenIndexType_t {
    miopenIndexUint8 = 0,
    miopenIndexUint16 = 1,
    miopenIndexUint32 = 2,
    miopenIndexUint64 = 3,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenIndicesType_t {
    MIOPEN_32BIT_INDICES = 0,
    MIOPEN_64BIT_INDICES = 1,
    MIOPEN_16BIT_INDICES = 2,
    MIOPEN_8BIT_INDICES = 3,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenLRNDescriptor {
    pub _address: u8,
}
pub type miopenLRNDescriptor_t = *mut miopenLRNDescriptor;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenLRNMode_t {
    miopenLRNWithinChannel = 0,
    miopenLRNCrossChannel = 1,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenMathType_t {
    miopenMathDefault = 0,
    miopenMathPedantic = 1,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenMhaDescriptor {
    pub _address: u8,
}
pub type miopenMhaDescriptor_t = *mut miopenMhaDescriptor;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenMhaMask_t {
    miopenMhaMaskNone = 0,
    miopenMhaMaskCausal = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenNanPropagation_t {
    MIOPEN_NOT_PROPAGATE_NAN = 0,
    MIOPEN_PROPAGATE_NAN = 1,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenOperatorArgs {
    pub _address: u8,
}
pub type miopenOperatorArgs_t = *mut miopenOperatorArgs;
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenOperatorDescriptor {
    pub _address: u8,
}
pub type miopenOperatorDescriptor_t = *mut miopenOperatorDescriptor;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenPaddingMode_t {
    miopenPaddingDefault = 0,
    miopenPaddingSame = 1,
    miopenPaddingValid = 2,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenPoolingDescriptor {
    pub _address: u8,
}
pub type miopenPoolingDescriptor_t = *mut miopenPoolingDescriptor;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenPoolingMode_t {
    miopenPoolingMax = 0,
    miopenPoolingAverage = 1,
    miopenPoolingAverageInclusive = 2,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenPoolingWorkspaceIndexMode_t {
    miopenPoolingWorkspaceIndexMask = 0,
    miopenPoolingWorkspaceIndexImage = 1,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenProblem {
    pub _address: u8,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenProblemDirection_t {
    miopenProblemDirectionForward = 0,
    miopenProblemDirectionBackward = 1,
    miopenProblemDirectionBackwardWeights = 2,
}
pub type miopenProblem_t = *mut miopenProblem;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNGType_t {
    MIOPEN_RNG_PSEUDO_XORWOW = 0,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNNAlgo_t {
    miopenRNNdefault = 0,
    miopenRNNfundamental = 1,
    miopenRNNroundedDynamic = 2,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNNBaseLayout_t {
    miopenRNNDataUnknownLayout = 0,
    miopenRNNDataSeqMajorNotPadded = 1,
    miopenRNNDataSeqMajorPadded = 2,
    miopenRNNDataBatchMajorPadded = 3,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNNBiasMode_t {
    miopenRNNNoBias = 0,
    miopenRNNwithBias = 1,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenRNNDescriptor {
    pub _address: u8,
}
pub type miopenRNNDescriptor_t = *mut miopenRNNDescriptor;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNNDirectionMode_t {
    miopenRNNunidirection = 0,
    miopenRNNbidirection = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNNFWDMode_t {
    miopenRNNTraining = 0,
    miopenRNNInference = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNNGEMMalgoMode_t {
    miopenRNNAlgoGEMM = 0,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNNInputMode_t {
    miopenRNNlinear = 0,
    miopenRNNskip = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNNMode_t {
    miopenRNNRELU = 0,
    miopenRNNTANH = 1,
    miopenLSTM = 2,
    miopenGRU = 3,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenRNNPaddingMode_t {
    miopenRNNIONotPadded = 0,
    miopenRNNIOWithPadding = 1,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenReduceTensorDescriptor {
    pub _address: u8,
}
pub type miopenReduceTensorDescriptor_t = *mut miopenReduceTensorDescriptor;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenReduceTensorIndices_t {
    MIOPEN_REDUCE_TENSOR_NO_INDICES = 0,
    MIOPEN_REDUCE_TENSOR_FLATTENED_INDICES = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenReduceTensorOp_t {
    MIOPEN_REDUCE_TENSOR_ADD = 0,
    MIOPEN_REDUCE_TENSOR_MUL = 1,
    MIOPEN_REDUCE_TENSOR_MIN = 2,
    MIOPEN_REDUCE_TENSOR_MAX = 3,
    MIOPEN_REDUCE_TENSOR_AMAX = 4,
    MIOPEN_REDUCE_TENSOR_AVG = 5,
    MIOPEN_REDUCE_TENSOR_NORM1 = 6,
    MIOPEN_REDUCE_TENSOR_NORM2 = 7,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenSeqTensorDescriptor {
    pub _address: u8,
}
pub type miopenSeqTensorDescriptor_t = *mut miopenSeqTensorDescriptor;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenSoftmaxAlgorithm_t {
    MIOPEN_SOFTMAX_FAST = 0,
    MIOPEN_SOFTMAX_ACCURATE = 1,
    MIOPEN_SOFTMAX_LOG = 2,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenSoftmaxDescriptor {
    pub _address: u8,
}
pub type miopenSoftmaxDescriptor_t = *mut miopenSoftmaxDescriptor;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenSoftmaxMode_t {
    MIOPEN_SOFTMAX_MODE_INSTANCE = 0,
    MIOPEN_SOFTMAX_MODE_CHANNEL = 1,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenSolution {
    pub _address: u8,
}
pub type miopenSolution_t = *mut miopenSolution;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenStatus_t {
    miopenStatusSuccess = 0,
    miopenStatusNotInitialized = 1,
    miopenStatusInvalidValue = 2,
    miopenStatusBadParm = 3,
    miopenStatusAllocFailed = 4,
    miopenStatusInternalError = 5,
    miopenStatusNotImplemented = 6,
    miopenStatusUnknownError = 7,
    miopenStatusUnsupportedOp = 8,
    miopenStatusGpuOperationsSkipped = 9,
    miopenStatusVersionMismatch = 10,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenTensorArgumentId_t {
    miopenTensorArgumentIdInvalid = 0,
    miopenTensorConvolutionX = 1,
    miopenTensorConvolutionW = 2,
    miopenTensorConvolutionY = 3,
    miopenTensorMhaK = 4,
    miopenTensorMhaQ = 5,
    miopenTensorMhaV = 6,
    miopenTensorMhaDescaleK = 7,
    miopenTensorMhaDescaleQ = 8,
    miopenTensorMhaDescaleV = 9,
    miopenTensorMhaDescaleS = 10,
    miopenTensorMhaScaleS = 11,
    miopenTensorMhaScaleO = 12,
    miopenTensorMhaDropoutProbability = 13,
    miopenTensorMhaDropoutSeed = 14,
    miopenTensorMhaDropoutOffset = 15,
    miopenTensorMhaO = 16,
    miopenTensorMhaAmaxO = 17,
    miopenTensorMhaAmaxS = 18,
    miopenTensorMhaM = 19,
    miopenTensorMhaZInv = 20,
    miopenTensorMhaDO = 21,
    miopenTensorMhaDescaleO = 22,
    miopenTensorMhaDescaleDO = 23,
    miopenTensorMhaDescaleDS = 24,
    miopenTensorMhaScaleDS = 25,
    miopenTensorMhaScaleDQ = 26,
    miopenTensorMhaScaleDK = 27,
    miopenTensorMhaScaleDV = 28,
    miopenTensorMhaDQ = 29,
    miopenTensorMhaDK = 30,
    miopenTensorMhaDV = 31,
    miopenTensorMhaAmaxDQ = 32,
    miopenTensorMhaAmaxDK = 33,
    miopenTensorMhaAmaxDV = 34,
    miopenTensorMhaAmaxDS = 35,
    miopenTensorMhaBias = 36,
    miopenTensorArgumentIsScalar = 2147483648,
    miopenTensorMhaMask = 2147483649,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenTensorArgument_t {
    pub id: miopenTensorArgumentId_t,
    pub descriptor: *mut miopenTensorDescriptor_t,
    pub buffer: *mut ::std::os::raw::c_void,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct miopenTensorDescriptor {
    pub _address: u8,
}
pub type miopenTensorDescriptor_t = *mut miopenTensorDescriptor;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenTensorLayout_t {
    miopenTensorNCHW = 0,
    miopenTensorNHWC = 1,
    miopenTensorCHWN = 2,
    miopenTensorNCHWc4 = 3,
    miopenTensorNCHWc8 = 4,
    miopenTensorCHWNc4 = 5,
    miopenTensorCHWNc8 = 6,
    miopenTensorNCDHW = 7,
    miopenTensorNDHWC = 8,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenTensorOp_t {
    miopenTensorOpAdd = 0,
    miopenTensorOpMul = 1,
    miopenTensorOpMin = 2,
    miopenTensorOpMax = 3,
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum miopenTuningPolicy_t {
    miopenTuningPolicyNone = 1,
    miopenTuningPolicyDbUpdate = 2,
    miopenTuningPolicySearch = 3,
    miopenTuningPolicySearchDbUpdate = 4,
    miopenTuningPolicyDbClean = 5,
}
impl miopenConvolutionFindMode_t {
    pub const miopenConvolutionFindModeDefault: miopenConvolutionFindMode_t =
        miopenConvolutionFindMode_t::miopenConvolutionFindModeDynamicHybrid;
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenActivationDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenActivationBackward") });
        unsafe {
            _f(
                handle, activDesc, alpha, yDesc, y, dyDesc, dy, xDesc, x, beta, dxDesc, dx,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenActivationBackward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenActivationBackward(
                handle, activDesc, alpha, yDesc, y, dyDesc, dy, xDesc, x, beta, dxDesc, dx,
            )
        }
    }
}
pub unsafe fn miopenActivationForward(
    handle: miopenHandle_t,
    activDesc: miopenActivationDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenActivationDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenActivationForward") });
        unsafe { _f(handle, activDesc, alpha, xDesc, x, beta, yDesc, y) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenActivationForward(
                handle: miopenHandle_t,
                activDesc: miopenActivationDescriptor_t,
                alpha: *const ::std::os::raw::c_void,
                xDesc: miopenTensorDescriptor_t,
                x: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                yDesc: miopenTensorDescriptor_t,
                y: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenActivationForward(handle, activDesc, alpha, xDesc, x, beta, yDesc, y) }
    }
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenActivationDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormBackwardActivation") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormBackwardActivation(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormBackwardActivation(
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
    }
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            miopenActivationDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormForwardInferenceActivation") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormForwardInferenceActivation(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormForwardInferenceActivation(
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
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenActivationDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe {
            load::<_F>("miopenBatchNormForwardInferenceActivationInvVariance")
        });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormForwardInferenceActivationInvVariance(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormForwardInferenceActivationInvVariance(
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
    }
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenActivationDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormForwardTrainingActivation") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormForwardTrainingActivation(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormForwardTrainingActivation(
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
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenActivationDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormForwardTrainingActivation_V2") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormForwardTrainingActivation_V2(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormForwardTrainingActivation_V2(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormalizationBackward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormalizationBackward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormalizationBackward(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormalizationBackward_V2") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormalizationBackward_V2(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormalizationBackward_V2(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormalizationForwardInference") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormalizationForwardInference(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormalizationForwardInference(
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
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe {
            load::<_F>("miopenBatchNormalizationForwardInferenceInvVariance")
        });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormalizationForwardInferenceInvVariance(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormalizationForwardInferenceInvVariance(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormalizationForwardInference_V2") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormalizationForwardInference_V2(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormalizationForwardInference_V2(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormalizationForwardTraining") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormalizationForwardTraining(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormalizationForwardTraining(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormalizationForwardTraining_V2") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormalizationForwardTraining_V2(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormalizationForwardTraining_V2(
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
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenBatchNormMode_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenBatchNormalizationForwardTraining_V3") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenBatchNormalizationForwardTraining_V3(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenBatchNormalizationForwardTraining_V3(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenCTCLossAlgo_t,
            miopenCTCLossDescriptor_t,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCTCLoss") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCTCLoss(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenCTCLoss(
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
    }
}
pub unsafe fn miopenCompileFusionPlan(
    handle: miopenHandle_t,
    fusePlanDesc: miopenFusionPlanDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(miopenHandle_t, miopenFusionPlanDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCompileFusionPlan") });
        unsafe { _f(handle, fusePlanDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCompileFusionPlan(
                handle: miopenHandle_t,
                fusePlanDesc: miopenFusionPlanDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCompileFusionPlan(handle, fusePlanDesc) }
    }
}
pub unsafe fn miopenConvolutionBackwardBias(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    dyDesc: miopenTensorDescriptor_t,
    dy: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    dbDesc: miopenTensorDescriptor_t,
    db: *mut ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardBias") });
        unsafe { _f(handle, alpha, dyDesc, dy, beta, dbDesc, db) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardBias(
                handle: miopenHandle_t,
                alpha: *const ::std::os::raw::c_void,
                dyDesc: miopenTensorDescriptor_t,
                dy: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                dbDesc: miopenTensorDescriptor_t,
                db: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenConvolutionBackwardBias(handle, alpha, dyDesc, dy, beta, dbDesc, db) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenConvBwdDataAlgorithm_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardData") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardData(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardData(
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
    }
}
pub unsafe fn miopenConvolutionBackwardDataCompileSolution(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    solution_id: u64,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            u64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S
            .get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardDataCompileSolution") });
        unsafe { _f(handle, dyDesc, wDesc, convDesc, dxDesc, solution_id) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardDataCompileSolution(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dxDesc: miopenTensorDescriptor_t,
                solution_id: u64,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardDataCompileSolution(
                handle,
                dyDesc,
                wDesc,
                convDesc,
                dxDesc,
                solution_id,
            )
        }
    }
}
pub unsafe fn miopenConvolutionBackwardDataGetSolution(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    maxSolutionCount: usize,
    solutionCount: *mut usize,
    solutions: *mut miopenConvSolution_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            usize,
            *mut usize,
            *mut miopenConvSolution_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardDataGetSolution") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardDataGetSolution(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dxDesc: miopenTensorDescriptor_t,
                maxSolutionCount: usize,
                solutionCount: *mut usize,
                solutions: *mut miopenConvSolution_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardDataGetSolution(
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
    }
}
pub unsafe fn miopenConvolutionBackwardDataGetSolutionCount(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    solutionCount: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S
            .get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardDataGetSolutionCount") });
        unsafe { _f(handle, dyDesc, wDesc, convDesc, dxDesc, solutionCount) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardDataGetSolutionCount(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dxDesc: miopenTensorDescriptor_t,
                solutionCount: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardDataGetSolutionCount(
                handle,
                dyDesc,
                wDesc,
                convDesc,
                dxDesc,
                solutionCount,
            )
        }
    }
}
pub unsafe fn miopenConvolutionBackwardDataGetSolutionWorkspaceSize(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    solution_id: u64,
    workSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            u64,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe {
            load::<_F>("miopenConvolutionBackwardDataGetSolutionWorkspaceSize")
        });
        unsafe {
            _f(
                handle,
                dyDesc,
                wDesc,
                convDesc,
                dxDesc,
                solution_id,
                workSpaceSize,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardDataGetSolutionWorkspaceSize(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dxDesc: miopenTensorDescriptor_t,
                solution_id: u64,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardDataGetSolutionWorkspaceSize(
                handle,
                dyDesc,
                wDesc,
                convDesc,
                dxDesc,
                solution_id,
                workSpaceSize,
            )
        }
    }
}
pub unsafe fn miopenConvolutionBackwardDataGetWorkSpaceSize(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dxDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S
            .get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardDataGetWorkSpaceSize") });
        unsafe { _f(handle, dyDesc, wDesc, convDesc, dxDesc, workSpaceSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardDataGetWorkSpaceSize(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dxDesc: miopenTensorDescriptor_t,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardDataGetWorkSpaceSize(
                handle,
                dyDesc,
                wDesc,
                convDesc,
                dxDesc,
                workSpaceSize,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            u64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardDataImmediate") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardDataImmediate(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardDataImmediate(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenConvBwdWeightsAlgorithm_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardWeights") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardWeights(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardWeights(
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
    }
}
pub unsafe fn miopenConvolutionBackwardWeightsCompileSolution(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    solution_id: u64,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            u64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe {
            load::<_F>("miopenConvolutionBackwardWeightsCompileSolution")
        });
        unsafe { _f(handle, dyDesc, xDesc, convDesc, dwDesc, solution_id) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardWeightsCompileSolution(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dwDesc: miopenTensorDescriptor_t,
                solution_id: u64,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardWeightsCompileSolution(
                handle,
                dyDesc,
                xDesc,
                convDesc,
                dwDesc,
                solution_id,
            )
        }
    }
}
pub unsafe fn miopenConvolutionBackwardWeightsGetSolution(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    maxSolutionCount: usize,
    solutionCount: *mut usize,
    solutions: *mut miopenConvSolution_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            usize,
            *mut usize,
            *mut miopenConvSolution_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardWeightsGetSolution") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardWeightsGetSolution(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dwDesc: miopenTensorDescriptor_t,
                maxSolutionCount: usize,
                solutionCount: *mut usize,
                solutions: *mut miopenConvSolution_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardWeightsGetSolution(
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
    }
}
pub unsafe fn miopenConvolutionBackwardWeightsGetSolutionCount(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    solutionCount: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe {
            load::<_F>("miopenConvolutionBackwardWeightsGetSolutionCount")
        });
        unsafe { _f(handle, dyDesc, xDesc, convDesc, dwDesc, solutionCount) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardWeightsGetSolutionCount(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dwDesc: miopenTensorDescriptor_t,
                solutionCount: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardWeightsGetSolutionCount(
                handle,
                dyDesc,
                xDesc,
                convDesc,
                dwDesc,
                solutionCount,
            )
        }
    }
}
pub unsafe fn miopenConvolutionBackwardWeightsGetSolutionWorkspaceSize(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    solution_id: u64,
    workSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            u64,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe {
            load::<_F>("miopenConvolutionBackwardWeightsGetSolutionWorkspaceSize")
        });
        unsafe {
            _f(
                handle,
                dyDesc,
                xDesc,
                convDesc,
                dwDesc,
                solution_id,
                workSpaceSize,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardWeightsGetSolutionWorkspaceSize(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dwDesc: miopenTensorDescriptor_t,
                solution_id: u64,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardWeightsGetSolutionWorkspaceSize(
                handle,
                dyDesc,
                xDesc,
                convDesc,
                dwDesc,
                solution_id,
                workSpaceSize,
            )
        }
    }
}
pub unsafe fn miopenConvolutionBackwardWeightsGetWorkSpaceSize(
    handle: miopenHandle_t,
    dyDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    dwDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe {
            load::<_F>("miopenConvolutionBackwardWeightsGetWorkSpaceSize")
        });
        unsafe { _f(handle, dyDesc, xDesc, convDesc, dwDesc, workSpaceSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardWeightsGetWorkSpaceSize(
                handle: miopenHandle_t,
                dyDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                dwDesc: miopenTensorDescriptor_t,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardWeightsGetWorkSpaceSize(
                handle,
                dyDesc,
                xDesc,
                convDesc,
                dwDesc,
                workSpaceSize,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            u64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionBackwardWeightsImmediate") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBackwardWeightsImmediate(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBackwardWeightsImmediate(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenConvFwdAlgorithm_t,
            *mut ::std::os::raw::c_void,
            usize,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenActivationDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionBiasActivationForward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionBiasActivationForward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionBiasActivationForward(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenConvFwdAlgorithm_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionForward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionForward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionForward(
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
    }
}
pub unsafe fn miopenConvolutionForwardBias(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    bDesc: miopenTensorDescriptor_t,
    b: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionForwardBias") });
        unsafe { _f(handle, alpha, bDesc, b, beta, yDesc, y) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionForwardBias(
                handle: miopenHandle_t,
                alpha: *const ::std::os::raw::c_void,
                bDesc: miopenTensorDescriptor_t,
                b: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                yDesc: miopenTensorDescriptor_t,
                y: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenConvolutionForwardBias(handle, alpha, bDesc, b, beta, yDesc, y) }
    }
}
pub unsafe fn miopenConvolutionForwardCompileSolution(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    solution_id: u64,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            u64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionForwardCompileSolution") });
        unsafe { _f(handle, wDesc, xDesc, convDesc, yDesc, solution_id) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionForwardCompileSolution(
                handle: miopenHandle_t,
                wDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                yDesc: miopenTensorDescriptor_t,
                solution_id: u64,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionForwardCompileSolution(
                handle,
                wDesc,
                xDesc,
                convDesc,
                yDesc,
                solution_id,
            )
        }
    }
}
pub unsafe fn miopenConvolutionForwardGetSolution(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    maxSolutionCount: usize,
    solutionCount: *mut usize,
    solutions: *mut miopenConvSolution_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            usize,
            *mut usize,
            *mut miopenConvSolution_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionForwardGetSolution") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionForwardGetSolution(
                handle: miopenHandle_t,
                wDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                yDesc: miopenTensorDescriptor_t,
                maxSolutionCount: usize,
                solutionCount: *mut usize,
                solutions: *mut miopenConvSolution_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionForwardGetSolution(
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
    }
}
pub unsafe fn miopenConvolutionForwardGetSolutionCount(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    solutionCount: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionForwardGetSolutionCount") });
        unsafe { _f(handle, wDesc, xDesc, convDesc, yDesc, solutionCount) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionForwardGetSolutionCount(
                handle: miopenHandle_t,
                wDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                yDesc: miopenTensorDescriptor_t,
                solutionCount: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionForwardGetSolutionCount(
                handle,
                wDesc,
                xDesc,
                convDesc,
                yDesc,
                solutionCount,
            )
        }
    }
}
pub unsafe fn miopenConvolutionForwardGetSolutionWorkspaceSize(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    solution_id: u64,
    workSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            u64,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe {
            load::<_F>("miopenConvolutionForwardGetSolutionWorkspaceSize")
        });
        unsafe {
            _f(
                handle,
                wDesc,
                xDesc,
                convDesc,
                yDesc,
                solution_id,
                workSpaceSize,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionForwardGetSolutionWorkspaceSize(
                handle: miopenHandle_t,
                wDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                yDesc: miopenTensorDescriptor_t,
                solution_id: u64,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionForwardGetSolutionWorkspaceSize(
                handle,
                wDesc,
                xDesc,
                convDesc,
                yDesc,
                solution_id,
                workSpaceSize,
            )
        }
    }
}
pub unsafe fn miopenConvolutionForwardGetWorkSpaceSize(
    handle: miopenHandle_t,
    wDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionForwardGetWorkSpaceSize") });
        unsafe { _f(handle, wDesc, xDesc, convDesc, yDesc, workSpaceSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionForwardGetWorkSpaceSize(
                handle: miopenHandle_t,
                wDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                yDesc: miopenTensorDescriptor_t,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionForwardGetWorkSpaceSize(
                handle,
                wDesc,
                xDesc,
                convDesc,
                yDesc,
                workSpaceSize,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            u64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenConvolutionForwardImmediate") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenConvolutionForwardImmediate(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenConvolutionForwardImmediate(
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
    }
}
pub unsafe fn miopenCreate(handle: *mut miopenHandle_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenHandle_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreate") });
        unsafe { _f(handle) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreate(handle: *mut miopenHandle_t) -> miopenStatus_t;
        }
        unsafe { miopenCreate(handle) }
    }
}
pub unsafe fn miopenCreateActivationDescriptor(
    activDesc: *mut miopenActivationDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenActivationDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateActivationDescriptor") });
        unsafe { _f(activDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateActivationDescriptor(
                activDesc: *mut miopenActivationDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateActivationDescriptor(activDesc) }
    }
}
pub unsafe fn miopenCreateCTCLossDescriptor(
    ctcLossDesc: *mut miopenCTCLossDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenCTCLossDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateCTCLossDescriptor") });
        unsafe { _f(ctcLossDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateCTCLossDescriptor(
                ctcLossDesc: *mut miopenCTCLossDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateCTCLossDescriptor(ctcLossDesc) }
    }
}
pub unsafe fn miopenCreateConvProblem(
    problem: *mut miopenProblem_t,
    operatorDesc: miopenConvolutionDescriptor_t,
    direction: miopenProblemDirection_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut miopenProblem_t,
            miopenConvolutionDescriptor_t,
            miopenProblemDirection_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateConvProblem") });
        unsafe { _f(problem, operatorDesc, direction) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateConvProblem(
                problem: *mut miopenProblem_t,
                operatorDesc: miopenConvolutionDescriptor_t,
                direction: miopenProblemDirection_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateConvProblem(problem, operatorDesc, direction) }
    }
}
pub unsafe fn miopenCreateConvolutionDescriptor(
    convDesc: *mut miopenConvolutionDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenConvolutionDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateConvolutionDescriptor") });
        unsafe { _f(convDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateConvolutionDescriptor(
                convDesc: *mut miopenConvolutionDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateConvolutionDescriptor(convDesc) }
    }
}
pub unsafe fn miopenCreateDropoutDescriptor(
    dropoutDesc: *mut miopenDropoutDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenDropoutDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateDropoutDescriptor") });
        unsafe { _f(dropoutDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateDropoutDescriptor(
                dropoutDesc: *mut miopenDropoutDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateDropoutDescriptor(dropoutDesc) }
    }
}
pub unsafe fn miopenCreateFindOptions(options: *mut miopenFindOptions_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenFindOptions_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateFindOptions") });
        unsafe { _f(options) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateFindOptions(options: *mut miopenFindOptions_t) -> miopenStatus_t;
        }
        unsafe { miopenCreateFindOptions(options) }
    }
}
pub unsafe fn miopenCreateFusionPlan(
    fusePlanDesc: *mut miopenFusionPlanDescriptor_t,
    fuseDirection: miopenFusionDirection_t,
    inputDesc: miopenTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut miopenFusionPlanDescriptor_t,
            miopenFusionDirection_t,
            miopenTensorDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateFusionPlan") });
        unsafe { _f(fusePlanDesc, fuseDirection, inputDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateFusionPlan(
                fusePlanDesc: *mut miopenFusionPlanDescriptor_t,
                fuseDirection: miopenFusionDirection_t,
                inputDesc: miopenTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateFusionPlan(fusePlanDesc, fuseDirection, inputDesc) }
    }
}
pub unsafe fn miopenCreateLRNDescriptor(lrnDesc: *mut miopenLRNDescriptor_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenLRNDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateLRNDescriptor") });
        unsafe { _f(lrnDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateLRNDescriptor(lrnDesc: *mut miopenLRNDescriptor_t) -> miopenStatus_t;
        }
        unsafe { miopenCreateLRNDescriptor(lrnDesc) }
    }
}
pub unsafe fn miopenCreateMhaDescriptor(mhaDesc: *mut miopenMhaDescriptor_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenMhaDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateMhaDescriptor") });
        unsafe { _f(mhaDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateMhaDescriptor(mhaDesc: *mut miopenMhaDescriptor_t) -> miopenStatus_t;
        }
        unsafe { miopenCreateMhaDescriptor(mhaDesc) }
    }
}
pub unsafe fn miopenCreateMhaProblem(
    problem: *mut miopenProblem_t,
    operatorDesc: miopenMhaDescriptor_t,
    direction: miopenProblemDirection_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut miopenProblem_t,
            miopenMhaDescriptor_t,
            miopenProblemDirection_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateMhaProblem") });
        unsafe { _f(problem, operatorDesc, direction) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateMhaProblem(
                problem: *mut miopenProblem_t,
                operatorDesc: miopenMhaDescriptor_t,
                direction: miopenProblemDirection_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateMhaProblem(problem, operatorDesc, direction) }
    }
}
pub unsafe fn miopenCreateOpActivationBackward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    activBwdOp: *mut miopenFusionOpDescriptor_t,
    mode: miopenActivationMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            *mut miopenFusionOpDescriptor_t,
            miopenActivationMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateOpActivationBackward") });
        unsafe { _f(fusePlanDesc, activBwdOp, mode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateOpActivationBackward(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                activBwdOp: *mut miopenFusionOpDescriptor_t,
                mode: miopenActivationMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateOpActivationBackward(fusePlanDesc, activBwdOp, mode) }
    }
}
pub unsafe fn miopenCreateOpActivationForward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    activFwdOp: *mut miopenFusionOpDescriptor_t,
    mode: miopenActivationMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            *mut miopenFusionOpDescriptor_t,
            miopenActivationMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateOpActivationForward") });
        unsafe { _f(fusePlanDesc, activFwdOp, mode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateOpActivationForward(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                activFwdOp: *mut miopenFusionOpDescriptor_t,
                mode: miopenActivationMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateOpActivationForward(fusePlanDesc, activFwdOp, mode) }
    }
}
pub unsafe fn miopenCreateOpBatchNormBackward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    bnBwdOp: *mut miopenFusionOpDescriptor_t,
    bn_mode: miopenBatchNormMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            *mut miopenFusionOpDescriptor_t,
            miopenBatchNormMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateOpBatchNormBackward") });
        unsafe { _f(fusePlanDesc, bnBwdOp, bn_mode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateOpBatchNormBackward(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                bnBwdOp: *mut miopenFusionOpDescriptor_t,
                bn_mode: miopenBatchNormMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateOpBatchNormBackward(fusePlanDesc, bnBwdOp, bn_mode) }
    }
}
pub unsafe fn miopenCreateOpBatchNormForward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    bnFwdOp: *mut miopenFusionOpDescriptor_t,
    bn_mode: miopenBatchNormMode_t,
    runningMeanVariance: bool,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            *mut miopenFusionOpDescriptor_t,
            miopenBatchNormMode_t,
            bool,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateOpBatchNormForward") });
        unsafe { _f(fusePlanDesc, bnFwdOp, bn_mode, runningMeanVariance) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateOpBatchNormForward(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                bnFwdOp: *mut miopenFusionOpDescriptor_t,
                bn_mode: miopenBatchNormMode_t,
                runningMeanVariance: bool,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenCreateOpBatchNormForward(fusePlanDesc, bnFwdOp, bn_mode, runningMeanVariance)
        }
    }
}
pub unsafe fn miopenCreateOpBatchNormInference(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    bnOp: *mut miopenFusionOpDescriptor_t,
    bn_mode: miopenBatchNormMode_t,
    bnScaleBiasMeanVarDesc: miopenTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            *mut miopenFusionOpDescriptor_t,
            miopenBatchNormMode_t,
            miopenTensorDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateOpBatchNormInference") });
        unsafe { _f(fusePlanDesc, bnOp, bn_mode, bnScaleBiasMeanVarDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateOpBatchNormInference(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                bnOp: *mut miopenFusionOpDescriptor_t,
                bn_mode: miopenBatchNormMode_t,
                bnScaleBiasMeanVarDesc: miopenTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenCreateOpBatchNormInference(fusePlanDesc, bnOp, bn_mode, bnScaleBiasMeanVarDesc)
        }
    }
}
pub unsafe fn miopenCreateOpBiasForward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    biasOp: *mut miopenFusionOpDescriptor_t,
    bDesc: miopenTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            *mut miopenFusionOpDescriptor_t,
            miopenTensorDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateOpBiasForward") });
        unsafe { _f(fusePlanDesc, biasOp, bDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateOpBiasForward(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                biasOp: *mut miopenFusionOpDescriptor_t,
                bDesc: miopenTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateOpBiasForward(fusePlanDesc, biasOp, bDesc) }
    }
}
pub unsafe fn miopenCreateOpConvForward(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    convOp: *mut miopenFusionOpDescriptor_t,
    convDesc: miopenConvolutionDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            *mut miopenFusionOpDescriptor_t,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateOpConvForward") });
        unsafe { _f(fusePlanDesc, convOp, convDesc, wDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateOpConvForward(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                convOp: *mut miopenFusionOpDescriptor_t,
                convDesc: miopenConvolutionDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateOpConvForward(fusePlanDesc, convOp, convDesc, wDesc) }
    }
}
pub unsafe fn miopenCreateOperatorArgs(args: *mut miopenOperatorArgs_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenOperatorArgs_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateOperatorArgs") });
        unsafe { _f(args) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateOperatorArgs(args: *mut miopenOperatorArgs_t) -> miopenStatus_t;
        }
        unsafe { miopenCreateOperatorArgs(args) }
    }
}
pub unsafe fn miopenCreatePoolingDescriptor(
    poolDesc: *mut miopenPoolingDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenPoolingDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreatePoolingDescriptor") });
        unsafe { _f(poolDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreatePoolingDescriptor(
                poolDesc: *mut miopenPoolingDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreatePoolingDescriptor(poolDesc) }
    }
}
pub unsafe fn miopenCreateRNNDescriptor(rnnDesc: *mut miopenRNNDescriptor_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenRNNDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateRNNDescriptor") });
        unsafe { _f(rnnDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateRNNDescriptor(rnnDesc: *mut miopenRNNDescriptor_t) -> miopenStatus_t;
        }
        unsafe { miopenCreateRNNDescriptor(rnnDesc) }
    }
}
pub unsafe fn miopenCreateReduceTensorDescriptor(
    reduceTensorDesc: *mut miopenReduceTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenReduceTensorDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateReduceTensorDescriptor") });
        unsafe { _f(reduceTensorDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateReduceTensorDescriptor(
                reduceTensorDesc: *mut miopenReduceTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateReduceTensorDescriptor(reduceTensorDesc) }
    }
}
pub unsafe fn miopenCreateSeqTensorDescriptor(
    tensorDesc: *mut miopenSeqTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenSeqTensorDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateSeqTensorDescriptor") });
        unsafe { _f(tensorDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateSeqTensorDescriptor(
                tensorDesc: *mut miopenSeqTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateSeqTensorDescriptor(tensorDesc) }
    }
}
pub unsafe fn miopenCreateSoftmaxDescriptor(
    softmaxDesc: *mut miopenSoftmaxDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenSoftmaxDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateSoftmaxDescriptor") });
        unsafe { _f(softmaxDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateSoftmaxDescriptor(
                softmaxDesc: *mut miopenSoftmaxDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateSoftmaxDescriptor(softmaxDesc) }
    }
}
pub unsafe fn miopenCreateTensorDescriptor(
    tensorDesc: *mut miopenTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut miopenTensorDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateTensorDescriptor") });
        unsafe { _f(tensorDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateTensorDescriptor(
                tensorDesc: *mut miopenTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateTensorDescriptor(tensorDesc) }
    }
}
pub unsafe fn miopenCreateWithStream(
    handle: *mut miopenHandle_t,
    stream: miopenAcceleratorQueue_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(*mut miopenHandle_t, miopenAcceleratorQueue_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenCreateWithStream") });
        unsafe { _f(handle, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenCreateWithStream(
                handle: *mut miopenHandle_t,
                stream: miopenAcceleratorQueue_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenCreateWithStream(handle, stream) }
    }
}
pub unsafe fn miopenDeriveBNTensorDescriptor(
    derivedBnDesc: miopenTensorDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    bn_mode: miopenBatchNormMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenBatchNormMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDeriveBNTensorDescriptor") });
        unsafe { _f(derivedBnDesc, xDesc, bn_mode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDeriveBNTensorDescriptor(
                derivedBnDesc: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                bn_mode: miopenBatchNormMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDeriveBNTensorDescriptor(derivedBnDesc, xDesc, bn_mode) }
    }
}
pub unsafe fn miopenDestroy(handle: miopenHandle_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenHandle_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroy") });
        unsafe { _f(handle) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroy(handle: miopenHandle_t) -> miopenStatus_t;
        }
        unsafe { miopenDestroy(handle) }
    }
}
pub unsafe fn miopenDestroyActivationDescriptor(
    activDesc: miopenActivationDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenActivationDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyActivationDescriptor") });
        unsafe { _f(activDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyActivationDescriptor(
                activDesc: miopenActivationDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDestroyActivationDescriptor(activDesc) }
    }
}
pub unsafe fn miopenDestroyCTCLossDescriptor(
    ctcLossDesc: miopenCTCLossDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenCTCLossDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyCTCLossDescriptor") });
        unsafe { _f(ctcLossDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyCTCLossDescriptor(
                ctcLossDesc: miopenCTCLossDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDestroyCTCLossDescriptor(ctcLossDesc) }
    }
}
pub unsafe fn miopenDestroyConvolutionDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenConvolutionDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyConvolutionDescriptor") });
        unsafe { _f(convDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyConvolutionDescriptor(
                convDesc: miopenConvolutionDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDestroyConvolutionDescriptor(convDesc) }
    }
}
pub unsafe fn miopenDestroyDropoutDescriptor(
    dropoutDesc: miopenDropoutDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenDropoutDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyDropoutDescriptor") });
        unsafe { _f(dropoutDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyDropoutDescriptor(
                dropoutDesc: miopenDropoutDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDestroyDropoutDescriptor(dropoutDesc) }
    }
}
pub unsafe fn miopenDestroyFindOptions(options: miopenFindOptions_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenFindOptions_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyFindOptions") });
        unsafe { _f(options) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyFindOptions(options: miopenFindOptions_t) -> miopenStatus_t;
        }
        unsafe { miopenDestroyFindOptions(options) }
    }
}
pub unsafe fn miopenDestroyFusionPlan(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenFusionPlanDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyFusionPlan") });
        unsafe { _f(fusePlanDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyFusionPlan(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDestroyFusionPlan(fusePlanDesc) }
    }
}
pub unsafe fn miopenDestroyLRNDescriptor(lrnDesc: miopenLRNDescriptor_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenLRNDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyLRNDescriptor") });
        unsafe { _f(lrnDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyLRNDescriptor(lrnDesc: miopenLRNDescriptor_t) -> miopenStatus_t;
        }
        unsafe { miopenDestroyLRNDescriptor(lrnDesc) }
    }
}
pub unsafe fn miopenDestroyOperatorArgs(args: miopenOperatorArgs_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenOperatorArgs_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyOperatorArgs") });
        unsafe { _f(args) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyOperatorArgs(args: miopenOperatorArgs_t) -> miopenStatus_t;
        }
        unsafe { miopenDestroyOperatorArgs(args) }
    }
}
pub unsafe fn miopenDestroyPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenPoolingDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyPoolingDescriptor") });
        unsafe { _f(poolDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyPoolingDescriptor(
                poolDesc: miopenPoolingDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDestroyPoolingDescriptor(poolDesc) }
    }
}
pub unsafe fn miopenDestroyProblem(problem: miopenProblem_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenProblem_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyProblem") });
        unsafe { _f(problem) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyProblem(problem: miopenProblem_t) -> miopenStatus_t;
        }
        unsafe { miopenDestroyProblem(problem) }
    }
}
pub unsafe fn miopenDestroyRNNDescriptor(rnnDesc: miopenRNNDescriptor_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenRNNDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyRNNDescriptor") });
        unsafe { _f(rnnDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyRNNDescriptor(rnnDesc: miopenRNNDescriptor_t) -> miopenStatus_t;
        }
        unsafe { miopenDestroyRNNDescriptor(rnnDesc) }
    }
}
pub unsafe fn miopenDestroyReduceTensorDescriptor(
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenReduceTensorDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyReduceTensorDescriptor") });
        unsafe { _f(reduceTensorDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyReduceTensorDescriptor(
                reduceTensorDesc: miopenReduceTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDestroyReduceTensorDescriptor(reduceTensorDesc) }
    }
}
pub unsafe fn miopenDestroySeqTensorDescriptor(
    tensorDesc: miopenSeqTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenSeqTensorDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroySeqTensorDescriptor") });
        unsafe { _f(tensorDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroySeqTensorDescriptor(
                tensorDesc: miopenSeqTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDestroySeqTensorDescriptor(tensorDesc) }
    }
}
pub unsafe fn miopenDestroySolution(solution: miopenSolution_t) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenSolution_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroySolution") });
        unsafe { _f(solution) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroySolution(solution: miopenSolution_t) -> miopenStatus_t;
        }
        unsafe { miopenDestroySolution(solution) }
    }
}
pub unsafe fn miopenDestroyTensorDescriptor(
    tensorDesc: miopenTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenTensorDescriptor_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDestroyTensorDescriptor") });
        unsafe { _f(tensorDesc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDestroyTensorDescriptor(
                tensorDesc: miopenTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDestroyTensorDescriptor(tensorDesc) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenDropoutDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDropoutBackward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDropoutBackward(
                handle: miopenHandle_t,
                dropoutDesc: miopenDropoutDescriptor_t,
                noise_shape: miopenTensorDescriptor_t,
                dyDesc: miopenTensorDescriptor_t,
                dy: *const ::std::os::raw::c_void,
                dxDesc: miopenTensorDescriptor_t,
                dx: *mut ::std::os::raw::c_void,
                reserveSpace: *mut ::std::os::raw::c_void,
                reserveSpaceSizeInBytes: usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenDropoutBackward(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenDropoutDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDropoutForward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDropoutForward(
                handle: miopenHandle_t,
                dropoutDesc: miopenDropoutDescriptor_t,
                noise_shape: miopenTensorDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                x: *const ::std::os::raw::c_void,
                yDesc: miopenTensorDescriptor_t,
                y: *mut ::std::os::raw::c_void,
                reserveSpace: *mut ::std::os::raw::c_void,
                reserveSpaceSizeInBytes: usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenDropoutForward(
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
    }
}
pub unsafe fn miopenDropoutGetReserveSpaceSize(
    xDesc: miopenTensorDescriptor_t,
    reserveSpaceSizeInBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenTensorDescriptor_t, *mut usize) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDropoutGetReserveSpaceSize") });
        unsafe { _f(xDesc, reserveSpaceSizeInBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDropoutGetReserveSpaceSize(
                xDesc: miopenTensorDescriptor_t,
                reserveSpaceSizeInBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDropoutGetReserveSpaceSize(xDesc, reserveSpaceSizeInBytes) }
    }
}
pub unsafe fn miopenDropoutGetStatesSize(
    handle: miopenHandle_t,
    stateSizeInBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenHandle_t, *mut usize) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenDropoutGetStatesSize") });
        unsafe { _f(handle, stateSizeInBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenDropoutGetStatesSize(
                handle: miopenHandle_t,
                stateSizeInBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenDropoutGetStatesSize(handle, stateSizeInBytes) }
    }
}
pub unsafe fn miopenEnableProfiling(handle: miopenHandle_t, enable: bool) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenHandle_t, bool) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenEnableProfiling") });
        unsafe { _f(handle, enable) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenEnableProfiling(handle: miopenHandle_t, enable: bool) -> miopenStatus_t;
        }
        unsafe { miopenEnableProfiling(handle, enable) }
    }
}
pub unsafe fn miopenExecuteFusionPlan(
    handle: miopenHandle_t,
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    inputDesc: miopenTensorDescriptor_t,
    input: *const ::std::os::raw::c_void,
    outputDesc: miopenTensorDescriptor_t,
    output: *mut ::std::os::raw::c_void,
    args: miopenOperatorArgs_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenFusionPlanDescriptor_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenOperatorArgs_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenExecuteFusionPlan") });
        unsafe {
            _f(
                handle,
                fusePlanDesc,
                inputDesc,
                input,
                outputDesc,
                output,
                args,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenExecuteFusionPlan(
                handle: miopenHandle_t,
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                inputDesc: miopenTensorDescriptor_t,
                input: *const ::std::os::raw::c_void,
                outputDesc: miopenTensorDescriptor_t,
                output: *mut ::std::os::raw::c_void,
                args: miopenOperatorArgs_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenExecuteFusionPlan(
                handle,
                fusePlanDesc,
                inputDesc,
                input,
                outputDesc,
                output,
                args,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenFusionPlanDescriptor_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenOperatorArgs_t,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenExecuteFusionPlan_v2") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenExecuteFusionPlan_v2(
                handle: miopenHandle_t,
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                inputDesc: miopenTensorDescriptor_t,
                input: *const ::std::os::raw::c_void,
                outputDesc: miopenTensorDescriptor_t,
                output: *mut ::std::os::raw::c_void,
                args: miopenOperatorArgs_t,
                workspace: *mut ::std::os::raw::c_void,
                workspaceSize: usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenExecuteFusionPlan_v2(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut miopenConvAlgoPerf_t,
            *mut ::std::os::raw::c_void,
            usize,
            bool,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenFindConvolutionBackwardDataAlgorithm") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenFindConvolutionBackwardDataAlgorithm(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenFindConvolutionBackwardDataAlgorithm(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut miopenConvAlgoPerf_t,
            *mut ::std::os::raw::c_void,
            usize,
            bool,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S
            .get_or_init(|| unsafe { load::<_F>("miopenFindConvolutionBackwardWeightsAlgorithm") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenFindConvolutionBackwardWeightsAlgorithm(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenFindConvolutionBackwardWeightsAlgorithm(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut miopenConvAlgoPerf_t,
            *mut ::std::os::raw::c_void,
            usize,
            bool,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenFindConvolutionForwardAlgorithm") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenFindConvolutionForwardAlgorithm(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenFindConvolutionForwardAlgorithm(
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
    }
}
pub unsafe fn miopenFindSolutions(
    handle: miopenHandle_t,
    problem: miopenProblem_t,
    options: miopenFindOptions_t,
    solutions: *mut miopenSolution_t,
    numSolutions: *mut usize,
    maxSolutions: usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenProblem_t,
            miopenFindOptions_t,
            *mut miopenSolution_t,
            *mut usize,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenFindSolutions") });
        unsafe {
            _f(
                handle,
                problem,
                options,
                solutions,
                numSolutions,
                maxSolutions,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenFindSolutions(
                handle: miopenHandle_t,
                problem: miopenProblem_t,
                options: miopenFindOptions_t,
                solutions: *mut miopenSolution_t,
                numSolutions: *mut usize,
                maxSolutions: usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenFindSolutions(
                handle,
                problem,
                options,
                solutions,
                numSolutions,
                maxSolutions,
            )
        }
    }
}
pub unsafe fn miopenFusionPlanConvolutionGetAlgo(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    requestAlgoCount: ::std::os::raw::c_int,
    returnedAlgoCount: *mut ::std::os::raw::c_int,
    returnedAlgos: *mut miopenConvFwdAlgorithm_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut miopenConvFwdAlgorithm_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenFusionPlanConvolutionGetAlgo") });
        unsafe {
            _f(
                fusePlanDesc,
                requestAlgoCount,
                returnedAlgoCount,
                returnedAlgos,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenFusionPlanConvolutionGetAlgo(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                requestAlgoCount: ::std::os::raw::c_int,
                returnedAlgoCount: *mut ::std::os::raw::c_int,
                returnedAlgos: *mut miopenConvFwdAlgorithm_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenFusionPlanConvolutionGetAlgo(
                fusePlanDesc,
                requestAlgoCount,
                returnedAlgoCount,
                returnedAlgos,
            )
        }
    }
}
pub unsafe fn miopenFusionPlanConvolutionSetAlgo(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    algo: miopenConvFwdAlgorithm_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            miopenConvFwdAlgorithm_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenFusionPlanConvolutionSetAlgo") });
        unsafe { _f(fusePlanDesc, algo) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenFusionPlanConvolutionSetAlgo(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                algo: miopenConvFwdAlgorithm_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenFusionPlanConvolutionSetAlgo(fusePlanDesc, algo) }
    }
}
pub unsafe fn miopenFusionPlanGetOp(
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    op_idx: ::std::os::raw::c_int,
    op: *mut miopenFusionOpDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFusionPlanDescriptor_t,
            ::std::os::raw::c_int,
            *mut miopenFusionOpDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenFusionPlanGetOp") });
        unsafe { _f(fusePlanDesc, op_idx, op) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenFusionPlanGetOp(
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                op_idx: ::std::os::raw::c_int,
                op: *mut miopenFusionOpDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenFusionPlanGetOp(fusePlanDesc, op_idx, op) }
    }
}
pub unsafe fn miopenFusionPlanGetWorkSpaceSize(
    handle: miopenHandle_t,
    fusePlanDesc: miopenFusionPlanDescriptor_t,
    workSpaceSize: *mut usize,
    algo: miopenConvFwdAlgorithm_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenFusionPlanDescriptor_t,
            *mut usize,
            miopenConvFwdAlgorithm_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenFusionPlanGetWorkSpaceSize") });
        unsafe { _f(handle, fusePlanDesc, workSpaceSize, algo) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenFusionPlanGetWorkSpaceSize(
                handle: miopenHandle_t,
                fusePlanDesc: miopenFusionPlanDescriptor_t,
                workSpaceSize: *mut usize,
                algo: miopenConvFwdAlgorithm_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenFusionPlanGetWorkSpaceSize(handle, fusePlanDesc, workSpaceSize, algo) }
    }
}
pub unsafe fn miopenGet2dPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
    mode: *mut miopenPoolingMode_t,
    windowHeight: *mut ::std::os::raw::c_int,
    windowWidth: *mut ::std::os::raw::c_int,
    pad_h: *mut ::std::os::raw::c_int,
    pad_w: *mut ::std::os::raw::c_int,
    stride_h: *mut ::std::os::raw::c_int,
    stride_w: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            *mut miopenPoolingMode_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGet2dPoolingDescriptor") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGet2dPoolingDescriptor(
                poolDesc: miopenPoolingDescriptor_t,
                mode: *mut miopenPoolingMode_t,
                windowHeight: *mut ::std::os::raw::c_int,
                windowWidth: *mut ::std::os::raw::c_int,
                pad_h: *mut ::std::os::raw::c_int,
                pad_w: *mut ::std::os::raw::c_int,
                stride_h: *mut ::std::os::raw::c_int,
                stride_w: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGet2dPoolingDescriptor(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenTensorDescriptor_t,
            *mut miopenDataType_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGet4dTensorDescriptor") });
        unsafe {
            _f(
                tensorDesc, dataType, n, c, h, w, nStride, cStride, hStride, wStride,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGet4dTensorDescriptor(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGet4dTensorDescriptor(
                tensorDesc, dataType, n, c, h, w, nStride, cStride, hStride, wStride,
            )
        }
    }
}
pub unsafe fn miopenGetActivationDescriptor(
    activDesc: miopenActivationDescriptor_t,
    mode: *mut miopenActivationMode_t,
    activAlpha: *mut f64,
    activBeta: *mut f64,
    activGamma: *mut f64,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenActivationDescriptor_t,
            *mut miopenActivationMode_t,
            *mut f64,
            *mut f64,
            *mut f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetActivationDescriptor") });
        unsafe { _f(activDesc, mode, activAlpha, activBeta, activGamma) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetActivationDescriptor(
                activDesc: miopenActivationDescriptor_t,
                mode: *mut miopenActivationMode_t,
                activAlpha: *mut f64,
                activBeta: *mut f64,
                activGamma: *mut f64,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetActivationDescriptor(activDesc, mode, activAlpha, activBeta, activGamma) }
    }
}
pub unsafe fn miopenGetCTCLossDescriptor(
    ctcLossDesc: miopenCTCLossDescriptor_t,
    dataType: *mut miopenDataType_t,
    blank_label_id: *mut ::std::os::raw::c_int,
    apply_softmax_layer: *mut bool,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenCTCLossDescriptor_t,
            *mut miopenDataType_t,
            *mut ::std::os::raw::c_int,
            *mut bool,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetCTCLossDescriptor") });
        unsafe { _f(ctcLossDesc, dataType, blank_label_id, apply_softmax_layer) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetCTCLossDescriptor(
                ctcLossDesc: miopenCTCLossDescriptor_t,
                dataType: *mut miopenDataType_t,
                blank_label_id: *mut ::std::os::raw::c_int,
                apply_softmax_layer: *mut bool,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetCTCLossDescriptor(ctcLossDesc, dataType, blank_label_id, apply_softmax_layer)
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            miopenCTCLossAlgo_t,
            miopenCTCLossDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetCTCLossWorkspaceSize") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetCTCLossWorkspaceSize(
                handle: miopenHandle_t,
                probsDesc: miopenTensorDescriptor_t,
                gradientsDesc: miopenTensorDescriptor_t,
                labels: *const ::std::os::raw::c_int,
                labelLengths: *const ::std::os::raw::c_int,
                inputLengths: *const ::std::os::raw::c_int,
                algo: miopenCTCLossAlgo_t,
                ctcLossDesc: miopenCTCLossDescriptor_t,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetCTCLossWorkspaceSize(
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
    }
}
pub unsafe fn miopenGetConvolutionAttribute(
    convDesc: miopenConvolutionDescriptor_t,
    attr: miopenConvolutionAttrib_t,
    value: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            miopenConvolutionAttrib_t,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetConvolutionAttribute") });
        unsafe { _f(convDesc, attr, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetConvolutionAttribute(
                convDesc: miopenConvolutionDescriptor_t,
                attr: miopenConvolutionAttrib_t,
                value: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetConvolutionAttribute(convDesc, attr, value) }
    }
}
pub unsafe fn miopenGetConvolutionDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
    c_mode: *mut miopenConvolutionMode_t,
    pad_h: *mut ::std::os::raw::c_int,
    pad_w: *mut ::std::os::raw::c_int,
    stride_h: *mut ::std::os::raw::c_int,
    stride_w: *mut ::std::os::raw::c_int,
    dilation_h: *mut ::std::os::raw::c_int,
    dilation_w: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            *mut miopenConvolutionMode_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetConvolutionDescriptor") });
        unsafe {
            _f(
                convDesc, c_mode, pad_h, pad_w, stride_h, stride_w, dilation_h, dilation_w,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetConvolutionDescriptor(
                convDesc: miopenConvolutionDescriptor_t,
                c_mode: *mut miopenConvolutionMode_t,
                pad_h: *mut ::std::os::raw::c_int,
                pad_w: *mut ::std::os::raw::c_int,
                stride_h: *mut ::std::os::raw::c_int,
                stride_w: *mut ::std::os::raw::c_int,
                dilation_h: *mut ::std::os::raw::c_int,
                dilation_w: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetConvolutionDescriptor(
                convDesc, c_mode, pad_h, pad_w, stride_h, stride_w, dilation_h, dilation_w,
            )
        }
    }
}
pub unsafe fn miopenGetConvolutionFindMode(
    convDesc: miopenConvolutionDescriptor_t,
    findMode: *mut miopenConvolutionFindMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            *mut miopenConvolutionFindMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetConvolutionFindMode") });
        unsafe { _f(convDesc, findMode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetConvolutionFindMode(
                convDesc: miopenConvolutionDescriptor_t,
                findMode: *mut miopenConvolutionFindMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetConvolutionFindMode(convDesc, findMode) }
    }
}
pub unsafe fn miopenGetConvolutionForwardOutputDim(
    convDesc: miopenConvolutionDescriptor_t,
    inputTensorDesc: miopenTensorDescriptor_t,
    filterDesc: miopenTensorDescriptor_t,
    n: *mut ::std::os::raw::c_int,
    c: *mut ::std::os::raw::c_int,
    h: *mut ::std::os::raw::c_int,
    w: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetConvolutionForwardOutputDim") });
        unsafe { _f(convDesc, inputTensorDesc, filterDesc, n, c, h, w) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetConvolutionForwardOutputDim(
                convDesc: miopenConvolutionDescriptor_t,
                inputTensorDesc: miopenTensorDescriptor_t,
                filterDesc: miopenTensorDescriptor_t,
                n: *mut ::std::os::raw::c_int,
                c: *mut ::std::os::raw::c_int,
                h: *mut ::std::os::raw::c_int,
                w: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetConvolutionForwardOutputDim(convDesc, inputTensorDesc, filterDesc, n, c, h, w)
        }
    }
}
pub unsafe fn miopenGetConvolutionGroupCount(
    convDesc: miopenConvolutionDescriptor_t,
    groupCount: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetConvolutionGroupCount") });
        unsafe { _f(convDesc, groupCount) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetConvolutionGroupCount(
                convDesc: miopenConvolutionDescriptor_t,
                groupCount: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetConvolutionGroupCount(convDesc, groupCount) }
    }
}
pub unsafe fn miopenGetConvolutionNdDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
    requestedSpatialDim: ::std::os::raw::c_int,
    spatialDim: *mut ::std::os::raw::c_int,
    padA: *mut ::std::os::raw::c_int,
    strideA: *mut ::std::os::raw::c_int,
    dilationA: *mut ::std::os::raw::c_int,
    c_mode: *mut miopenConvolutionMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut miopenConvolutionMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetConvolutionNdDescriptor") });
        unsafe {
            _f(
                convDesc,
                requestedSpatialDim,
                spatialDim,
                padA,
                strideA,
                dilationA,
                c_mode,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetConvolutionNdDescriptor(
                convDesc: miopenConvolutionDescriptor_t,
                requestedSpatialDim: ::std::os::raw::c_int,
                spatialDim: *mut ::std::os::raw::c_int,
                padA: *mut ::std::os::raw::c_int,
                strideA: *mut ::std::os::raw::c_int,
                dilationA: *mut ::std::os::raw::c_int,
                c_mode: *mut miopenConvolutionMode_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetConvolutionNdDescriptor(
                convDesc,
                requestedSpatialDim,
                spatialDim,
                padA,
                strideA,
                dilationA,
                c_mode,
            )
        }
    }
}
pub unsafe fn miopenGetConvolutionNdForwardOutputDim(
    convDesc: miopenConvolutionDescriptor_t,
    inputTensorDesc: miopenTensorDescriptor_t,
    filterDesc: miopenTensorDescriptor_t,
    nDim: *mut ::std::os::raw::c_int,
    outputTensorDimA: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetConvolutionNdForwardOutputDim") });
        unsafe {
            _f(
                convDesc,
                inputTensorDesc,
                filterDesc,
                nDim,
                outputTensorDimA,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetConvolutionNdForwardOutputDim(
                convDesc: miopenConvolutionDescriptor_t,
                inputTensorDesc: miopenTensorDescriptor_t,
                filterDesc: miopenTensorDescriptor_t,
                nDim: *mut ::std::os::raw::c_int,
                outputTensorDimA: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetConvolutionNdForwardOutputDim(
                convDesc,
                inputTensorDesc,
                filterDesc,
                nDim,
                outputTensorDimA,
            )
        }
    }
}
pub unsafe fn miopenGetConvolutionSpatialDim(
    convDesc: miopenConvolutionDescriptor_t,
    spatialDim: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetConvolutionSpatialDim") });
        unsafe { _f(convDesc, spatialDim) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetConvolutionSpatialDim(
                convDesc: miopenConvolutionDescriptor_t,
                spatialDim: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetConvolutionSpatialDim(convDesc, spatialDim) }
    }
}
pub unsafe fn miopenGetDropoutDescriptor(
    dropoutDesc: miopenDropoutDescriptor_t,
    handle: miopenHandle_t,
    dropout: *mut f32,
    states: *mut *mut ::std::os::raw::c_void,
    seed: *mut ::std::os::raw::c_ulonglong,
    use_mask: *mut bool,
    state_evo: *mut bool,
    rng_mode: *mut miopenRNGType_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenDropoutDescriptor_t,
            miopenHandle_t,
            *mut f32,
            *mut *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_ulonglong,
            *mut bool,
            *mut bool,
            *mut miopenRNGType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetDropoutDescriptor") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetDropoutDescriptor(
                dropoutDesc: miopenDropoutDescriptor_t,
                handle: miopenHandle_t,
                dropout: *mut f32,
                states: *mut *mut ::std::os::raw::c_void,
                seed: *mut ::std::os::raw::c_ulonglong,
                use_mask: *mut bool,
                state_evo: *mut bool,
                rng_mode: *mut miopenRNGType_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetDropoutDescriptor(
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
    }
}
pub unsafe fn miopenGetErrorString(error: miopenStatus_t) -> *const ::std::os::raw::c_char {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenStatus_t) -> *const ::std::os::raw::c_char;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetErrorString") });
        unsafe { _f(error) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetErrorString(error: miopenStatus_t) -> *const ::std::os::raw::c_char;
        }
        unsafe { miopenGetErrorString(error) }
    }
}
pub unsafe fn miopenGetKernelTime(handle: miopenHandle_t, time: *mut f32) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenHandle_t, *mut f32) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetKernelTime") });
        unsafe { _f(handle, time) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetKernelTime(handle: miopenHandle_t, time: *mut f32) -> miopenStatus_t;
        }
        unsafe { miopenGetKernelTime(handle, time) }
    }
}
pub unsafe fn miopenGetLRNDescriptor(
    lrnDesc: miopenLRNDescriptor_t,
    mode: *mut miopenLRNMode_t,
    lrnN: *mut ::std::os::raw::c_uint,
    lrnAlpha: *mut f64,
    lrnBeta: *mut f64,
    lrnK: *mut f64,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenLRNDescriptor_t,
            *mut miopenLRNMode_t,
            *mut ::std::os::raw::c_uint,
            *mut f64,
            *mut f64,
            *mut f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetLRNDescriptor") });
        unsafe { _f(lrnDesc, mode, lrnN, lrnAlpha, lrnBeta, lrnK) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetLRNDescriptor(
                lrnDesc: miopenLRNDescriptor_t,
                mode: *mut miopenLRNMode_t,
                lrnN: *mut ::std::os::raw::c_uint,
                lrnAlpha: *mut f64,
                lrnBeta: *mut f64,
                lrnK: *mut f64,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetLRNDescriptor(lrnDesc, mode, lrnN, lrnAlpha, lrnBeta, lrnK) }
    }
}
pub unsafe fn miopenGetMhaDescriptor(
    mhaDesc: miopenMhaDescriptor_t,
    scale: *mut f32,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenMhaDescriptor_t, *mut f32) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetMhaDescriptor") });
        unsafe { _f(mhaDesc, scale) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetMhaDescriptor(
                mhaDesc: miopenMhaDescriptor_t,
                scale: *mut f32,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetMhaDescriptor(mhaDesc, scale) }
    }
}
pub unsafe fn miopenGetNdPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
    nbDimsRequested: ::std::os::raw::c_int,
    mode: *mut miopenPoolingMode_t,
    nbDims: *mut ::std::os::raw::c_int,
    windowDimA: *mut ::std::os::raw::c_int,
    padA: *mut ::std::os::raw::c_int,
    stridesA: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            ::std::os::raw::c_int,
            *mut miopenPoolingMode_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetNdPoolingDescriptor") });
        unsafe {
            _f(
                poolDesc,
                nbDimsRequested,
                mode,
                nbDims,
                windowDimA,
                padA,
                stridesA,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetNdPoolingDescriptor(
                poolDesc: miopenPoolingDescriptor_t,
                nbDimsRequested: ::std::os::raw::c_int,
                mode: *mut miopenPoolingMode_t,
                nbDims: *mut ::std::os::raw::c_int,
                windowDimA: *mut ::std::os::raw::c_int,
                padA: *mut ::std::os::raw::c_int,
                stridesA: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetNdPoolingDescriptor(
                poolDesc,
                nbDimsRequested,
                mode,
                nbDims,
                windowDimA,
                padA,
                stridesA,
            )
        }
    }
}
pub unsafe fn miopenGetPoolingForwardOutputDim(
    poolDesc: miopenPoolingDescriptor_t,
    tensorDesc: miopenTensorDescriptor_t,
    n: *mut ::std::os::raw::c_int,
    c: *mut ::std::os::raw::c_int,
    h: *mut ::std::os::raw::c_int,
    w: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetPoolingForwardOutputDim") });
        unsafe { _f(poolDesc, tensorDesc, n, c, h, w) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetPoolingForwardOutputDim(
                poolDesc: miopenPoolingDescriptor_t,
                tensorDesc: miopenTensorDescriptor_t,
                n: *mut ::std::os::raw::c_int,
                c: *mut ::std::os::raw::c_int,
                h: *mut ::std::os::raw::c_int,
                w: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetPoolingForwardOutputDim(poolDesc, tensorDesc, n, c, h, w) }
    }
}
pub unsafe fn miopenGetPoolingIndexType(
    poolDesc: miopenPoolingDescriptor_t,
    index_type: *mut miopenIndexType_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            *mut miopenIndexType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetPoolingIndexType") });
        unsafe { _f(poolDesc, index_type) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetPoolingIndexType(
                poolDesc: miopenPoolingDescriptor_t,
                index_type: *mut miopenIndexType_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetPoolingIndexType(poolDesc, index_type) }
    }
}
pub unsafe fn miopenGetPoolingNdForwardOutputDim(
    poolDesc: miopenPoolingDescriptor_t,
    tensorDesc: miopenTensorDescriptor_t,
    dims: ::std::os::raw::c_int,
    tensorDimArr: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            miopenTensorDescriptor_t,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetPoolingNdForwardOutputDim") });
        unsafe { _f(poolDesc, tensorDesc, dims, tensorDimArr) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetPoolingNdForwardOutputDim(
                poolDesc: miopenPoolingDescriptor_t,
                tensorDesc: miopenTensorDescriptor_t,
                dims: ::std::os::raw::c_int,
                tensorDimArr: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetPoolingNdForwardOutputDim(poolDesc, tensorDesc, dims, tensorDimArr) }
    }
}
pub unsafe fn miopenGetPoolingWorkSpaceIndexMode(
    poolDesc: miopenPoolingDescriptor_t,
    workspace_index: *mut miopenPoolingWorkspaceIndexMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            *mut miopenPoolingWorkspaceIndexMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetPoolingWorkSpaceIndexMode") });
        unsafe { _f(poolDesc, workspace_index) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetPoolingWorkSpaceIndexMode(
                poolDesc: miopenPoolingDescriptor_t,
                workspace_index: *mut miopenPoolingWorkspaceIndexMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetPoolingWorkSpaceIndexMode(poolDesc, workspace_index) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenSeqTensorDescriptor_t,
            *mut miopenDataType_t,
            *mut miopenRNNBaseLayout_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNDataSeqTensorDescriptor") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNDataSeqTensorDescriptor(
                seqTensorDesc: miopenSeqTensorDescriptor_t,
                dataType: *mut miopenDataType_t,
                layout: *mut miopenRNNBaseLayout_t,
                maxSequenceLen: *mut ::std::os::raw::c_int,
                batchSize: *mut ::std::os::raw::c_int,
                vectorSize: *mut ::std::os::raw::c_int,
                sequenceLenArrayLimit: ::std::os::raw::c_int,
                sequenceLenArray: *mut ::std::os::raw::c_int,
                paddingMarker: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetRNNDataSeqTensorDescriptor(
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
    }
}
pub unsafe fn miopenGetRNNDescriptor(
    rnnDesc: miopenRNNDescriptor_t,
    rnnMode: *mut miopenRNNMode_t,
    algoMode: *mut miopenRNNAlgo_t,
    inputMode: *mut miopenRNNInputMode_t,
    dirMode: *mut miopenRNNDirectionMode_t,
    biasMode: *mut miopenRNNBiasMode_t,
    hiddenSize: *mut ::std::os::raw::c_int,
    layer: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenRNNDescriptor_t,
            *mut miopenRNNMode_t,
            *mut miopenRNNAlgo_t,
            *mut miopenRNNInputMode_t,
            *mut miopenRNNDirectionMode_t,
            *mut miopenRNNBiasMode_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNDescriptor") });
        unsafe {
            _f(
                rnnDesc, rnnMode, algoMode, inputMode, dirMode, biasMode, hiddenSize, layer,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNDescriptor(
                rnnDesc: miopenRNNDescriptor_t,
                rnnMode: *mut miopenRNNMode_t,
                algoMode: *mut miopenRNNAlgo_t,
                inputMode: *mut miopenRNNInputMode_t,
                dirMode: *mut miopenRNNDirectionMode_t,
                biasMode: *mut miopenRNNBiasMode_t,
                hiddenSize: *mut ::std::os::raw::c_int,
                layer: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetRNNDescriptor(
                rnnDesc, rnnMode, algoMode, inputMode, dirMode, biasMode, hiddenSize, layer,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenRNNDescriptor_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut miopenDropoutDescriptor_t,
            *mut miopenRNNInputMode_t,
            *mut miopenRNNDirectionMode_t,
            *mut miopenRNNMode_t,
            *mut miopenRNNBiasMode_t,
            *mut miopenRNNAlgo_t,
            *mut miopenDataType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNDescriptor_V2") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNDescriptor_V2(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetRNNDescriptor_V2(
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
    }
}
pub unsafe fn miopenGetRNNHiddenTensorSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    seqLen: ::std::os::raw::c_int,
    xDesc: *mut miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            *mut miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNHiddenTensorSize") });
        unsafe { _f(handle, rnnDesc, seqLen, xDesc, numBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNHiddenTensorSize(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                seqLen: ::std::os::raw::c_int,
                xDesc: *mut miopenTensorDescriptor_t,
                numBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetRNNHiddenTensorSize(handle, rnnDesc, seqLen, xDesc, numBytes) }
    }
}
pub unsafe fn miopenGetRNNInputTensorSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    seqLen: ::std::os::raw::c_int,
    xDesc: *mut miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            *mut miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNInputTensorSize") });
        unsafe { _f(handle, rnnDesc, seqLen, xDesc, numBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNInputTensorSize(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                seqLen: ::std::os::raw::c_int,
                xDesc: *mut miopenTensorDescriptor_t,
                numBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetRNNInputTensorSize(handle, rnnDesc, seqLen, xDesc, numBytes) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNLayerBias") });
        unsafe {
            _f(
                handle, rnnDesc, layer, xDesc, wDesc, w, biasID, biasDesc, layerBias,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNLayerBias(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                layer: ::std::os::raw::c_int,
                xDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                w: *const ::std::os::raw::c_void,
                biasID: ::std::os::raw::c_int,
                biasDesc: miopenTensorDescriptor_t,
                layerBias: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetRNNLayerBias(
                handle, rnnDesc, layer, xDesc, wDesc, w, biasID, biasDesc, layerBias,
            )
        }
    }
}
pub unsafe fn miopenGetRNNLayerBiasOffset(
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    biasID: ::std::os::raw::c_int,
    biasDesc: miopenTensorDescriptor_t,
    layerBiasOffset: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNLayerBiasOffset") });
        unsafe { _f(rnnDesc, layer, xDesc, biasID, biasDesc, layerBiasOffset) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNLayerBiasOffset(
                rnnDesc: miopenRNNDescriptor_t,
                layer: ::std::os::raw::c_int,
                xDesc: miopenTensorDescriptor_t,
                biasID: ::std::os::raw::c_int,
                biasDesc: miopenTensorDescriptor_t,
                layerBiasOffset: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetRNNLayerBiasOffset(rnnDesc, layer, xDesc, biasID, biasDesc, layerBiasOffset)
        }
    }
}
pub unsafe fn miopenGetRNNLayerBiasSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    biasID: ::std::os::raw::c_int,
    numBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNLayerBiasSize") });
        unsafe { _f(handle, rnnDesc, layer, biasID, numBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNLayerBiasSize(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                layer: ::std::os::raw::c_int,
                biasID: ::std::os::raw::c_int,
                numBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetRNNLayerBiasSize(handle, rnnDesc, layer, biasID, numBytes) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNLayerParam") });
        unsafe {
            _f(
                handle, rnnDesc, layer, xDesc, wDesc, w, paramID, paramDesc, layerParam,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNLayerParam(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                layer: ::std::os::raw::c_int,
                xDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                w: *const ::std::os::raw::c_void,
                paramID: ::std::os::raw::c_int,
                paramDesc: miopenTensorDescriptor_t,
                layerParam: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetRNNLayerParam(
                handle, rnnDesc, layer, xDesc, wDesc, w, paramID, paramDesc, layerParam,
            )
        }
    }
}
pub unsafe fn miopenGetRNNLayerParamOffset(
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    paramID: ::std::os::raw::c_int,
    paramDesc: miopenTensorDescriptor_t,
    layerParamOffset: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNLayerParamOffset") });
        unsafe { _f(rnnDesc, layer, xDesc, paramID, paramDesc, layerParamOffset) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNLayerParamOffset(
                rnnDesc: miopenRNNDescriptor_t,
                layer: ::std::os::raw::c_int,
                xDesc: miopenTensorDescriptor_t,
                paramID: ::std::os::raw::c_int,
                paramDesc: miopenTensorDescriptor_t,
                layerParamOffset: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetRNNLayerParamOffset(
                rnnDesc,
                layer,
                xDesc,
                paramID,
                paramDesc,
                layerParamOffset,
            )
        }
    }
}
pub unsafe fn miopenGetRNNLayerParamSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    layer: ::std::os::raw::c_int,
    xDesc: miopenTensorDescriptor_t,
    paramID: ::std::os::raw::c_int,
    numBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            ::std::os::raw::c_int,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNLayerParamSize") });
        unsafe { _f(handle, rnnDesc, layer, xDesc, paramID, numBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNLayerParamSize(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                layer: ::std::os::raw::c_int,
                xDesc: miopenTensorDescriptor_t,
                paramID: ::std::os::raw::c_int,
                numBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetRNNLayerParamSize(handle, rnnDesc, layer, xDesc, paramID, numBytes) }
    }
}
pub unsafe fn miopenGetRNNPaddingMode(
    rnnDesc: miopenRNNDescriptor_t,
    paddingMode: *mut miopenRNNPaddingMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenRNNDescriptor_t,
            *mut miopenRNNPaddingMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNPaddingMode") });
        unsafe { _f(rnnDesc, paddingMode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNPaddingMode(
                rnnDesc: miopenRNNDescriptor_t,
                paddingMode: *mut miopenRNNPaddingMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetRNNPaddingMode(rnnDesc, paddingMode) }
    }
}
pub unsafe fn miopenGetRNNParamsDescriptor(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    wDesc: miopenTensorDescriptor_t,
    dtype: miopenDataType_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenDataType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNParamsDescriptor") });
        unsafe { _f(handle, rnnDesc, xDesc, wDesc, dtype) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNParamsDescriptor(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                dtype: miopenDataType_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetRNNParamsDescriptor(handle, rnnDesc, xDesc, wDesc, dtype) }
    }
}
pub unsafe fn miopenGetRNNParamsSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    xDesc: miopenTensorDescriptor_t,
    numBytes: *mut usize,
    dtype: miopenDataType_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
            miopenDataType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNParamsSize") });
        unsafe { _f(handle, rnnDesc, xDesc, numBytes, dtype) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNParamsSize(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                xDesc: miopenTensorDescriptor_t,
                numBytes: *mut usize,
                dtype: miopenDataType_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetRNNParamsSize(handle, rnnDesc, xDesc, numBytes, dtype) }
    }
}
pub unsafe fn miopenGetRNNTempSpaceSizes(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    xDesc: miopenSeqTensorDescriptor_t,
    fwdMode: miopenRNNFWDMode_t,
    workSpaceSize: *mut usize,
    reserveSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            miopenSeqTensorDescriptor_t,
            miopenRNNFWDMode_t,
            *mut usize,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNTempSpaceSizes") });
        unsafe {
            _f(
                handle,
                rnnDesc,
                xDesc,
                fwdMode,
                workSpaceSize,
                reserveSpaceSize,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNTempSpaceSizes(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                xDesc: miopenSeqTensorDescriptor_t,
                fwdMode: miopenRNNFWDMode_t,
                workSpaceSize: *mut usize,
                reserveSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetRNNTempSpaceSizes(
                handle,
                rnnDesc,
                xDesc,
                fwdMode,
                workSpaceSize,
                reserveSpaceSize,
            )
        }
    }
}
pub unsafe fn miopenGetRNNTrainingReserveSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    sequenceLen: ::std::os::raw::c_int,
    xDesc: *const miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            *const miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNTrainingReserveSize") });
        unsafe { _f(handle, rnnDesc, sequenceLen, xDesc, numBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNTrainingReserveSize(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                sequenceLen: ::std::os::raw::c_int,
                xDesc: *const miopenTensorDescriptor_t,
                numBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetRNNTrainingReserveSize(handle, rnnDesc, sequenceLen, xDesc, numBytes) }
    }
}
pub unsafe fn miopenGetRNNWorkspaceSize(
    handle: miopenHandle_t,
    rnnDesc: miopenRNNDescriptor_t,
    sequenceLen: ::std::os::raw::c_int,
    xDesc: *const miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            *const miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetRNNWorkspaceSize") });
        unsafe { _f(handle, rnnDesc, sequenceLen, xDesc, numBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetRNNWorkspaceSize(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                sequenceLen: ::std::os::raw::c_int,
                xDesc: *const miopenTensorDescriptor_t,
                numBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetRNNWorkspaceSize(handle, rnnDesc, sequenceLen, xDesc, numBytes) }
    }
}
pub unsafe fn miopenGetReduceTensorDescriptor(
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
    reduceTensorOp: *mut miopenReduceTensorOp_t,
    reduceTensorCompType: *mut miopenDataType_t,
    reduceTensorNanOpt: *mut miopenNanPropagation_t,
    reduceTensorIndices: *mut miopenReduceTensorIndices_t,
    reduceTensorIndicesType: *mut miopenIndicesType_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenReduceTensorDescriptor_t,
            *mut miopenReduceTensorOp_t,
            *mut miopenDataType_t,
            *mut miopenNanPropagation_t,
            *mut miopenReduceTensorIndices_t,
            *mut miopenIndicesType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetReduceTensorDescriptor") });
        unsafe {
            _f(
                reduceTensorDesc,
                reduceTensorOp,
                reduceTensorCompType,
                reduceTensorNanOpt,
                reduceTensorIndices,
                reduceTensorIndicesType,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetReduceTensorDescriptor(
                reduceTensorDesc: miopenReduceTensorDescriptor_t,
                reduceTensorOp: *mut miopenReduceTensorOp_t,
                reduceTensorCompType: *mut miopenDataType_t,
                reduceTensorNanOpt: *mut miopenNanPropagation_t,
                reduceTensorIndices: *mut miopenReduceTensorIndices_t,
                reduceTensorIndicesType: *mut miopenIndicesType_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetReduceTensorDescriptor(
                reduceTensorDesc,
                reduceTensorOp,
                reduceTensorCompType,
                reduceTensorNanOpt,
                reduceTensorIndices,
                reduceTensorIndicesType,
            )
        }
    }
}
pub unsafe fn miopenGetReductionIndicesSize(
    handle: miopenHandle_t,
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
    aDesc: miopenTensorDescriptor_t,
    cDesc: miopenTensorDescriptor_t,
    sizeInBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenReduceTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetReductionIndicesSize") });
        unsafe { _f(handle, reduceTensorDesc, aDesc, cDesc, sizeInBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetReductionIndicesSize(
                handle: miopenHandle_t,
                reduceTensorDesc: miopenReduceTensorDescriptor_t,
                aDesc: miopenTensorDescriptor_t,
                cDesc: miopenTensorDescriptor_t,
                sizeInBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetReductionIndicesSize(handle, reduceTensorDesc, aDesc, cDesc, sizeInBytes)
        }
    }
}
pub unsafe fn miopenGetReductionWorkspaceSize(
    handle: miopenHandle_t,
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
    aDesc: miopenTensorDescriptor_t,
    cDesc: miopenTensorDescriptor_t,
    sizeInBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenReduceTensorDescriptor_t,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetReductionWorkspaceSize") });
        unsafe { _f(handle, reduceTensorDesc, aDesc, cDesc, sizeInBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetReductionWorkspaceSize(
                handle: miopenHandle_t,
                reduceTensorDesc: miopenReduceTensorDescriptor_t,
                aDesc: miopenTensorDescriptor_t,
                cDesc: miopenTensorDescriptor_t,
                sizeInBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenGetReductionWorkspaceSize(handle, reduceTensorDesc, aDesc, cDesc, sizeInBytes)
        }
    }
}
pub unsafe fn miopenGetSoftmaxDescriptor(
    softmaxDesc: miopenSoftmaxDescriptor_t,
    alpha: *mut f32,
    beta: *mut f32,
    algorithm: *mut miopenSoftmaxAlgorithm_t,
    mode: *mut miopenSoftmaxMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenSoftmaxDescriptor_t,
            *mut f32,
            *mut f32,
            *mut miopenSoftmaxAlgorithm_t,
            *mut miopenSoftmaxMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetSoftmaxDescriptor") });
        unsafe { _f(softmaxDesc, alpha, beta, algorithm, mode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetSoftmaxDescriptor(
                softmaxDesc: miopenSoftmaxDescriptor_t,
                alpha: *mut f32,
                beta: *mut f32,
                algorithm: *mut miopenSoftmaxAlgorithm_t,
                mode: *mut miopenSoftmaxMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetSoftmaxDescriptor(softmaxDesc, alpha, beta, algorithm, mode) }
    }
}
pub unsafe fn miopenGetSolutionSize(
    solution: miopenSolution_t,
    size: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenSolution_t, *mut usize) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetSolutionSize") });
        unsafe { _f(solution, size) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetSolutionSize(
                solution: miopenSolution_t,
                size: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetSolutionSize(solution, size) }
    }
}
pub unsafe fn miopenGetSolutionSolverId(
    solution: miopenSolution_t,
    solverId: *mut u64,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenSolution_t, *mut u64) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetSolutionSolverId") });
        unsafe { _f(solution, solverId) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetSolutionSolverId(
                solution: miopenSolution_t,
                solverId: *mut u64,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetSolutionSolverId(solution, solverId) }
    }
}
pub unsafe fn miopenGetSolutionTime(solution: miopenSolution_t, time: *mut f32) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenSolution_t, *mut f32) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetSolutionTime") });
        unsafe { _f(solution, time) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetSolutionTime(solution: miopenSolution_t, time: *mut f32) -> miopenStatus_t;
        }
        unsafe { miopenGetSolutionTime(solution, time) }
    }
}
pub unsafe fn miopenGetSolutionWorkspaceSize(
    solution: miopenSolution_t,
    workspaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenSolution_t, *mut usize) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetSolutionWorkspaceSize") });
        unsafe { _f(solution, workspaceSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetSolutionWorkspaceSize(
                solution: miopenSolution_t,
                workspaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetSolutionWorkspaceSize(solution, workspaceSize) }
    }
}
pub unsafe fn miopenGetSolverIdConvAlgorithm(
    solverId: u64,
    result: *mut miopenConvAlgorithm_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(u64, *mut miopenConvAlgorithm_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetSolverIdConvAlgorithm") });
        unsafe { _f(solverId, result) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetSolverIdConvAlgorithm(
                solverId: u64,
                result: *mut miopenConvAlgorithm_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetSolverIdConvAlgorithm(solverId, result) }
    }
}
pub unsafe fn miopenGetStream(
    handle: miopenHandle_t,
    streamID: *mut miopenAcceleratorQueue_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(miopenHandle_t, *mut miopenAcceleratorQueue_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetStream") });
        unsafe { _f(handle, streamID) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetStream(
                handle: miopenHandle_t,
                streamID: *mut miopenAcceleratorQueue_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetStream(handle, streamID) }
    }
}
pub unsafe fn miopenGetTensorDescriptor(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: *mut miopenDataType_t,
    dimsA: *mut ::std::os::raw::c_int,
    stridesA: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenTensorDescriptor_t,
            *mut miopenDataType_t,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetTensorDescriptor") });
        unsafe { _f(tensorDesc, dataType, dimsA, stridesA) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetTensorDescriptor(
                tensorDesc: miopenTensorDescriptor_t,
                dataType: *mut miopenDataType_t,
                dimsA: *mut ::std::os::raw::c_int,
                stridesA: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetTensorDescriptor(tensorDesc, dataType, dimsA, stridesA) }
    }
}
pub unsafe fn miopenGetTensorDescriptorSize(
    tensorDesc: miopenTensorDescriptor_t,
    size: *mut ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetTensorDescriptorSize") });
        unsafe { _f(tensorDesc, size) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetTensorDescriptorSize(
                tensorDesc: miopenTensorDescriptor_t,
                size: *mut ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetTensorDescriptorSize(tensorDesc, size) }
    }
}
pub unsafe fn miopenGetTensorNumBytes(
    tensorDesc: miopenTensorDescriptor_t,
    numBytes: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenTensorDescriptor_t, *mut usize) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetTensorNumBytes") });
        unsafe { _f(tensorDesc, numBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetTensorNumBytes(
                tensorDesc: miopenTensorDescriptor_t,
                numBytes: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetTensorNumBytes(tensorDesc, numBytes) }
    }
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn miopenGetTuningPolicy(
    handle: miopenHandle_t,
    value: *mut miopenTuningPolicy_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenHandle_t, *mut miopenTuningPolicy_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetTuningPolicy") });
        unsafe { _f(handle, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetTuningPolicy(
                handle: miopenHandle_t,
                value: *mut miopenTuningPolicy_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetTuningPolicy(handle, value) }
    }
}
pub unsafe fn miopenGetVersion(
    major: *mut usize,
    minor: *mut usize,
    patch: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut usize, *mut usize, *mut usize) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenGetVersion") });
        unsafe { _f(major, minor, patch) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenGetVersion(
                major: *mut usize,
                minor: *mut usize,
                patch: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenGetVersion(major, minor, patch) }
    }
}
pub unsafe fn miopenInitConvolutionDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
    c_mode: miopenConvolutionMode_t,
    pad_h: ::std::os::raw::c_int,
    pad_w: ::std::os::raw::c_int,
    stride_h: ::std::os::raw::c_int,
    stride_w: ::std::os::raw::c_int,
    dilation_h: ::std::os::raw::c_int,
    dilation_w: ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            miopenConvolutionMode_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenInitConvolutionDescriptor") });
        unsafe {
            _f(
                convDesc, c_mode, pad_h, pad_w, stride_h, stride_w, dilation_h, dilation_w,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenInitConvolutionDescriptor(
                convDesc: miopenConvolutionDescriptor_t,
                c_mode: miopenConvolutionMode_t,
                pad_h: ::std::os::raw::c_int,
                pad_w: ::std::os::raw::c_int,
                stride_h: ::std::os::raw::c_int,
                stride_w: ::std::os::raw::c_int,
                dilation_h: ::std::os::raw::c_int,
                dilation_w: ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenInitConvolutionDescriptor(
                convDesc, c_mode, pad_h, pad_w, stride_h, stride_w, dilation_h, dilation_w,
            )
        }
    }
}
pub unsafe fn miopenInitConvolutionNdDescriptor(
    convDesc: miopenConvolutionDescriptor_t,
    spatialDim: ::std::os::raw::c_int,
    padA: *const ::std::os::raw::c_int,
    strideA: *const ::std::os::raw::c_int,
    dilationA: *const ::std::os::raw::c_int,
    c_mode: miopenConvolutionMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            miopenConvolutionMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenInitConvolutionNdDescriptor") });
        unsafe { _f(convDesc, spatialDim, padA, strideA, dilationA, c_mode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenInitConvolutionNdDescriptor(
                convDesc: miopenConvolutionDescriptor_t,
                spatialDim: ::std::os::raw::c_int,
                padA: *const ::std::os::raw::c_int,
                strideA: *const ::std::os::raw::c_int,
                dilationA: *const ::std::os::raw::c_int,
                c_mode: miopenConvolutionMode_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenInitConvolutionNdDescriptor(
                convDesc, spatialDim, padA, strideA, dilationA, c_mode,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenLRNDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenLRNBackward") });
        unsafe {
            _f(
                handle, lrnDesc, alpha, yDesc, y, dyDesc, dy, xDesc, x, beta, dxDesc, dx, workSpace,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenLRNBackward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenLRNBackward(
                handle, lrnDesc, alpha, yDesc, y, dyDesc, dy, xDesc, x, beta, dxDesc, dx, workSpace,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenLRNDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            bool,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenLRNForward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenLRNForward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenLRNForward(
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
    }
}
pub unsafe fn miopenLRNGetWorkSpaceSize(
    yDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenTensorDescriptor_t, *mut usize) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenLRNGetWorkSpaceSize") });
        unsafe { _f(yDesc, workSpaceSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenLRNGetWorkSpaceSize(
                yDesc: miopenTensorDescriptor_t,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenLRNGetWorkSpaceSize(yDesc, workSpaceSize) }
    }
}
pub unsafe fn miopenLoadSolution(
    solution: *mut miopenSolution_t,
    data: *const ::std::os::raw::c_char,
    size: usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut miopenSolution_t,
            *const ::std::os::raw::c_char,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenLoadSolution") });
        unsafe { _f(solution, data, size) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenLoadSolution(
                solution: *mut miopenSolution_t,
                data: *const ::std::os::raw::c_char,
                size: usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenLoadSolution(solution, data, size) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorOp_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenOpTensor") });
        unsafe {
            _f(
                handle, tensorOp, alpha1, aDesc, A, alpha2, bDesc, B, beta, cDesc, C,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenOpTensor(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenOpTensor(
                handle, tensorOp, alpha1, aDesc, A, alpha2, bDesc, B, beta, cDesc, C,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenPoolingDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenPoolingBackward") });
        unsafe {
            _f(
                handle, poolDesc, alpha, yDesc, y, dyDesc, dy, xDesc, x, beta, dxDesc, dx,
                workSpace,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenPoolingBackward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenPoolingBackward(
                handle, poolDesc, alpha, yDesc, y, dyDesc, dy, xDesc, x, beta, dxDesc, dx,
                workSpace,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenPoolingDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            bool,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenPoolingForward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenPoolingForward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenPoolingForward(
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
    }
}
pub unsafe fn miopenPoolingGetWorkSpaceSize(
    yDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenTensorDescriptor_t, *mut usize) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenPoolingGetWorkSpaceSize") });
        unsafe { _f(yDesc, workSpaceSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenPoolingGetWorkSpaceSize(
                yDesc: miopenTensorDescriptor_t,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenPoolingGetWorkSpaceSize(yDesc, workSpaceSize) }
    }
}
pub unsafe fn miopenPoolingGetWorkSpaceSizeV2(
    poolDesc: miopenPoolingDescriptor_t,
    yDesc: miopenTensorDescriptor_t,
    workSpaceSize: *mut usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            miopenTensorDescriptor_t,
            *mut usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenPoolingGetWorkSpaceSizeV2") });
        unsafe { _f(poolDesc, yDesc, workSpaceSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenPoolingGetWorkSpaceSizeV2(
                poolDesc: miopenPoolingDescriptor_t,
                yDesc: miopenTensorDescriptor_t,
                workSpaceSize: *mut usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenPoolingGetWorkSpaceSizeV2(poolDesc, yDesc, workSpaceSize) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            *const miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenRNNBackwardData") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenRNNBackwardData(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenRNNBackwardData(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            miopenSeqTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenSeqTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            usize,
            *mut ::std::os::raw::c_void,
            usize,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenRNNBackwardSeqData") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenRNNBackwardSeqData(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenRNNBackwardSeqData(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            *const miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            *const ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenRNNBackwardWeights") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenRNNBackwardWeights(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenRNNBackwardWeights(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            miopenSeqTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenSeqTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            *mut ::std::os::raw::c_void,
            usize,
            *const ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenRNNBackwardWeightsSeqTensor") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenRNNBackwardWeightsSeqTensor(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenRNNBackwardWeightsSeqTensor(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            miopenRNNFWDMode_t,
            miopenSeqTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            miopenSeqTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            usize,
            *mut ::std::os::raw::c_void,
            usize,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenRNNForward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenRNNForward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenRNNForward(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            *const miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenRNNForwardInference") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenRNNForwardInference(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenRNNForwardInference(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            *const miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenRNNForwardTraining") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenRNNForwardTraining(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenRNNForwardTraining(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenReduceTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            usize,
            *mut ::std::os::raw::c_void,
            usize,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenReduceTensor") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenReduceTensor(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenReduceTensor(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenDropoutDescriptor_t,
            miopenHandle_t,
            f32,
            *mut ::std::os::raw::c_void,
            usize,
            ::std::os::raw::c_ulonglong,
            bool,
            bool,
            miopenRNGType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenRestoreDropoutDescriptor") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenRestoreDropoutDescriptor(
                dropoutDesc: miopenDropoutDescriptor_t,
                handle: miopenHandle_t,
                dropout: f32,
                states: *mut ::std::os::raw::c_void,
                stateSizeInBytes: usize,
                seed: ::std::os::raw::c_ulonglong,
                use_mask: bool,
                state_evo: bool,
                rng_mode: miopenRNGType_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenRestoreDropoutDescriptor(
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
    }
}
pub unsafe fn miopenRunSolution(
    handle: miopenHandle_t,
    solution: miopenSolution_t,
    nInputs: usize,
    tensors: *const miopenTensorArgument_t,
    workspace: *mut ::std::os::raw::c_void,
    workspaceSize: usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenSolution_t,
            usize,
            *const miopenTensorArgument_t,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenRunSolution") });
        unsafe { _f(handle, solution, nInputs, tensors, workspace, workspaceSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenRunSolution(
                handle: miopenHandle_t,
                solution: miopenSolution_t,
                nInputs: usize,
                tensors: *const miopenTensorArgument_t,
                workspace: *mut ::std::os::raw::c_void,
                workspaceSize: usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenRunSolution(handle, solution, nInputs, tensors, workspace, workspaceSize) }
    }
}
pub unsafe fn miopenSaveSolution(
    solution: miopenSolution_t,
    data: *mut ::std::os::raw::c_char,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(miopenSolution_t, *mut ::std::os::raw::c_char) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSaveSolution") });
        unsafe { _f(solution, data) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSaveSolution(
                solution: miopenSolution_t,
                data: *mut ::std::os::raw::c_char,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSaveSolution(solution, data) }
    }
}
pub unsafe fn miopenScaleTensor(
    handle: miopenHandle_t,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    alpha: *const ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenScaleTensor") });
        unsafe { _f(handle, yDesc, y, alpha) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenScaleTensor(
                handle: miopenHandle_t,
                yDesc: miopenTensorDescriptor_t,
                y: *mut ::std::os::raw::c_void,
                alpha: *const ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenScaleTensor(handle, yDesc, y, alpha) }
    }
}
pub unsafe fn miopenSet2dPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
    mode: miopenPoolingMode_t,
    windowHeight: ::std::os::raw::c_int,
    windowWidth: ::std::os::raw::c_int,
    pad_h: ::std::os::raw::c_int,
    pad_w: ::std::os::raw::c_int,
    stride_h: ::std::os::raw::c_int,
    stride_w: ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            miopenPoolingMode_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSet2dPoolingDescriptor") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSet2dPoolingDescriptor(
                poolDesc: miopenPoolingDescriptor_t,
                mode: miopenPoolingMode_t,
                windowHeight: ::std::os::raw::c_int,
                windowWidth: ::std::os::raw::c_int,
                pad_h: ::std::os::raw::c_int,
                pad_w: ::std::os::raw::c_int,
                stride_h: ::std::os::raw::c_int,
                stride_w: ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSet2dPoolingDescriptor(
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
    }
}
pub unsafe fn miopenSet4dTensorDescriptor(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: miopenDataType_t,
    n: ::std::os::raw::c_int,
    c: ::std::os::raw::c_int,
    h: ::std::os::raw::c_int,
    w: ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenTensorDescriptor_t,
            miopenDataType_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSet4dTensorDescriptor") });
        unsafe { _f(tensorDesc, dataType, n, c, h, w) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSet4dTensorDescriptor(
                tensorDesc: miopenTensorDescriptor_t,
                dataType: miopenDataType_t,
                n: ::std::os::raw::c_int,
                c: ::std::os::raw::c_int,
                h: ::std::os::raw::c_int,
                w: ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSet4dTensorDescriptor(tensorDesc, dataType, n, c, h, w) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenTensorDescriptor_t,
            miopenDataType_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSet4dTensorDescriptorEx") });
        unsafe {
            _f(
                tensorDesc, dataType, n, c, h, w, nStride, cStride, hStride, wStride,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSet4dTensorDescriptorEx(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSet4dTensorDescriptorEx(
                tensorDesc, dataType, n, c, h, w, nStride, cStride, hStride, wStride,
            )
        }
    }
}
pub unsafe fn miopenSetActivationDescriptor(
    activDesc: miopenActivationDescriptor_t,
    mode: miopenActivationMode_t,
    activAlpha: f64,
    activBeta: f64,
    activGamma: f64,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenActivationDescriptor_t,
            miopenActivationMode_t,
            f64,
            f64,
            f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetActivationDescriptor") });
        unsafe { _f(activDesc, mode, activAlpha, activBeta, activGamma) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetActivationDescriptor(
                activDesc: miopenActivationDescriptor_t,
                mode: miopenActivationMode_t,
                activAlpha: f64,
                activBeta: f64,
                activGamma: f64,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetActivationDescriptor(activDesc, mode, activAlpha, activBeta, activGamma) }
    }
}
pub unsafe fn miopenSetAllocator(
    handle: miopenHandle_t,
    allocator: miopenAllocatorFunction,
    deallocator: miopenDeallocatorFunction,
    allocatorContext: *mut ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenAllocatorFunction,
            miopenDeallocatorFunction,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetAllocator") });
        unsafe { _f(handle, allocator, deallocator, allocatorContext) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetAllocator(
                handle: miopenHandle_t,
                allocator: miopenAllocatorFunction,
                deallocator: miopenDeallocatorFunction,
                allocatorContext: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetAllocator(handle, allocator, deallocator, allocatorContext) }
    }
}
pub unsafe fn miopenSetCTCLossDescriptor(
    ctcLossDesc: miopenCTCLossDescriptor_t,
    dataType: miopenDataType_t,
    blank_label_id: ::std::os::raw::c_int,
    apply_softmax_layer: bool,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenCTCLossDescriptor_t,
            miopenDataType_t,
            ::std::os::raw::c_int,
            bool,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetCTCLossDescriptor") });
        unsafe { _f(ctcLossDesc, dataType, blank_label_id, apply_softmax_layer) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetCTCLossDescriptor(
                ctcLossDesc: miopenCTCLossDescriptor_t,
                dataType: miopenDataType_t,
                blank_label_id: ::std::os::raw::c_int,
                apply_softmax_layer: bool,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetCTCLossDescriptor(ctcLossDesc, dataType, blank_label_id, apply_softmax_layer)
        }
    }
}
pub unsafe fn miopenSetConvolutionAttribute(
    convDesc: miopenConvolutionDescriptor_t,
    attr: miopenConvolutionAttrib_t,
    value: ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            miopenConvolutionAttrib_t,
            ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetConvolutionAttribute") });
        unsafe { _f(convDesc, attr, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetConvolutionAttribute(
                convDesc: miopenConvolutionDescriptor_t,
                attr: miopenConvolutionAttrib_t,
                value: ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetConvolutionAttribute(convDesc, attr, value) }
    }
}
pub unsafe fn miopenSetConvolutionFindMode(
    convDesc: miopenConvolutionDescriptor_t,
    findMode: miopenConvolutionFindMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            miopenConvolutionFindMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetConvolutionFindMode") });
        unsafe { _f(convDesc, findMode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetConvolutionFindMode(
                convDesc: miopenConvolutionDescriptor_t,
                findMode: miopenConvolutionFindMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetConvolutionFindMode(convDesc, findMode) }
    }
}
pub unsafe fn miopenSetConvolutionGroupCount(
    convDesc: miopenConvolutionDescriptor_t,
    groupCount: ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetConvolutionGroupCount") });
        unsafe { _f(convDesc, groupCount) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetConvolutionGroupCount(
                convDesc: miopenConvolutionDescriptor_t,
                groupCount: ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetConvolutionGroupCount(convDesc, groupCount) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenDropoutDescriptor_t,
            miopenHandle_t,
            f32,
            *mut ::std::os::raw::c_void,
            usize,
            ::std::os::raw::c_ulonglong,
            bool,
            bool,
            miopenRNGType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetDropoutDescriptor") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetDropoutDescriptor(
                dropoutDesc: miopenDropoutDescriptor_t,
                handle: miopenHandle_t,
                dropout: f32,
                states: *mut ::std::os::raw::c_void,
                stateSizeInBytes: usize,
                seed: ::std::os::raw::c_ulonglong,
                use_mask: bool,
                state_evo: bool,
                rng_mode: miopenRNGType_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetDropoutDescriptor(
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
    }
}
pub unsafe fn miopenSetFindOptionAttachBinaries(
    options: miopenFindOptions_t,
    attach: ::std::os::raw::c_uint,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(miopenFindOptions_t, ::std::os::raw::c_uint) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetFindOptionAttachBinaries") });
        unsafe { _f(options, attach) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetFindOptionAttachBinaries(
                options: miopenFindOptions_t,
                attach: ::std::os::raw::c_uint,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetFindOptionAttachBinaries(options, attach) }
    }
}
pub unsafe fn miopenSetFindOptionPreallocatedTensor(
    options: miopenFindOptions_t,
    id: miopenTensorArgumentId_t,
    buffer: *mut ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFindOptions_t,
            miopenTensorArgumentId_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetFindOptionPreallocatedTensor") });
        unsafe { _f(options, id, buffer) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetFindOptionPreallocatedTensor(
                options: miopenFindOptions_t,
                id: miopenTensorArgumentId_t,
                buffer: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetFindOptionPreallocatedTensor(options, id, buffer) }
    }
}
pub unsafe fn miopenSetFindOptionPreallocatedWorkspace(
    options: miopenFindOptions_t,
    buffer: *mut ::std::os::raw::c_void,
    size: usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenFindOptions_t,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("miopenSetFindOptionPreallocatedWorkspace") });
        unsafe { _f(options, buffer, size) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetFindOptionPreallocatedWorkspace(
                options: miopenFindOptions_t,
                buffer: *mut ::std::os::raw::c_void,
                size: usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetFindOptionPreallocatedWorkspace(options, buffer, size) }
    }
}
pub unsafe fn miopenSetFindOptionResultsOrder(
    options: miopenFindOptions_t,
    value: miopenFindResultsOrder_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(miopenFindOptions_t, miopenFindResultsOrder_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetFindOptionResultsOrder") });
        unsafe { _f(options, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetFindOptionResultsOrder(
                options: miopenFindOptions_t,
                value: miopenFindResultsOrder_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetFindOptionResultsOrder(options, value) }
    }
}
pub unsafe fn miopenSetFindOptionTuning(
    options: miopenFindOptions_t,
    value: ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(miopenFindOptions_t, ::std::os::raw::c_int) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetFindOptionTuning") });
        unsafe { _f(options, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetFindOptionTuning(
                options: miopenFindOptions_t,
                value: ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetFindOptionTuning(options, value) }
    }
}
pub unsafe fn miopenSetFindOptionWorkspaceLimit(
    options: miopenFindOptions_t,
    value: usize,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenFindOptions_t, usize) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetFindOptionWorkspaceLimit") });
        unsafe { _f(options, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetFindOptionWorkspaceLimit(
                options: miopenFindOptions_t,
                value: usize,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetFindOptionWorkspaceLimit(options, value) }
    }
}
pub unsafe fn miopenSetLRNDescriptor(
    lrnDesc: miopenLRNDescriptor_t,
    mode: miopenLRNMode_t,
    lrnN: ::std::os::raw::c_uint,
    lrnAlpha: f64,
    lrnBeta: f64,
    lrnK: f64,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenLRNDescriptor_t,
            miopenLRNMode_t,
            ::std::os::raw::c_uint,
            f64,
            f64,
            f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetLRNDescriptor") });
        unsafe { _f(lrnDesc, mode, lrnN, lrnAlpha, lrnBeta, lrnK) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetLRNDescriptor(
                lrnDesc: miopenLRNDescriptor_t,
                mode: miopenLRNMode_t,
                lrnN: ::std::os::raw::c_uint,
                lrnAlpha: f64,
                lrnBeta: f64,
                lrnK: f64,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetLRNDescriptor(lrnDesc, mode, lrnN, lrnAlpha, lrnBeta, lrnK) }
    }
}
pub unsafe fn miopenSetMhaDescriptor(mhaDesc: miopenMhaDescriptor_t, scale: f32) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenMhaDescriptor_t, f32) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetMhaDescriptor") });
        unsafe { _f(mhaDesc, scale) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetMhaDescriptor(mhaDesc: miopenMhaDescriptor_t, scale: f32)
            -> miopenStatus_t;
        }
        unsafe { miopenSetMhaDescriptor(mhaDesc, scale) }
    }
}
pub unsafe fn miopenSetNdPoolingDescriptor(
    poolDesc: miopenPoolingDescriptor_t,
    mode: miopenPoolingMode_t,
    nbDims: ::std::os::raw::c_int,
    windowDimA: *const ::std::os::raw::c_int,
    padA: *const ::std::os::raw::c_int,
    stridesA: *const ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            miopenPoolingMode_t,
            ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetNdPoolingDescriptor") });
        unsafe { _f(poolDesc, mode, nbDims, windowDimA, padA, stridesA) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetNdPoolingDescriptor(
                poolDesc: miopenPoolingDescriptor_t,
                mode: miopenPoolingMode_t,
                nbDims: ::std::os::raw::c_int,
                windowDimA: *const ::std::os::raw::c_int,
                padA: *const ::std::os::raw::c_int,
                stridesA: *const ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetNdPoolingDescriptor(poolDesc, mode, nbDims, windowDimA, padA, stridesA) }
    }
}
pub unsafe fn miopenSetNdTensorDescriptorWithLayout(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: miopenDataType_t,
    tensorLayout: miopenTensorLayout_t,
    lens: *const ::std::os::raw::c_int,
    num_lens: ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenTensorDescriptor_t,
            miopenDataType_t,
            miopenTensorLayout_t,
            *const ::std::os::raw::c_int,
            ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetNdTensorDescriptorWithLayout") });
        unsafe { _f(tensorDesc, dataType, tensorLayout, lens, num_lens) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetNdTensorDescriptorWithLayout(
                tensorDesc: miopenTensorDescriptor_t,
                dataType: miopenDataType_t,
                tensorLayout: miopenTensorLayout_t,
                lens: *const ::std::os::raw::c_int,
                num_lens: ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetNdTensorDescriptorWithLayout(
                tensorDesc,
                dataType,
                tensorLayout,
                lens,
                num_lens,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenOperatorArgs_t,
            miopenFusionOpDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            f64,
            f64,
            f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetOpArgsActivBackward") });
        unsafe {
            _f(
                args, activBwdOp, alpha, beta, y, reserved, activAlpha, activBeta, activGamma,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetOpArgsActivBackward(
                args: miopenOperatorArgs_t,
                activBwdOp: miopenFusionOpDescriptor_t,
                alpha: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                y: *const ::std::os::raw::c_void,
                reserved: *const ::std::os::raw::c_void,
                activAlpha: f64,
                activBeta: f64,
                activGamma: f64,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetOpArgsActivBackward(
                args, activBwdOp, alpha, beta, y, reserved, activAlpha, activBeta, activGamma,
            )
        }
    }
}
pub unsafe fn miopenSetOpArgsActivForward(
    args: miopenOperatorArgs_t,
    activFwdOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    activAlpha: f64,
    activBeta: f64,
    activGamma: f64,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenOperatorArgs_t,
            miopenFusionOpDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            f64,
            f64,
            f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetOpArgsActivForward") });
        unsafe {
            _f(
                args, activFwdOp, alpha, beta, activAlpha, activBeta, activGamma,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetOpArgsActivForward(
                args: miopenOperatorArgs_t,
                activFwdOp: miopenFusionOpDescriptor_t,
                alpha: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                activAlpha: f64,
                activBeta: f64,
                activGamma: f64,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetOpArgsActivForward(
                args, activFwdOp, alpha, beta, activAlpha, activBeta, activGamma,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenOperatorArgs_t,
            miopenFusionOpDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetOpArgsBatchNormBackward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetOpArgsBatchNormBackward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetOpArgsBatchNormBackward(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenOperatorArgs_t,
            miopenFusionOpDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            f64,
            f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetOpArgsBatchNormForward") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetOpArgsBatchNormForward(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetOpArgsBatchNormForward(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenOperatorArgs_t,
            miopenFusionOpDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            f64,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetOpArgsBatchNormInference") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetOpArgsBatchNormInference(
                args: miopenOperatorArgs_t,
                bnOp: miopenFusionOpDescriptor_t,
                alpha: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                bnScale: *const ::std::os::raw::c_void,
                bnBias: *const ::std::os::raw::c_void,
                estimatedMean: *const ::std::os::raw::c_void,
                estimatedVariance: *const ::std::os::raw::c_void,
                epsilon: f64,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetOpArgsBatchNormInference(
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
    }
}
pub unsafe fn miopenSetOpArgsBiasForward(
    args: miopenOperatorArgs_t,
    biasOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    bias: *const ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenOperatorArgs_t,
            miopenFusionOpDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetOpArgsBiasForward") });
        unsafe { _f(args, biasOp, alpha, beta, bias) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetOpArgsBiasForward(
                args: miopenOperatorArgs_t,
                biasOp: miopenFusionOpDescriptor_t,
                alpha: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                bias: *const ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetOpArgsBiasForward(args, biasOp, alpha, beta, bias) }
    }
}
pub unsafe fn miopenSetOpArgsConvForward(
    args: miopenOperatorArgs_t,
    convOp: miopenFusionOpDescriptor_t,
    alpha: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    w: *const ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenOperatorArgs_t,
            miopenFusionOpDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetOpArgsConvForward") });
        unsafe { _f(args, convOp, alpha, beta, w) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetOpArgsConvForward(
                args: miopenOperatorArgs_t,
                convOp: miopenFusionOpDescriptor_t,
                alpha: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                w: *const ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetOpArgsConvForward(args, convOp, alpha, beta, w) }
    }
}
pub unsafe fn miopenSetPoolingIndexType(
    poolDesc: miopenPoolingDescriptor_t,
    index_type: miopenIndexType_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(miopenPoolingDescriptor_t, miopenIndexType_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetPoolingIndexType") });
        unsafe { _f(poolDesc, index_type) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetPoolingIndexType(
                poolDesc: miopenPoolingDescriptor_t,
                index_type: miopenIndexType_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetPoolingIndexType(poolDesc, index_type) }
    }
}
pub unsafe fn miopenSetPoolingWorkSpaceIndexMode(
    poolDesc: miopenPoolingDescriptor_t,
    workspace_index: miopenPoolingWorkspaceIndexMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenPoolingDescriptor_t,
            miopenPoolingWorkspaceIndexMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetPoolingWorkSpaceIndexMode") });
        unsafe { _f(poolDesc, workspace_index) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetPoolingWorkSpaceIndexMode(
                poolDesc: miopenPoolingDescriptor_t,
                workspace_index: miopenPoolingWorkspaceIndexMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetPoolingWorkSpaceIndexMode(poolDesc, workspace_index) }
    }
}
pub unsafe fn miopenSetProblemTensorDescriptor(
    problem: miopenProblem_t,
    id: miopenTensorArgumentId_t,
    descriptor: miopenTensorDescriptor_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenProblem_t,
            miopenTensorArgumentId_t,
            miopenTensorDescriptor_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetProblemTensorDescriptor") });
        unsafe { _f(problem, id, descriptor) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetProblemTensorDescriptor(
                problem: miopenProblem_t,
                id: miopenTensorArgumentId_t,
                descriptor: miopenTensorDescriptor_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetProblemTensorDescriptor(problem, id, descriptor) }
    }
}
pub unsafe fn miopenSetRNNDataSeqTensorDescriptor(
    seqTensorDesc: miopenSeqTensorDescriptor_t,
    dataType: miopenDataType_t,
    layout: miopenRNNBaseLayout_t,
    maxSequenceLen: ::std::os::raw::c_int,
    batchSize: ::std::os::raw::c_int,
    vectorSize: ::std::os::raw::c_int,
    sequenceLenArray: *const ::std::os::raw::c_int,
    paddingMarker: *mut ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenSeqTensorDescriptor_t,
            miopenDataType_t,
            miopenRNNBaseLayout_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetRNNDataSeqTensorDescriptor") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetRNNDataSeqTensorDescriptor(
                seqTensorDesc: miopenSeqTensorDescriptor_t,
                dataType: miopenDataType_t,
                layout: miopenRNNBaseLayout_t,
                maxSequenceLen: ::std::os::raw::c_int,
                batchSize: ::std::os::raw::c_int,
                vectorSize: ::std::os::raw::c_int,
                sequenceLenArray: *const ::std::os::raw::c_int,
                paddingMarker: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetRNNDataSeqTensorDescriptor(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            miopenRNNInputMode_t,
            miopenRNNDirectionMode_t,
            miopenRNNMode_t,
            miopenRNNBiasMode_t,
            miopenRNNAlgo_t,
            miopenDataType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetRNNDescriptor") });
        unsafe {
            _f(
                rnnDesc, hsize, nlayers, inMode, direction, rnnMode, biasMode, algo, dataType,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetRNNDescriptor(
                rnnDesc: miopenRNNDescriptor_t,
                hsize: ::std::os::raw::c_int,
                nlayers: ::std::os::raw::c_int,
                inMode: miopenRNNInputMode_t,
                direction: miopenRNNDirectionMode_t,
                rnnMode: miopenRNNMode_t,
                biasMode: miopenRNNBiasMode_t,
                algo: miopenRNNAlgo_t,
                dataType: miopenDataType_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetRNNDescriptor(
                rnnDesc, hsize, nlayers, inMode, direction, rnnMode, biasMode, algo, dataType,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            miopenDropoutDescriptor_t,
            miopenRNNInputMode_t,
            miopenRNNDirectionMode_t,
            miopenRNNMode_t,
            miopenRNNBiasMode_t,
            miopenRNNAlgo_t,
            miopenDataType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetRNNDescriptor_V2") });
        unsafe {
            _f(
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
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetRNNDescriptor_V2(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetRNNDescriptor_V2(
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
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetRNNLayerBias") });
        unsafe {
            _f(
                handle, rnnDesc, layer, xDesc, wDesc, w, biasID, biasDesc, layerBias,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetRNNLayerBias(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                layer: ::std::os::raw::c_int,
                xDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                w: *mut ::std::os::raw::c_void,
                biasID: ::std::os::raw::c_int,
                biasDesc: miopenTensorDescriptor_t,
                layerBias: *const ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetRNNLayerBias(
                handle, rnnDesc, layer, xDesc, wDesc, w, biasID, biasDesc, layerBias,
            )
        }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenRNNDescriptor_t,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            ::std::os::raw::c_int,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetRNNLayerParam") });
        unsafe {
            _f(
                handle, rnnDesc, layer, xDesc, wDesc, w, paramID, paramDesc, layerParam,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetRNNLayerParam(
                handle: miopenHandle_t,
                rnnDesc: miopenRNNDescriptor_t,
                layer: ::std::os::raw::c_int,
                xDesc: miopenTensorDescriptor_t,
                wDesc: miopenTensorDescriptor_t,
                w: *mut ::std::os::raw::c_void,
                paramID: ::std::os::raw::c_int,
                paramDesc: miopenTensorDescriptor_t,
                layerParam: *const ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetRNNLayerParam(
                handle, rnnDesc, layer, xDesc, wDesc, w, paramID, paramDesc, layerParam,
            )
        }
    }
}
pub unsafe fn miopenSetRNNPaddingMode(
    rnnDesc: miopenRNNDescriptor_t,
    paddingMode: miopenRNNPaddingMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(miopenRNNDescriptor_t, miopenRNNPaddingMode_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetRNNPaddingMode") });
        unsafe { _f(rnnDesc, paddingMode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetRNNPaddingMode(
                rnnDesc: miopenRNNDescriptor_t,
                paddingMode: miopenRNNPaddingMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetRNNPaddingMode(rnnDesc, paddingMode) }
    }
}
pub unsafe fn miopenSetReduceTensorDescriptor(
    reduceTensorDesc: miopenReduceTensorDescriptor_t,
    reduceTensorOp: miopenReduceTensorOp_t,
    reduceTensorCompType: miopenDataType_t,
    reduceTensorNanOpt: miopenNanPropagation_t,
    reduceTensorIndices: miopenReduceTensorIndices_t,
    reduceTensorIndicesType: miopenIndicesType_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenReduceTensorDescriptor_t,
            miopenReduceTensorOp_t,
            miopenDataType_t,
            miopenNanPropagation_t,
            miopenReduceTensorIndices_t,
            miopenIndicesType_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetReduceTensorDescriptor") });
        unsafe {
            _f(
                reduceTensorDesc,
                reduceTensorOp,
                reduceTensorCompType,
                reduceTensorNanOpt,
                reduceTensorIndices,
                reduceTensorIndicesType,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetReduceTensorDescriptor(
                reduceTensorDesc: miopenReduceTensorDescriptor_t,
                reduceTensorOp: miopenReduceTensorOp_t,
                reduceTensorCompType: miopenDataType_t,
                reduceTensorNanOpt: miopenNanPropagation_t,
                reduceTensorIndices: miopenReduceTensorIndices_t,
                reduceTensorIndicesType: miopenIndicesType_t,
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSetReduceTensorDescriptor(
                reduceTensorDesc,
                reduceTensorOp,
                reduceTensorCompType,
                reduceTensorNanOpt,
                reduceTensorIndices,
                reduceTensorIndicesType,
            )
        }
    }
}
pub unsafe fn miopenSetSoftmaxDescriptor(
    softmaxDesc: miopenSoftmaxDescriptor_t,
    alpha: f32,
    beta: f32,
    algorithm: miopenSoftmaxAlgorithm_t,
    mode: miopenSoftmaxMode_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenSoftmaxDescriptor_t,
            f32,
            f32,
            miopenSoftmaxAlgorithm_t,
            miopenSoftmaxMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetSoftmaxDescriptor") });
        unsafe { _f(softmaxDesc, alpha, beta, algorithm, mode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetSoftmaxDescriptor(
                softmaxDesc: miopenSoftmaxDescriptor_t,
                alpha: f32,
                beta: f32,
                algorithm: miopenSoftmaxAlgorithm_t,
                mode: miopenSoftmaxMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetSoftmaxDescriptor(softmaxDesc, alpha, beta, algorithm, mode) }
    }
}
pub unsafe fn miopenSetStream(
    handle: miopenHandle_t,
    streamID: miopenAcceleratorQueue_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenHandle_t, miopenAcceleratorQueue_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetStream") });
        unsafe { _f(handle, streamID) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetStream(
                handle: miopenHandle_t,
                streamID: miopenAcceleratorQueue_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetStream(handle, streamID) }
    }
}
pub unsafe fn miopenSetTensor(
    handle: miopenHandle_t,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
    alpha: *const ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetTensor") });
        unsafe { _f(handle, yDesc, y, alpha) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetTensor(
                handle: miopenHandle_t,
                yDesc: miopenTensorDescriptor_t,
                y: *mut ::std::os::raw::c_void,
                alpha: *const ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetTensor(handle, yDesc, y, alpha) }
    }
}
pub unsafe fn miopenSetTensorDescriptor(
    tensorDesc: miopenTensorDescriptor_t,
    dataType: miopenDataType_t,
    nbDims: ::std::os::raw::c_int,
    dimsA: *const ::std::os::raw::c_int,
    stridesA: *const ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenTensorDescriptor_t,
            miopenDataType_t,
            ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetTensorDescriptor") });
        unsafe { _f(tensorDesc, dataType, nbDims, dimsA, stridesA) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetTensorDescriptor(
                tensorDesc: miopenTensorDescriptor_t,
                dataType: miopenDataType_t,
                nbDims: ::std::os::raw::c_int,
                dimsA: *const ::std::os::raw::c_int,
                stridesA: *const ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetTensorDescriptor(tensorDesc, dataType, nbDims, dimsA, stridesA) }
    }
}
pub unsafe fn miopenSetTransposeConvNdOutputPadding(
    convDesc: miopenConvolutionDescriptor_t,
    spatialDim: ::std::os::raw::c_int,
    adjA: *const ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetTransposeConvNdOutputPadding") });
        unsafe { _f(convDesc, spatialDim, adjA) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetTransposeConvNdOutputPadding(
                convDesc: miopenConvolutionDescriptor_t,
                spatialDim: ::std::os::raw::c_int,
                adjA: *const ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetTransposeConvNdOutputPadding(convDesc, spatialDim, adjA) }
    }
}
pub unsafe fn miopenSetTransposeConvOutputPadding(
    convDesc: miopenConvolutionDescriptor_t,
    adj_h: ::std::os::raw::c_int,
    adj_w: ::std::os::raw::c_int,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenConvolutionDescriptor_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetTransposeConvOutputPadding") });
        unsafe { _f(convDesc, adj_h, adj_w) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetTransposeConvOutputPadding(
                convDesc: miopenConvolutionDescriptor_t,
                adj_h: ::std::os::raw::c_int,
                adj_w: ::std::os::raw::c_int,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetTransposeConvOutputPadding(convDesc, adj_h, adj_w) }
    }
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn miopenSetTuningPolicy(
    handle: miopenHandle_t,
    newValue: miopenTuningPolicy_t,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(miopenHandle_t, miopenTuningPolicy_t) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSetTuningPolicy") });
        unsafe { _f(handle, newValue) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSetTuningPolicy(
                handle: miopenHandle_t,
                newValue: miopenTuningPolicy_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSetTuningPolicy(handle, newValue) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSoftmaxBackward") });
        unsafe { _f(handle, alpha, yDesc, y, dyDesc, dy, beta, dxDesc, dx) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSoftmaxBackward(
                handle: miopenHandle_t,
                alpha: *const ::std::os::raw::c_void,
                yDesc: miopenTensorDescriptor_t,
                y: *const ::std::os::raw::c_void,
                dyDesc: miopenTensorDescriptor_t,
                dy: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                dxDesc: miopenTensorDescriptor_t,
                dx: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSoftmaxBackward(handle, alpha, yDesc, y, dyDesc, dy, beta, dxDesc, dx) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenSoftmaxAlgorithm_t,
            miopenSoftmaxMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSoftmaxBackward_V2") });
        unsafe {
            _f(
                handle, alpha, yDesc, y, dyDesc, dy, beta, dxDesc, dx, algorithm, mode,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSoftmaxBackward_V2(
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
            ) -> miopenStatus_t;
        }
        unsafe {
            miopenSoftmaxBackward_V2(
                handle, alpha, yDesc, y, dyDesc, dy, beta, dxDesc, dx, algorithm, mode,
            )
        }
    }
}
pub unsafe fn miopenSoftmaxForward(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSoftmaxForward") });
        unsafe { _f(handle, alpha, xDesc, x, beta, yDesc, y) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSoftmaxForward(
                handle: miopenHandle_t,
                alpha: *const ::std::os::raw::c_void,
                xDesc: miopenTensorDescriptor_t,
                x: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                yDesc: miopenTensorDescriptor_t,
                y: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSoftmaxForward(handle, alpha, xDesc, x, beta, yDesc, y) }
    }
}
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
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
            miopenSoftmaxAlgorithm_t,
            miopenSoftmaxMode_t,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenSoftmaxForward_V2") });
        unsafe { _f(handle, alpha, xDesc, x, beta, yDesc, y, algorithm, mode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenSoftmaxForward_V2(
                handle: miopenHandle_t,
                alpha: *const ::std::os::raw::c_void,
                xDesc: miopenTensorDescriptor_t,
                x: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                yDesc: miopenTensorDescriptor_t,
                y: *mut ::std::os::raw::c_void,
                algorithm: miopenSoftmaxAlgorithm_t,
                mode: miopenSoftmaxMode_t,
            ) -> miopenStatus_t;
        }
        unsafe { miopenSoftmaxForward_V2(handle, alpha, xDesc, x, beta, yDesc, y, algorithm, mode) }
    }
}
pub unsafe fn miopenTransformTensor(
    handle: miopenHandle_t,
    alpha: *const ::std::os::raw::c_void,
    xDesc: miopenTensorDescriptor_t,
    x: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    yDesc: miopenTensorDescriptor_t,
    y: *mut ::std::os::raw::c_void,
) -> miopenStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            miopenHandle_t,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            miopenTensorDescriptor_t,
            *mut ::std::os::raw::c_void,
        ) -> miopenStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("miopenTransformTensor") });
        unsafe { _f(handle, alpha, xDesc, x, beta, yDesc, y) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn miopenTransformTensor(
                handle: miopenHandle_t,
                alpha: *const ::std::os::raw::c_void,
                xDesc: miopenTensorDescriptor_t,
                x: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                yDesc: miopenTensorDescriptor_t,
                y: *mut ::std::os::raw::c_void,
            ) -> miopenStatus_t;
        }
        unsafe { miopenTransformTensor(handle, alpha, xDesc, x, beta, yDesc, y) }
    }
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn is_lib_present() -> bool {
    let choices = crate::get_lib_name_candidates("MIOpen", &["libMIOpen.so.1", "libMIOpen.so"]);
    choices
        .iter()
        .any(|choice| ::libloading::Library::new(choice).is_ok())
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn lib() -> &'static ::libloading::Library {
    static LIB: OnceLock<::libloading::Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let choices = crate::get_lib_name_candidates("MIOpen", &["libMIOpen.so.1", "libMIOpen.so"]);
        for choice in choices.iter() {
            if let Ok(lib) = ::libloading::Library::new(choice) {
                return lib;
            }
        }
        crate::panic_no_lib_found("MIOpen", &choices);
    })
}
