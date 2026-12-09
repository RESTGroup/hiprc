//! [ROCTX](https://rocm.docs.amd.com/projects/rocprofiler/en/latest/)
//! bindings: the AMD code-annotation API.
//!
//! The module has the usual three levels:
//!
//! 1. [`safe`] — `mark`, `range_push`/`range_pop`, and the [`Range`] guard.
//! 2. [`result`] — thin wrappers over the raw entry points (they carry no
//!    status codes).
//! 3. [`sys`] — raw bindings generated from the ROCm header snapshots.
//!
//! The legacy `roctracer/roctx.h` surface is identical from ROCm 6.4 through
//! 10.2 and is served by `libroctx64`; the newer
//! `rocprofiler-sdk-roctx` additions (profiler pause/resume, naming) are out
//! of scope for now. This module is enabled by the opt-in `roctx` feature and
//! has no dependency on the `hip` feature.

pub mod result;
pub mod safe;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use safe::*;
