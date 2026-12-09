//! [hipTensor](https://rocm.docs.amd.com/projects/hipTensor/en/latest/)
//! bindings.
//!
//! hipTensor is the cuTENSOR-compatible tensor algebra library. The module
//! has the usual levels, limited by tier like cudarc's `cutensor`:
//!
//! 1. [`result`] — thin `Result` wrappers over the descriptor/plan/execute
//!    pipeline.
//! 2. [`sys`] — raw bindings generated from the ROCm header snapshots.
//!
//! There is no `safe` layer: descriptor, plan, and callback lifetimes stay
//! with the caller, matching cudarc's `cutensor` tier.
//!
//! # Version availability
//!
//! hipTensor ships a C API from ROCm 7.2 (hipTensor 2.2.0) only; enabling the
//! `hiptensor` feature with `rocm-06040` or `rocm-07000` is a build error.
//! Trinary contraction entry points gate to `rocm-07140` (hipTensor 2.3.0).
//! The `hiptensorLogger*` family is bound in [`sys`] but not wrapped in
//! [`result`]: it carries no tensor semantics.

pub mod result;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use result::*;
