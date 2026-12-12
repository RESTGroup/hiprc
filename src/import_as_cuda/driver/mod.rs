//! `cudarc::driver`: `hip` under cudarc's driver API names.

pub mod result;
pub mod safe;
pub mod sys;
pub use safe::*;
