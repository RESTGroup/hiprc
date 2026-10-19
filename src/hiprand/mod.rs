//! [HipRand] safe bindings around [hipRAND](https://rocm.docs.amd.com/projects/hipRAND/en/latest/).
//!
//! Instantiate with [`HipRand::new`], then fill existing
//! [`HipSlice`](crate::hip::HipSlice) or
//! [`HipViewMut`](crate::hip::HipViewMut) buffers with one of:
//!
//! 1. Uniform - [`HipRand::fill_with_uniform`]
//! 2. Normal - [`HipRand::fill_with_normal`]
//! 3. Log-normal - [`HipRand::fill_with_log_normal`]
//!
//! `f32` and `f64` are always supported. With the `f16` feature,
//! `half::f16` is supported for uniform, normal, and log-normal
//! distributions. hipRAND has no bfloat16 generation entry points, so
//! `half::bf16` is not supported.

pub mod result;
pub mod safe;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use safe::*;
