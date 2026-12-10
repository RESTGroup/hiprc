#![cfg(feature = "hipfile")]

//! CPU tests for the `hipfile` module.
//!
//! These need `libhipfile` present but do not require a GPU IO driver: the
//! driver-open path is asserted to fail cleanly when the driver is absent.

use hiprc::hipfile::result as rt;

#[test]
fn version_and_error_strings() {
    let (major, minor, _patch) = rt::version().expect("version");
    assert!((major, minor) >= (0, 6), "hipFile {major}.{minor}");

    let error =
        rt::HipfileError::from_status(hiprc::hipfile::sys::hipFileOpError_t::hipFileIONotSupported);
    assert!(!error.description().is_empty());
}

#[test]
fn driver_open_fails_cleanly_without_gpu_io_driver() {
    // The local install has no GPU IO driver; the driver must report that
    // rather than crash. On machines with the driver this assertion is
    // skipped by the early-return.
    match rt::driver_open() {
        Ok(()) => {
            // A driver is present; clean up.
            rt::driver_close().expect("driver close");
        }
        Err(error) => {
            assert!(
                error.description().to_ascii_lowercase().contains("driver")
                    || error.err != hiprc::hipfile::sys::hipFileOpError_t::hipFileSuccess,
                "unexpected driver-open failure: {error:?}"
            );
        }
    }
    assert_eq!(rt::use_count(), 0, "use count must return to zero");
}
