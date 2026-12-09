//! Safe ROCTX annotation helpers.
//!
//! Mirrors cudarc's `nvtx` safe surface for the entry points ROCTX has:
//! [`mark`], [`range_push`]/[`range_pop`], the RAII [`Range`] guard, and
//! [`scoped_range`]. ROCTX has no event-attributes API, so cudarc's
//! `Event`/`Payload` machinery has no counterpart here.

use super::result;
use super::sys;
use std::ffi::CString;

/// Marks an instantaneous event with `message`.
pub fn mark(message: impl AsRef<str>) {
    let Ok(message) = CString::new(message.as_ref()) else {
        return;
    };
    result::mark(&message);
}

/// Pushes a nested range onto the annotation stack.
///
/// The return value is the nesting level; every push must be balanced by
/// [`range_pop`], or by dropping a [`Range`] guard.
pub fn range_push(message: impl AsRef<str>) -> i32 {
    let Ok(message) = CString::new(message.as_ref()) else {
        return -1;
    };
    result::range_push(&message)
}

/// Pops the innermost pushed range; returns `-1` when the stack is empty.
pub fn range_pop() -> i32 {
    result::range_pop()
}

/// A ROCTX range that is stopped when dropped.
///
/// Created by [`scoped_range`] or [`Range::new`]. Unlike pushed ranges,
/// started ranges stop in any order, which makes the guard safe to hold
/// across interleaved scopes. Range ids are process-wide, so the guard may
/// move between threads before it stops the range.
#[derive(Debug)]
pub struct Range {
    id: sys::roctx_range_id_t,
}

impl Range {
    /// Starts a range that stops when the guard drops.
    pub fn new(message: impl AsRef<str>) -> Self {
        let id = CString::new(message.as_ref())
            .map(|message| unsafe { result::range_start(&message) })
            .unwrap_or(0);
        Self { id }
    }

    /// The raw range id.
    #[must_use]
    pub fn id(&self) -> sys::roctx_range_id_t {
        self.id
    }

    /// Stops the range now instead of at drop.
    pub fn stop(self) {
        self.stop_inner();
    }

    fn stop_inner(self) {
        if self.id != 0 {
            unsafe { result::range_stop(self.id) };
        }
        core::mem::forget(self);
    }
}

impl Drop for Range {
    fn drop(&mut self) {
        if self.id != 0 {
            unsafe { result::range_stop(self.id) };
        }
    }
}

/// Starts a [`Range`] that stops when the returned guard drops.
pub fn scoped_range(message: impl AsRef<str>) -> Range {
    Range::new(message)
}
