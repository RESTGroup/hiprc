//! [HipBlas] wraps the [hipBLAS API](https://rocm.docs.amd.com/projects/hipBLAS/en/latest/).
//!
//! To use:
//!
//! 1. Instantiate a [`HipBlas`] handle with [`HipBlas::new`].
//! 2. Choose your operation: the [`Gemm`], [`Gemv`], [`Asum`], and
//!    [`GroupedGemm`] traits, which [`HipBlas`] implements.
//! 3. f16/bf16/f32/f64 are supported at the trait level with the `f16`
//!    feature; f32/f64 are always available.
//! 4. Instantiate the corresponding config: [`GemmConfig`],
//!    [`StridedBatchedConfig`], [`GemvConfig`], [`AsumConfig`], or
//!    [`GroupedGemmConfig`].
//! 5. Call [`HipBlas::gemm`](Gemm::gemm), [`HipBlas::gemv`](Gemv::gemv), or
//!    [`HipBlas::asum`](Asum::asum).
//!
//! All operations accept [`DevicePtr`](crate::hip::DevicePtr) and
//! [`DevicePtrMut`](crate::hip::DevicePtrMut), so
//! [`HipSlice`](crate::hip::HipSlice), [`HipView`](crate::hip::HipView), and
//! [`HipViewMut`](crate::hip::HipViewMut) all work.

pub mod result;
pub mod safe;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use safe::*;
