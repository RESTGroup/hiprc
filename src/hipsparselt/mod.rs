//! [hipSPARSELt](https://rocm.docs.amd.com/projects/hipSPARSELt/en/latest/)
//! bindings: structured sparse matrix multiplication.
//!
//! The module has the usual levels, limited to `sys` + `result` — hipSPARSELt
//! has no cudarc counterpart, and descriptor/plan/algorithm lifetimes stay
//! with the caller:
//!
//! 1. [`result`] — thin `Result` wrappers over handle, descriptors, plan,
//!    compression, and matmul entry points.
//! 2. [`sys`] — raw bindings generated from the ROCm header snapshots.
//!
//! The header reuses `hipsparse` enums for operands and layout; those types
//! are emitted into this module's [`sys`] until a dedicated `hipsparse`
//! module takes ownership.
//!
//! This module is enabled by the opt-in `hipsparselt` feature and depends on
//! `hip`.

pub mod result;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;
