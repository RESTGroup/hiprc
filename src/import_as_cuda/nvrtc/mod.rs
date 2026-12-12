//! `cudarc::nvrtc`: `hiprtc` under cudarc's names.
//!
//! `sys` aliases follow AMD's HIPIFY table; `result` and `safe` provide
//! cudarc-shaped adapters over `hiprtc`.

pub mod result;
pub mod safe;
pub mod sys;
pub use safe::*;

/// Returns whether the hipRTC shared library can be loaded.
#[cfg(feature = "dynamic-loading")]
pub fn is_culib_present() -> bool {
    unsafe { sys::is_culib_present() }
}
