//! Grouped GEMM.
//!
//! hipBLAS exposes no grouped-batched entry point, so this layer issues one
//! `hipblasGemmEx` call per problem while preserving cuBLAS's grouped
//! configuration shape.

use super::{result, result::HipblasError, sys};
use crate::hip::{DevicePtr, DevicePtrMut};
use crate::hipblas::HipBlas;
use crate::types::DeviceRepr;
use core::ffi::{c_int, c_void};
use std::vec::Vec;

/// Element type accepted by [`GroupedGemm`].
pub trait GroupedGemmDtype: DeviceRepr {
    /// Type of the `alpha` and `beta` scalars.
    type ComputeType: DeviceRepr + Copy;

    /// The hipBLAS data type.
    fn data_type() -> sys::hipDataType;

    /// The hipBLAS compute type.
    fn compute_type() -> sys::hipblasComputeType_t;
}

impl GroupedGemmDtype for f32 {
    type ComputeType = f32;

    fn data_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_32F
    }

    fn compute_type() -> sys::hipblasComputeType_t {
        sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F
    }
}

impl GroupedGemmDtype for f64 {
    type ComputeType = f64;

    fn data_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_64F
    }

    fn compute_type() -> sys::hipblasComputeType_t {
        sys::hipblasComputeType_t::HIPBLAS_COMPUTE_64F
    }
}

#[cfg(feature = "f16")]
impl GroupedGemmDtype for half::f16 {
    type ComputeType = f32;

    fn data_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_16F
    }

    fn compute_type() -> sys::hipblasComputeType_t {
        sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F
    }
}

#[cfg(feature = "f16")]
impl GroupedGemmDtype for half::bf16 {
    type ComputeType = f32;

    fn data_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_16BF
    }

    fn compute_type() -> sys::hipblasComputeType_t {
        sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F
    }
}

/// Grouped GEMM configuration. Every vector has one entry per group; the
/// `problem_sizes` vector gives the number of problems in each group.
pub struct GroupedGemmConfig<T: GroupedGemmDtype> {
    /// Transpose mode of `B` for each group.
    pub transbs: Vec<sys::hipblasOperation_t>,
    /// Transpose mode of `A` for each group.
    pub transas: Vec<sys::hipblasOperation_t>,
    /// `m` for each group.
    pub ms: Vec<usize>,
    /// `n` for each group.
    pub ns: Vec<usize>,
    /// `k` for each group.
    pub ks: Vec<usize>,
    /// `alpha` for each group.
    pub alphas: Vec<T::ComputeType>,
    /// `beta` for each group.
    pub betas: Vec<T::ComputeType>,
    /// Leading dimension of `A` for each group.
    pub ldas: Vec<usize>,
    /// Leading dimension of `B` for each group.
    pub ldbs: Vec<usize>,
    /// Leading dimension of `C` for each group.
    pub ldcs: Vec<usize>,
    /// Number of problems in each group.
    pub problem_sizes: Vec<usize>,
}

impl<T: GroupedGemmDtype> GroupedGemmConfig<T> {
    /// Total number of problems across all groups.
    pub fn problem_count(&self) -> usize {
        self.problem_sizes.iter().sum()
    }

    /// Number of groups.
    pub fn group_count(&self) -> usize {
        self.problem_sizes.len()
    }

    /// Panics if the per-group vectors do not all have the same length.
    pub fn validate(&self) {
        let group_count = self.group_count();
        assert_eq!(self.transbs.len(), group_count);
        assert_eq!(self.transas.len(), group_count);
        assert_eq!(self.ms.len(), group_count);
        assert_eq!(self.ns.len(), group_count);
        assert_eq!(self.ks.len(), group_count);
        assert_eq!(self.alphas.len(), group_count);
        assert_eq!(self.betas.len(), group_count);
        assert_eq!(self.ldas.len(), group_count);
        assert_eq!(self.ldbs.len(), group_count);
        assert_eq!(self.ldcs.len(), group_count);
    }
}

/// Grouped matrix-matrix multiplication.
pub trait GroupedGemm<T: GroupedGemmDtype> {
    /// Multiplies each problem's `A` and `B` into its `C`.
    ///
    /// # Safety
    ///
    /// Slices must be correctly sized for the configured dimensions, and the
    /// per-problem slice lists must match [`GroupedGemmConfig::problem_count`].
    unsafe fn grouped_gemm<A: DevicePtr<T>, B: DevicePtr<T>, C: DevicePtrMut<T>>(
        &self,
        config: GroupedGemmConfig<T>,
        a_slices: &[&A],
        b_slices: &[&B],
        c_slices: &mut [&mut C],
    ) -> Result<(), HipblasError>;
}

impl<T: GroupedGemmDtype> GroupedGemm<T> for HipBlas {
    unsafe fn grouped_gemm<A: DevicePtr<T>, B: DevicePtr<T>, C: DevicePtrMut<T>>(
        &self,
        config: GroupedGemmConfig<T>,
        a_slices: &[&A],
        b_slices: &[&B],
        c_slices: &mut [&mut C],
    ) -> Result<(), HipblasError> {
        config.validate();
        assert_eq!(a_slices.len(), config.problem_count());
        assert_eq!(b_slices.len(), config.problem_count());
        assert_eq!(c_slices.len(), config.problem_count());

        let group_of_problem: Vec<usize> = config
            .problem_sizes
            .iter()
            .enumerate()
            .flat_map(|(group, &count)| std::iter::repeat_n(group, count))
            .collect();

        for (problem, &group) in group_of_problem.iter().enumerate() {
            let alpha = config.alphas[group];
            let beta = config.betas[group];
            let (a, _record_a) = a_slices[problem].device_ptr(&self.stream);
            let (b, _record_b) = b_slices[problem].device_ptr(&self.stream);
            let (c, _record_c) = c_slices[problem].device_ptr_mut(&self.stream);
            unsafe {
                result::gemm_ex(
                    self.handle,
                    config.transas[group],
                    config.transbs[group],
                    config.ms[group] as c_int,
                    config.ns[group] as c_int,
                    config.ks[group] as c_int,
                    (&alpha) as *const T::ComputeType as *const c_void,
                    a as *const c_void,
                    T::data_type(),
                    config.ldas[group] as c_int,
                    b as *const c_void,
                    T::data_type(),
                    config.ldbs[group] as c_int,
                    (&beta) as *const T::ComputeType as *const c_void,
                    c,
                    T::data_type(),
                    config.ldcs[group] as c_int,
                    T::compute_type(),
                    sys::hipblasGemmAlgo_t::HIPBLAS_GEMM_DEFAULT,
                )?;
            }
        }
        Ok(())
    }
}
