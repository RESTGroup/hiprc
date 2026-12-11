#![cfg(feature = "roctx")]

//! Tests for the `roctx` module.
//!
//! ROCTX annotations are host-side calls; they need a ROCm install that ships
//! `libroctx64` but no GPU work.
//!
//! DTK's annotation layer is a stub: `roctxRangePush` and `roctxRangeStart`
//! return 0 unconditionally and no nesting depth is tracked. The ROCm
//! depth/range-id semantics are therefore only asserted on ROCm builds. On DTK
//! the calls are still exercised, so a missing symbol or a broken ABI is still
//! caught.

use hiprc::roctx::safe;
use std::ffi::CString;

fn lib_available() -> bool {
    #[cfg(feature = "dynamic-loading")]
    {
        unsafe { hiprc::roctx::sys::is_lib_present() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        true
    }
}

/// Whether this toolkit's ROCTX layer assigns range ids and tracks depth.
fn tracks_ranges() -> bool {
    hiprc::ABI_FAMILY != "dtk"
}

#[test]
fn mark_and_pushed_ranges() {
    if !lib_available() {
        println!("skip: libroctx64 is not installed");
        return;
    }
    safe::mark("hiprc: test mark");
    if !tracks_ranges() {
        // DTK returns 0 for every push/pop; exercise the calls without
        // asserting ROCm's nesting semantics.
        assert!(safe::range_push("outer") >= 0);
        assert!(safe::range_push("inner") >= 0);
        let _ = safe::range_pop();
        let _ = safe::range_pop();
        let _ = safe::range_pop();
        return;
    }
    assert_eq!(safe::range_push("outer"), 0);
    assert_eq!(safe::range_push("inner"), 1);
    assert_eq!(safe::range_pop(), 1);
    assert_eq!(safe::range_pop(), 0);
    assert_eq!(safe::range_pop(), -1);
}

#[test]
fn scoped_range_stops_on_drop() {
    if !lib_available() {
        println!("skip: libroctx64 is not installed");
        return;
    }
    {
        let range = safe::scoped_range("hiprc: scoped");
        if tracks_ranges() {
            assert!(range.id() != 0);
        }
        // Interleave a pushed range; started ranges stop in any order.
        assert!(safe::range_push("pushed") >= 0);
        safe::range_pop();
    }
    // Dropping must have stopped the range; nothing observable to assert
    // beyond "no crash" — ROCTX has no query API.
}

#[test]
fn explicit_stop_and_raw_result_layer() {
    if !lib_available() {
        println!("skip: libroctx64 is not installed");
        return;
    }
    let message = CString::new("hiprc: explicit").unwrap();
    let id = hiprc::roctx::result::range_start(&message);
    if tracks_ranges() {
        assert!(id != 0);
        unsafe { hiprc::roctx::result::range_stop(id) };
    }
    // DTK returns 0 and there is no live range to stop.
    safe::mark("hiprc: after stop");
}
