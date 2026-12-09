//! hipFFT bindings.
//!
//! [`sys`] is generated from the ROCm header snapshots and covers both the
//! cuFFT-compatible API in `hipfft.h` and the extended API in `hipfftXt.h`.

#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;
