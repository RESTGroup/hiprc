//! [MIOpen](https://rocm.docs.amd.com/projects/MIOpen/en/latest/) bindings:
//! AMD's deep-learning primitive library (the cuDNN counterpart).
//!
//! The module has the generated [`result`] level and [`sys`] raw bindings.
//! cudarc's cudnn is sys + result with a curated safe layer; MIOpen's API
//! diverges from cuDNN enough that a safe layer needs its own design — the
//! generated surface lands first.
//!
//! Enabled by the opt-in `miopen` feature and depends on `hip`.

pub mod result;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;
