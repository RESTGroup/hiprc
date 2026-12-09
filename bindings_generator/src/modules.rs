//! Module definitions: headers, allowlists, and shared-library facts.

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
    /// Use the 7.0+ HIP complex types when binding pre-7.0 hipBLAS.
    pub pre_v7_hip_complex: bool,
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
        pre_v7_hip_complex: false,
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
        pre_v7_hip_complex: false,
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
        pre_v7_hip_complex: true,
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
        pre_v7_hip_complex: false,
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
        pre_v7_hip_complex: false,
    },
];
