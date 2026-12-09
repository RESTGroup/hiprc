//! [hipFFT](https://rocm.docs.amd.com/projects/hipFFT/en/latest/) bindings.
//!
//! hipFFT is the cuFFT-compatible FFT library layered over rocFFT. The
//! module has the usual three levels:
//!
//! 1. [`safe`] — [`HipFft`] owns a classic plan and its stream.
//! 2. [`result`] — thin `Result` wrappers over the full classic and extended
//!    APIs.
//! 3. [`sys`] — raw bindings generated from the ROCm header snapshots.
//!
//! # Classic API
//!
//! [`HipFft`] covers the cuFFT-shaped subset: [`HipFft::plan_1d`],
//! [`HipFft::plan_2d`], [`HipFft::plan_3d`], [`HipFft::plan_many`], and the
//! `exec_c2c`/`exec_r2c`/`exec_c2r`/`exec_z2z`/`exec_d2z`/`exec_z2d`
//! methods. Transform types come from [`hipfftType`]; directions use
//! [`FftDirection`]. Buffers are [`Complex32`] and [`Complex64`], which match
//! hipFFT's complex layout.
//!
//! ```no_run
//! use hiprc::hip::HipContext;
//! use hiprc::hipfft::{Complex32, FftDirection, HipFft, hipfftType};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let ctx = HipContext::new(0)?;
//! let stream = ctx.default_stream();
//! let fft = HipFft::plan_1d(8, hipfftType::HIPFFT_C2C, 1, stream.clone())?;
//!
//! let mut input = stream.clone_htod(&[Complex32::new(1.0, 0.0); 8])?;
//! let mut output = stream.alloc_zeros::<Complex32>(8)?;
//! fft.exec_c2c(&mut input, &mut output, FftDirection::Forward)?;
//! stream.synchronize()?;
//! # Ok(())
//! # }
//! ```
//!
//! # Extended API
//!
//! `hipfftXt.h` is available at the [`result`] level only: descriptors,
//! callbacks, JIT callbacks, and multi-device plans have caller-managed
//! lifetimes. Descriptor plans are multi-device: `hipfftXtMalloc` rejects a
//! single-device plan with `HIPFFT_INVALID_PLAN` on ROCm 10.2.
//! `hipfftXtSetWorkArea` and `hipfftXtSetJITCallback` are present only on
//! ROCm 10.1 and newer.
//!
//! # Version availability
//!
//! The classic `hipfft.h` declarations are unchanged from ROCm 6.4 through
//! 10.2. The extended additions above are the only ABI-node-gated functions.
//!
//! This module is enabled by the opt-in `hipfft` feature.

pub mod result;
pub mod safe;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use safe::*;
