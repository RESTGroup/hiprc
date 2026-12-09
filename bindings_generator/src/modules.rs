//! Module definitions: headers, allowlists, and shared-library facts.

/// ABI-equivalent shape differences to rewrite in pre-7.0 bindings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreV7Rewrite {
    None,
    HipComplex,
    HipRuntime,
    HipRtc,
    HipBlasLtFp8,
}

pub struct ModuleConfig {
    pub name: &'static str,
    /// Header included by `src/<name>/sys/wrapper.h`.
    pub header: &'static str,
    pub allow_functions: &'static [&'static str],
    pub block_functions: &'static [&'static str],
    pub allow_types: &'static [&'static str],
    pub allow_vars: &'static [&'static str],
    /// Logical library name used for runtime candidate lookup.
    pub logical_lib: &'static str,
    /// SONAME candidates, most specific first.
    pub sonames: &'static [&'static str],
    /// ABI-equivalent pre-7.0 shape rewrite.
    pub pre_v7_rewrite: PreV7Rewrite,
}

pub const MODULES: &[ModuleConfig] = &[
    ModuleConfig {
        name: "hip",
        header: "hip/hip_runtime_api.h",
        allow_functions: &["^hip.*"],
        allow_types: &["^hip.*", "^ihip.*"],
        allow_vars: &["^hip.*"],
        block_functions: &["^hip_impl_.*"],
        logical_lib: "amdhip64",
        sonames: &["libamdhip64.so.7", "libamdhip64.so"],
        pre_v7_rewrite: PreV7Rewrite::HipRuntime,
    },
    ModuleConfig {
        name: "hiprtc",
        header: "hip/hiprtc.h",
        allow_functions: &["^hiprtc.*"],
        allow_types: &["^hiprtc.*"],
        allow_vars: &["^hiprtc.*"],
        block_functions: &[],
        logical_lib: "hiprtc",
        sonames: &["libhiprtc.so.7", "libhiprtc.so"],
        pre_v7_rewrite: PreV7Rewrite::HipRtc,
    },
    ModuleConfig {
        name: "hipblas",
        header: "hipblas/hipblas.h",
        allow_functions: &["^hipblas.*"],
        allow_types: &["^hipblas.*"],
        allow_vars: &["^hipblas.*"],
        block_functions: &[],
        logical_lib: "hipblas",
        sonames: &["libhipblas.so.3", "libhipblas.so.2", "libhipblas.so"],
        pre_v7_rewrite: PreV7Rewrite::HipComplex,
    },
    ModuleConfig {
        name: "hipblaslt",
        header: "hipblaslt/hipblaslt.h",
        allow_functions: &["^hipblasLt.*"],
        allow_types: &["^hipblasLt.*", "^hipblaslt.*"],
        allow_vars: &["^hipblasLt.*", "^HIPBLASLT.*"],
        block_functions: &[],
        logical_lib: "hipblaslt",
        sonames: &["libhipblaslt.so.1", "libhipblaslt.so.0", "libhipblaslt.so"],
        pre_v7_rewrite: PreV7Rewrite::HipBlasLtFp8,
    },
    ModuleConfig {
        name: "hipfft",
        header: "hipfft/hipfft.h",
        allow_functions: &["^hipfft.*"],
        allow_types: &["^hipfft.*", "^hipLib.*", "^hipXt.*", "^hiplib.*"],
        allow_vars: &["^hipfft.*", "^HIPFFT.*", "^MAX_HIP.*"],
        block_functions: &[],
        logical_lib: "hipfft",
        sonames: &["libhipfft.so.0", "libhipfft.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
    },
    ModuleConfig {
        name: "hiprand",
        header: "hiprand/hiprand.h",
        allow_functions: &["^hiprand.*"],
        allow_types: &["^hiprand.*"],
        allow_vars: &["^hiprand.*"],
        block_functions: &[],
        logical_lib: "hiprand",
        sonames: &["libhiprand.so.1", "libhiprand.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
    },
];
