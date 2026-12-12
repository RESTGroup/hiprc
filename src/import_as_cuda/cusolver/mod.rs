//! `cudarc::cusolver`: `hipsolver` under cudarc's names.

pub mod result;
pub mod safe;
pub mod sys;
pub use safe::*;

/// Returns the loaded hipSOLVER shared library (cudarc's `cusolver::culib`).
#[cfg(feature = "dynamic-loading")]
pub fn culib() -> &'static ::libloading::Library {
    unsafe { crate::hipsolver::sys::lib() }
}

/// Returns whether the hipSOLVER shared library can be loaded.
#[cfg(feature = "dynamic-loading")]
pub fn is_culib_present() -> bool {
    unsafe { crate::hipsolver::sys::is_lib_present() }
}
