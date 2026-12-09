//! [rocprofiler-sdk](https://rocm.docs.amd.com/projects/rocprofiler-sdk/en/latest/)
//! bindings: the profiling and tracing SDK (ROCm 7.14+).
//!
//! The module has the generated [`result`] level and [`sys`] raw bindings.
//! The SDK's context/buffer/callback model has no cudarc counterpart; a
//! safe layer needs its own design.
//!
//! Enabled by the opt-in `rocprofiler` feature (no `hip` dependency: the
//! SDK is process-level instrumentation, not HIP-device work).

pub mod result;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;
