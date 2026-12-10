#![cfg(feature = "hipfile")]

//! CPU tests for the `hipfile` module.
//!
//! These need `libhipfile` present but do not require a GPU IO driver: the
//! driver-open path is asserted to fail cleanly when the driver is absent.

use hiprc::hipfile::result as rt;

fn lib_available() -> bool {
    #[cfg(feature = "dynamic-loading")]
    {
        unsafe { hiprc::hipfile::sys::is_lib_present() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        true
    }
}

#[test]
fn version_and_error_strings() {
    if !lib_available() {
        println!("skip: libhipfile is not installed");
        return;
    }
    let (major, minor, _patch) = rt::version().expect("version");
    assert!((major, minor) >= (0, 6), "hipFile {major}.{minor}");

    let error =
        rt::HipfileError::from_status(hiprc::hipfile::sys::hipFileOpError_t::hipFileIONotSupported);
    assert!(!error.description().is_empty());
}

#[test]
fn driver_open_fails_cleanly_without_gpu_io_driver() {
    if !lib_available() {
        println!("skip: libhipfile is not installed");
        return;
    }
    // The driver must either open or report a driver/IO-specific failure;
    // any other error indicates a broken binding.
    match rt::driver_open() {
        Ok(()) => {
            // A driver is present; clean up.
            rt::driver_close().expect("driver close");
        }
        Err(error) => {
            use hiprc::hipfile::sys::hipFileOpError_t::{
                hipFileDeviceNotFound, hipFileDriverError, hipFileDriverNotInitialized,
                hipFileDriverSetupError, hipFileHipDriverError, hipFileIODisabled,
                hipFileIONotSupported, hipFilePlatformNotSupported,
            };
            assert!(
                matches!(
                    error.err,
                    hipFileDriverNotInitialized
                        | hipFileDriverSetupError
                        | hipFileIONotSupported
                        | hipFilePlatformNotSupported
                        | hipFileDeviceNotFound
                        | hipFileDriverError
                        | hipFileHipDriverError
                        | hipFileIODisabled
                ),
                "unexpected driver-open failure: {error:?}"
            );
        }
    }
    assert_eq!(rt::use_count(), 0, "use count must return to zero");
}
