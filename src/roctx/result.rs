//! Thin wrappers over [`crate::roctx::sys`].
//!
//! ROCTX entry points return no status codes, so these wrappers are plain
//! functions rather than `Result`-returning ones; they exist so callers can
//! work at the wrapper tier without touching [`sys`] directly.

use super::sys;
use core::ffi::CStr;

/// Marks an instantaneous event with `message`.
pub fn mark(message: &CStr) {
    unsafe { sys::roctxMarkA(message.as_ptr()) }
}

/// Pushes a nested range onto the annotation stack and returns its nesting
/// level.
///
/// Every push must be balanced by [`range_pop`], or by dropping a
/// [`crate::roctx::safe::Range`] guard.
pub fn range_push(message: &CStr) -> i32 {
    unsafe { sys::roctxRangePushA(message.as_ptr()) }
}

/// Pops the innermost pushed range and returns its nesting level, or `-1`
/// when the stack is empty.
pub fn range_pop() -> i32 {
    unsafe { sys::roctxRangePop() }
}

/// Starts a range identified by `message` and returns its id; stop it with
/// [`range_stop`], in any nesting order.
///
/// # Safety
///
/// `id` must not have been stopped already.
pub unsafe fn range_start(message: &CStr) -> sys::roctx_range_id_t {
    unsafe { sys::roctxRangeStartA(message.as_ptr()) }
}

/// Stops a range started by [`range_start`].
///
/// # Safety
///
/// `id` must not have been stopped already.
pub unsafe fn range_stop(id: sys::roctx_range_id_t) {
    unsafe { sys::roctxRangeStop(id) }
}
