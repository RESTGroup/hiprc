//! `cudarc::nvrtc`: `hiprtc` under cudarc's names.
//!
//! `sys` aliases follow AMD's HIPIFY table; `result` and `safe` provide
//! cudarc-shaped adapters over `hiprtc`.

pub mod result;
pub mod safe;
pub mod sys;
pub use safe::*;
