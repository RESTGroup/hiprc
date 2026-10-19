//! HIP runtime wrappers in three levels.
//!
//! - [`safe`] — device-bound ownership: [`HipContext`], [`HipStream`],
//!   [`HipSlice`], modules, graphs, and unified memory.
//! - [`result`] — thin `Result` wrappers over [`sys`].
//! - [`sys`] — raw FFI bindings with dynamic-loading adapters.
//!
//! # Example
//!
//! ```no_run
//! use hiprc::hip::{HipContext, LaunchConfig};
//!
//! let ctx = HipContext::new(0).unwrap();
//! let stream = ctx.default_stream();
//! let a = stream.clone_htod(&[1.0f32, 2.0, 3.0]).unwrap();
//! let host = stream.clone_dtoh(&a).unwrap();
//! assert_eq!(host, [1.0, 2.0, 3.0]);
//! ```

pub mod result;
pub mod safe;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use safe::*;
