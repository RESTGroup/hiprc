#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#[doc = r" Newest ROCm version these bindings were generated from."]
pub const BINDINGS_ROCM_VERSION: &str = "10.2.0";
#[doc = r" ROCm header snapshots these bindings were generated from."]
pub const BINDINGS_ROCM_VERSIONS: &str = "6.4.4, 7.0.2, 7.2.4, 7.14.0, 10.0.0, 10.1.0, 10.2.0";
#[doc = r" Header these bindings were generated from."]
pub const BINDINGS_HEADER: &str = "hiprand/hiprand.h";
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
#[repr(C)]
#[derive(Debug, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct __half {
    pub __x: ::std::os::raw::c_ushort,
}
pub type half = __half;
pub type hipStream_t = *mut ihipStream_t;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiprandDirectionVectorSet {
    HIPRAND_DIRECTION_VECTORS_32_JOEKUO6 = 101,
    HIPRAND_SCRAMBLED_DIRECTION_VECTORS_32_JOEKUO6 = 102,
    HIPRAND_DIRECTION_VECTORS_64_JOEKUO6 = 103,
    HIPRAND_SCRAMBLED_DIRECTION_VECTORS_64_JOEKUO6 = 104,
}
pub type hiprandDirectionVectors32_t = [::std::os::raw::c_uint; 32usize];
pub type hiprandDirectionVectors64_t = [::std::os::raw::c_ulonglong; 64usize];
pub type hiprandDiscreteDistribution_st = rocrand_discrete_distribution_st;
pub type hiprandDiscreteDistribution_t = *mut hiprandDiscreteDistribution_st;
pub type hiprandGenerator_st = rocrand_generator_base_type;
pub type hiprandGenerator_t = *mut hiprandGenerator_st;
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiprandOrdering {
    HIPRAND_ORDERING_PSEUDO_BEST = 100,
    HIPRAND_ORDERING_PSEUDO_DEFAULT = 101,
    HIPRAND_ORDERING_PSEUDO_SEEDED = 102,
    HIPRAND_ORDERING_PSEUDO_LEGACY = 103,
    HIPRAND_ORDERING_PSEUDO_DYNAMIC = 104,
    HIPRAND_ORDERING_QUASI_DEFAULT = 201,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiprandRngType {
    HIPRAND_RNG_TEST = 0,
    HIPRAND_RNG_PSEUDO_DEFAULT = 400,
    HIPRAND_RNG_PSEUDO_XORWOW = 401,
    HIPRAND_RNG_PSEUDO_MRG32K3A = 402,
    HIPRAND_RNG_PSEUDO_MTGP32 = 403,
    HIPRAND_RNG_PSEUDO_MT19937 = 404,
    HIPRAND_RNG_PSEUDO_PHILOX4_32_10 = 405,
    HIPRAND_RNG_QUASI_DEFAULT = 500,
    HIPRAND_RNG_QUASI_SOBOL32 = 501,
    HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL32 = 502,
    HIPRAND_RNG_QUASI_SOBOL64 = 503,
    HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL64 = 504,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiprandStatus {
    HIPRAND_STATUS_SUCCESS = 0,
    HIPRAND_STATUS_VERSION_MISMATCH = 100,
    HIPRAND_STATUS_NOT_INITIALIZED = 101,
    HIPRAND_STATUS_ALLOCATION_FAILED = 102,
    HIPRAND_STATUS_TYPE_ERROR = 103,
    HIPRAND_STATUS_OUT_OF_RANGE = 104,
    HIPRAND_STATUS_LENGTH_NOT_MULTIPLE = 105,
    HIPRAND_STATUS_DOUBLE_PRECISION_REQUIRED = 106,
    HIPRAND_STATUS_LAUNCH_FAILURE = 201,
    HIPRAND_STATUS_PREEXISTING_FAILURE = 202,
    HIPRAND_STATUS_INITIALIZATION_FAILED = 203,
    HIPRAND_STATUS_ARCH_MISMATCH = 204,
    HIPRAND_STATUS_INTERNAL_ERROR = 999,
    HIPRAND_STATUS_NOT_IMPLEMENTED = 1000,
}
#[repr(C)]
#[derive(Debug)]
pub struct ihipStream_t {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct rocrand_discrete_distribution_st {
    pub size: ::std::os::raw::c_uint,
    pub offset: ::std::os::raw::c_uint,
    pub alias: *mut ::std::os::raw::c_uint,
    pub probability: *mut f64,
    pub cdf: *mut f64,
}
#[repr(C)]
#[derive(Debug)]
pub struct rocrand_generator_base_type {
    _unused: [u8; 0],
}
pub use self::hiprandDirectionVectorSet as hiprandDirectionVectorSet_t;
pub use self::hiprandOrdering as hiprandOrdering_t;
pub use self::hiprandRngType as hiprandRngType_t;
pub use self::hiprandStatus as hiprandStatus_t;
pub unsafe fn hiprandCreateGenerator(
    generator: *mut hiprandGenerator_t,
    rng_type: hiprandRngType_t,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(*mut hiprandGenerator_t, hiprandRngType_t) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandCreateGenerator") });
        unsafe { _f(generator, rng_type) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandCreateGenerator(
                generator: *mut hiprandGenerator_t,
                rng_type: hiprandRngType_t,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandCreateGenerator(generator, rng_type) }
    }
}
pub unsafe fn hiprandCreateGeneratorHost(
    generator: *mut hiprandGenerator_t,
    rng_type: hiprandRngType_t,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(*mut hiprandGenerator_t, hiprandRngType_t) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandCreateGeneratorHost") });
        unsafe { _f(generator, rng_type) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandCreateGeneratorHost(
                generator: *mut hiprandGenerator_t,
                rng_type: hiprandRngType_t,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandCreateGeneratorHost(generator, rng_type) }
    }
}
pub unsafe fn hiprandCreatePoissonDistribution(
    lambda: f64,
    discrete_distribution: *mut hiprandDiscreteDistribution_t,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(f64, *mut hiprandDiscreteDistribution_t) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandCreatePoissonDistribution") });
        unsafe { _f(lambda, discrete_distribution) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandCreatePoissonDistribution(
                lambda: f64,
                discrete_distribution: *mut hiprandDiscreteDistribution_t,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandCreatePoissonDistribution(lambda, discrete_distribution) }
    }
}
pub unsafe fn hiprandDestroyDistribution(
    discrete_distribution: hiprandDiscreteDistribution_t,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiprandDiscreteDistribution_t) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandDestroyDistribution") });
        unsafe { _f(discrete_distribution) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandDestroyDistribution(
                discrete_distribution: hiprandDiscreteDistribution_t,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandDestroyDistribution(discrete_distribution) }
    }
}
pub unsafe fn hiprandDestroyGenerator(generator: hiprandGenerator_t) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiprandGenerator_t) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandDestroyGenerator") });
        unsafe { _f(generator) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandDestroyGenerator(generator: hiprandGenerator_t) -> hiprandStatus_t;
        }
        unsafe { hiprandDestroyGenerator(generator) }
    }
}
pub unsafe fn hiprandGenerate(
    generator: hiprandGenerator_t,
    output_data: *mut ::std::os::raw::c_uint,
    n: usize,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiprandGenerator_t,
            *mut ::std::os::raw::c_uint,
            usize,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerate") });
        unsafe { _f(generator, output_data, n) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerate(
                generator: hiprandGenerator_t,
                output_data: *mut ::std::os::raw::c_uint,
                n: usize,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerate(generator, output_data, n) }
    }
}
pub unsafe fn hiprandGenerateChar(
    generator: hiprandGenerator_t,
    output_data: *mut ::std::os::raw::c_uchar,
    n: usize,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiprandGenerator_t,
            *mut ::std::os::raw::c_uchar,
            usize,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateChar") });
        unsafe { _f(generator, output_data, n) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateChar(
                generator: hiprandGenerator_t,
                output_data: *mut ::std::os::raw::c_uchar,
                n: usize,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateChar(generator, output_data, n) }
    }
}
pub unsafe fn hiprandGenerateLogNormal(
    generator: hiprandGenerator_t,
    output_data: *mut f32,
    n: usize,
    mean: f32,
    stddev: f32,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(hiprandGenerator_t, *mut f32, usize, f32, f32) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateLogNormal") });
        unsafe { _f(generator, output_data, n, mean, stddev) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateLogNormal(
                generator: hiprandGenerator_t,
                output_data: *mut f32,
                n: usize,
                mean: f32,
                stddev: f32,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateLogNormal(generator, output_data, n, mean, stddev) }
    }
}
pub unsafe fn hiprandGenerateLogNormalDouble(
    generator: hiprandGenerator_t,
    output_data: *mut f64,
    n: usize,
    mean: f64,
    stddev: f64,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(hiprandGenerator_t, *mut f64, usize, f64, f64) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateLogNormalDouble") });
        unsafe { _f(generator, output_data, n, mean, stddev) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateLogNormalDouble(
                generator: hiprandGenerator_t,
                output_data: *mut f64,
                n: usize,
                mean: f64,
                stddev: f64,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateLogNormalDouble(generator, output_data, n, mean, stddev) }
    }
}
pub unsafe fn hiprandGenerateLogNormalHalf(
    generator: hiprandGenerator_t,
    output_data: *mut half,
    n: usize,
    mean: half,
    stddev: half,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiprandGenerator_t,
            *mut half,
            usize,
            half,
            half,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateLogNormalHalf") });
        unsafe { _f(generator, output_data, n, mean, stddev) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateLogNormalHalf(
                generator: hiprandGenerator_t,
                output_data: *mut half,
                n: usize,
                mean: half,
                stddev: half,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateLogNormalHalf(generator, output_data, n, mean, stddev) }
    }
}
pub unsafe fn hiprandGenerateLongLong(
    generator: hiprandGenerator_t,
    output_data: *mut ::std::os::raw::c_ulonglong,
    n: usize,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiprandGenerator_t,
            *mut ::std::os::raw::c_ulonglong,
            usize,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateLongLong") });
        unsafe { _f(generator, output_data, n) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateLongLong(
                generator: hiprandGenerator_t,
                output_data: *mut ::std::os::raw::c_ulonglong,
                n: usize,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateLongLong(generator, output_data, n) }
    }
}
pub unsafe fn hiprandGenerateNormal(
    generator: hiprandGenerator_t,
    output_data: *mut f32,
    n: usize,
    mean: f32,
    stddev: f32,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(hiprandGenerator_t, *mut f32, usize, f32, f32) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateNormal") });
        unsafe { _f(generator, output_data, n, mean, stddev) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateNormal(
                generator: hiprandGenerator_t,
                output_data: *mut f32,
                n: usize,
                mean: f32,
                stddev: f32,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateNormal(generator, output_data, n, mean, stddev) }
    }
}
pub unsafe fn hiprandGenerateNormalDouble(
    generator: hiprandGenerator_t,
    output_data: *mut f64,
    n: usize,
    mean: f64,
    stddev: f64,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(hiprandGenerator_t, *mut f64, usize, f64, f64) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateNormalDouble") });
        unsafe { _f(generator, output_data, n, mean, stddev) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateNormalDouble(
                generator: hiprandGenerator_t,
                output_data: *mut f64,
                n: usize,
                mean: f64,
                stddev: f64,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateNormalDouble(generator, output_data, n, mean, stddev) }
    }
}
pub unsafe fn hiprandGenerateNormalHalf(
    generator: hiprandGenerator_t,
    output_data: *mut half,
    n: usize,
    mean: half,
    stddev: half,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiprandGenerator_t,
            *mut half,
            usize,
            half,
            half,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateNormalHalf") });
        unsafe { _f(generator, output_data, n, mean, stddev) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateNormalHalf(
                generator: hiprandGenerator_t,
                output_data: *mut half,
                n: usize,
                mean: half,
                stddev: half,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateNormalHalf(generator, output_data, n, mean, stddev) }
    }
}
pub unsafe fn hiprandGeneratePoisson(
    generator: hiprandGenerator_t,
    output_data: *mut ::std::os::raw::c_uint,
    n: usize,
    lambda: f64,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiprandGenerator_t,
            *mut ::std::os::raw::c_uint,
            usize,
            f64,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGeneratePoisson") });
        unsafe { _f(generator, output_data, n, lambda) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGeneratePoisson(
                generator: hiprandGenerator_t,
                output_data: *mut ::std::os::raw::c_uint,
                n: usize,
                lambda: f64,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGeneratePoisson(generator, output_data, n, lambda) }
    }
}
pub unsafe fn hiprandGenerateSeeds(generator: hiprandGenerator_t) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiprandGenerator_t) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateSeeds") });
        unsafe { _f(generator) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateSeeds(generator: hiprandGenerator_t) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateSeeds(generator) }
    }
}
pub unsafe fn hiprandGenerateShort(
    generator: hiprandGenerator_t,
    output_data: *mut ::std::os::raw::c_ushort,
    n: usize,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiprandGenerator_t,
            *mut ::std::os::raw::c_ushort,
            usize,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateShort") });
        unsafe { _f(generator, output_data, n) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateShort(
                generator: hiprandGenerator_t,
                output_data: *mut ::std::os::raw::c_ushort,
                n: usize,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateShort(generator, output_data, n) }
    }
}
pub unsafe fn hiprandGenerateUniform(
    generator: hiprandGenerator_t,
    output_data: *mut f32,
    n: usize,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiprandGenerator_t, *mut f32, usize) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateUniform") });
        unsafe { _f(generator, output_data, n) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateUniform(
                generator: hiprandGenerator_t,
                output_data: *mut f32,
                n: usize,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateUniform(generator, output_data, n) }
    }
}
pub unsafe fn hiprandGenerateUniformDouble(
    generator: hiprandGenerator_t,
    output_data: *mut f64,
    n: usize,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiprandGenerator_t, *mut f64, usize) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateUniformDouble") });
        unsafe { _f(generator, output_data, n) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateUniformDouble(
                generator: hiprandGenerator_t,
                output_data: *mut f64,
                n: usize,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateUniformDouble(generator, output_data, n) }
    }
}
pub unsafe fn hiprandGenerateUniformHalf(
    generator: hiprandGenerator_t,
    output_data: *mut half,
    n: usize,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiprandGenerator_t, *mut half, usize) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGenerateUniformHalf") });
        unsafe { _f(generator, output_data, n) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGenerateUniformHalf(
                generator: hiprandGenerator_t,
                output_data: *mut half,
                n: usize,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGenerateUniformHalf(generator, output_data, n) }
    }
}
pub unsafe fn hiprandGetDirectionVectors32(
    vectors: *mut *mut hiprandDirectionVectors32_t,
    set: hiprandDirectionVectorSet_t,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut *mut hiprandDirectionVectors32_t,
            hiprandDirectionVectorSet_t,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGetDirectionVectors32") });
        unsafe { _f(vectors, set) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGetDirectionVectors32(
                vectors: *mut *mut hiprandDirectionVectors32_t,
                set: hiprandDirectionVectorSet_t,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGetDirectionVectors32(vectors, set) }
    }
}
pub unsafe fn hiprandGetDirectionVectors64(
    vectors: *mut *mut hiprandDirectionVectors64_t,
    set: hiprandDirectionVectorSet_t,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut *mut hiprandDirectionVectors64_t,
            hiprandDirectionVectorSet_t,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGetDirectionVectors64") });
        unsafe { _f(vectors, set) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGetDirectionVectors64(
                vectors: *mut *mut hiprandDirectionVectors64_t,
                set: hiprandDirectionVectorSet_t,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGetDirectionVectors64(vectors, set) }
    }
}
pub unsafe fn hiprandGetScrambleConstants32(
    constants: *mut *const ::std::os::raw::c_uint,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut *const ::std::os::raw::c_uint) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGetScrambleConstants32") });
        unsafe { _f(constants) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGetScrambleConstants32(
                constants: *mut *const ::std::os::raw::c_uint,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGetScrambleConstants32(constants) }
    }
}
pub unsafe fn hiprandGetScrambleConstants64(
    constants: *mut *const ::std::os::raw::c_ulonglong,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut *const ::std::os::raw::c_ulonglong) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGetScrambleConstants64") });
        unsafe { _f(constants) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGetScrambleConstants64(
                constants: *mut *const ::std::os::raw::c_ulonglong,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandGetScrambleConstants64(constants) }
    }
}
pub unsafe fn hiprandGetVersion(version: *mut ::std::os::raw::c_int) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut ::std::os::raw::c_int) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandGetVersion") });
        unsafe { _f(version) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandGetVersion(version: *mut ::std::os::raw::c_int) -> hiprandStatus_t;
        }
        unsafe { hiprandGetVersion(version) }
    }
}
pub unsafe fn hiprandSetGeneratorOffset(
    generator: hiprandGenerator_t,
    offset: ::std::os::raw::c_ulonglong,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiprandGenerator_t,
            ::std::os::raw::c_ulonglong,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandSetGeneratorOffset") });
        unsafe { _f(generator, offset) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandSetGeneratorOffset(
                generator: hiprandGenerator_t,
                offset: ::std::os::raw::c_ulonglong,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandSetGeneratorOffset(generator, offset) }
    }
}
pub unsafe fn hiprandSetGeneratorOrdering(
    generator: hiprandGenerator_t,
    order: hiprandOrdering_t,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiprandGenerator_t, hiprandOrdering_t) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandSetGeneratorOrdering") });
        unsafe { _f(generator, order) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandSetGeneratorOrdering(
                generator: hiprandGenerator_t,
                order: hiprandOrdering_t,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandSetGeneratorOrdering(generator, order) }
    }
}
pub unsafe fn hiprandSetPseudoRandomGeneratorSeed(
    generator: hiprandGenerator_t,
    seed: ::std::os::raw::c_ulonglong,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hiprandGenerator_t,
            ::std::os::raw::c_ulonglong,
        ) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandSetPseudoRandomGeneratorSeed") });
        unsafe { _f(generator, seed) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandSetPseudoRandomGeneratorSeed(
                generator: hiprandGenerator_t,
                seed: ::std::os::raw::c_ulonglong,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandSetPseudoRandomGeneratorSeed(generator, seed) }
    }
}
pub unsafe fn hiprandSetQuasiRandomGeneratorDimensions(
    generator: hiprandGenerator_t,
    dimensions: ::std::os::raw::c_uint,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F =
            unsafe extern "C" fn(hiprandGenerator_t, ::std::os::raw::c_uint) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f =
            _S.get_or_init(|| unsafe { load::<_F>("hiprandSetQuasiRandomGeneratorDimensions") });
        unsafe { _f(generator, dimensions) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandSetQuasiRandomGeneratorDimensions(
                generator: hiprandGenerator_t,
                dimensions: ::std::os::raw::c_uint,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandSetQuasiRandomGeneratorDimensions(generator, dimensions) }
    }
}
pub unsafe fn hiprandSetStream(
    generator: hiprandGenerator_t,
    stream: hipStream_t,
) -> hiprandStatus_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hiprandGenerator_t, hipStream_t) -> hiprandStatus_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hiprandSetStream") });
        unsafe { _f(generator, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hiprandSetStream(
                generator: hiprandGenerator_t,
                stream: hipStream_t,
            ) -> hiprandStatus_t;
        }
        unsafe { hiprandSetStream(generator, stream) }
    }
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn is_lib_present() -> bool {
    let choices = crate::get_lib_name_candidates("hiprand", &["libhiprand.so.1", "libhiprand.so"]);
    choices
        .iter()
        .any(|choice| ::libloading::Library::new(choice).is_ok())
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn lib() -> &'static ::libloading::Library {
    static LIB: OnceLock<::libloading::Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let choices =
            crate::get_lib_name_candidates("hiprand", &["libhiprand.so.1", "libhiprand.so"]);
        for choice in choices.iter() {
            if let Ok(lib) = ::libloading::Library::new(choice) {
                return lib;
            }
        }
        crate::panic_no_lib_found("hiprand", &choices);
    })
}
