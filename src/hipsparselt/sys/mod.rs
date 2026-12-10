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
pub const BINDINGS_HEADER: &str = "hipsparselt/hipsparselt.h";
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
#[cfg(any(feature = "rocm-06040"))]
pub use crate::hip::sys::hipDataType;
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use crate::hip::sys::hipDataType;
pub use crate::hip::sys::hipLibraryPropertyType;
pub use crate::hip::sys::hipStream_t;
pub use crate::hip::sys::ihipStream_t;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtComputetype_t {
    HIPSPARSELT_COMPUTE_16F = 0,
    HIPSPARSELT_COMPUTE_32I = 1,
    HIPSPARSELT_COMPUTE_32F = 2,
    HIPSPARSELT_COMPUTE_TF32 = 3,
    HIPSPARSELT_COMPUTE_TF32_FAST = 4,
}
#[cfg(any(feature = "rocm-06040"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtDatatype_t {
    HIPSPARSELT_R_16F = 150,
    HIPSPARSELT_R_32F = 151,
    HIPSPARSELT_R_8I = 160,
    HIPSPARSELT_R_16BF = 168,
    HIPSPARSELT_R_8F = 170,
    HIPSPARSELT_R_8BF = 171,
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtHandle_t {
    pub data: [u8; 11024usize],
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[repr(align(16))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtHandle_t {
    pub data: [u8; 512usize],
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtMatDescAttribute_t {
    HIPSPARSELT_MAT_NUM_BATCHES = 0,
    HIPSPARSELT_MAT_BATCH_STRIDE = 1,
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtMatDescriptor_t {
    pub data: [u8; 11024usize],
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[repr(align(16))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtMatDescriptor_t {
    pub data: [u8; 512usize],
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtMatmulAlgAttribute_t {
    HIPSPARSELT_MATMUL_ALG_CONFIG_ID = 0,
    HIPSPARSELT_MATMUL_ALG_CONFIG_MAX_ID = 1,
    HIPSPARSELT_MATMUL_SEARCH_ITERATIONS = 2,
    HIPSPARSELT_MATMUL_SPLIT_K = 3,
    HIPSPARSELT_MATMUL_SPLIT_K_MODE = 4,
    HIPSPARSELT_MATMUL_SPLIT_K_BUFFERS = 5,
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtMatmulAlgSelection_t {
    pub data: [u8; 11024usize],
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[repr(align(16))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtMatmulAlgSelection_t {
    pub data: [u8; 512usize],
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtMatmulAlg_t {
    HIPSPARSELT_MATMUL_ALG_DEFAULT = 0,
}
#[cfg(any(feature = "rocm-06040"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtMatmulDescAttribute_t {
    HIPSPARSELT_MATMUL_ACTIVATION_RELU = 0,
    HIPSPARSELT_MATMUL_ACTIVATION_RELU_UPPERBOUND = 1,
    HIPSPARSELT_MATMUL_ACTIVATION_RELU_THRESHOLD = 2,
    HIPSPARSELT_MATMUL_ACTIVATION_GELU = 3,
    HIPSPARSELT_MATMUL_ACTIVATION_GELU_SCALING = 4,
    HIPSPARSELT_MATMUL_ALPHA_VECTOR_SCALING = 5,
    HIPSPARSELT_MATMUL_BETA_VECTOR_SCALING = 6,
    HIPSPARSELT_MATMUL_BIAS_STRIDE = 7,
    HIPSPARSELT_MATMUL_BIAS_POINTER = 8,
    HIPSPARSELT_MATMUL_ACTIVATION_ABS = 9,
    HIPSPARSELT_MATMUL_ACTIVATION_LEAKYRELU = 10,
    HIPSPARSELT_MATMUL_ACTIVATION_LEAKYRELU_ALPHA = 11,
    HIPSPARSELT_MATMUL_ACTIVATION_SIGMOID = 12,
    HIPSPARSELT_MATMUL_ACTIVATION_TANH = 13,
    HIPSPARSELT_MATMUL_ACTIVATION_TANH_ALPHA = 14,
    HIPSPARSELT_MATMUL_ACTIVATION_TANH_BETA = 15,
    HIPSPARSELT_MATMUL_BIAS_TYPE = 16,
}
#[cfg(any(feature = "rocm-07000", feature = "rocm-07020", feature = "rocm-07140"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtMatmulDescAttribute_t {
    HIPSPARSELT_MATMUL_ACTIVATION_RELU = 0,
    HIPSPARSELT_MATMUL_ACTIVATION_RELU_UPPERBOUND = 1,
    HIPSPARSELT_MATMUL_ACTIVATION_RELU_THRESHOLD = 2,
    HIPSPARSELT_MATMUL_ACTIVATION_GELU = 3,
    HIPSPARSELT_MATMUL_ACTIVATION_GELU_SCALING = 4,
    HIPSPARSELT_MATMUL_ALPHA_VECTOR_SCALING = 5,
    HIPSPARSELT_MATMUL_BETA_VECTOR_SCALING = 6,
    HIPSPARSELT_MATMUL_BIAS_STRIDE = 7,
    HIPSPARSELT_MATMUL_BIAS_POINTER = 8,
    HIPSPARSELT_MATMUL_ACTIVATION_ABS = 9,
    HIPSPARSELT_MATMUL_ACTIVATION_LEAKYRELU = 10,
    HIPSPARSELT_MATMUL_ACTIVATION_LEAKYRELU_ALPHA = 11,
    HIPSPARSELT_MATMUL_ACTIVATION_SIGMOID = 12,
    HIPSPARSELT_MATMUL_ACTIVATION_TANH = 13,
    HIPSPARSELT_MATMUL_ACTIVATION_TANH_ALPHA = 14,
    HIPSPARSELT_MATMUL_ACTIVATION_TANH_BETA = 15,
    HIPSPARSELT_MATMUL_BIAS_TYPE = 16,
    HIPSPARSELT_MATMUL_SPARSE_MAT_POINTER = 17,
}
#[cfg(any(feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtMatmulDescAttribute_t {
    HIPSPARSELT_MATMUL_ACTIVATION_RELU = 0,
    HIPSPARSELT_MATMUL_ACTIVATION_RELU_UPPERBOUND = 1,
    HIPSPARSELT_MATMUL_ACTIVATION_RELU_THRESHOLD = 2,
    HIPSPARSELT_MATMUL_ACTIVATION_GELU = 3,
    HIPSPARSELT_MATMUL_ACTIVATION_GELU_SCALING = 4,
    HIPSPARSELT_MATMUL_ALPHA_VECTOR_SCALING = 5,
    HIPSPARSELT_MATMUL_BETA_VECTOR_SCALING = 6,
    HIPSPARSELT_MATMUL_BIAS_STRIDE = 7,
    HIPSPARSELT_MATMUL_BIAS_POINTER = 8,
    HIPSPARSELT_MATMUL_ACTIVATION_ABS = 9,
    HIPSPARSELT_MATMUL_ACTIVATION_LEAKYRELU = 10,
    HIPSPARSELT_MATMUL_ACTIVATION_LEAKYRELU_ALPHA = 11,
    HIPSPARSELT_MATMUL_ACTIVATION_SIGMOID = 12,
    HIPSPARSELT_MATMUL_ACTIVATION_TANH = 13,
    HIPSPARSELT_MATMUL_ACTIVATION_TANH_ALPHA = 14,
    HIPSPARSELT_MATMUL_ACTIVATION_TANH_BETA = 15,
    HIPSPARSELT_MATMUL_BIAS_TYPE = 16,
    HIPSPARSELT_MATMUL_SPARSE_MAT_POINTER = 17,
    HIPSPARSELT_MATMUL_GATE_RESIDUAL_MAT_POINTER = 18,
    HIPSPARSELT_MATMUL_GATE_RESIDUAL_DESC = 19,
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtMatmulDescriptor_t {
    pub data: [u8; 11024usize],
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[repr(align(16))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtMatmulDescriptor_t {
    pub data: [u8; 512usize],
}
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtMatmulPlan_t {
    pub data: [u8; 11024usize],
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[repr(align(16))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipsparseLtMatmulPlan_t {
    pub data: [u8; 512usize],
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtPruneAlg_t {
    HIPSPARSELT_PRUNE_SPMMA_TILE = 0,
    HIPSPARSELT_PRUNE_SPMMA_STRIP = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtSparsity_t {
    HIPSPARSELT_SPARSITY_50_PERCENT = 0,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseLtSplitKMode_t {
    HIPSPARSELT_SPLIT_K_MODE_ONE_KERNEL = 0,
    HIPSPARSELT_SPLIT_K_MODE_TWO_KERNELS = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseOperation_t {
    HIPSPARSE_OPERATION_NON_TRANSPOSE = 0,
    HIPSPARSE_OPERATION_TRANSPOSE = 1,
    HIPSPARSE_OPERATION_CONJUGATE_TRANSPOSE = 2,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseOrder_t {
    HIPSPARSE_ORDER_COLUMN = 1,
    HIPSPARSE_ORDER_ROW = 2,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipsparseStatus_t {
    HIPSPARSE_STATUS_SUCCESS = 0,
    HIPSPARSE_STATUS_NOT_INITIALIZED = 1,
    HIPSPARSE_STATUS_ALLOC_FAILED = 2,
    HIPSPARSE_STATUS_INVALID_VALUE = 3,
    HIPSPARSE_STATUS_ARCH_MISMATCH = 4,
    HIPSPARSE_STATUS_MAPPING_ERROR = 5,
    HIPSPARSE_STATUS_EXECUTION_FAILED = 6,
    HIPSPARSE_STATUS_INTERNAL_ERROR = 7,
    HIPSPARSE_STATUS_MATRIX_TYPE_NOT_SUPPORTED = 8,
    HIPSPARSE_STATUS_ZERO_PIVOT = 9,
    HIPSPARSE_STATUS_NOT_SUPPORTED = 10,
    HIPSPARSE_STATUS_INSUFFICIENT_RESOURCES = 11,
}
impl hipsparseOrder_t {
    pub const HIPSPARSE_ORDER_COL: hipsparseOrder_t = hipsparseOrder_t::HIPSPARSE_ORDER_COLUMN;
}
pub unsafe fn hipsparseLtDenseDescriptorInit(
    handle: *const hipsparseLtHandle_t,
    matDescr: *mut hipsparseLtMatDescriptor_t,
    rows: i64,
    cols: i64,
    ld: i64,
    alignment: u32,
    valueType: hipDataType,
    order: hipsparseOrder_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut hipsparseLtMatDescriptor_t,
            i64,
            i64,
            i64,
            u32,
            hipDataType,
            hipsparseOrder_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtDenseDescriptorInit") });
        unsafe {
            _f(
                handle, matDescr, rows, cols, ld, alignment, valueType, order,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtDenseDescriptorInit(
                handle: *const hipsparseLtHandle_t,
                matDescr: *mut hipsparseLtMatDescriptor_t,
                rows: i64,
                cols: i64,
                ld: i64,
                alignment: u32,
                valueType: hipDataType,
                order: hipsparseOrder_t,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtDenseDescriptorInit(
                handle, matDescr, rows, cols, ld, alignment, valueType, order,
            )
        }
    }
}
pub unsafe fn hipsparseLtDestroy(handle: *const hipsparseLtHandle_t) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*const hipsparseLtHandle_t) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtDestroy") });
        unsafe { _f(handle) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtDestroy(handle: *const hipsparseLtHandle_t) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtDestroy(handle) }
    }
}
pub unsafe fn hipsparseLtGetArchName(
    archName: *mut *mut ::std::os::raw::c_char,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut *mut ::std::os::raw::c_char) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtGetArchName") });
        unsafe { _f(archName) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtGetArchName(
                archName: *mut *mut ::std::os::raw::c_char,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtGetArchName(archName) }
    }
}
pub unsafe fn hipsparseLtGetGitRevision(
    handle: hipsparseLtHandle_t,
    rev: *mut ::std::os::raw::c_char,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipsparseLtHandle_t,
            *mut ::std::os::raw::c_char,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtGetGitRevision") });
        unsafe { _f(handle, rev) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtGetGitRevision(
                handle: hipsparseLtHandle_t,
                rev: *mut ::std::os::raw::c_char,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtGetGitRevision(handle, rev) }
    }
}
pub unsafe fn hipsparseLtGetProperty(
    propertyType: hipLibraryPropertyType,
    value: *mut ::std::os::raw::c_int,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipLibraryPropertyType,
            *mut ::std::os::raw::c_int,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtGetProperty") });
        unsafe { _f(propertyType, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtGetProperty(
                propertyType: hipLibraryPropertyType,
                value: *mut ::std::os::raw::c_int,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtGetProperty(propertyType, value) }
    }
}
pub unsafe fn hipsparseLtGetVersion(
    handle: *const hipsparseLtHandle_t,
    version: *mut ::std::os::raw::c_int,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut ::std::os::raw::c_int,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtGetVersion") });
        unsafe { _f(handle, version) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtGetVersion(
                handle: *const hipsparseLtHandle_t,
                version: *mut ::std::os::raw::c_int,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtGetVersion(handle, version) }
    }
}
pub unsafe fn hipsparseLtInit(handle: *mut hipsparseLtHandle_t) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut hipsparseLtHandle_t) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtInit") });
        unsafe { _f(handle) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtInit(handle: *mut hipsparseLtHandle_t) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtInit(handle) }
    }
}
pub unsafe fn hipsparseLtInitialize() {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn();
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtInitialize") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtInitialize();
        }
        unsafe { hipsparseLtInitialize() }
    }
}
pub unsafe fn hipsparseLtMatDescGetAttribute(
    handle: *const hipsparseLtHandle_t,
    matDescr: *const hipsparseLtMatDescriptor_t,
    matAttribute: hipsparseLtMatDescAttribute_t,
    data: *mut ::std::os::raw::c_void,
    dataSize: usize,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatDescriptor_t,
            hipsparseLtMatDescAttribute_t,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatDescGetAttribute") });
        unsafe { _f(handle, matDescr, matAttribute, data, dataSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatDescGetAttribute(
                handle: *const hipsparseLtHandle_t,
                matDescr: *const hipsparseLtMatDescriptor_t,
                matAttribute: hipsparseLtMatDescAttribute_t,
                data: *mut ::std::os::raw::c_void,
                dataSize: usize,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatDescGetAttribute(handle, matDescr, matAttribute, data, dataSize) }
    }
}
pub unsafe fn hipsparseLtMatDescSetAttribute(
    handle: *const hipsparseLtHandle_t,
    matDescr: *mut hipsparseLtMatDescriptor_t,
    matAttribute: hipsparseLtMatDescAttribute_t,
    data: *const ::std::os::raw::c_void,
    dataSize: usize,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut hipsparseLtMatDescriptor_t,
            hipsparseLtMatDescAttribute_t,
            *const ::std::os::raw::c_void,
            usize,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatDescSetAttribute") });
        unsafe { _f(handle, matDescr, matAttribute, data, dataSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatDescSetAttribute(
                handle: *const hipsparseLtHandle_t,
                matDescr: *mut hipsparseLtMatDescriptor_t,
                matAttribute: hipsparseLtMatDescAttribute_t,
                data: *const ::std::os::raw::c_void,
                dataSize: usize,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatDescSetAttribute(handle, matDescr, matAttribute, data, dataSize) }
    }
}
pub unsafe fn hipsparseLtMatDescriptorDestroy(
    matDescr: *const hipsparseLtMatDescriptor_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*const hipsparseLtMatDescriptor_t) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatDescriptorDestroy") });
        unsafe { _f(matDescr) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatDescriptorDestroy(
                matDescr: *const hipsparseLtMatDescriptor_t,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatDescriptorDestroy(matDescr) }
    }
}
pub unsafe fn hipsparseLtMatmul(
    handle: *const hipsparseLtHandle_t,
    plan: *const hipsparseLtMatmulPlan_t,
    alpha: *const ::std::os::raw::c_void,
    d_A: *const ::std::os::raw::c_void,
    d_B: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    d_C: *const ::std::os::raw::c_void,
    d_D: *mut ::std::os::raw::c_void,
    workspace: *mut ::std::os::raw::c_void,
    streams: *mut hipStream_t,
    numStreams: i32,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatmulPlan_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut hipStream_t,
            i32,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmul") });
        unsafe {
            _f(
                handle, plan, alpha, d_A, d_B, beta, d_C, d_D, workspace, streams, numStreams,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmul(
                handle: *const hipsparseLtHandle_t,
                plan: *const hipsparseLtMatmulPlan_t,
                alpha: *const ::std::os::raw::c_void,
                d_A: *const ::std::os::raw::c_void,
                d_B: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                d_C: *const ::std::os::raw::c_void,
                d_D: *mut ::std::os::raw::c_void,
                workspace: *mut ::std::os::raw::c_void,
                streams: *mut hipStream_t,
                numStreams: i32,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtMatmul(
                handle, plan, alpha, d_A, d_B, beta, d_C, d_D, workspace, streams, numStreams,
            )
        }
    }
}
pub unsafe fn hipsparseLtMatmulAlgGetAttribute(
    handle: *const hipsparseLtHandle_t,
    algSelection: *const hipsparseLtMatmulAlgSelection_t,
    attribute: hipsparseLtMatmulAlgAttribute_t,
    data: *mut ::std::os::raw::c_void,
    dataSize: usize,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatmulAlgSelection_t,
            hipsparseLtMatmulAlgAttribute_t,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulAlgGetAttribute") });
        unsafe { _f(handle, algSelection, attribute, data, dataSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulAlgGetAttribute(
                handle: *const hipsparseLtHandle_t,
                algSelection: *const hipsparseLtMatmulAlgSelection_t,
                attribute: hipsparseLtMatmulAlgAttribute_t,
                data: *mut ::std::os::raw::c_void,
                dataSize: usize,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatmulAlgGetAttribute(handle, algSelection, attribute, data, dataSize) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipsparseLtMatmulAlgSelectionDestroy(
    algSelection: *const hipsparseLtMatmulAlgSelection_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*const hipsparseLtMatmulAlgSelection_t) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulAlgSelectionDestroy") });
        unsafe { _f(algSelection) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulAlgSelectionDestroy(
                algSelection: *const hipsparseLtMatmulAlgSelection_t,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatmulAlgSelectionDestroy(algSelection) }
    }
}
pub unsafe fn hipsparseLtMatmulAlgSelectionInit(
    handle: *const hipsparseLtHandle_t,
    algSelection: *mut hipsparseLtMatmulAlgSelection_t,
    matmulDescr: *const hipsparseLtMatmulDescriptor_t,
    alg: hipsparseLtMatmulAlg_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut hipsparseLtMatmulAlgSelection_t,
            *const hipsparseLtMatmulDescriptor_t,
            hipsparseLtMatmulAlg_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulAlgSelectionInit") });
        unsafe { _f(handle, algSelection, matmulDescr, alg) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulAlgSelectionInit(
                handle: *const hipsparseLtHandle_t,
                algSelection: *mut hipsparseLtMatmulAlgSelection_t,
                matmulDescr: *const hipsparseLtMatmulDescriptor_t,
                alg: hipsparseLtMatmulAlg_t,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatmulAlgSelectionInit(handle, algSelection, matmulDescr, alg) }
    }
}
pub unsafe fn hipsparseLtMatmulAlgSetAttribute(
    handle: *const hipsparseLtHandle_t,
    algSelection: *mut hipsparseLtMatmulAlgSelection_t,
    attribute: hipsparseLtMatmulAlgAttribute_t,
    data: *const ::std::os::raw::c_void,
    dataSize: usize,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut hipsparseLtMatmulAlgSelection_t,
            hipsparseLtMatmulAlgAttribute_t,
            *const ::std::os::raw::c_void,
            usize,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulAlgSetAttribute") });
        unsafe { _f(handle, algSelection, attribute, data, dataSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulAlgSetAttribute(
                handle: *const hipsparseLtHandle_t,
                algSelection: *mut hipsparseLtMatmulAlgSelection_t,
                attribute: hipsparseLtMatmulAlgAttribute_t,
                data: *const ::std::os::raw::c_void,
                dataSize: usize,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatmulAlgSetAttribute(handle, algSelection, attribute, data, dataSize) }
    }
}
pub unsafe fn hipsparseLtMatmulDescGetAttribute(
    handle: *const hipsparseLtHandle_t,
    matmulDescr: *const hipsparseLtMatmulDescriptor_t,
    matmulAttribute: hipsparseLtMatmulDescAttribute_t,
    data: *mut ::std::os::raw::c_void,
    dataSize: usize,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatmulDescriptor_t,
            hipsparseLtMatmulDescAttribute_t,
            *mut ::std::os::raw::c_void,
            usize,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulDescGetAttribute") });
        unsafe { _f(handle, matmulDescr, matmulAttribute, data, dataSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulDescGetAttribute(
                handle: *const hipsparseLtHandle_t,
                matmulDescr: *const hipsparseLtMatmulDescriptor_t,
                matmulAttribute: hipsparseLtMatmulDescAttribute_t,
                data: *mut ::std::os::raw::c_void,
                dataSize: usize,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtMatmulDescGetAttribute(handle, matmulDescr, matmulAttribute, data, dataSize)
        }
    }
}
pub unsafe fn hipsparseLtMatmulDescSetAttribute(
    handle: *const hipsparseLtHandle_t,
    matmulDescr: *mut hipsparseLtMatmulDescriptor_t,
    matmulAttribute: hipsparseLtMatmulDescAttribute_t,
    data: *const ::std::os::raw::c_void,
    dataSize: usize,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut hipsparseLtMatmulDescriptor_t,
            hipsparseLtMatmulDescAttribute_t,
            *const ::std::os::raw::c_void,
            usize,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulDescSetAttribute") });
        unsafe { _f(handle, matmulDescr, matmulAttribute, data, dataSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulDescSetAttribute(
                handle: *const hipsparseLtHandle_t,
                matmulDescr: *mut hipsparseLtMatmulDescriptor_t,
                matmulAttribute: hipsparseLtMatmulDescAttribute_t,
                data: *const ::std::os::raw::c_void,
                dataSize: usize,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtMatmulDescSetAttribute(handle, matmulDescr, matmulAttribute, data, dataSize)
        }
    }
}
pub unsafe fn hipsparseLtMatmulDescriptorInit(
    handle: *const hipsparseLtHandle_t,
    matmulDescr: *mut hipsparseLtMatmulDescriptor_t,
    opA: hipsparseOperation_t,
    opB: hipsparseOperation_t,
    matA: *const hipsparseLtMatDescriptor_t,
    matB: *const hipsparseLtMatDescriptor_t,
    matC: *const hipsparseLtMatDescriptor_t,
    matD: *const hipsparseLtMatDescriptor_t,
    computeType: hipsparseLtComputetype_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut hipsparseLtMatmulDescriptor_t,
            hipsparseOperation_t,
            hipsparseOperation_t,
            *const hipsparseLtMatDescriptor_t,
            *const hipsparseLtMatDescriptor_t,
            *const hipsparseLtMatDescriptor_t,
            *const hipsparseLtMatDescriptor_t,
            hipsparseLtComputetype_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulDescriptorInit") });
        unsafe {
            _f(
                handle,
                matmulDescr,
                opA,
                opB,
                matA,
                matB,
                matC,
                matD,
                computeType,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulDescriptorInit(
                handle: *const hipsparseLtHandle_t,
                matmulDescr: *mut hipsparseLtMatmulDescriptor_t,
                opA: hipsparseOperation_t,
                opB: hipsparseOperation_t,
                matA: *const hipsparseLtMatDescriptor_t,
                matB: *const hipsparseLtMatDescriptor_t,
                matC: *const hipsparseLtMatDescriptor_t,
                matD: *const hipsparseLtMatDescriptor_t,
                computeType: hipsparseLtComputetype_t,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtMatmulDescriptorInit(
                handle,
                matmulDescr,
                opA,
                opB,
                matA,
                matB,
                matC,
                matD,
                computeType,
            )
        }
    }
}
pub unsafe fn hipsparseLtMatmulGetWorkspace(
    handle: *const hipsparseLtHandle_t,
    plan: *const hipsparseLtMatmulPlan_t,
    workspaceSize: *mut usize,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatmulPlan_t,
            *mut usize,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulGetWorkspace") });
        unsafe { _f(handle, plan, workspaceSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulGetWorkspace(
                handle: *const hipsparseLtHandle_t,
                plan: *const hipsparseLtMatmulPlan_t,
                workspaceSize: *mut usize,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatmulGetWorkspace(handle, plan, workspaceSize) }
    }
}
pub unsafe fn hipsparseLtMatmulPlanDestroy(
    plan: *const hipsparseLtMatmulPlan_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*const hipsparseLtMatmulPlan_t) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulPlanDestroy") });
        unsafe { _f(plan) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulPlanDestroy(
                plan: *const hipsparseLtMatmulPlan_t,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatmulPlanDestroy(plan) }
    }
}
pub unsafe fn hipsparseLtMatmulPlanInit(
    handle: *const hipsparseLtHandle_t,
    plan: *mut hipsparseLtMatmulPlan_t,
    matmulDescr: *const hipsparseLtMatmulDescriptor_t,
    algSelection: *const hipsparseLtMatmulAlgSelection_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut hipsparseLtMatmulPlan_t,
            *const hipsparseLtMatmulDescriptor_t,
            *const hipsparseLtMatmulAlgSelection_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulPlanInit") });
        unsafe { _f(handle, plan, matmulDescr, algSelection) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulPlanInit(
                handle: *const hipsparseLtHandle_t,
                plan: *mut hipsparseLtMatmulPlan_t,
                matmulDescr: *const hipsparseLtMatmulDescriptor_t,
                algSelection: *const hipsparseLtMatmulAlgSelection_t,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtMatmulPlanInit(handle, plan, matmulDescr, algSelection) }
    }
}
pub unsafe fn hipsparseLtMatmulSearch(
    handle: *const hipsparseLtHandle_t,
    plan: *mut hipsparseLtMatmulPlan_t,
    alpha: *const ::std::os::raw::c_void,
    d_A: *const ::std::os::raw::c_void,
    d_B: *const ::std::os::raw::c_void,
    beta: *const ::std::os::raw::c_void,
    d_C: *const ::std::os::raw::c_void,
    d_D: *mut ::std::os::raw::c_void,
    workspace: *mut ::std::os::raw::c_void,
    streams: *mut hipStream_t,
    numStreams: i32,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut hipsparseLtMatmulPlan_t,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut hipStream_t,
            i32,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtMatmulSearch") });
        unsafe {
            _f(
                handle, plan, alpha, d_A, d_B, beta, d_C, d_D, workspace, streams, numStreams,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtMatmulSearch(
                handle: *const hipsparseLtHandle_t,
                plan: *mut hipsparseLtMatmulPlan_t,
                alpha: *const ::std::os::raw::c_void,
                d_A: *const ::std::os::raw::c_void,
                d_B: *const ::std::os::raw::c_void,
                beta: *const ::std::os::raw::c_void,
                d_C: *const ::std::os::raw::c_void,
                d_D: *mut ::std::os::raw::c_void,
                workspace: *mut ::std::os::raw::c_void,
                streams: *mut hipStream_t,
                numStreams: i32,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtMatmulSearch(
                handle, plan, alpha, d_A, d_B, beta, d_C, d_D, workspace, streams, numStreams,
            )
        }
    }
}
pub unsafe fn hipsparseLtSpMMACompress(
    handle: *const hipsparseLtHandle_t,
    plan: *const hipsparseLtMatmulPlan_t,
    d_dense: *const ::std::os::raw::c_void,
    d_compressed: *mut ::std::os::raw::c_void,
    d_compressBuffer: *mut ::std::os::raw::c_void,
    stream: hipStream_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatmulPlan_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            hipStream_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtSpMMACompress") });
        unsafe {
            _f(
                handle,
                plan,
                d_dense,
                d_compressed,
                d_compressBuffer,
                stream,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtSpMMACompress(
                handle: *const hipsparseLtHandle_t,
                plan: *const hipsparseLtMatmulPlan_t,
                d_dense: *const ::std::os::raw::c_void,
                d_compressed: *mut ::std::os::raw::c_void,
                d_compressBuffer: *mut ::std::os::raw::c_void,
                stream: hipStream_t,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtSpMMACompress(
                handle,
                plan,
                d_dense,
                d_compressed,
                d_compressBuffer,
                stream,
            )
        }
    }
}
pub unsafe fn hipsparseLtSpMMACompress2(
    handle: *const hipsparseLtHandle_t,
    sparseMatDescr: *const hipsparseLtMatDescriptor_t,
    isSparseA: ::std::os::raw::c_int,
    op: hipsparseOperation_t,
    d_dense: *const ::std::os::raw::c_void,
    d_compressed: *mut ::std::os::raw::c_void,
    d_compressBuffer: *mut ::std::os::raw::c_void,
    stream: hipStream_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatDescriptor_t,
            ::std::os::raw::c_int,
            hipsparseOperation_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            hipStream_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtSpMMACompress2") });
        unsafe {
            _f(
                handle,
                sparseMatDescr,
                isSparseA,
                op,
                d_dense,
                d_compressed,
                d_compressBuffer,
                stream,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtSpMMACompress2(
                handle: *const hipsparseLtHandle_t,
                sparseMatDescr: *const hipsparseLtMatDescriptor_t,
                isSparseA: ::std::os::raw::c_int,
                op: hipsparseOperation_t,
                d_dense: *const ::std::os::raw::c_void,
                d_compressed: *mut ::std::os::raw::c_void,
                d_compressBuffer: *mut ::std::os::raw::c_void,
                stream: hipStream_t,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtSpMMACompress2(
                handle,
                sparseMatDescr,
                isSparseA,
                op,
                d_dense,
                d_compressed,
                d_compressBuffer,
                stream,
            )
        }
    }
}
pub unsafe fn hipsparseLtSpMMACompressedSize(
    handle: *const hipsparseLtHandle_t,
    plan: *const hipsparseLtMatmulPlan_t,
    compressedSize: *mut usize,
    compressBufferSize: *mut usize,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatmulPlan_t,
            *mut usize,
            *mut usize,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtSpMMACompressedSize") });
        unsafe { _f(handle, plan, compressedSize, compressBufferSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtSpMMACompressedSize(
                handle: *const hipsparseLtHandle_t,
                plan: *const hipsparseLtMatmulPlan_t,
                compressedSize: *mut usize,
                compressBufferSize: *mut usize,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtSpMMACompressedSize(handle, plan, compressedSize, compressBufferSize) }
    }
}
pub unsafe fn hipsparseLtSpMMACompressedSize2(
    handle: *const hipsparseLtHandle_t,
    sparseMatDescr: *const hipsparseLtMatDescriptor_t,
    compressedSize: *mut usize,
    compressBufferSize: *mut usize,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatDescriptor_t,
            *mut usize,
            *mut usize,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtSpMMACompressedSize2") });
        unsafe { _f(handle, sparseMatDescr, compressedSize, compressBufferSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtSpMMACompressedSize2(
                handle: *const hipsparseLtHandle_t,
                sparseMatDescr: *const hipsparseLtMatDescriptor_t,
                compressedSize: *mut usize,
                compressBufferSize: *mut usize,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtSpMMACompressedSize2(
                handle,
                sparseMatDescr,
                compressedSize,
                compressBufferSize,
            )
        }
    }
}
pub unsafe fn hipsparseLtSpMMAPrune(
    handle: *const hipsparseLtHandle_t,
    matmulDescr: *const hipsparseLtMatmulDescriptor_t,
    d_in: *const ::std::os::raw::c_void,
    d_out: *mut ::std::os::raw::c_void,
    pruneAlg: hipsparseLtPruneAlg_t,
    stream: hipStream_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatmulDescriptor_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            hipsparseLtPruneAlg_t,
            hipStream_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtSpMMAPrune") });
        unsafe { _f(handle, matmulDescr, d_in, d_out, pruneAlg, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtSpMMAPrune(
                handle: *const hipsparseLtHandle_t,
                matmulDescr: *const hipsparseLtMatmulDescriptor_t,
                d_in: *const ::std::os::raw::c_void,
                d_out: *mut ::std::os::raw::c_void,
                pruneAlg: hipsparseLtPruneAlg_t,
                stream: hipStream_t,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtSpMMAPrune(handle, matmulDescr, d_in, d_out, pruneAlg, stream) }
    }
}
pub unsafe fn hipsparseLtSpMMAPrune2(
    handle: *const hipsparseLtHandle_t,
    sparseMatDescr: *const hipsparseLtMatDescriptor_t,
    isSparseA: ::std::os::raw::c_int,
    op: hipsparseOperation_t,
    d_in: *const ::std::os::raw::c_void,
    d_out: *mut ::std::os::raw::c_void,
    pruneAlg: hipsparseLtPruneAlg_t,
    stream: hipStream_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatDescriptor_t,
            ::std::os::raw::c_int,
            hipsparseOperation_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            hipsparseLtPruneAlg_t,
            hipStream_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtSpMMAPrune2") });
        unsafe {
            _f(
                handle,
                sparseMatDescr,
                isSparseA,
                op,
                d_in,
                d_out,
                pruneAlg,
                stream,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtSpMMAPrune2(
                handle: *const hipsparseLtHandle_t,
                sparseMatDescr: *const hipsparseLtMatDescriptor_t,
                isSparseA: ::std::os::raw::c_int,
                op: hipsparseOperation_t,
                d_in: *const ::std::os::raw::c_void,
                d_out: *mut ::std::os::raw::c_void,
                pruneAlg: hipsparseLtPruneAlg_t,
                stream: hipStream_t,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtSpMMAPrune2(
                handle,
                sparseMatDescr,
                isSparseA,
                op,
                d_in,
                d_out,
                pruneAlg,
                stream,
            )
        }
    }
}
pub unsafe fn hipsparseLtSpMMAPruneCheck(
    handle: *const hipsparseLtHandle_t,
    matmulDescr: *const hipsparseLtMatmulDescriptor_t,
    d_in: *const ::std::os::raw::c_void,
    d_valid: *mut ::std::os::raw::c_int,
    stream: hipStream_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatmulDescriptor_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_int,
            hipStream_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtSpMMAPruneCheck") });
        unsafe { _f(handle, matmulDescr, d_in, d_valid, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtSpMMAPruneCheck(
                handle: *const hipsparseLtHandle_t,
                matmulDescr: *const hipsparseLtMatmulDescriptor_t,
                d_in: *const ::std::os::raw::c_void,
                d_valid: *mut ::std::os::raw::c_int,
                stream: hipStream_t,
            ) -> hipsparseStatus_t;
        }
        unsafe { hipsparseLtSpMMAPruneCheck(handle, matmulDescr, d_in, d_valid, stream) }
    }
}
pub unsafe fn hipsparseLtSpMMAPruneCheck2(
    handle: *const hipsparseLtHandle_t,
    sparseMatDescr: *const hipsparseLtMatDescriptor_t,
    isSparseA: ::std::os::raw::c_int,
    op: hipsparseOperation_t,
    d_in: *const ::std::os::raw::c_void,
    d_valid: *mut ::std::os::raw::c_int,
    stream: hipStream_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *const hipsparseLtMatDescriptor_t,
            ::std::os::raw::c_int,
            hipsparseOperation_t,
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_int,
            hipStream_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtSpMMAPruneCheck2") });
        unsafe { _f(handle, sparseMatDescr, isSparseA, op, d_in, d_valid, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtSpMMAPruneCheck2(
                handle: *const hipsparseLtHandle_t,
                sparseMatDescr: *const hipsparseLtMatDescriptor_t,
                isSparseA: ::std::os::raw::c_int,
                op: hipsparseOperation_t,
                d_in: *const ::std::os::raw::c_void,
                d_valid: *mut ::std::os::raw::c_int,
                stream: hipStream_t,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtSpMMAPruneCheck2(
                handle,
                sparseMatDescr,
                isSparseA,
                op,
                d_in,
                d_valid,
                stream,
            )
        }
    }
}
pub unsafe fn hipsparseLtStructuredDescriptorInit(
    handle: *const hipsparseLtHandle_t,
    matDescr: *mut hipsparseLtMatDescriptor_t,
    rows: i64,
    cols: i64,
    ld: i64,
    alignment: u32,
    valueType: hipDataType,
    order: hipsparseOrder_t,
    sparsity: hipsparseLtSparsity_t,
) -> hipsparseStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const hipsparseLtHandle_t,
            *mut hipsparseLtMatDescriptor_t,
            i64,
            i64,
            i64,
            u32,
            hipDataType,
            hipsparseOrder_t,
            hipsparseLtSparsity_t,
        ) -> hipsparseStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipsparseLtStructuredDescriptorInit") });
        unsafe {
            _f(
                handle, matDescr, rows, cols, ld, alignment, valueType, order, sparsity,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipsparseLtStructuredDescriptorInit(
                handle: *const hipsparseLtHandle_t,
                matDescr: *mut hipsparseLtMatDescriptor_t,
                rows: i64,
                cols: i64,
                ld: i64,
                alignment: u32,
                valueType: hipDataType,
                order: hipsparseOrder_t,
                sparsity: hipsparseLtSparsity_t,
            ) -> hipsparseStatus_t;
        }
        unsafe {
            hipsparseLtStructuredDescriptorInit(
                handle, matDescr, rows, cols, ld, alignment, valueType, order, sparsity,
            )
        }
    }
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn is_lib_present() -> bool {
    let choices = crate::get_lib_name_candidates(
        "hipsparselt",
        &["libhipsparselt.so.0", "libhipsparselt.so"],
    );
    choices
        .iter()
        .any(|choice| ::libloading::Library::new(choice).is_ok())
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn lib() -> &'static ::libloading::Library {
    static LIB: OnceLock<::libloading::Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let choices = crate::get_lib_name_candidates(
            "hipsparselt",
            &["libhipsparselt.so.0", "libhipsparselt.so"],
        );
        for choice in choices.iter() {
            if let Ok(lib) = ::libloading::Library::new(choice) {
                return lib;
            }
        }
        crate::panic_no_lib_found("hipsparselt", &choices);
    })
}
