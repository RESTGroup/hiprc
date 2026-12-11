//! Thin `Result` wrappers over [`crate::hiprand::sys`].
//!
//! Functions taking a raw generator handle are `unsafe`: the caller must pass
//! a handle created by [`create_generator`] or [`create_generator_host`] that
//! has not been destroyed.

use super::sys;

/// Result type for hipRAND calls.
pub type HiprandResult<T> = Result<T, HiprandError>;

/// A hipRAND status code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HiprandError(pub sys::hiprandStatus_t);

impl HiprandError {
    /// Treats `HIPRAND_STATUS_SUCCESS` as `Ok(())`.
    pub fn result(self) -> HiprandResult<()> {
        if self.0 == sys::hiprandStatus_t::HIPRAND_STATUS_SUCCESS {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// The raw status code.
    pub fn code(&self) -> sys::hiprandStatus_t {
        self.0
    }

    /// The hipRAND status name.
    #[must_use]
    pub fn description(&self) -> &'static str {
        use sys::hiprandStatus as S;
        match self.0 {
            S::HIPRAND_STATUS_SUCCESS => "success",
            S::HIPRAND_STATUS_VERSION_MISMATCH => "version mismatch",
            S::HIPRAND_STATUS_NOT_INITIALIZED => "not initialized",
            S::HIPRAND_STATUS_ALLOCATION_FAILED => "allocation failed",
            S::HIPRAND_STATUS_TYPE_ERROR => "type error",
            S::HIPRAND_STATUS_OUT_OF_RANGE => "out of range",
            S::HIPRAND_STATUS_LENGTH_NOT_MULTIPLE => "length not multiple",
            S::HIPRAND_STATUS_DOUBLE_PRECISION_REQUIRED => "double precision required",
            S::HIPRAND_STATUS_LAUNCH_FAILURE => "launch failure",
            S::HIPRAND_STATUS_PREEXISTING_FAILURE => "preexisting failure",
            S::HIPRAND_STATUS_INITIALIZATION_FAILED => "initialization failed",
            S::HIPRAND_STATUS_ARCH_MISMATCH => "architecture mismatch",
            S::HIPRAND_STATUS_INTERNAL_ERROR => "internal error",
            S::HIPRAND_STATUS_NOT_IMPLEMENTED => "not implemented",
        }
    }
}

impl From<sys::hiprandStatus_t> for HiprandError {
    fn from(status: sys::hiprandStatus_t) -> Self {
        Self(status)
    }
}

impl std::fmt::Debug for HiprandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HiprandError({:?}: {})", self.0, self.description())
    }
}

impl std::fmt::Display for HiprandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({:?})", self.description(), self.0)
    }
}

impl std::error::Error for HiprandError {}

/// Converts a raw status code into a result.
pub trait HiprandErrorCheck {
    fn result(self) -> HiprandResult<()>;
}

impl HiprandErrorCheck for sys::hiprandStatus_t {
    fn result(self) -> HiprandResult<()> {
        HiprandError(self).result()
    }
}

impl HiprandErrorCheck for HiprandError {
    fn result(self) -> HiprandResult<()> {
        if self.0 == sys::hiprandStatus_t::HIPRAND_STATUS_SUCCESS {
            Ok(())
        } else {
            Err(self)
        }
    }
}

/// Creates a GPU generator with the default pseudo-random type.
pub fn create_generator_default() -> HiprandResult<sys::hiprandGenerator_t> {
    create_generator(sys::hiprandRngType_t::HIPRAND_RNG_PSEUDO_DEFAULT)
}

/// Creates a GPU generator of type `rng_type`.
pub fn create_generator(rng_type: sys::hiprandRngType_t) -> HiprandResult<sys::hiprandGenerator_t> {
    let mut generator = std::mem::MaybeUninit::uninit();
    unsafe { sys::hiprandCreateGenerator(generator.as_mut_ptr(), rng_type) }.result()?;
    Ok(unsafe { generator.assume_init() })
}

/// Creates a host generator with the default pseudo-random type.
pub fn create_generator_host_default() -> HiprandResult<sys::hiprandGenerator_t> {
    create_generator_host(sys::hiprandRngType_t::HIPRAND_RNG_PSEUDO_DEFAULT)
}

/// Creates a generator that produces random numbers on the host CPU.
pub fn create_generator_host(
    rng_type: sys::hiprandRngType_t,
) -> HiprandResult<sys::hiprandGenerator_t> {
    let mut generator = std::mem::MaybeUninit::uninit();
    unsafe { sys::hiprandCreateGeneratorHost(generator.as_mut_ptr(), rng_type) }.result()?;
    Ok(unsafe { generator.assume_init() })
}

/// Destroys a generator.
///
/// # Safety
///
/// `generator` must have been created by hipRAND and must not be used again.
pub unsafe fn destroy_generator(generator: sys::hiprandGenerator_t) -> HiprandResult<()> {
    unsafe { sys::hiprandDestroyGenerator(generator) }.result()
}

/// Sets the pseudo-random generator seed.
///
/// # Safety
///
/// The generator must be valid and not destroyed.
pub unsafe fn set_seed(generator: sys::hiprandGenerator_t, seed: u64) -> HiprandResult<()> {
    unsafe { sys::hiprandSetPseudoRandomGeneratorSeed(generator, seed) }.result()
}

/// Sets the generator offset.
///
/// # Safety
///
/// The generator must be valid and not destroyed.
pub unsafe fn set_offset(generator: sys::hiprandGenerator_t, offset: u64) -> HiprandResult<()> {
    unsafe { sys::hiprandSetGeneratorOffset(generator, offset) }.result()
}

/// Sets the stream used for kernel launches.
///
/// # Safety
///
/// Both the generator and the stream must be valid and not destroyed.
pub unsafe fn set_stream(
    generator: sys::hiprandGenerator_t,
    stream: sys::hipStream_t,
) -> HiprandResult<()> {
    unsafe { sys::hiprandSetStream(generator, stream) }.result()
}

/// Sets the ordering of the generated sequence.
///
/// # Safety
///
/// The generator must be valid and not destroyed.
#[cfg(any(
    feature = "rocm-06040",
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26040",
    feature = "dtk-26100"
))]
pub unsafe fn set_ordering(
    generator: sys::hiprandGenerator_t,
    ordering: sys::hiprandOrdering_t,
) -> HiprandResult<()> {
    unsafe { sys::hiprandSetGeneratorOrdering(generator, ordering) }.result()
}

/// Sets the number of dimensions of a quasi-random generator.
///
/// # Safety
///
/// The generator must be valid and not destroyed.
pub unsafe fn set_quasi_random_generator_dimensions(
    generator: sys::hiprandGenerator_t,
    dimensions: u32,
) -> HiprandResult<()> {
    unsafe { sys::hiprandSetQuasiRandomGeneratorDimensions(generator, dimensions) }.result()
}

/// Initializes the generator's state (GPU or host).
///
/// # Safety
///
/// The generator must be valid and not destroyed.
pub unsafe fn generate_seeds(generator: sys::hiprandGenerator_t) -> HiprandResult<()> {
    unsafe { sys::hiprandGenerateSeeds(generator) }.result()
}

/// Returns the underlying rocRAND library version.
///
/// # Safety
///
/// May be called at any time; kept unsafe for symmetry with the raw API.
pub unsafe fn get_version() -> HiprandResult<i32> {
    let mut version = 0;
    unsafe { sys::hiprandGetVersion(&mut version) }.result()?;
    Ok(version)
}

/// Creates a Poisson distribution histogram in device memory.
///
/// # Safety
///
/// The returned handle must be released with [`destroy_distribution`].
pub unsafe fn create_poisson_distribution(
    lambda: f64,
) -> HiprandResult<sys::hiprandDiscreteDistribution_t> {
    let mut distribution = std::mem::MaybeUninit::uninit();
    unsafe { sys::hiprandCreatePoissonDistribution(lambda, distribution.as_mut_ptr()) }.result()?;
    Ok(unsafe { distribution.assume_init() })
}

/// Destroys a distribution created by [`create_poisson_distribution`].
///
/// # Safety
///
/// `distribution` must not be used again.
pub unsafe fn destroy_distribution(
    distribution: sys::hiprandDiscreteDistribution_t,
) -> HiprandResult<()> {
    unsafe { sys::hiprandDestroyDistribution(distribution) }.result()
}

/// Distribution generation functions.
pub mod generate {
    use super::{HiprandError, HiprandErrorCheck, sys};

    /// Fills `out` with `num` uniformly distributed `f32` values in `(0, 1]`.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn uniform_f32(
        generator: sys::hiprandGenerator_t,
        out: *mut f32,
        num: usize,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateUniform(generator, out, num) }.result()
    }

    /// Fills `out` with `num` uniformly distributed `f64` values in `(0, 1]`.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn uniform_f64(
        generator: sys::hiprandGenerator_t,
        out: *mut f64,
        num: usize,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateUniformDouble(generator, out, num) }.result()
    }

    /// Fills `out` with `num` uniformly distributed `f16` values in `(0, 1]`.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn uniform_f16(
        generator: sys::hiprandGenerator_t,
        out: *mut sys::half,
        num: usize,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateUniformHalf(generator, out, num) }.result()
    }

    /// Fills `out` with `num` uniformly distributed `u8` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn uniform_u8(
        generator: sys::hiprandGenerator_t,
        out: *mut u8,
        num: usize,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateChar(generator, out, num) }.result()
    }

    /// Fills `out` with `num` uniformly distributed `u16` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn uniform_u16(
        generator: sys::hiprandGenerator_t,
        out: *mut u16,
        num: usize,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateShort(generator, out, num) }.result()
    }

    /// Fills `out` with `num` uniformly distributed `u32` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn uniform_u32(
        generator: sys::hiprandGenerator_t,
        out: *mut u32,
        num: usize,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerate(generator, out, num) }.result()
    }

    /// Fills `out` with `num` uniformly distributed `u64` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn uniform_u64(
        generator: sys::hiprandGenerator_t,
        out: *mut u64,
        num: usize,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateLongLong(generator, out, num) }.result()
    }

    /// Fills `out` with `num` normally distributed `f32` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn normal_f32(
        generator: sys::hiprandGenerator_t,
        out: *mut f32,
        num: usize,
        mean: f32,
        std: f32,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateNormal(generator, out, num, mean, std) }.result()
    }

    /// Fills `out` with `num` normally distributed `f64` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn normal_f64(
        generator: sys::hiprandGenerator_t,
        out: *mut f64,
        num: usize,
        mean: f64,
        std: f64,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateNormalDouble(generator, out, num, mean, std) }.result()
    }

    /// Fills `out` with `num` normally distributed `f16` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn normal_f16(
        generator: sys::hiprandGenerator_t,
        out: *mut sys::half,
        num: usize,
        mean: sys::half,
        std: sys::half,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateNormalHalf(generator, out, num, mean, std) }.result()
    }

    /// Fills `out` with `num` log-normally distributed `f32` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn log_normal_f32(
        generator: sys::hiprandGenerator_t,
        out: *mut f32,
        num: usize,
        mean: f32,
        std: f32,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateLogNormal(generator, out, num, mean, std) }.result()
    }

    /// Fills `out` with `num` log-normally distributed `f64` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn log_normal_f64(
        generator: sys::hiprandGenerator_t,
        out: *mut f64,
        num: usize,
        mean: f64,
        std: f64,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateLogNormalDouble(generator, out, num, mean, std) }.result()
    }

    /// Fills `out` with `num` log-normally distributed `f16` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn log_normal_f16(
        generator: sys::hiprandGenerator_t,
        out: *mut sys::half,
        num: usize,
        mean: sys::half,
        std: sys::half,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGenerateLogNormalHalf(generator, out, num, mean, std) }.result()
    }

    /// Fills `out` with `num` Poisson-distributed `u32` values.
    ///
    /// # Safety
    ///
    /// The generator must be valid, and `out` must point to `num` writable values.
    pub unsafe fn poisson_u32(
        generator: sys::hiprandGenerator_t,
        out: *mut u32,
        num: usize,
        lambda: f64,
    ) -> Result<(), HiprandError> {
        unsafe { sys::hiprandGeneratePoisson(generator, out, num, lambda) }.result()
    }
}

/// Fill a device buffer with uniformly distributed values of type `T`.
pub trait UniformFill<T> {
    /// # Safety
    ///
    /// `out` must point to `num` writable values for a valid generator.
    unsafe fn fill(self, out: *mut T, num: usize) -> Result<(), HiprandError>;
}

impl UniformFill<f32> for sys::hiprandGenerator_t {
    unsafe fn fill(self, out: *mut f32, num: usize) -> Result<(), HiprandError> {
        unsafe { generate::uniform_f32(self, out, num) }
    }
}

impl UniformFill<f64> for sys::hiprandGenerator_t {
    unsafe fn fill(self, out: *mut f64, num: usize) -> Result<(), HiprandError> {
        unsafe { generate::uniform_f64(self, out, num) }
    }
}

impl UniformFill<u8> for sys::hiprandGenerator_t {
    unsafe fn fill(self, out: *mut u8, num: usize) -> Result<(), HiprandError> {
        unsafe { generate::uniform_u8(self, out, num) }
    }
}

impl UniformFill<u16> for sys::hiprandGenerator_t {
    unsafe fn fill(self, out: *mut u16, num: usize) -> Result<(), HiprandError> {
        unsafe { generate::uniform_u16(self, out, num) }
    }
}

impl UniformFill<u32> for sys::hiprandGenerator_t {
    unsafe fn fill(self, out: *mut u32, num: usize) -> Result<(), HiprandError> {
        unsafe { generate::uniform_u32(self, out, num) }
    }
}

impl UniformFill<u64> for sys::hiprandGenerator_t {
    unsafe fn fill(self, out: *mut u64, num: usize) -> Result<(), HiprandError> {
        unsafe { generate::uniform_u64(self, out, num) }
    }
}

#[cfg(feature = "f16")]
impl UniformFill<half::f16> for sys::hiprandGenerator_t {
    unsafe fn fill(self, out: *mut half::f16, num: usize) -> Result<(), HiprandError> {
        unsafe { generate::uniform_f16(self, out.cast(), num) }
    }
}

/// Fill a device buffer with normally distributed values of type `T`.
pub trait NormalFill<T> {
    /// # Safety
    ///
    /// `out` must point to `num` writable values for a valid generator.
    unsafe fn fill(self, out: *mut T, num: usize, mean: T, std: T) -> Result<(), HiprandError>;
}

impl NormalFill<f32> for sys::hiprandGenerator_t {
    unsafe fn fill(
        self,
        out: *mut f32,
        num: usize,
        mean: f32,
        std: f32,
    ) -> Result<(), HiprandError> {
        unsafe { generate::normal_f32(self, out, num, mean, std) }
    }
}

impl NormalFill<f64> for sys::hiprandGenerator_t {
    unsafe fn fill(
        self,
        out: *mut f64,
        num: usize,
        mean: f64,
        std: f64,
    ) -> Result<(), HiprandError> {
        unsafe { generate::normal_f64(self, out, num, mean, std) }
    }
}

#[cfg(feature = "f16")]
impl NormalFill<half::f16> for sys::hiprandGenerator_t {
    unsafe fn fill(
        self,
        out: *mut half::f16,
        num: usize,
        mean: half::f16,
        std: half::f16,
    ) -> Result<(), HiprandError> {
        unsafe { generate::normal_f16(self, out.cast(), num, sys_half(mean), sys_half(std)) }
    }
}

/// Fill a device buffer with log-normally distributed values of type `T`.
pub trait LogNormalFill<T> {
    /// # Safety
    ///
    /// `out` must point to `num` writable values for a valid generator.
    unsafe fn fill(self, out: *mut T, num: usize, mean: T, std: T) -> Result<(), HiprandError>;
}

impl LogNormalFill<f32> for sys::hiprandGenerator_t {
    unsafe fn fill(
        self,
        out: *mut f32,
        num: usize,
        mean: f32,
        std: f32,
    ) -> Result<(), HiprandError> {
        unsafe { generate::log_normal_f32(self, out, num, mean, std) }
    }
}

impl LogNormalFill<f64> for sys::hiprandGenerator_t {
    unsafe fn fill(
        self,
        out: *mut f64,
        num: usize,
        mean: f64,
        std: f64,
    ) -> Result<(), HiprandError> {
        unsafe { generate::log_normal_f64(self, out, num, mean, std) }
    }
}

#[cfg(feature = "f16")]
impl LogNormalFill<half::f16> for sys::hiprandGenerator_t {
    unsafe fn fill(
        self,
        out: *mut half::f16,
        num: usize,
        mean: half::f16,
        std: half::f16,
    ) -> Result<(), HiprandError> {
        unsafe { generate::log_normal_f16(self, out.cast(), num, sys_half(mean), sys_half(std)) }
    }
}

/// Fill a device buffer with Poisson-distributed `u32` values.
pub trait PoissonFill<T> {
    /// # Safety
    ///
    /// `out` must point to `num` writable values for a valid generator.
    unsafe fn fill(self, out: *mut T, num: usize, lambda: f64) -> Result<(), HiprandError>;
}

impl PoissonFill<u32> for sys::hiprandGenerator_t {
    unsafe fn fill(self, out: *mut u32, num: usize, lambda: f64) -> Result<(), HiprandError> {
        unsafe { generate::poisson_u32(self, out, num, lambda) }
    }
}

#[cfg(feature = "f16")]
fn sys_half(value: half::f16) -> sys::half {
    sys::half {
        __x: value.to_bits(),
    }
}
