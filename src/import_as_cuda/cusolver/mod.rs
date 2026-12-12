//! `cudarc::cusolver`: `hipsolver` under cudarc's names.

pub mod result;
pub mod safe;
pub mod sys;
pub use safe::*;
