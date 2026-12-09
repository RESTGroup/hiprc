#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#[doc = r" Newest ROCm version these bindings were generated from."]
pub const BINDINGS_ROCM_VERSION: &str = "10.2.0";
#[doc = r" ROCm header snapshots these bindings were generated from."]
pub const BINDINGS_ROCM_VERSIONS: &str = "6.4.4, 7.0.2, 7.2.4, 7.14.0, 10.0.0, 10.1.0, 10.2.0";
#[doc = r" Header these bindings were generated from."]
pub const BINDINGS_HEADER: &str = "hipfft/hipfft.h";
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
pub const HIPFFT_BACKWARD: u32 = 1;
pub const HIPFFT_FORWARD: i32 = -1;
pub const MAX_HIP_DESCRIPTOR_GPUS: u32 = 64;
#[derive(PartialEq, Eq, Copy, Clone, Debug, Hash)]
#[repr(C, align(16))]
pub struct __BindgenOpaqueArray16<T>(pub T);
#[derive(PartialEq, Eq, Copy, Clone, Debug, Hash)]
#[repr(C, align(8))]
pub struct __BindgenOpaqueArray8<T>(pub T);
pub type double2 = __BindgenOpaqueArray16<[u8; 16usize]>;
pub type float2 = __BindgenOpaqueArray8<[u8; 8usize]>;
pub type hipComplex = hipFloatComplex;
#[cfg(any(feature = "rocm-06040"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipDataType {
    HIP_R_32F = 0,
    HIP_R_64F = 1,
    HIP_R_16F = 2,
    HIP_R_8I = 3,
    HIP_C_32F = 4,
    HIP_C_64F = 5,
    HIP_C_16F = 6,
    HIP_C_8I = 7,
    HIP_R_8U = 8,
    HIP_C_8U = 9,
    HIP_R_32I = 10,
    HIP_C_32I = 11,
    HIP_R_32U = 12,
    HIP_C_32U = 13,
    HIP_R_16BF = 14,
    HIP_C_16BF = 15,
    HIP_R_4I = 16,
    HIP_C_4I = 17,
    HIP_R_4U = 18,
    HIP_C_4U = 19,
    HIP_R_16I = 20,
    HIP_C_16I = 21,
    HIP_R_16U = 22,
    HIP_C_16U = 23,
    HIP_R_64I = 24,
    HIP_C_64I = 25,
    HIP_R_64U = 26,
    HIP_C_64U = 27,
    HIP_R_8F_E4M3 = 28,
    HIP_R_8F_E5M2 = 29,
    HIP_R_8F_E4M3_FNUZ = 1000,
    HIP_R_8F_E5M2_FNUZ = 1001,
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipDataType {
    HIP_R_32F = 0,
    HIP_R_64F = 1,
    HIP_R_16F = 2,
    HIP_R_8I = 3,
    HIP_C_32F = 4,
    HIP_C_64F = 5,
    HIP_C_16F = 6,
    HIP_C_8I = 7,
    HIP_R_8U = 8,
    HIP_C_8U = 9,
    HIP_R_32I = 10,
    HIP_C_32I = 11,
    HIP_R_32U = 12,
    HIP_C_32U = 13,
    HIP_R_16BF = 14,
    HIP_C_16BF = 15,
    HIP_R_4I = 16,
    HIP_C_4I = 17,
    HIP_R_4U = 18,
    HIP_C_4U = 19,
    HIP_R_16I = 20,
    HIP_C_16I = 21,
    HIP_R_16U = 22,
    HIP_C_16U = 23,
    HIP_R_64I = 24,
    HIP_C_64I = 25,
    HIP_R_64U = 26,
    HIP_C_64U = 27,
    HIP_R_8F_E4M3 = 28,
    HIP_R_8F_E5M2 = 29,
    HIP_R_8F_UE8M0 = 30,
    HIP_R_6F_E2M3 = 31,
    HIP_R_6F_E3M2 = 32,
    HIP_R_4F_E2M1 = 33,
    HIP_R_8F_E4M3_FNUZ = 1000,
    HIP_R_8F_E5M2_FNUZ = 1001,
}
pub type hipDoubleComplex = double2;
pub type hipFloatComplex = float2;
pub type hipLibXtDesc = hipLibXtDesc_t;
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipLibXtDesc_t {
    pub version: ::std::os::raw::c_int,
    pub descriptor: *mut hipXtDesc,
    pub library: hiplibFormat,
    pub subFormat: ::std::os::raw::c_int,
    pub libDescriptor: *mut ::std::os::raw::c_void,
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
pub enum hipLibraryOption_e {
    hipLibraryHostUniversalFunctionAndDataTable = 0,
    hipLibraryBinaryIsPreserved = 1,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipLibraryPropertyType {
    HIP_LIBRARY_MAJOR_VERSION = 0,
    HIP_LIBRARY_MINOR_VERSION = 1,
    HIP_LIBRARY_PATCH_LEVEL = 2,
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub type hipLibrary_t = *mut ihipLibrary_t;
pub type hipStream_t = *mut ihipStream_t;
pub type hipXtDesc = hipXtDesc_t;
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipXtDesc_t {
    pub version: ::std::os::raw::c_int,
    pub nGPUs: ::std::os::raw::c_int,
    pub GPUs: [::std::os::raw::c_int; 64usize],
    pub data: [*mut ::std::os::raw::c_void; 64usize],
    pub size: [usize; 64usize],
    pub hipXtState: *mut ::std::os::raw::c_void,
}
pub type hipfftCallbackLoadC = ::std::option::Option<
    unsafe extern "C" fn(
        dataIn: *mut ::std::os::raw::c_void,
        offset: usize,
        callerInfo: *mut ::std::os::raw::c_void,
        sharedPointer: *mut ::std::os::raw::c_void,
    ) -> hipfftComplex,
>;
pub type hipfftCallbackLoadD = ::std::option::Option<
    unsafe extern "C" fn(
        dataIn: *mut ::std::os::raw::c_void,
        offset: usize,
        callerInfo: *mut ::std::os::raw::c_void,
        sharedPointer: *mut ::std::os::raw::c_void,
    ) -> hipfftDoubleReal,
>;
pub type hipfftCallbackLoadR = ::std::option::Option<
    unsafe extern "C" fn(
        dataIn: *mut ::std::os::raw::c_void,
        offset: usize,
        callerInfo: *mut ::std::os::raw::c_void,
        sharedPointer: *mut ::std::os::raw::c_void,
    ) -> hipfftReal,
>;
pub type hipfftCallbackLoadZ = ::std::option::Option<
    unsafe extern "C" fn(
        dataIn: *mut ::std::os::raw::c_void,
        offset: usize,
        callerInfo: *mut ::std::os::raw::c_void,
        sharedPointer: *mut ::std::os::raw::c_void,
    ) -> hipfftDoubleComplex,
>;
pub type hipfftCallbackStoreC = ::std::option::Option<
    unsafe extern "C" fn(
        dataOut: *mut ::std::os::raw::c_void,
        offset: usize,
        element: hipfftComplex,
        callerInfo: *mut ::std::os::raw::c_void,
        sharedPointer: *mut ::std::os::raw::c_void,
    ),
>;
pub type hipfftCallbackStoreD = ::std::option::Option<
    unsafe extern "C" fn(
        dataOut: *mut ::std::os::raw::c_void,
        offset: usize,
        element: hipfftDoubleReal,
        callerInfo: *mut ::std::os::raw::c_void,
        sharedPointer: *mut ::std::os::raw::c_void,
    ),
>;
pub type hipfftCallbackStoreR = ::std::option::Option<
    unsafe extern "C" fn(
        dataOut: *mut ::std::os::raw::c_void,
        offset: usize,
        element: hipfftReal,
        callerInfo: *mut ::std::os::raw::c_void,
        sharedPointer: *mut ::std::os::raw::c_void,
    ),
>;
pub type hipfftCallbackStoreZ = ::std::option::Option<
    unsafe extern "C" fn(
        dataOut: *mut ::std::os::raw::c_void,
        offset: usize,
        element: hipfftDoubleComplex,
        callerInfo: *mut ::std::os::raw::c_void,
        sharedPointer: *mut ::std::os::raw::c_void,
    ),
>;
pub type hipfftComplex = hipComplex;
pub type hipfftDoubleComplex = hipDoubleComplex;
pub type hipfftDoubleReal = f64;
pub type hipfftHandle = *mut hipfftHandle_t;
#[repr(C)]
#[derive(Debug)]
pub struct hipfftHandle_t {
    _unused: [u8; 0],
}
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub type hipfftJITCallbackLoadC = ::std::option::Option<
    unsafe extern "C" fn(
        data: *mut ::std::os::raw::c_void,
        offset: ::std::os::raw::c_ulonglong,
        cbdata: *mut ::std::os::raw::c_void,
        sharedMem: *mut ::std::os::raw::c_void,
    ) -> hipfftComplex,
>;
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub type hipfftJITCallbackLoadD = ::std::option::Option<
    unsafe extern "C" fn(
        data: *mut ::std::os::raw::c_void,
        offset: ::std::os::raw::c_ulonglong,
        cbdata: *mut ::std::os::raw::c_void,
        sharedMem: *mut ::std::os::raw::c_void,
    ) -> hipfftDoubleReal,
>;
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub type hipfftJITCallbackLoadR = ::std::option::Option<
    unsafe extern "C" fn(
        data: *mut ::std::os::raw::c_void,
        offset: ::std::os::raw::c_ulonglong,
        cbdata: *mut ::std::os::raw::c_void,
        sharedMem: *mut ::std::os::raw::c_void,
    ) -> hipfftReal,
>;
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub type hipfftJITCallbackLoadZ = ::std::option::Option<
    unsafe extern "C" fn(
        data: *mut ::std::os::raw::c_void,
        offset: ::std::os::raw::c_ulonglong,
        cbdata: *mut ::std::os::raw::c_void,
        sharedMem: *mut ::std::os::raw::c_void,
    ) -> hipfftDoubleComplex,
>;
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub type hipfftJITCallbackStoreC = ::std::option::Option<
    unsafe extern "C" fn(
        data: *mut ::std::os::raw::c_void,
        offset: ::std::os::raw::c_ulonglong,
        element: hipfftComplex,
        cbdata: *mut ::std::os::raw::c_void,
        sharedMem: *mut ::std::os::raw::c_void,
    ),
>;
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub type hipfftJITCallbackStoreD = ::std::option::Option<
    unsafe extern "C" fn(
        data: *mut ::std::os::raw::c_void,
        offset: ::std::os::raw::c_ulonglong,
        element: hipfftDoubleReal,
        cbdata: *mut ::std::os::raw::c_void,
        sharedMem: *mut ::std::os::raw::c_void,
    ),
>;
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub type hipfftJITCallbackStoreR = ::std::option::Option<
    unsafe extern "C" fn(
        data: *mut ::std::os::raw::c_void,
        offset: ::std::os::raw::c_ulonglong,
        element: hipfftReal,
        cbdata: *mut ::std::os::raw::c_void,
        sharedMem: *mut ::std::os::raw::c_void,
    ),
>;
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub type hipfftJITCallbackStoreZ = ::std::option::Option<
    unsafe extern "C" fn(
        data: *mut ::std::os::raw::c_void,
        offset: ::std::os::raw::c_ulonglong,
        element: hipfftDoubleComplex,
        cbdata: *mut ::std::os::raw::c_void,
        sharedMem: *mut ::std::os::raw::c_void,
    ),
>;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipfftLibraryPropertyType_t {
    HIPFFT_MAJOR_VERSION = 0,
    HIPFFT_MINOR_VERSION = 1,
    HIPFFT_PATCH_LEVEL = 2,
}
pub type hipfftReal = f32;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipfftResult_t {
    HIPFFT_SUCCESS = 0,
    HIPFFT_INVALID_PLAN = 1,
    HIPFFT_ALLOC_FAILED = 2,
    HIPFFT_INVALID_TYPE = 3,
    HIPFFT_INVALID_VALUE = 4,
    HIPFFT_INTERNAL_ERROR = 5,
    HIPFFT_EXEC_FAILED = 6,
    HIPFFT_SETUP_FAILED = 7,
    HIPFFT_INVALID_SIZE = 8,
    HIPFFT_UNALIGNED_DATA = 9,
    HIPFFT_INCOMPLETE_PARAMETER_LIST = 10,
    HIPFFT_INVALID_DEVICE = 11,
    HIPFFT_PARSE_ERROR = 12,
    HIPFFT_NO_WORKSPACE = 13,
    HIPFFT_NOT_IMPLEMENTED = 14,
    HIPFFT_NOT_SUPPORTED = 16,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipfftType_t {
    HIPFFT_R2C = 42,
    HIPFFT_C2R = 44,
    HIPFFT_C2C = 41,
    HIPFFT_D2Z = 106,
    HIPFFT_Z2D = 108,
    HIPFFT_Z2Z = 105,
}
pub const hipfftVersionMajor: u32 = 1;
pub const hipfftVersionMinor: u32 = 0;
#[cfg(any(feature = "rocm-06040"))]
pub const hipfftVersionPatch: u32 = 18;
#[cfg(any(feature = "rocm-07000"))]
pub const hipfftVersionPatch: u32 = 20;
#[cfg(any(feature = "rocm-07200"))]
pub const hipfftVersionPatch: u32 = 22;
#[cfg(any(feature = "rocm-07140"))]
pub const hipfftVersionPatch: u32 = 24;
#[cfg(any(feature = "rocm-10000"))]
pub const hipfftVersionPatch: u32 = 25;
#[cfg(any(feature = "rocm-10100"))]
pub const hipfftVersionPatch: u32 = 26;
#[cfg(any(feature = "rocm-10200"))]
pub const hipfftVersionPatch: u32 = 27;
#[cfg(any(feature = "rocm-06040"))]
pub const hipfftVersionTweak: u32 = 3998288;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipfftXtCallbackType_t {
    HIPFFT_CB_LD_COMPLEX = 0,
    HIPFFT_CB_LD_COMPLEX_DOUBLE = 1,
    HIPFFT_CB_LD_REAL = 2,
    HIPFFT_CB_LD_REAL_DOUBLE = 3,
    HIPFFT_CB_ST_COMPLEX = 4,
    HIPFFT_CB_ST_COMPLEX_DOUBLE = 5,
    HIPFFT_CB_ST_REAL = 6,
    HIPFFT_CB_ST_REAL_DOUBLE = 7,
    HIPFFT_CB_UNDEFINED = 8,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipfftXtCopyType_t {
    HIPFFT_COPY_HOST_TO_DEVICE = 0,
    HIPFFT_COPY_DEVICE_TO_HOST = 1,
    HIPFFT_COPY_DEVICE_TO_DEVICE = 2,
    HIPFFT_COPY_UNDEFINED = 3,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipfftXtSubFormat_t {
    HIPFFT_XT_FORMAT_INPUT = 0,
    HIPFFT_XT_FORMAT_OUTPUT = 1,
    HIPFFT_XT_FORMAT_INPLACE = 2,
    HIPFFT_XT_FORMAT_INPLACE_SHUFFLED = 3,
    HIPFFT_XT_FORMAT_1D_INPUT_SHUFFLED = 4,
    HIPFFT_FORMAT_UNDEFINED = 5,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiplibFormat_t {
    HIPLIB_FORMAT_HIPFFT = 0,
    HIPLIB_FORMAT_UNDEFINED = 1,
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
pub struct ihipLibrary_t {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct ihipStream_t {
    _unused: [u8; 0],
}
impl<T: Copy + Default, const N: usize> Default for __BindgenOpaqueArray16<[T; N]> {
    fn default() -> Self {
        Self([<T as Default>::default(); N])
    }
}
impl<T: Copy + Default, const N: usize> Default for __BindgenOpaqueArray8<[T; N]> {
    fn default() -> Self {
        Self([<T as Default>::default(); N])
    }
}
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
pub use self::hipLibraryOption_e as hipLibraryOption;
pub use self::hipfftLibraryPropertyType_t as hipfftLibraryPropertyType;
pub use self::hipfftResult_t as hipfftResult;
pub use self::hipfftType_t as hipfftType;
pub use self::hipfftXtCallbackType_t as hipfftXtCallbackType;
pub use self::hipfftXtCopyType_t as hipfftXtCopyType;
pub use self::hipfftXtSubFormat_t as hipfftXtSubFormat;
pub use self::hiplibFormat_t as hiplibFormat;
pub unsafe fn hipfftCreate(plan: *mut hipfftHandle) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut hipfftHandle) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftCreate") });
        unsafe { _f(plan) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftCreate(plan: *mut hipfftHandle) -> hipfftResult;
        }
        unsafe { hipfftCreate(plan) }
    }
}
pub unsafe fn hipfftDestroy(plan: hipfftHandle) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipfftHandle) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftDestroy") });
        unsafe { _f(plan) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftDestroy(plan: hipfftHandle) -> hipfftResult;
        }
        unsafe { hipfftDestroy(plan) }
    }
}
pub unsafe fn hipfftEstimate1d(
    nx: ::std::os::raw::c_int,
    type_: hipfftType,
    batch: ::std::os::raw::c_int,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            ::std::os::raw::c_int,
            hipfftType,
            ::std::os::raw::c_int,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftEstimate1d") });
        unsafe { _f(nx, type_, batch, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftEstimate1d(
                nx: ::std::os::raw::c_int,
                type_: hipfftType,
                batch: ::std::os::raw::c_int,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftEstimate1d(nx, type_, batch, workSize) }
    }
}
pub unsafe fn hipfftEstimate2d(
    nx: ::std::os::raw::c_int,
    ny: ::std::os::raw::c_int,
    type_: hipfftType,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftEstimate2d") });
        unsafe { _f(nx, ny, type_, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftEstimate2d(
                nx: ::std::os::raw::c_int,
                ny: ::std::os::raw::c_int,
                type_: hipfftType,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftEstimate2d(nx, ny, type_, workSize) }
    }
}
pub unsafe fn hipfftEstimate3d(
    nx: ::std::os::raw::c_int,
    ny: ::std::os::raw::c_int,
    nz: ::std::os::raw::c_int,
    type_: hipfftType,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftEstimate3d") });
        unsafe { _f(nx, ny, nz, type_, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftEstimate3d(
                nx: ::std::os::raw::c_int,
                ny: ::std::os::raw::c_int,
                nz: ::std::os::raw::c_int,
                type_: hipfftType,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftEstimate3d(nx, ny, nz, type_, workSize) }
    }
}
pub unsafe fn hipfftEstimateMany(
    rank: ::std::os::raw::c_int,
    n: *mut ::std::os::raw::c_int,
    inembed: *mut ::std::os::raw::c_int,
    istride: ::std::os::raw::c_int,
    idist: ::std::os::raw::c_int,
    onembed: *mut ::std::os::raw::c_int,
    ostride: ::std::os::raw::c_int,
    odist: ::std::os::raw::c_int,
    type_: hipfftType,
    batch: ::std::os::raw::c_int,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            ::std::os::raw::c_int,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftEstimateMany") });
        unsafe {
            _f(
                rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch, workSize,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftEstimateMany(
                rank: ::std::os::raw::c_int,
                n: *mut ::std::os::raw::c_int,
                inembed: *mut ::std::os::raw::c_int,
                istride: ::std::os::raw::c_int,
                idist: ::std::os::raw::c_int,
                onembed: *mut ::std::os::raw::c_int,
                ostride: ::std::os::raw::c_int,
                odist: ::std::os::raw::c_int,
                type_: hipfftType,
                batch: ::std::os::raw::c_int,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe {
            hipfftEstimateMany(
                rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch, workSize,
            )
        }
    }
}
pub unsafe fn hipfftExecC2C(
    plan: hipfftHandle,
    idata: *mut hipfftComplex,
    odata: *mut hipfftComplex,
    direction: ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipfftComplex,
            *mut hipfftComplex,
            ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftExecC2C") });
        unsafe { _f(plan, idata, odata, direction) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftExecC2C(
                plan: hipfftHandle,
                idata: *mut hipfftComplex,
                odata: *mut hipfftComplex,
                direction: ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftExecC2C(plan, idata, odata, direction) }
    }
}
pub unsafe fn hipfftExecC2R(
    plan: hipfftHandle,
    idata: *mut hipfftComplex,
    odata: *mut hipfftReal,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(hipfftHandle, *mut hipfftComplex, *mut hipfftReal) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftExecC2R") });
        unsafe { _f(plan, idata, odata) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftExecC2R(
                plan: hipfftHandle,
                idata: *mut hipfftComplex,
                odata: *mut hipfftReal,
            ) -> hipfftResult;
        }
        unsafe { hipfftExecC2R(plan, idata, odata) }
    }
}
pub unsafe fn hipfftExecD2Z(
    plan: hipfftHandle,
    idata: *mut hipfftDoubleReal,
    odata: *mut hipfftDoubleComplex,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipfftDoubleReal,
            *mut hipfftDoubleComplex,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftExecD2Z") });
        unsafe { _f(plan, idata, odata) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftExecD2Z(
                plan: hipfftHandle,
                idata: *mut hipfftDoubleReal,
                odata: *mut hipfftDoubleComplex,
            ) -> hipfftResult;
        }
        unsafe { hipfftExecD2Z(plan, idata, odata) }
    }
}
pub unsafe fn hipfftExecR2C(
    plan: hipfftHandle,
    idata: *mut hipfftReal,
    odata: *mut hipfftComplex,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(hipfftHandle, *mut hipfftReal, *mut hipfftComplex) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftExecR2C") });
        unsafe { _f(plan, idata, odata) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftExecR2C(
                plan: hipfftHandle,
                idata: *mut hipfftReal,
                odata: *mut hipfftComplex,
            ) -> hipfftResult;
        }
        unsafe { hipfftExecR2C(plan, idata, odata) }
    }
}
pub unsafe fn hipfftExecZ2D(
    plan: hipfftHandle,
    idata: *mut hipfftDoubleComplex,
    odata: *mut hipfftDoubleReal,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipfftDoubleComplex,
            *mut hipfftDoubleReal,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftExecZ2D") });
        unsafe { _f(plan, idata, odata) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftExecZ2D(
                plan: hipfftHandle,
                idata: *mut hipfftDoubleComplex,
                odata: *mut hipfftDoubleReal,
            ) -> hipfftResult;
        }
        unsafe { hipfftExecZ2D(plan, idata, odata) }
    }
}
pub unsafe fn hipfftExecZ2Z(
    plan: hipfftHandle,
    idata: *mut hipfftDoubleComplex,
    odata: *mut hipfftDoubleComplex,
    direction: ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipfftDoubleComplex,
            *mut hipfftDoubleComplex,
            ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftExecZ2Z") });
        unsafe { _f(plan, idata, odata, direction) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftExecZ2Z(
                plan: hipfftHandle,
                idata: *mut hipfftDoubleComplex,
                odata: *mut hipfftDoubleComplex,
                direction: ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftExecZ2Z(plan, idata, odata, direction) }
    }
}
pub unsafe fn hipfftExtPlanScaleFactor(plan: hipfftHandle, scalefactor: f64) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipfftHandle, f64) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftExtPlanScaleFactor") });
        unsafe { _f(plan, scalefactor) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftExtPlanScaleFactor(plan: hipfftHandle, scalefactor: f64) -> hipfftResult;
        }
        unsafe { hipfftExtPlanScaleFactor(plan, scalefactor) }
    }
}
pub unsafe fn hipfftGetProperty(
    type_: hipfftLibraryPropertyType,
    value: *mut ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftLibraryPropertyType,
            *mut ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftGetProperty") });
        unsafe { _f(type_, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftGetProperty(
                type_: hipfftLibraryPropertyType,
                value: *mut ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftGetProperty(type_, value) }
    }
}
pub unsafe fn hipfftGetSize(plan: hipfftHandle, workSize: *mut usize) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipfftHandle, *mut usize) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftGetSize") });
        unsafe { _f(plan, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftGetSize(plan: hipfftHandle, workSize: *mut usize) -> hipfftResult;
        }
        unsafe { hipfftGetSize(plan, workSize) }
    }
}
pub unsafe fn hipfftGetSize1d(
    plan: hipfftHandle,
    nx: ::std::os::raw::c_int,
    type_: hipfftType,
    batch: ::std::os::raw::c_int,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            hipfftType,
            ::std::os::raw::c_int,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftGetSize1d") });
        unsafe { _f(plan, nx, type_, batch, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftGetSize1d(
                plan: hipfftHandle,
                nx: ::std::os::raw::c_int,
                type_: hipfftType,
                batch: ::std::os::raw::c_int,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftGetSize1d(plan, nx, type_, batch, workSize) }
    }
}
pub unsafe fn hipfftGetSize2d(
    plan: hipfftHandle,
    nx: ::std::os::raw::c_int,
    ny: ::std::os::raw::c_int,
    type_: hipfftType,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftGetSize2d") });
        unsafe { _f(plan, nx, ny, type_, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftGetSize2d(
                plan: hipfftHandle,
                nx: ::std::os::raw::c_int,
                ny: ::std::os::raw::c_int,
                type_: hipfftType,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftGetSize2d(plan, nx, ny, type_, workSize) }
    }
}
pub unsafe fn hipfftGetSize3d(
    plan: hipfftHandle,
    nx: ::std::os::raw::c_int,
    ny: ::std::os::raw::c_int,
    nz: ::std::os::raw::c_int,
    type_: hipfftType,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftGetSize3d") });
        unsafe { _f(plan, nx, ny, nz, type_, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftGetSize3d(
                plan: hipfftHandle,
                nx: ::std::os::raw::c_int,
                ny: ::std::os::raw::c_int,
                nz: ::std::os::raw::c_int,
                type_: hipfftType,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftGetSize3d(plan, nx, ny, nz, type_, workSize) }
    }
}
pub unsafe fn hipfftGetSizeMany(
    plan: hipfftHandle,
    rank: ::std::os::raw::c_int,
    n: *mut ::std::os::raw::c_int,
    inembed: *mut ::std::os::raw::c_int,
    istride: ::std::os::raw::c_int,
    idist: ::std::os::raw::c_int,
    onembed: *mut ::std::os::raw::c_int,
    ostride: ::std::os::raw::c_int,
    odist: ::std::os::raw::c_int,
    type_: hipfftType,
    batch: ::std::os::raw::c_int,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            ::std::os::raw::c_int,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftGetSizeMany") });
        unsafe {
            _f(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
                workSize,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftGetSizeMany(
                plan: hipfftHandle,
                rank: ::std::os::raw::c_int,
                n: *mut ::std::os::raw::c_int,
                inembed: *mut ::std::os::raw::c_int,
                istride: ::std::os::raw::c_int,
                idist: ::std::os::raw::c_int,
                onembed: *mut ::std::os::raw::c_int,
                ostride: ::std::os::raw::c_int,
                odist: ::std::os::raw::c_int,
                type_: hipfftType,
                batch: ::std::os::raw::c_int,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe {
            hipfftGetSizeMany(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
                workSize,
            )
        }
    }
}
pub unsafe fn hipfftGetSizeMany64(
    plan: hipfftHandle,
    rank: ::std::os::raw::c_int,
    n: *mut ::std::os::raw::c_longlong,
    inembed: *mut ::std::os::raw::c_longlong,
    istride: ::std::os::raw::c_longlong,
    idist: ::std::os::raw::c_longlong,
    onembed: *mut ::std::os::raw::c_longlong,
    ostride: ::std::os::raw::c_longlong,
    odist: ::std::os::raw::c_longlong,
    type_: hipfftType,
    batch: ::std::os::raw::c_longlong,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_longlong,
            *mut ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            *mut ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            hipfftType,
            ::std::os::raw::c_longlong,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftGetSizeMany64") });
        unsafe {
            _f(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
                workSize,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftGetSizeMany64(
                plan: hipfftHandle,
                rank: ::std::os::raw::c_int,
                n: *mut ::std::os::raw::c_longlong,
                inembed: *mut ::std::os::raw::c_longlong,
                istride: ::std::os::raw::c_longlong,
                idist: ::std::os::raw::c_longlong,
                onembed: *mut ::std::os::raw::c_longlong,
                ostride: ::std::os::raw::c_longlong,
                odist: ::std::os::raw::c_longlong,
                type_: hipfftType,
                batch: ::std::os::raw::c_longlong,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe {
            hipfftGetSizeMany64(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
                workSize,
            )
        }
    }
}
pub unsafe fn hipfftGetVersion(version: *mut ::std::os::raw::c_int) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut ::std::os::raw::c_int) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftGetVersion") });
        unsafe { _f(version) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftGetVersion(version: *mut ::std::os::raw::c_int) -> hipfftResult;
        }
        unsafe { hipfftGetVersion(version) }
    }
}
pub unsafe fn hipfftMakePlan1d(
    plan: hipfftHandle,
    nx: ::std::os::raw::c_int,
    type_: hipfftType,
    batch: ::std::os::raw::c_int,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            hipfftType,
            ::std::os::raw::c_int,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftMakePlan1d") });
        unsafe { _f(plan, nx, type_, batch, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftMakePlan1d(
                plan: hipfftHandle,
                nx: ::std::os::raw::c_int,
                type_: hipfftType,
                batch: ::std::os::raw::c_int,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftMakePlan1d(plan, nx, type_, batch, workSize) }
    }
}
pub unsafe fn hipfftMakePlan2d(
    plan: hipfftHandle,
    nx: ::std::os::raw::c_int,
    ny: ::std::os::raw::c_int,
    type_: hipfftType,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftMakePlan2d") });
        unsafe { _f(plan, nx, ny, type_, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftMakePlan2d(
                plan: hipfftHandle,
                nx: ::std::os::raw::c_int,
                ny: ::std::os::raw::c_int,
                type_: hipfftType,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftMakePlan2d(plan, nx, ny, type_, workSize) }
    }
}
pub unsafe fn hipfftMakePlan3d(
    plan: hipfftHandle,
    nx: ::std::os::raw::c_int,
    ny: ::std::os::raw::c_int,
    nz: ::std::os::raw::c_int,
    type_: hipfftType,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftMakePlan3d") });
        unsafe { _f(plan, nx, ny, nz, type_, workSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftMakePlan3d(
                plan: hipfftHandle,
                nx: ::std::os::raw::c_int,
                ny: ::std::os::raw::c_int,
                nz: ::std::os::raw::c_int,
                type_: hipfftType,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftMakePlan3d(plan, nx, ny, nz, type_, workSize) }
    }
}
pub unsafe fn hipfftMakePlanMany(
    plan: hipfftHandle,
    rank: ::std::os::raw::c_int,
    n: *mut ::std::os::raw::c_int,
    inembed: *mut ::std::os::raw::c_int,
    istride: ::std::os::raw::c_int,
    idist: ::std::os::raw::c_int,
    onembed: *mut ::std::os::raw::c_int,
    ostride: ::std::os::raw::c_int,
    odist: ::std::os::raw::c_int,
    type_: hipfftType,
    batch: ::std::os::raw::c_int,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            ::std::os::raw::c_int,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftMakePlanMany") });
        unsafe {
            _f(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
                workSize,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftMakePlanMany(
                plan: hipfftHandle,
                rank: ::std::os::raw::c_int,
                n: *mut ::std::os::raw::c_int,
                inembed: *mut ::std::os::raw::c_int,
                istride: ::std::os::raw::c_int,
                idist: ::std::os::raw::c_int,
                onembed: *mut ::std::os::raw::c_int,
                ostride: ::std::os::raw::c_int,
                odist: ::std::os::raw::c_int,
                type_: hipfftType,
                batch: ::std::os::raw::c_int,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe {
            hipfftMakePlanMany(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
                workSize,
            )
        }
    }
}
pub unsafe fn hipfftMakePlanMany64(
    plan: hipfftHandle,
    rank: ::std::os::raw::c_int,
    n: *mut ::std::os::raw::c_longlong,
    inembed: *mut ::std::os::raw::c_longlong,
    istride: ::std::os::raw::c_longlong,
    idist: ::std::os::raw::c_longlong,
    onembed: *mut ::std::os::raw::c_longlong,
    ostride: ::std::os::raw::c_longlong,
    odist: ::std::os::raw::c_longlong,
    type_: hipfftType,
    batch: ::std::os::raw::c_longlong,
    workSize: *mut usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_longlong,
            *mut ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            *mut ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            hipfftType,
            ::std::os::raw::c_longlong,
            *mut usize,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftMakePlanMany64") });
        unsafe {
            _f(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
                workSize,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftMakePlanMany64(
                plan: hipfftHandle,
                rank: ::std::os::raw::c_int,
                n: *mut ::std::os::raw::c_longlong,
                inembed: *mut ::std::os::raw::c_longlong,
                istride: ::std::os::raw::c_longlong,
                idist: ::std::os::raw::c_longlong,
                onembed: *mut ::std::os::raw::c_longlong,
                ostride: ::std::os::raw::c_longlong,
                odist: ::std::os::raw::c_longlong,
                type_: hipfftType,
                batch: ::std::os::raw::c_longlong,
                workSize: *mut usize,
            ) -> hipfftResult;
        }
        unsafe {
            hipfftMakePlanMany64(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
                workSize,
            )
        }
    }
}
pub unsafe fn hipfftPlan1d(
    plan: *mut hipfftHandle,
    nx: ::std::os::raw::c_int,
    type_: hipfftType,
    batch: ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut hipfftHandle,
            ::std::os::raw::c_int,
            hipfftType,
            ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftPlan1d") });
        unsafe { _f(plan, nx, type_, batch) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftPlan1d(
                plan: *mut hipfftHandle,
                nx: ::std::os::raw::c_int,
                type_: hipfftType,
                batch: ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftPlan1d(plan, nx, type_, batch) }
    }
}
pub unsafe fn hipfftPlan2d(
    plan: *mut hipfftHandle,
    nx: ::std::os::raw::c_int,
    ny: ::std::os::raw::c_int,
    type_: hipfftType,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut hipfftHandle,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftPlan2d") });
        unsafe { _f(plan, nx, ny, type_) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftPlan2d(
                plan: *mut hipfftHandle,
                nx: ::std::os::raw::c_int,
                ny: ::std::os::raw::c_int,
                type_: hipfftType,
            ) -> hipfftResult;
        }
        unsafe { hipfftPlan2d(plan, nx, ny, type_) }
    }
}
pub unsafe fn hipfftPlan3d(
    plan: *mut hipfftHandle,
    nx: ::std::os::raw::c_int,
    ny: ::std::os::raw::c_int,
    nz: ::std::os::raw::c_int,
    type_: hipfftType,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut hipfftHandle,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftPlan3d") });
        unsafe { _f(plan, nx, ny, nz, type_) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftPlan3d(
                plan: *mut hipfftHandle,
                nx: ::std::os::raw::c_int,
                ny: ::std::os::raw::c_int,
                nz: ::std::os::raw::c_int,
                type_: hipfftType,
            ) -> hipfftResult;
        }
        unsafe { hipfftPlan3d(plan, nx, ny, nz, type_) }
    }
}
pub unsafe fn hipfftPlanMany(
    plan: *mut hipfftHandle,
    rank: ::std::os::raw::c_int,
    n: *mut ::std::os::raw::c_int,
    inembed: *mut ::std::os::raw::c_int,
    istride: ::std::os::raw::c_int,
    idist: ::std::os::raw::c_int,
    onembed: *mut ::std::os::raw::c_int,
    ostride: ::std::os::raw::c_int,
    odist: ::std::os::raw::c_int,
    type_: hipfftType,
    batch: ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut hipfftHandle,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            hipfftType,
            ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftPlanMany") });
        unsafe {
            _f(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftPlanMany(
                plan: *mut hipfftHandle,
                rank: ::std::os::raw::c_int,
                n: *mut ::std::os::raw::c_int,
                inembed: *mut ::std::os::raw::c_int,
                istride: ::std::os::raw::c_int,
                idist: ::std::os::raw::c_int,
                onembed: *mut ::std::os::raw::c_int,
                ostride: ::std::os::raw::c_int,
                odist: ::std::os::raw::c_int,
                type_: hipfftType,
                batch: ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe {
            hipfftPlanMany(
                plan, rank, n, inembed, istride, idist, onembed, ostride, odist, type_, batch,
            )
        }
    }
}
pub unsafe fn hipfftSetAutoAllocation(
    plan: hipfftHandle,
    autoAllocate: ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipfftHandle, ::std::os::raw::c_int) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftSetAutoAllocation") });
        unsafe { _f(plan, autoAllocate) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftSetAutoAllocation(
                plan: hipfftHandle,
                autoAllocate: ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftSetAutoAllocation(plan, autoAllocate) }
    }
}
pub unsafe fn hipfftSetStream(plan: hipfftHandle, stream: hipStream_t) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipfftHandle, hipStream_t) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftSetStream") });
        unsafe { _f(plan, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftSetStream(plan: hipfftHandle, stream: hipStream_t) -> hipfftResult;
        }
        unsafe { hipfftSetStream(plan, stream) }
    }
}
pub unsafe fn hipfftSetWorkArea(
    plan: hipfftHandle,
    workArea: *mut ::std::os::raw::c_void,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipfftHandle, *mut ::std::os::raw::c_void) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftSetWorkArea") });
        unsafe { _f(plan, workArea) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftSetWorkArea(
                plan: hipfftHandle,
                workArea: *mut ::std::os::raw::c_void,
            ) -> hipfftResult;
        }
        unsafe { hipfftSetWorkArea(plan, workArea) }
    }
}
pub unsafe fn hipfftXtClearCallback(
    plan: hipfftHandle,
    cbtype: hipfftXtCallbackType,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipfftHandle, hipfftXtCallbackType) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtClearCallback") });
        unsafe { _f(plan, cbtype) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtClearCallback(
                plan: hipfftHandle,
                cbtype: hipfftXtCallbackType,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtClearCallback(plan, cbtype) }
    }
}
pub unsafe fn hipfftXtExec(
    plan: hipfftHandle,
    input: *mut ::std::os::raw::c_void,
    output: *mut ::std::os::raw::c_void,
    direction: ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtExec") });
        unsafe { _f(plan, input, output, direction) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtExec(
                plan: hipfftHandle,
                input: *mut ::std::os::raw::c_void,
                output: *mut ::std::os::raw::c_void,
                direction: ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtExec(plan, input, output, direction) }
    }
}
pub unsafe fn hipfftXtExecDescriptor(
    plan: hipfftHandle,
    input: *mut hipLibXtDesc,
    output: *mut hipLibXtDesc,
    direction: ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipLibXtDesc,
            *mut hipLibXtDesc,
            ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtExecDescriptor") });
        unsafe { _f(plan, input, output, direction) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtExecDescriptor(
                plan: hipfftHandle,
                input: *mut hipLibXtDesc,
                output: *mut hipLibXtDesc,
                direction: ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtExecDescriptor(plan, input, output, direction) }
    }
}
pub unsafe fn hipfftXtExecDescriptorC2C(
    plan: hipfftHandle,
    input: *mut hipLibXtDesc,
    output: *mut hipLibXtDesc,
    direction: ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipLibXtDesc,
            *mut hipLibXtDesc,
            ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtExecDescriptorC2C") });
        unsafe { _f(plan, input, output, direction) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtExecDescriptorC2C(
                plan: hipfftHandle,
                input: *mut hipLibXtDesc,
                output: *mut hipLibXtDesc,
                direction: ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtExecDescriptorC2C(plan, input, output, direction) }
    }
}
pub unsafe fn hipfftXtExecDescriptorC2R(
    plan: hipfftHandle,
    input: *mut hipLibXtDesc,
    output: *mut hipLibXtDesc,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipLibXtDesc,
            *mut hipLibXtDesc,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtExecDescriptorC2R") });
        unsafe { _f(plan, input, output) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtExecDescriptorC2R(
                plan: hipfftHandle,
                input: *mut hipLibXtDesc,
                output: *mut hipLibXtDesc,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtExecDescriptorC2R(plan, input, output) }
    }
}
pub unsafe fn hipfftXtExecDescriptorD2Z(
    plan: hipfftHandle,
    input: *mut hipLibXtDesc,
    output: *mut hipLibXtDesc,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipLibXtDesc,
            *mut hipLibXtDesc,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtExecDescriptorD2Z") });
        unsafe { _f(plan, input, output) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtExecDescriptorD2Z(
                plan: hipfftHandle,
                input: *mut hipLibXtDesc,
                output: *mut hipLibXtDesc,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtExecDescriptorD2Z(plan, input, output) }
    }
}
pub unsafe fn hipfftXtExecDescriptorR2C(
    plan: hipfftHandle,
    input: *mut hipLibXtDesc,
    output: *mut hipLibXtDesc,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipLibXtDesc,
            *mut hipLibXtDesc,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtExecDescriptorR2C") });
        unsafe { _f(plan, input, output) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtExecDescriptorR2C(
                plan: hipfftHandle,
                input: *mut hipLibXtDesc,
                output: *mut hipLibXtDesc,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtExecDescriptorR2C(plan, input, output) }
    }
}
pub unsafe fn hipfftXtExecDescriptorZ2D(
    plan: hipfftHandle,
    input: *mut hipLibXtDesc,
    output: *mut hipLibXtDesc,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipLibXtDesc,
            *mut hipLibXtDesc,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtExecDescriptorZ2D") });
        unsafe { _f(plan, input, output) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtExecDescriptorZ2D(
                plan: hipfftHandle,
                input: *mut hipLibXtDesc,
                output: *mut hipLibXtDesc,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtExecDescriptorZ2D(plan, input, output) }
    }
}
pub unsafe fn hipfftXtExecDescriptorZ2Z(
    plan: hipfftHandle,
    input: *mut hipLibXtDesc,
    output: *mut hipLibXtDesc,
    direction: ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut hipLibXtDesc,
            *mut hipLibXtDesc,
            ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtExecDescriptorZ2Z") });
        unsafe { _f(plan, input, output, direction) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtExecDescriptorZ2Z(
                plan: hipfftHandle,
                input: *mut hipLibXtDesc,
                output: *mut hipLibXtDesc,
                direction: ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtExecDescriptorZ2Z(plan, input, output, direction) }
    }
}
pub unsafe fn hipfftXtFree(desc: *mut hipLibXtDesc) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut hipLibXtDesc) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtFree") });
        unsafe { _f(desc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtFree(desc: *mut hipLibXtDesc) -> hipfftResult;
        }
        unsafe { hipfftXtFree(desc) }
    }
}
pub unsafe fn hipfftXtGetSizeMany(
    plan: hipfftHandle,
    rank: ::std::os::raw::c_int,
    n: *mut ::std::os::raw::c_longlong,
    inembed: *mut ::std::os::raw::c_longlong,
    istride: ::std::os::raw::c_longlong,
    idist: ::std::os::raw::c_longlong,
    inputType: hipDataType,
    onembed: *mut ::std::os::raw::c_longlong,
    ostride: ::std::os::raw::c_longlong,
    odist: ::std::os::raw::c_longlong,
    outputType: hipDataType,
    batch: ::std::os::raw::c_longlong,
    workSize: *mut usize,
    executionType: hipDataType,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_longlong,
            *mut ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            hipDataType,
            *mut ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            hipDataType,
            ::std::os::raw::c_longlong,
            *mut usize,
            hipDataType,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtGetSizeMany") });
        unsafe {
            _f(
                plan,
                rank,
                n,
                inembed,
                istride,
                idist,
                inputType,
                onembed,
                ostride,
                odist,
                outputType,
                batch,
                workSize,
                executionType,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtGetSizeMany(
                plan: hipfftHandle,
                rank: ::std::os::raw::c_int,
                n: *mut ::std::os::raw::c_longlong,
                inembed: *mut ::std::os::raw::c_longlong,
                istride: ::std::os::raw::c_longlong,
                idist: ::std::os::raw::c_longlong,
                inputType: hipDataType,
                onembed: *mut ::std::os::raw::c_longlong,
                ostride: ::std::os::raw::c_longlong,
                odist: ::std::os::raw::c_longlong,
                outputType: hipDataType,
                batch: ::std::os::raw::c_longlong,
                workSize: *mut usize,
                executionType: hipDataType,
            ) -> hipfftResult;
        }
        unsafe {
            hipfftXtGetSizeMany(
                plan,
                rank,
                n,
                inembed,
                istride,
                idist,
                inputType,
                onembed,
                ostride,
                odist,
                outputType,
                batch,
                workSize,
                executionType,
            )
        }
    }
}
pub unsafe fn hipfftXtMakePlanMany(
    plan: hipfftHandle,
    rank: ::std::os::raw::c_int,
    n: *mut ::std::os::raw::c_longlong,
    inembed: *mut ::std::os::raw::c_longlong,
    istride: ::std::os::raw::c_longlong,
    idist: ::std::os::raw::c_longlong,
    inputType: hipDataType,
    onembed: *mut ::std::os::raw::c_longlong,
    ostride: ::std::os::raw::c_longlong,
    odist: ::std::os::raw::c_longlong,
    outputType: hipDataType,
    batch: ::std::os::raw::c_longlong,
    workSize: *mut usize,
    executionType: hipDataType,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_longlong,
            *mut ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            hipDataType,
            *mut ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            ::std::os::raw::c_longlong,
            hipDataType,
            ::std::os::raw::c_longlong,
            *mut usize,
            hipDataType,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtMakePlanMany") });
        unsafe {
            _f(
                plan,
                rank,
                n,
                inembed,
                istride,
                idist,
                inputType,
                onembed,
                ostride,
                odist,
                outputType,
                batch,
                workSize,
                executionType,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtMakePlanMany(
                plan: hipfftHandle,
                rank: ::std::os::raw::c_int,
                n: *mut ::std::os::raw::c_longlong,
                inembed: *mut ::std::os::raw::c_longlong,
                istride: ::std::os::raw::c_longlong,
                idist: ::std::os::raw::c_longlong,
                inputType: hipDataType,
                onembed: *mut ::std::os::raw::c_longlong,
                ostride: ::std::os::raw::c_longlong,
                odist: ::std::os::raw::c_longlong,
                outputType: hipDataType,
                batch: ::std::os::raw::c_longlong,
                workSize: *mut usize,
                executionType: hipDataType,
            ) -> hipfftResult;
        }
        unsafe {
            hipfftXtMakePlanMany(
                plan,
                rank,
                n,
                inembed,
                istride,
                idist,
                inputType,
                onembed,
                ostride,
                odist,
                outputType,
                batch,
                workSize,
                executionType,
            )
        }
    }
}
pub unsafe fn hipfftXtMalloc(
    plan: hipfftHandle,
    desc: *mut *mut hipLibXtDesc,
    format: hipfftXtSubFormat,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut *mut hipLibXtDesc,
            hipfftXtSubFormat,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtMalloc") });
        unsafe { _f(plan, desc, format) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtMalloc(
                plan: hipfftHandle,
                desc: *mut *mut hipLibXtDesc,
                format: hipfftXtSubFormat,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtMalloc(plan, desc, format) }
    }
}
pub unsafe fn hipfftXtMemcpy(
    plan: hipfftHandle,
    dest: *mut ::std::os::raw::c_void,
    src: *mut ::std::os::raw::c_void,
    type_: hipfftXtCopyType,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            hipfftXtCopyType,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtMemcpy") });
        unsafe { _f(plan, dest, src, type_) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtMemcpy(
                plan: hipfftHandle,
                dest: *mut ::std::os::raw::c_void,
                src: *mut ::std::os::raw::c_void,
                type_: hipfftXtCopyType,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtMemcpy(plan, dest, src, type_) }
    }
}
pub unsafe fn hipfftXtSetCallback(
    plan: hipfftHandle,
    callbacks: *mut *mut ::std::os::raw::c_void,
    cbtype: hipfftXtCallbackType,
    callbackData: *mut *mut ::std::os::raw::c_void,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *mut *mut ::std::os::raw::c_void,
            hipfftXtCallbackType,
            *mut *mut ::std::os::raw::c_void,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtSetCallback") });
        unsafe { _f(plan, callbacks, cbtype, callbackData) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtSetCallback(
                plan: hipfftHandle,
                callbacks: *mut *mut ::std::os::raw::c_void,
                cbtype: hipfftXtCallbackType,
                callbackData: *mut *mut ::std::os::raw::c_void,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtSetCallback(plan, callbacks, cbtype, callbackData) }
    }
}
pub unsafe fn hipfftXtSetCallbackSharedSize(
    plan: hipfftHandle,
    cbtype: hipfftXtCallbackType,
    sharedSize: usize,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipfftHandle, hipfftXtCallbackType, usize) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtSetCallbackSharedSize") });
        unsafe { _f(plan, cbtype, sharedSize) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtSetCallbackSharedSize(
                plan: hipfftHandle,
                cbtype: hipfftXtCallbackType,
                sharedSize: usize,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtSetCallbackSharedSize(plan, cbtype, sharedSize) }
    }
}
pub unsafe fn hipfftXtSetGPUs(
    plan: hipfftHandle,
    count: ::std::os::raw::c_int,
    gpus: *mut ::std::os::raw::c_int,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            ::std::os::raw::c_int,
            *mut ::std::os::raw::c_int,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtSetGPUs") });
        unsafe { _f(plan, count, gpus) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtSetGPUs(
                plan: hipfftHandle,
                count: ::std::os::raw::c_int,
                gpus: *mut ::std::os::raw::c_int,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtSetGPUs(plan, count, gpus) }
    }
}
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub unsafe fn hipfftXtSetJITCallback(
    plan: hipfftHandle,
    symbol_name: *const ::std::os::raw::c_char,
    bitcode_data: *const ::std::os::raw::c_void,
    bitcode_len_bytes: usize,
    cbtype: hipfftXtCallbackType,
    cbdata: *mut *mut ::std::os::raw::c_void,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipfftHandle,
            *const ::std::os::raw::c_char,
            *const ::std::os::raw::c_void,
            usize,
            hipfftXtCallbackType,
            *mut *mut ::std::os::raw::c_void,
        ) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtSetJITCallback") });
        unsafe {
            _f(
                plan,
                symbol_name,
                bitcode_data,
                bitcode_len_bytes,
                cbtype,
                cbdata,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtSetJITCallback(
                plan: hipfftHandle,
                symbol_name: *const ::std::os::raw::c_char,
                bitcode_data: *const ::std::os::raw::c_void,
                bitcode_len_bytes: usize,
                cbtype: hipfftXtCallbackType,
                cbdata: *mut *mut ::std::os::raw::c_void,
            ) -> hipfftResult;
        }
        unsafe {
            hipfftXtSetJITCallback(
                plan,
                symbol_name,
                bitcode_data,
                bitcode_len_bytes,
                cbtype,
                cbdata,
            )
        }
    }
}
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub unsafe fn hipfftXtSetWorkArea(
    plan: hipfftHandle,
    workArea: *mut *mut ::std::os::raw::c_void,
) -> hipfftResult {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(hipfftHandle, *mut *mut ::std::os::raw::c_void) -> hipfftResult;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipfftXtSetWorkArea") });
        unsafe { _f(plan, workArea) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipfftXtSetWorkArea(
                plan: hipfftHandle,
                workArea: *mut *mut ::std::os::raw::c_void,
            ) -> hipfftResult;
        }
        unsafe { hipfftXtSetWorkArea(plan, workArea) }
    }
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn is_lib_present() -> bool {
    let choices = crate::get_lib_name_candidates("hipfft", &["libhipfft.so.0", "libhipfft.so"]);
    choices
        .iter()
        .any(|choice| ::libloading::Library::new(choice).is_ok())
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn lib() -> &'static ::libloading::Library {
    static LIB: OnceLock<::libloading::Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let choices = crate::get_lib_name_candidates("hipfft", &["libhipfft.so.0", "libhipfft.so"]);
        for choice in choices.iter() {
            if let Ok(lib) = ::libloading::Library::new(choice) {
                return lib;
            }
        }
        crate::panic_no_lib_found("hipfft", &choices);
    })
}
