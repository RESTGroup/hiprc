//! [hipSOLVER](https://rocm.docs.amd.com/projects/hipSOLVER/en/latest/)
//! bindings: dense and sparse solvers and eigensolvers.
//!
//! The module has the usual levels, limited by tier like cudarc's `cusolver`:
//!
//! 1. [`safe`] — thin handle wrappers only; the routine surface stays at the
//!    [`result`] level, where workspace-query idioms keep caller control.
//! 2. [`result`] — thin `Result` wrappers over the full dense, dense-64,
//!    refactor, and sparse surfaces.
//! 3. [`sys`] — raw bindings generated from the ROCm header snapshots.
//!
//! This module is enabled by the opt-in `hipsolver` feature and depends on
//! `hip`.

pub mod result;
pub mod safe;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use safe::*;
