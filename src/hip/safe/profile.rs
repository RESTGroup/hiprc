//! Profiler control.

use crate::hip::result::HipError;
use crate::hip::sys;

/// Starts profiling on creation and stops it on drop.
#[derive(Default)]
pub struct Profiler;

impl Profiler {
    /// Enables profile collection by the active profiling tool.
    pub fn new() -> Result<Self, HipError> {
        profiler_start()?;
        Ok(Self {})
    }
}

impl Drop for Profiler {
    fn drop(&mut self) {
        profiler_stop().ok();
    }
}

/// Enables profile collection by the active profiling tool.
///
/// For an RAII wrapper, see [`Profiler`].
pub fn profiler_start() -> Result<(), HipError> {
    HipError(unsafe { sys::hipProfilerStart() }).result()
}

/// Disables profile collection by the active profiling tool.
pub fn profiler_stop() -> Result<(), HipError> {
    HipError(unsafe { sys::hipProfilerStop() }).result()
}
