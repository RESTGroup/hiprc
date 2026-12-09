//! [RCCL](https://rocm.docs.amd.com/projects/rccl/en/latest/) bindings: the
//! AMD collective-communications library, a NCCL-compatible API.
//!
//! The module has the usual three levels:
//!
//! 1. [`safe`] — [`Comm`] rank communicator with the collective operations.
//! 2. [`result`] — thin `Result` wrappers over [`sys`].
//! 3. [`sys`] — raw bindings generated from the ROCm header snapshots.
//!
//! # Header availability
//!
//! Bindings are generated from the mainline `rccl-dev` snapshots (ROCm 6.4
//! through 7.2); the Radeon channels ship no rccl headers, so items
//! introduced into the RCCL header after 7.2 are not bound. RCCL keeps the
//! NCCL 2.x ABI, so the bound surface applies to every supported release.
//!
//! This module is enabled by the opt-in `rccl` feature and depends on `hip`.

pub mod result;
pub mod safe;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use safe::*;
