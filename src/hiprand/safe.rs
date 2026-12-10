//! Safe hipRAND generator and fill traits.
//!
//! [`HipRand`] owns a GPU generator and the [`HipStream`] it launches on. It
//! fills [`HipSlice`](crate::hip::HipSlice) and
//! [`HipViewMut`](crate::hip::HipViewMut) through the [`DevicePtrMut`] trait.
//!
//! Host generators created by
//! [`create_generator_host`](super::result::create_generator_host) are raw
//! result-level API only; they write to host memory and do not fit the
//! device-buffer fill interface.

use super::{result, sys};
use crate::hip::result::HipError;
use crate::hip::safe::{DevicePtrMut, HipContext, HipStream};
use std::sync::Arc;

/// Host-side RNG that fills device buffers with random values.
///
/// The three distributions are:
/// 1. Uniform - [`HipRand::fill_with_uniform`]
/// 2. Normal - [`HipRand::fill_with_normal`]
/// 3. Log-normal - [`HipRand::fill_with_log_normal`]
///
/// Poisson-distributed `u32` output uses [`HipRand::fill_with_poisson`].
pub struct HipRand {
    pub(crate) generator: sys::hiprandGenerator_t,
    pub(crate) stream: Arc<HipStream>,
}

impl HipRand {
    /// Creates the default pseudo-random generator and seeds it with `seed`.
    pub fn new(seed: u64, stream: Arc<HipStream>) -> result::HiprandResult<Self> {
        Self::new_with_type(
            seed,
            sys::hiprandRngType_t::HIPRAND_RNG_PSEUDO_DEFAULT,
            stream,
        )
    }

    /// Creates a generator of type `rng_type` and seeds it with `seed`.
    pub fn new_with_type(
        seed: u64,
        rng_type: sys::hiprandRngType_t,
        stream: Arc<HipStream>,
    ) -> result::HiprandResult<Self> {
        let ctx = stream.context();
        ctx.record_err(ctx.bind_to_thread());

        let generator = result::create_generator(rng_type)?;
        let initialized = unsafe {
            result::set_stream(generator, stream.hip_stream().cast())
                .and_then(|()| result::set_seed(generator, seed))
        };
        if let Err(error) = initialized {
            if let Err(destroy_error) = unsafe { result::destroy_generator(generator) } {
                defer_error(ctx, Err(destroy_error));
            }
            return Err(error);
        }
        Ok(Self { generator, stream })
    }

    /// The raw generator handle.
    pub fn generator(&self) -> sys::hiprandGenerator_t {
        self.generator
    }

    /// The stream this generator launches on.
    pub fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }

    /// Re-seeds the generator.
    pub fn set_seed(&mut self, seed: u64) -> result::HiprandResult<()> {
        self.bind_device();
        unsafe { result::set_seed(self.generator, seed) }
    }

    /// Sets the generator's absolute offset.
    pub fn set_offset(&mut self, offset: u64) -> result::HiprandResult<()> {
        self.bind_device();
        unsafe { result::set_offset(self.generator, offset) }
    }

    /// Sets the ordering of the generated sequence.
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
    pub fn set_ordering(&mut self, ordering: sys::hiprandOrdering_t) -> result::HiprandResult<()> {
        self.bind_device();
        unsafe { result::set_ordering(self.generator, ordering) }
    }

    /// Sets the number of dimensions of a quasi-random generator.
    pub fn set_quasi_random_generator_dimensions(
        &mut self,
        dimensions: u32,
    ) -> result::HiprandResult<()> {
        self.bind_device();
        unsafe { result::set_quasi_random_generator_dimensions(self.generator, dimensions) }
    }

    /// Initializes the generator state explicitly.
    pub fn generate_seeds(&mut self) -> result::HiprandResult<()> {
        self.bind_device();
        unsafe { result::generate_seeds(self.generator) }
    }

    fn bind_device(&self) {
        let ctx = self.stream.context();
        ctx.record_err(ctx.bind_to_thread());
    }

    /// Switches the launch stream.
    ///
    /// # Safety
    ///
    /// Work previously queued by this generator on the old stream must be
    /// synchronized before the generator is used on the new stream.
    pub unsafe fn set_stream(&mut self, stream: Arc<HipStream>) -> result::HiprandResult<()> {
        let ctx = stream.context();
        ctx.record_err(ctx.bind_to_thread());
        self.stream = stream;
        unsafe { result::set_stream(self.generator, self.stream.hip_stream().cast()) }
    }

    /// Fills `dst` with uniformly distributed values.
    ///
    /// Floating-point outputs lie in `(0, 1]`; integer outputs cover their
    /// full range.
    pub fn fill_with_uniform<T, Dst: DevicePtrMut<T>>(
        &self,
        dst: &mut Dst,
    ) -> result::HiprandResult<()>
    where
        sys::hiprandGenerator_t: result::UniformFill<T>,
    {
        self.bind_device();
        let num = dst.len();
        let (ptr, _record) = dst.device_ptr_mut(&self.stream);
        unsafe { result::UniformFill::fill(self.generator, ptr.cast(), num) }
    }

    /// Fills `dst` with normally distributed values.
    pub fn fill_with_normal<T, Dst: DevicePtrMut<T>>(
        &self,
        dst: &mut Dst,
        mean: T,
        std: T,
    ) -> result::HiprandResult<()>
    where
        sys::hiprandGenerator_t: result::NormalFill<T>,
    {
        self.bind_device();
        let num = dst.len();
        let (ptr, _record) = dst.device_ptr_mut(&self.stream);
        unsafe { result::NormalFill::fill(self.generator, ptr.cast(), num, mean, std) }
    }

    /// Fills `dst` with log-normally distributed values.
    pub fn fill_with_log_normal<T, Dst: DevicePtrMut<T>>(
        &self,
        dst: &mut Dst,
        mean: T,
        std: T,
    ) -> result::HiprandResult<()>
    where
        sys::hiprandGenerator_t: result::LogNormalFill<T>,
    {
        self.bind_device();
        let num = dst.len();
        let (ptr, _record) = dst.device_ptr_mut(&self.stream);
        unsafe { result::LogNormalFill::fill(self.generator, ptr.cast(), num, mean, std) }
    }

    /// Fills `dst` with Poisson-distributed `u32` values.
    pub fn fill_with_poisson<Dst: DevicePtrMut<u32>>(
        &self,
        dst: &mut Dst,
        lambda: f64,
    ) -> result::HiprandResult<()> {
        self.bind_device();
        let num = dst.len();
        let (ptr, _record) = dst.device_ptr_mut(&self.stream);
        unsafe { result::PoissonFill::fill(self.generator, ptr.cast(), num, lambda) }
    }

    /// Fills `dst` from `distribution`.
    pub fn fill<T, Dst, D>(&self, dst: &mut Dst, distribution: &D) -> result::HiprandResult<()>
    where
        Dst: DevicePtrMut<T>,
        D: Rng<T>,
    {
        distribution.fill(self, dst)
    }
}

impl Drop for HipRand {
    fn drop(&mut self) {
        let generator = std::mem::replace(&mut self.generator, std::ptr::null_mut());
        if generator.is_null() {
            return;
        }
        let ctx = self.stream.context();
        ctx.record_err(ctx.bind_to_thread());
        defer_error(ctx, unsafe { result::destroy_generator(generator) });
    }
}

/// A distribution selector for [`HipRand::fill`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Distributions<T> {
    /// Uniform: floats in `(0, 1]`, integers over their full range.
    Uniform,
    /// Normal distribution with the given mean and standard deviation.
    Normal {
        /// Distribution mean.
        mean: T,
        /// Distribution standard deviation.
        std: T,
    },
    /// Log-normal distribution with the given mean and standard deviation.
    LogNormal {
        /// Distribution mean.
        mean: T,
        /// Distribution standard deviation.
        std: T,
    },
}

/// A distribution that can fill a device buffer of type `T`.
pub trait Rng<T> {
    /// Fills `dst` with samples of this distribution.
    fn fill<Dst: DevicePtrMut<T>>(&self, rng: &HipRand, dst: &mut Dst)
    -> result::HiprandResult<()>;
}

impl<T: Copy> Rng<T> for Distributions<T>
where
    sys::hiprandGenerator_t:
        result::UniformFill<T> + result::NormalFill<T> + result::LogNormalFill<T>,
{
    fn fill<Dst: DevicePtrMut<T>>(
        &self,
        rng: &HipRand,
        dst: &mut Dst,
    ) -> result::HiprandResult<()> {
        match *self {
            Distributions::Uniform => rng.fill_with_uniform(dst),
            Distributions::Normal { mean, std } => rng.fill_with_normal(dst, mean, std),
            Distributions::LogNormal { mean, std } => rng.fill_with_log_normal(dst, mean, std),
        }
    }
}

/// Defers a hipRAND error through the stream's context.
///
/// [`HipContext::record_err`] takes a [`HipError`], so the status is mapped to
/// the closest HIP error code. Drop paths must not panic.
fn defer_error(ctx: &HipContext, result: result::HiprandResult<()>) {
    if let Err(error) = result {
        ctx.record_err::<()>(Err(HipError(hip_status(error.0))));
    }
}

fn hip_status(status: sys::hiprandStatus_t) -> crate::hip::sys::hipError_t {
    use crate::hip::sys::hipError_t;
    use sys::hiprandStatus_t::*;
    match status {
        HIPRAND_STATUS_SUCCESS => hipError_t::hipSuccess,
        HIPRAND_STATUS_NOT_INITIALIZED => hipError_t::hipErrorNotInitialized,
        HIPRAND_STATUS_ALLOCATION_FAILED => hipError_t::hipErrorOutOfMemory,
        HIPRAND_STATUS_TYPE_ERROR
        | HIPRAND_STATUS_OUT_OF_RANGE
        | HIPRAND_STATUS_LENGTH_NOT_MULTIPLE
        | HIPRAND_STATUS_DOUBLE_PRECISION_REQUIRED => hipError_t::hipErrorInvalidValue,
        HIPRAND_STATUS_LAUNCH_FAILURE => hipError_t::hipErrorLaunchFailure,
        HIPRAND_STATUS_PREEXISTING_FAILURE => hipError_t::hipErrorPriorLaunchFailure,
        HIPRAND_STATUS_INITIALIZATION_FAILED => hipError_t::hipErrorNotInitialized,
        HIPRAND_STATUS_ARCH_MISMATCH => hipError_t::hipErrorNoBinaryForGpu,
        HIPRAND_STATUS_INTERNAL_ERROR => hipError_t::hipErrorUnknown,
        HIPRAND_STATUS_NOT_IMPLEMENTED => hipError_t::hipErrorNotSupported,
        HIPRAND_STATUS_VERSION_MISMATCH => hipError_t::hipErrorInvalidImage,
    }
}
