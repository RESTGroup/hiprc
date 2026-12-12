//! Shared guards for GPU integration tests.

#![allow(dead_code)]

/// Returns `true` (and prints a skip message) when fewer than `required`
/// HIP devices are usable. CI hosts have no GPU; local runs exercise the
/// tests without treating an absent device as a failure.
pub fn require_devices(required: usize) -> bool {
    #[cfg(any(feature = "fallback-dynamic-loading", feature = "dynamic-loading"))]
    if unsafe { !hiprc::hip::sys::is_lib_present() } {
        println!("skip: libamdhip64 is not installed");
        return true;
    }
    let found = hiprc::hip::result::device::get_count().unwrap_or(0).max(0) as usize;
    if found < required {
        println!("skip: requires {required} HIP device(s), found {found}");
        return true;
    }
    false
}

/// Returns `true` (and prints a skip message) when the named module's shared
/// library is not installed. CPU-only CI has HIP stubs in some images, so the
/// device count alone is not enough.
pub fn require_lib(module: &str) -> bool {
    #[cfg(any(feature = "fallback-dynamic-loading", feature = "dynamic-loading"))]
    {
        let present = unsafe {
            match module {
                #[cfg(feature = "hip")]
                "hip" => hiprc::hip::sys::is_lib_present(),
                #[cfg(feature = "hiprtc")]
                "hiprtc" => hiprc::hiprtc::sys::is_lib_present(),
                #[cfg(feature = "hipblas")]
                "hipblas" => hiprc::hipblas::sys::is_lib_present(),
                #[cfg(feature = "hipblaslt")]
                "hipblaslt" => hiprc::hipblaslt::sys::is_lib_present(),
                #[cfg(feature = "hipfft")]
                "hipfft" => hiprc::hipfft::sys::is_lib_present(),
                #[cfg(feature = "hiprand")]
                "hiprand" => hiprc::hiprand::sys::is_lib_present(),
                #[cfg(feature = "hipsolver")]
                "hipsolver" => hiprc::hipsolver::sys::is_lib_present(),
                #[cfg(feature = "hipsparse")]
                "hipsparse" => hiprc::hipsparse::sys::is_lib_present(),
                #[cfg(feature = "hipsparselt")]
                "hipsparselt" => hiprc::hipsparselt::sys::is_lib_present(),
                #[cfg(feature = "rocblas")]
                "rocblas" => hiprc::rocblas::sys::is_lib_present(),
                #[cfg(feature = "rocsolver")]
                "rocsolver" => hiprc::rocsolver::sys::is_lib_present(),
                #[cfg(feature = "miopen")]
                "miopen" => hiprc::miopen::sys::is_lib_present(),
                #[cfg(feature = "rocprofiler")]
                "rocprofiler" => hiprc::rocprofiler::sys::is_lib_present(),
                #[cfg(feature = "rccl")]
                "rccl" => hiprc::rccl::sys::is_lib_present(),
                #[cfg(feature = "roctx")]
                "roctx" => hiprc::roctx::sys::is_lib_present(),
                #[cfg(feature = "hipfile")]
                "hipfile" => hiprc::hipfile::sys::is_lib_present(),
                #[cfg(feature = "hiptensor")]
                "hiptensor" => hiprc::hiptensor::sys::is_lib_present(),
                // A misspelled name must fail loudly, not skip the test.
                _ => panic!("require_lib: unknown module `{module}`"),
            }
        };
        if !present {
            println!("skip: {module} is not installed");
            return true;
        }
    }
    false
}
