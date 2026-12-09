//! [hipFile](https://rocm.docs.amd.com/projects/hipFILE/en/latest/) bindings:
//! GPU-initiated file IO.
//!
//! The module has the usual levels, limited by tier like cudarc's `cufile`:
//!
//! 1. [`result`] — thin `Result` wrappers over driver, handle, buffer,
//!    stream registration, sync/async read-write, and batch-IO entry points.
//! 2. [`sys`] — raw bindings generated from the ROCm header snapshots.
//!
//! There is no `safe` layer: descriptor, handle, and batch lifetimes stay
//! with the caller.
//!
//! # Version availability
//!
//! hipFile ships from ROCm 7.14 only (Radeon channels; mainline repositories
//! carry no packages). Enabling the `hipfile` feature with an older ABI node
//! is a build error.
//!
//! This module is enabled by the opt-in `hipfile` feature and depends on
//! `hip`.

pub mod result;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;
