//! [hipSPARSE](https://rocm.docs.amd.com/projects/hipSPARSE/en/latest/)
//! bindings: sparse linear algebra.
//!
//! The module has the usual levels, limited by tier like cudarc's `cusparse`:
//!
//! 1. [`result`] — generated thin `Result` wrappers over the full surface.
//! 2. [`sys`] — raw bindings generated from the ROCm header snapshots.
//!
//! There is no `safe` layer, matching cudarc. This module is enabled by the
//! opt-in `hipsparse` feature and depends on `hip`.

pub mod result;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;
