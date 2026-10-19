//! hipRTC wrappers in three levels.
//!
//! Compilation targets one AMDGPU architecture; [`safe::compile`] detects it
//! from the current device. The resulting [`crate::hip::safe::CodeObject`] is
//! loaded with [`crate::hip::HipContext::load_module`].

pub mod result;
pub mod safe;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use safe::*;
