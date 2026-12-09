#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#[doc = r" Newest ROCm version these bindings were generated from."]
pub const BINDINGS_ROCM_VERSION: &str = "10.2.0";
#[doc = r" ROCm header snapshots these bindings were generated from."]
pub const BINDINGS_ROCM_VERSIONS: &str = "7.2.4, 7.14.0, 10.0.0, 10.1.0, 10.2.0";
#[doc = r" Header these bindings were generated from."]
pub const BINDINGS_HEADER: &str = "hiptensor/hiptensor.h";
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
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub use crate::hip::sys::hipStream_t;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub use crate::hip::sys::ihipStream_t;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub const HIPTENSOR_MAJOR_VERSION: u32 = 2;
#[cfg(any(feature = "rocm-07200"))]
pub const HIPTENSOR_MINOR_VERSION: u32 = 2;
#[cfg(any(feature = "rocm-07140"))]
pub const HIPTENSOR_MINOR_VERSION: u32 = 3;
#[cfg(any(feature = "rocm-10000", feature = "rocm-10100", feature = "rocm-10200"))]
pub const HIPTENSOR_MINOR_VERSION: u32 = 4;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub const HIPTENSOR_PATCH_VERSION: u32 = 0;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type __off64_t = ::std::os::raw::c_long;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type __off_t = ::std::os::raw::c_long;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type __uint64_t = ::std::os::raw::c_ulong;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(i32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorAlgo_t {
    HIPTENSOR_ALGO_ACTOR_CRITIC = -8,
    HIPTENSOR_ALGO_DEFAULT = -1,
    HIPTENSOR_ALGO_DEFAULT_PATIENT = -6,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorAutotuneMode_t {
    HIPTENSOR_AUTOTUNE_MODE_NONE = 0,
    HIPTENSOR_AUTOTUNE_MODE_INCREMENTAL = 1,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorCacheMode_t {
    HIPTENSOR_CACHE_MODE_NONE = 0,
    HIPTENSOR_CACHE_MODE_PEDANTIC = 1,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorComputeDescriptor_t {
    HIPTENSOR_COMPUTE_DESC_32F = 4,
    HIPTENSOR_COMPUTE_DESC_64F = 16,
    HIPTENSOR_COMPUTE_DESC_16F = 1,
    HIPTENSOR_COMPUTE_DESC_16BF = 1024,
    HIPTENSOR_COMPUTE_DESC_C32F = 2048,
    HIPTENSOR_COMPUTE_DESC_C64F = 4096,
    HIPTENSOR_COMPUTE_DESC_NONE = 0,
    HIPTENSOR_COMPUTE_DESC_8U = 64,
    HIPTENSOR_COMPUTE_DESC_8I = 256,
    HIPTENSOR_COMPUTE_DESC_32U = 128,
    HIPTENSOR_COMPUTE_DESC_32I = 512,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorDataType_t {
    HIPTENSOR_R_32F = 0,
    HIPTENSOR_R_64F = 1,
    HIPTENSOR_R_16F = 2,
    HIPTENSOR_R_8I = 3,
    HIPTENSOR_C_32F = 4,
    HIPTENSOR_C_64F = 5,
    HIPTENSOR_C_16F = 6,
    HIPTENSOR_C_8I = 7,
    HIPTENSOR_R_8U = 8,
    HIPTENSOR_C_8U = 9,
    HIPTENSOR_R_32I = 10,
    HIPTENSOR_C_32I = 11,
    HIPTENSOR_R_32U = 12,
    HIPTENSOR_C_32U = 13,
    HIPTENSOR_R_16BF = 14,
    HIPTENSOR_C_16BF = 15,
    HIPTENSOR_R_4I = 16,
    HIPTENSOR_C_4I = 17,
    HIPTENSOR_R_4U = 18,
    HIPTENSOR_C_4U = 19,
    HIPTENSOR_R_16I = 20,
    HIPTENSOR_C_16I = 21,
    HIPTENSOR_R_16U = 22,
    HIPTENSOR_C_16U = 23,
    HIPTENSOR_R_64I = 24,
    HIPTENSOR_C_64I = 25,
    HIPTENSOR_R_64U = 26,
    HIPTENSOR_C_64U = 27,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(C)]
#[derive(Debug)]
pub struct hiptensorHandle {
    _unused: [u8; 0],
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type hiptensorHandle_t = *mut hiptensorHandle;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorJitMode_t {
    HIPTENSOR_JIT_MODE_NONE = 0,
    HIPTENSOR_JIT_MODE_DEFAULT = 1,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorLogLevel_t {
    HIPTENSOR_LOG_LEVEL_OFF = 0,
    HIPTENSOR_LOG_LEVEL_ERROR = 1,
    HIPTENSOR_LOG_LEVEL_PERF_TRACE = 2,
    HIPTENSOR_LOG_LEVEL_PERF_HINT = 4,
    HIPTENSOR_LOG_LEVEL_HEURISTICS_TRACE = 8,
    HIPTENSOR_LOG_LEVEL_API_TRACE = 16,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type hiptensorLoggerCallback_t = ::std::option::Option<
    unsafe extern "C" fn(
        logContext: i32,
        funcName: *const ::std::os::raw::c_char,
        msg: *const ::std::os::raw::c_char,
    ),
>;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(C)]
#[derive(Debug)]
pub struct hiptensorOperationDescriptor {
    _unused: [u8; 0],
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorOperationDescriptorAttribute_t {
    HIPTENSOR_OPERATION_DESCRIPTOR_TAG = 0,
    HIPTENSOR_OPERATION_DESCRIPTOR_SCALAR_TYPE = 1,
    HIPTENSOR_OPERATION_DESCRIPTOR_FLOPS = 2,
    HIPTENSOR_OPERATION_DESCRIPTOR_MOVED_BYTES = 3,
    HIPTENSOR_OPERATION_DESCRIPTOR_PADDING_LEFT = 4,
    HIPTENSOR_OPERATION_DESCRIPTOR_PADDING_RIGHT = 5,
    HIPTENSOR_OPERATION_DESCRIPTOR_PADDING_VALUE = 6,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type hiptensorOperationDescriptor_t = *mut hiptensorOperationDescriptor;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorOperator_t {
    HIPTENSOR_OP_IDENTITY = 1,
    HIPTENSOR_OP_SQRT = 2,
    HIPTENSOR_OP_RELU = 8,
    HIPTENSOR_OP_CONJ = 9,
    HIPTENSOR_OP_RCP = 10,
    HIPTENSOR_OP_SIGMOID = 11,
    HIPTENSOR_OP_TANH = 12,
    HIPTENSOR_OP_EXP = 22,
    HIPTENSOR_OP_LOG = 23,
    HIPTENSOR_OP_ABS = 24,
    HIPTENSOR_OP_NEG = 25,
    HIPTENSOR_OP_SIN = 26,
    HIPTENSOR_OP_COS = 27,
    HIPTENSOR_OP_TAN = 28,
    HIPTENSOR_OP_SINH = 29,
    HIPTENSOR_OP_COSH = 30,
    HIPTENSOR_OP_ASIN = 31,
    HIPTENSOR_OP_ACOS = 32,
    HIPTENSOR_OP_ATAN = 33,
    HIPTENSOR_OP_ASINH = 34,
    HIPTENSOR_OP_ACOSH = 35,
    HIPTENSOR_OP_ATANH = 36,
    HIPTENSOR_OP_CEIL = 37,
    HIPTENSOR_OP_FLOOR = 38,
    HIPTENSOR_OP_ADD = 3,
    HIPTENSOR_OP_MUL = 5,
    HIPTENSOR_OP_MAX = 6,
    HIPTENSOR_OP_MIN = 7,
    HIPTENSOR_OP_UNKNOWN = 126,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(C)]
#[derive(Debug)]
pub struct hiptensorPlan {
    _unused: [u8; 0],
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorPlanAttribute_t {
    HIPTENSOR_PLAN_REQUIRED_WORKSPACE = 0,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(C)]
#[derive(Debug)]
pub struct hiptensorPlanPreference {
    _unused: [u8; 0],
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorPlanPreferenceAttribute_t {
    HIPTENSOR_PLAN_PREFERENCE_AUTOTUNE_MODE = 0,
    HIPTENSOR_PLAN_PREFERENCE_CACHE_MODE = 1,
    HIPTENSOR_PLAN_PREFERENCE_INCREMENTAL_COUNT = 2,
    HIPTENSOR_PLAN_PREFERENCE_ALGO = 3,
    HIPTENSOR_PLAN_PREFERENCE_KERNEL_RANK = 4,
    HIPTENSOR_PLAN_PREFERENCE_JIT = 5,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type hiptensorPlanPreference_t = *mut hiptensorPlanPreference;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type hiptensorPlan_t = *mut hiptensorPlan;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorStatus_t {
    HIPTENSOR_STATUS_SUCCESS = 0,
    HIPTENSOR_STATUS_NOT_INITIALIZED = 1,
    HIPTENSOR_STATUS_ALLOC_FAILED = 3,
    HIPTENSOR_STATUS_INVALID_VALUE = 7,
    HIPTENSOR_STATUS_ARCH_MISMATCH = 8,
    HIPTENSOR_STATUS_EXECUTION_FAILED = 13,
    HIPTENSOR_STATUS_INTERNAL_ERROR = 14,
    HIPTENSOR_STATUS_NOT_SUPPORTED = 15,
    HIPTENSOR_STATUS_CK_ERROR = 17,
    HIPTENSOR_STATUS_HIP_ERROR = 18,
    HIPTENSOR_STATUS_INSUFFICIENT_WORKSPACE = 19,
    HIPTENSOR_STATUS_INSUFFICIENT_DRIVER = 20,
    HIPTENSOR_STATUS_IO_ERROR = 21,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(C)]
#[derive(Debug)]
pub struct hiptensorTensorDescriptor {
    _unused: [u8; 0],
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type hiptensorTensorDescriptor_t = *mut hiptensorTensorDescriptor;
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorWorksizePreference_t {
    HIPTENSOR_WORKSPACE_MIN = 1,
    HIPTENSOR_WORKSPACE_DEFAULT = 2,
    HIPTENSOR_WORKSPACE_MAX = 3,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorContract(
    handle: hiptensorHandle_t,
    plan: hiptensorPlan_t,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    B: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    C: *const ::std::os::raw::c_void,
    D: *mut ::std::os::raw::c_void,
    workspace: *mut ::std::os::raw::c_void,
    workspaceSize: u64,
    stream: hipStream_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorPlan_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            u64,
            hipStream_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorContract") });
        unsafe {
            _f(
                handle,
                plan,
                alpha,
                A,
                B,
                beta,
                C,
                D,
                workspace,
                workspaceSize,
                stream,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorContract(
                handle: hiptensorHandle_t,
                plan: hiptensorPlan_t,
                alpha: *const ::std::os::raw::c_void,
                A: *const ::std::os::raw::c_void,
                B: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                C: *const ::std::os::raw::c_void,
                D: *mut ::std::os::raw::c_void,
                workspace: *mut ::std::os::raw::c_void,
                workspaceSize: u64,
                stream: hipStream_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorContract(
                handle,
                plan,
                alpha,
                A,
                B,
                beta,
                C,
                D,
                workspace,
                workspaceSize,
                stream,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorContractTrinary(
    handle: hiptensorHandle_t,
    plan: hiptensorPlan_t,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    B: *const ::std::os::raw::c_void,
    C: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    D: *const ::std::os::raw::c_void,
    E: *mut ::std::os::raw::c_void,
    workspace: *mut ::std::os::raw::c_void,
    workspaceSize: u64,
    stream: hipStream_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorPlan_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            u64,
            hipStream_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorContractTrinary") });
        unsafe {
            _f(
                handle,
                plan,
                alpha,
                A,
                B,
                C,
                beta,
                D,
                E,
                workspace,
                workspaceSize,
                stream,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorContractTrinary(
                handle: hiptensorHandle_t,
                plan: hiptensorPlan_t,
                alpha: *const ::std::os::raw::c_void,
                A: *const ::std::os::raw::c_void,
                B: *const ::std::os::raw::c_void,
                C: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                D: *const ::std::os::raw::c_void,
                E: *mut ::std::os::raw::c_void,
                workspace: *mut ::std::os::raw::c_void,
                workspaceSize: u64,
                stream: hipStream_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorContractTrinary(
                handle,
                plan,
                alpha,
                A,
                B,
                C,
                beta,
                D,
                E,
                workspace,
                workspaceSize,
                stream,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreate(handle: *mut hiptensorHandle_t) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut hiptensorHandle_t) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreate") });
        unsafe { _f(handle) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreate(handle: *mut hiptensorHandle_t) -> hiptensorStatus_t;
        }
        unsafe { hiptensorCreate(handle) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreateContraction(
    handle: hiptensorHandle_t,
    desc: *mut hiptensorOperationDescriptor_t,
    descA: hiptensorTensorDescriptor_t,
    modeA: *const i32,
    opA: hiptensorOperator_t,
    descB: hiptensorTensorDescriptor_t,
    modeB: *const i32,
    opB: hiptensorOperator_t,
    descC: hiptensorTensorDescriptor_t,
    modeC: *const i32,
    opC: hiptensorOperator_t,
    descD: hiptensorTensorDescriptor_t,
    modeD: *const i32,
    descCompute: hiptensorComputeDescriptor_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *mut hiptensorOperationDescriptor_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorComputeDescriptor_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreateContraction") });
        unsafe {
            _f(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descB,
                modeB,
                opB,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                descCompute,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreateContraction(
                handle: hiptensorHandle_t,
                desc: *mut hiptensorOperationDescriptor_t,
                descA: hiptensorTensorDescriptor_t,
                modeA: *const i32,
                opA: hiptensorOperator_t,
                descB: hiptensorTensorDescriptor_t,
                modeB: *const i32,
                opB: hiptensorOperator_t,
                descC: hiptensorTensorDescriptor_t,
                modeC: *const i32,
                opC: hiptensorOperator_t,
                descD: hiptensorTensorDescriptor_t,
                modeD: *const i32,
                descCompute: hiptensorComputeDescriptor_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorCreateContraction(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descB,
                modeB,
                opB,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                descCompute,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreateContractionTrinary(
    handle: hiptensorHandle_t,
    desc: *mut hiptensorOperationDescriptor_t,
    descA: hiptensorTensorDescriptor_t,
    modeA: *const i32,
    opA: hiptensorOperator_t,
    descB: hiptensorTensorDescriptor_t,
    modeB: *const i32,
    opB: hiptensorOperator_t,
    descC: hiptensorTensorDescriptor_t,
    modeC: *const i32,
    opC: hiptensorOperator_t,
    descD: hiptensorTensorDescriptor_t,
    modeD: *const i32,
    opD: hiptensorOperator_t,
    descE: hiptensorTensorDescriptor_t,
    modeE: *const i32,
    descCompute: hiptensorComputeDescriptor_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *mut hiptensorOperationDescriptor_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorComputeDescriptor_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreateContractionTrinary") });
        unsafe {
            _f(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descB,
                modeB,
                opB,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                opD,
                descE,
                modeE,
                descCompute,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreateContractionTrinary(
                handle: hiptensorHandle_t,
                desc: *mut hiptensorOperationDescriptor_t,
                descA: hiptensorTensorDescriptor_t,
                modeA: *const i32,
                opA: hiptensorOperator_t,
                descB: hiptensorTensorDescriptor_t,
                modeB: *const i32,
                opB: hiptensorOperator_t,
                descC: hiptensorTensorDescriptor_t,
                modeC: *const i32,
                opC: hiptensorOperator_t,
                descD: hiptensorTensorDescriptor_t,
                modeD: *const i32,
                opD: hiptensorOperator_t,
                descE: hiptensorTensorDescriptor_t,
                modeE: *const i32,
                descCompute: hiptensorComputeDescriptor_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorCreateContractionTrinary(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descB,
                modeB,
                opB,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                opD,
                descE,
                modeE,
                descCompute,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreateElementwiseBinary(
    handle: hiptensorHandle_t,
    desc: *mut hiptensorOperationDescriptor_t,
    descA: hiptensorTensorDescriptor_t,
    modeA: *const i32,
    opA: hiptensorOperator_t,
    descC: hiptensorTensorDescriptor_t,
    modeC: *const i32,
    opC: hiptensorOperator_t,
    descD: hiptensorTensorDescriptor_t,
    modeD: *const i32,
    opAC: hiptensorOperator_t,
    descCompute: hiptensorComputeDescriptor_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *mut hiptensorOperationDescriptor_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorComputeDescriptor_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreateElementwiseBinary") });
        unsafe {
            _f(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                opAC,
                descCompute,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreateElementwiseBinary(
                handle: hiptensorHandle_t,
                desc: *mut hiptensorOperationDescriptor_t,
                descA: hiptensorTensorDescriptor_t,
                modeA: *const i32,
                opA: hiptensorOperator_t,
                descC: hiptensorTensorDescriptor_t,
                modeC: *const i32,
                opC: hiptensorOperator_t,
                descD: hiptensorTensorDescriptor_t,
                modeD: *const i32,
                opAC: hiptensorOperator_t,
                descCompute: hiptensorComputeDescriptor_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorCreateElementwiseBinary(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                opAC,
                descCompute,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreateElementwiseTrinary(
    handle: hiptensorHandle_t,
    desc: *mut hiptensorOperationDescriptor_t,
    descA: hiptensorTensorDescriptor_t,
    modeA: *const i32,
    opA: hiptensorOperator_t,
    descB: hiptensorTensorDescriptor_t,
    modeB: *const i32,
    opB: hiptensorOperator_t,
    descC: hiptensorTensorDescriptor_t,
    modeC: *const i32,
    opC: hiptensorOperator_t,
    descD: hiptensorTensorDescriptor_t,
    modeD: *const i32,
    opAB: hiptensorOperator_t,
    opABC: hiptensorOperator_t,
    descCompute: hiptensorComputeDescriptor_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *mut hiptensorOperationDescriptor_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorOperator_t,
            hiptensorComputeDescriptor_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreateElementwiseTrinary") });
        unsafe {
            _f(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descB,
                modeB,
                opB,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                opAB,
                opABC,
                descCompute,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreateElementwiseTrinary(
                handle: hiptensorHandle_t,
                desc: *mut hiptensorOperationDescriptor_t,
                descA: hiptensorTensorDescriptor_t,
                modeA: *const i32,
                opA: hiptensorOperator_t,
                descB: hiptensorTensorDescriptor_t,
                modeB: *const i32,
                opB: hiptensorOperator_t,
                descC: hiptensorTensorDescriptor_t,
                modeC: *const i32,
                opC: hiptensorOperator_t,
                descD: hiptensorTensorDescriptor_t,
                modeD: *const i32,
                opAB: hiptensorOperator_t,
                opABC: hiptensorOperator_t,
                descCompute: hiptensorComputeDescriptor_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorCreateElementwiseTrinary(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descB,
                modeB,
                opB,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                opAB,
                opABC,
                descCompute,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreatePermutation(
    handle: hiptensorHandle_t,
    desc: *mut hiptensorOperationDescriptor_t,
    descA: hiptensorTensorDescriptor_t,
    modeA: *const i32,
    opA: hiptensorOperator_t,
    descB: hiptensorTensorDescriptor_t,
    modeB: *const i32,
    descCompute: hiptensorComputeDescriptor_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *mut hiptensorOperationDescriptor_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorComputeDescriptor_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreatePermutation") });
        unsafe { _f(handle, desc, descA, modeA, opA, descB, modeB, descCompute) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreatePermutation(
                handle: hiptensorHandle_t,
                desc: *mut hiptensorOperationDescriptor_t,
                descA: hiptensorTensorDescriptor_t,
                modeA: *const i32,
                opA: hiptensorOperator_t,
                descB: hiptensorTensorDescriptor_t,
                modeB: *const i32,
                descCompute: hiptensorComputeDescriptor_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorCreatePermutation(handle, desc, descA, modeA, opA, descB, modeB, descCompute)
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreatePlan(
    handle: hiptensorHandle_t,
    plan: *mut hiptensorPlan_t,
    desc: hiptensorOperationDescriptor_t,
    pref: hiptensorPlanPreference_t,
    workspaceSizeLimit: u64,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *mut hiptensorPlan_t,
            hiptensorOperationDescriptor_t,
            hiptensorPlanPreference_t,
            u64,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreatePlan") });
        unsafe { _f(handle, plan, desc, pref, workspaceSizeLimit) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreatePlan(
                handle: hiptensorHandle_t,
                plan: *mut hiptensorPlan_t,
                desc: hiptensorOperationDescriptor_t,
                pref: hiptensorPlanPreference_t,
                workspaceSizeLimit: u64,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorCreatePlan(handle, plan, desc, pref, workspaceSizeLimit) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreatePlanPreference(
    handle: hiptensorHandle_t,
    pref: *mut hiptensorPlanPreference_t,
    algo: hiptensorAlgo_t,
    jitMode: hiptensorJitMode_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *mut hiptensorPlanPreference_t,
            hiptensorAlgo_t,
            hiptensorJitMode_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreatePlanPreference") });
        unsafe { _f(handle, pref, algo, jitMode) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreatePlanPreference(
                handle: hiptensorHandle_t,
                pref: *mut hiptensorPlanPreference_t,
                algo: hiptensorAlgo_t,
                jitMode: hiptensorJitMode_t,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorCreatePlanPreference(handle, pref, algo, jitMode) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreateReduction(
    handle: hiptensorHandle_t,
    desc: *mut hiptensorOperationDescriptor_t,
    descA: hiptensorTensorDescriptor_t,
    modeA: *const i32,
    opA: hiptensorOperator_t,
    descC: hiptensorTensorDescriptor_t,
    modeC: *const i32,
    opC: hiptensorOperator_t,
    descD: hiptensorTensorDescriptor_t,
    modeD: *const i32,
    opReduce: hiptensorOperator_t,
    descCompute: hiptensorComputeDescriptor_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *mut hiptensorOperationDescriptor_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorTensorDescriptor_t,
            *const i32,
            hiptensorOperator_t,
            hiptensorComputeDescriptor_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreateReduction") });
        unsafe {
            _f(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                opReduce,
                descCompute,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreateReduction(
                handle: hiptensorHandle_t,
                desc: *mut hiptensorOperationDescriptor_t,
                descA: hiptensorTensorDescriptor_t,
                modeA: *const i32,
                opA: hiptensorOperator_t,
                descC: hiptensorTensorDescriptor_t,
                modeC: *const i32,
                opC: hiptensorOperator_t,
                descD: hiptensorTensorDescriptor_t,
                modeD: *const i32,
                opReduce: hiptensorOperator_t,
                descCompute: hiptensorComputeDescriptor_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorCreateReduction(
                handle,
                desc,
                descA,
                modeA,
                opA,
                descC,
                modeC,
                opC,
                descD,
                modeD,
                opReduce,
                descCompute,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorCreateTensorDescriptor(
    handle: hiptensorHandle_t,
    desc: *mut hiptensorTensorDescriptor_t,
    numModes: u32,
    lens: *const i64,
    strides: *const i64,
    dataType: hiptensorDataType_t,
    alignmentRequirement: u32,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *mut hiptensorTensorDescriptor_t,
            u32,
            *const i64,
            *const i64,
            hiptensorDataType_t,
            u32,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorCreateTensorDescriptor") });
        unsafe {
            _f(
                handle,
                desc,
                numModes,
                lens,
                strides,
                dataType,
                alignmentRequirement,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorCreateTensorDescriptor(
                handle: hiptensorHandle_t,
                desc: *mut hiptensorTensorDescriptor_t,
                numModes: u32,
                lens: *const i64,
                strides: *const i64,
                dataType: hiptensorDataType_t,
                alignmentRequirement: u32,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorCreateTensorDescriptor(
                handle,
                desc,
                numModes,
                lens,
                strides,
                dataType,
                alignmentRequirement,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorDestroy(handle: hiptensorHandle_t) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiptensorHandle_t) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorDestroy") });
        unsafe { _f(handle) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorDestroy(handle: hiptensorHandle_t) -> hiptensorStatus_t;
        }
        unsafe { hiptensorDestroy(handle) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorDestroyOperationDescriptor(
    desc: hiptensorOperationDescriptor_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiptensorOperationDescriptor_t) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorDestroyOperationDescriptor") });
        unsafe { _f(desc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorDestroyOperationDescriptor(
                desc: hiptensorOperationDescriptor_t,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorDestroyOperationDescriptor(desc) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorDestroyPlan(plan: hiptensorPlan_t) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiptensorPlan_t) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorDestroyPlan") });
        unsafe { _f(plan) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorDestroyPlan(plan: hiptensorPlan_t) -> hiptensorStatus_t;
        }
        unsafe { hiptensorDestroyPlan(plan) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorDestroyPlanPreference(pref: hiptensorPlanPreference_t) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiptensorPlanPreference_t) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorDestroyPlanPreference") });
        unsafe { _f(pref) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorDestroyPlanPreference(pref: hiptensorPlanPreference_t)
            -> hiptensorStatus_t;
        }
        unsafe { hiptensorDestroyPlanPreference(pref) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorDestroyTensorDescriptor(
    desc: hiptensorTensorDescriptor_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiptensorTensorDescriptor_t) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorDestroyTensorDescriptor") });
        unsafe { _f(desc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorDestroyTensorDescriptor(
                desc: hiptensorTensorDescriptor_t,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorDestroyTensorDescriptor(desc) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorElementwiseBinaryExecute(
    handle: hiptensorHandle_t,
    plan: hiptensorPlan_t,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    gamma: *const ::std::os::raw::c_void,
    C: *const ::std::os::raw::c_void,
    D: *mut ::std::os::raw::c_void,
    stream: hipStream_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorPlan_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            hipStream_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorElementwiseBinaryExecute") });
        unsafe { _f(handle, plan, alpha, A, gamma, C, D, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorElementwiseBinaryExecute(
                handle: hiptensorHandle_t,
                plan: hiptensorPlan_t,
                alpha: *const ::std::os::raw::c_void,
                A: *const ::std::os::raw::c_void,
                gamma: *const ::std::os::raw::c_void,
                C: *const ::std::os::raw::c_void,
                D: *mut ::std::os::raw::c_void,
                stream: hipStream_t,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorElementwiseBinaryExecute(handle, plan, alpha, A, gamma, C, D, stream) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorElementwiseTrinaryExecute(
    handle: hiptensorHandle_t,
    plan: hiptensorPlan_t,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    B: *const ::std::os::raw::c_void,
    gamma: *const ::std::os::raw::c_void,
    C: *const ::std::os::raw::c_void,
    D: *mut ::std::os::raw::c_void,
    stream: hipStream_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorPlan_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            hipStream_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorElementwiseTrinaryExecute") });
        unsafe { _f(handle, plan, alpha, A, beta, B, gamma, C, D, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorElementwiseTrinaryExecute(
                handle: hiptensorHandle_t,
                plan: hiptensorPlan_t,
                alpha: *const ::std::os::raw::c_void,
                A: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                B: *const ::std::os::raw::c_void,
                gamma: *const ::std::os::raw::c_void,
                C: *const ::std::os::raw::c_void,
                D: *mut ::std::os::raw::c_void,
                stream: hipStream_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorElementwiseTrinaryExecute(handle, plan, alpha, A, beta, B, gamma, C, D, stream)
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorEstimateWorkspaceSize(
    handle: hiptensorHandle_t,
    desc: hiptensorOperationDescriptor_t,
    planPref: hiptensorPlanPreference_t,
    workspacePref: hiptensorWorksizePreference_t,
    workspaceSizeEstimate: *mut u64,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorOperationDescriptor_t,
            hiptensorPlanPreference_t,
            hiptensorWorksizePreference_t,
            *mut u64,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorEstimateWorkspaceSize") });
        unsafe { _f(handle, desc, planPref, workspacePref, workspaceSizeEstimate) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorEstimateWorkspaceSize(
                handle: hiptensorHandle_t,
                desc: hiptensorOperationDescriptor_t,
                planPref: hiptensorPlanPreference_t,
                workspacePref: hiptensorWorksizePreference_t,
                workspaceSizeEstimate: *mut u64,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorEstimateWorkspaceSize(
                handle,
                desc,
                planPref,
                workspacePref,
                workspaceSizeEstimate,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorGetErrorString(error: hiptensorStatus_t) -> *const ::std::os::raw::c_char {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiptensorStatus_t) -> *const ::std::os::raw::c_char;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorGetErrorString") });
        unsafe { _f(error) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorGetErrorString(error: hiptensorStatus_t) -> *const ::std::os::raw::c_char;
        }
        unsafe { hiptensorGetErrorString(error) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorGetHiprtVersion() -> ::std::os::raw::c_int {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> ::std::os::raw::c_int;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorGetHiprtVersion") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorGetHiprtVersion() -> ::std::os::raw::c_int;
        }
        unsafe { hiptensorGetHiprtVersion() }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorGetVersion() -> usize {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> usize;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorGetVersion") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorGetVersion() -> usize;
        }
        unsafe { hiptensorGetVersion() }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorHandleReadPlanCacheFromFile(
    handle: hiptensorHandle_t,
    fileName: *const ::std::os::raw::c_char,
    numCachelinesRead: *mut u32,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *const ::std::os::raw::c_char,
            *mut u32,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorHandleReadPlanCacheFromFile") });
        unsafe { _f(handle, fileName, numCachelinesRead) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorHandleReadPlanCacheFromFile(
                handle: hiptensorHandle_t,
                fileName: *const ::std::os::raw::c_char,
                numCachelinesRead: *mut u32,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorHandleReadPlanCacheFromFile(handle, fileName, numCachelinesRead) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorHandleResizePlanCache(
    handle: hiptensorHandle_t,
    numEntries: u32,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiptensorHandle_t, u32) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorHandleResizePlanCache") });
        unsafe { _f(handle, numEntries) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorHandleResizePlanCache(
                handle: hiptensorHandle_t,
                numEntries: u32,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorHandleResizePlanCache(handle, numEntries) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorHandleWritePlanCacheToFile(
    handle: hiptensorHandle_t,
    fileName: *const ::std::os::raw::c_char,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *const ::std::os::raw::c_char,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorHandleWritePlanCacheToFile") });
        unsafe { _f(handle, fileName) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorHandleWritePlanCacheToFile(
                handle: hiptensorHandle_t,
                fileName: *const ::std::os::raw::c_char,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorHandleWritePlanCacheToFile(handle, fileName) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorLoggerForceDisable() -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorLoggerForceDisable") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorLoggerForceDisable() -> hiptensorStatus_t;
        }
        unsafe { hiptensorLoggerForceDisable() }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorLoggerOpenFile(logFile: *const ::std::os::raw::c_char) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*const ::std::os::raw::c_char) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorLoggerOpenFile") });
        unsafe { _f(logFile) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorLoggerOpenFile(logFile: *const ::std::os::raw::c_char)
            -> hiptensorStatus_t;
        }
        unsafe { hiptensorLoggerOpenFile(logFile) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorLoggerSetCallback(callback: hiptensorLoggerCallback_t) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiptensorLoggerCallback_t) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorLoggerSetCallback") });
        unsafe { _f(callback) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorLoggerSetCallback(callback: hiptensorLoggerCallback_t)
            -> hiptensorStatus_t;
        }
        unsafe { hiptensorLoggerSetCallback(callback) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorLoggerSetLevel(level: hiptensorLogLevel_t) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiptensorLogLevel_t) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorLoggerSetLevel") });
        unsafe { _f(level) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorLoggerSetLevel(level: hiptensorLogLevel_t) -> hiptensorStatus_t;
        }
        unsafe { hiptensorLoggerSetLevel(level) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorLoggerSetMask(mask: i32) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(i32) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorLoggerSetMask") });
        unsafe { _f(mask) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorLoggerSetMask(mask: i32) -> hiptensorStatus_t;
        }
        unsafe { hiptensorLoggerSetMask(mask) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorOperationDescriptorGetAttribute(
    handle: hiptensorHandle_t,
    desc: hiptensorOperationDescriptor_t,
    attr: hiptensorOperationDescriptorAttribute_t,
    buf: *mut ::std::os::raw::c_void,
    sizeInBytes: usize,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorOperationDescriptor_t,
            hiptensorOperationDescriptorAttribute_t,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("hiptensorOperationDescriptorGetAttribute") });
        unsafe { _f(handle, desc, attr, buf, sizeInBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorOperationDescriptorGetAttribute(
                handle: hiptensorHandle_t,
                desc: hiptensorOperationDescriptor_t,
                attr: hiptensorOperationDescriptorAttribute_t,
                buf: *mut ::std::os::raw::c_void,
                sizeInBytes: usize,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorOperationDescriptorGetAttribute(handle, desc, attr, buf, sizeInBytes) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorOperationDescriptorSetAttribute(
    handle: hiptensorHandle_t,
    desc: hiptensorOperationDescriptor_t,
    attr: hiptensorOperationDescriptorAttribute_t,
    buf: *const ::std::os::raw::c_void,
    sizeInBytes: usize,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorOperationDescriptor_t,
            hiptensorOperationDescriptorAttribute_t,
            *const ::std::os::raw::c_void,
            usize,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("hiptensorOperationDescriptorSetAttribute") });
        unsafe { _f(handle, desc, attr, buf, sizeInBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorOperationDescriptorSetAttribute(
                handle: hiptensorHandle_t,
                desc: hiptensorOperationDescriptor_t,
                attr: hiptensorOperationDescriptorAttribute_t,
                buf: *const ::std::os::raw::c_void,
                sizeInBytes: usize,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorOperationDescriptorSetAttribute(handle, desc, attr, buf, sizeInBytes) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorPermute(
    handle: hiptensorHandle_t,
    plan: hiptensorPlan_t,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    B: *mut ::std::os::raw::c_void,
    stream: hipStream_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorPlan_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            hipStream_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorPermute") });
        unsafe { _f(handle, plan, alpha, A, B, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorPermute(
                handle: hiptensorHandle_t,
                plan: hiptensorPlan_t,
                alpha: *const ::std::os::raw::c_void,
                A: *const ::std::os::raw::c_void,
                B: *mut ::std::os::raw::c_void,
                stream: hipStream_t,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorPermute(handle, plan, alpha, A, B, stream) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorPlanGetAttribute(
    handle: hiptensorHandle_t,
    plan: hiptensorPlan_t,
    attr: hiptensorPlanAttribute_t,
    buf: *mut ::std::os::raw::c_void,
    sizeInBytes: usize,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorPlan_t,
            hiptensorPlanAttribute_t,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorPlanGetAttribute") });
        unsafe { _f(handle, plan, attr, buf, sizeInBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorPlanGetAttribute(
                handle: hiptensorHandle_t,
                plan: hiptensorPlan_t,
                attr: hiptensorPlanAttribute_t,
                buf: *mut ::std::os::raw::c_void,
                sizeInBytes: usize,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorPlanGetAttribute(handle, plan, attr, buf, sizeInBytes) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorPlanPreferenceSetAttribute(
    handle: hiptensorHandle_t,
    pref: hiptensorPlanPreference_t,
    attr: hiptensorPlanPreferenceAttribute_t,
    buf: *const ::std::os::raw::c_void,
    sizeInBytes: usize,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorPlanPreference_t,
            hiptensorPlanPreferenceAttribute_t,
            *const ::std::os::raw::c_void,
            usize,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorPlanPreferenceSetAttribute") });
        unsafe { _f(handle, pref, attr, buf, sizeInBytes) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorPlanPreferenceSetAttribute(
                handle: hiptensorHandle_t,
                pref: hiptensorPlanPreference_t,
                attr: hiptensorPlanPreferenceAttribute_t,
                buf: *const ::std::os::raw::c_void,
                sizeInBytes: usize,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorPlanPreferenceSetAttribute(handle, pref, attr, buf, sizeInBytes) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorReadKernelCacheFromFile(
    handle: hiptensorHandle_t,
    fileName: *const ::std::os::raw::c_char,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *const ::std::os::raw::c_char,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorReadKernelCacheFromFile") });
        unsafe { _f(handle, fileName) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorReadKernelCacheFromFile(
                handle: hiptensorHandle_t,
                fileName: *const ::std::os::raw::c_char,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorReadKernelCacheFromFile(handle, fileName) }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorReduce(
    handle: hiptensorHandle_t,
    plan: hiptensorPlan_t,
    alpha: *const ::std::os::raw::c_void,
    A: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    C: *const ::std::os::raw::c_void,
    D: *mut ::std::os::raw::c_void,
    workspace: *mut ::std::os::raw::c_void,
    workspaceSize: u64,
    stream: hipStream_t,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            hiptensorPlan_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            u64,
            hipStream_t,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorReduce") });
        unsafe {
            _f(
                handle,
                plan,
                alpha,
                A,
                beta,
                C,
                D,
                workspace,
                workspaceSize,
                stream,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorReduce(
                handle: hiptensorHandle_t,
                plan: hiptensorPlan_t,
                alpha: *const ::std::os::raw::c_void,
                A: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                C: *const ::std::os::raw::c_void,
                D: *mut ::std::os::raw::c_void,
                workspace: *mut ::std::os::raw::c_void,
                workspaceSize: u64,
                stream: hipStream_t,
            ) -> hiptensorStatus_t;
        }
        unsafe {
            hiptensorReduce(
                handle,
                plan,
                alpha,
                A,
                beta,
                C,
                D,
                workspace,
                workspaceSize,
                stream,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub unsafe fn hiptensorWriteKernelCacheToFile(
    handle: hiptensorHandle_t,
    fileName: *const ::std::os::raw::c_char,
) -> hiptensorStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiptensorHandle_t,
            *const ::std::os::raw::c_char,
        ) -> hiptensorStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiptensorWriteKernelCacheToFile") });
        unsafe { _f(handle, fileName) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiptensorWriteKernelCacheToFile(
                handle: hiptensorHandle_t,
                fileName: *const ::std::os::raw::c_char,
            ) -> hiptensorStatus_t;
        }
        unsafe { hiptensorWriteKernelCacheToFile(handle, fileName) }
    }
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn is_lib_present() -> bool {
    let choices =
        crate::get_lib_name_candidates("hiptensor", &["libhiptensor.so.0", "libhiptensor.so"]);
    choices
        .iter()
        .any(|choice| ::libloading::Library::new(choice).is_ok())
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn lib() -> &'static ::libloading::Library {
    static LIB: OnceLock<::libloading::Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let choices =
            crate::get_lib_name_candidates("hiptensor", &["libhiptensor.so.0", "libhiptensor.so"]);
        for choice in choices.iter() {
            if let Ok(lib) = ::libloading::Library::new(choice) {
                return lib;
            }
        }
        crate::panic_no_lib_found("hiptensor", &choices);
    })
}
