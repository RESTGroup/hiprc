//! CUDA-to-HIP name mapping: HIPIFY table, prefix rules, and overrides.

use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const DRIVER_DOMAIN: &str = "CUDA_Driver_API_functions->HIP";
pub const RUNTIME_DOMAIN: &str = "CUDA_Runtime_API_functions->HIP";

pub const ALL_DOMAINS: &[&str] = &[
    DRIVER_DOMAIN,
    RUNTIME_DOMAIN,
    "CUBLAS_API->HIP",
    "CUSOLVER_API->HIP",
    "CUSPARSE_API->HIP",
    "CURAND_API->HIP",
    "CUFFT_API->HIP",
    "CUTENSOR_API->HIP",
    "CUDA_RTC_API->HIP",
    "cuComplex_API->HIP",
];

/// Version constants intentionally withheld (`missing`) from `import_as_cuda`.
pub const VERSION_CONSTANTS: &[&str] = &[
    "CUDA_VERSION",
    "CUDART_VERSION",
    "CUBLAS_VER_MAJOR",
    "CUBLAS_VER_MINOR",
    "CUBLAS_VER_PATCH",
    "CUBLAS_VER_BUILD",
    "CUSOLVER_VER_MAJOR",
    "CUSOLVER_VER_MINOR",
    "CUSOLVER_VER_PATCH",
    "CUSOLVER_VER_BUILD",
    "CUSPARSE_VER_MAJOR",
    "CUSPARSE_VER_MINOR",
    "CUSPARSE_VER_PATCH",
    "CUSPARSE_VER_BUILD",
    "CURAND_VER_MAJOR",
    "CURAND_VER_MINOR",
    "CURAND_VER_PATCH",
    "CURAND_VER_BUILD",
    "CUFFT_VER_MAJOR",
    "CUFFT_VER_MINOR",
    "CUFFT_VER_PATCH",
    "CUFFT_VER_BUILD",
    "CUTENSOR_MAJOR",
    "CUTENSOR_MINOR",
    "CUTENSOR_PATCH",
    "NCCL_MAJOR",
    "NCCL_MINOR",
    "NCCL_PATCH",
    "NCCL_VERSION_CODE",
];

/// Global FFI name overrides (checked before HIPIFY).
const GLOBAL_OVERRIDES: &[(&str, &str)] = &[
    ("culib", "lib"),
    ("is_culib_present", "is_lib_present"),
    ("cudaDataType_t", "hipDataType"),
    ("cudaDataType_enum", "hipDataType"),
    ("cusolver_int_t", "c_int"),
    ("CUuuid", "hipUUID_t"),
    ("CUdeviceptr_v2", "c_ulonglong"),
    ("CU_EVENT_WAIT_DEFAULT", "hipEventWaitDefault"),
    ("CU_EVENT_WAIT_EXTERNAL", "hipEventWaitExternal"),
    ("CU_EVENT_SCHED_AUTO", "hipEventScheduleAuto"),
    ("CU_EVENT_SCHED_SPIN", "hipEventScheduleSpin"),
    ("CU_EVENT_SCHED_YIELD", "hipEventScheduleYield"),
    (
        "CU_EVENT_SCHED_BLOCKING_SYNC",
        "hipEventScheduleBlockingSync",
    ),
    ("CUTENSOR_STATUS_CUDA_ERROR", "HIPTENSOR_STATUS_HIP_ERROR"),
    ("CUTENSOR_STATUS_CUBLAS_ERROR", "HIPTENSOR_STATUS_CK_ERROR"),
];

/// Module-specific FFI type overrides where cudarc re-declares a shared type
/// that HIP binds under a library-local name.
const MODULE_OVERRIDES: &[(&str, &str, &str)] = &[
    ("cutensor", "cudaDataType", "hiptensorDataType_t"),
    ("cutensor", "cudaDataType_t", "hiptensorDataType_t"),
    ("cutensor", "cudaDataType_enum", "hiptensorDataType_t"),
];

/// Safe/result tier exact type-name overrides.
const SAFE_OVERRIDES: &[(&str, &str)] = &[
    ("DriverError", "HipError"),
    ("RuntimeError", "HipError"),
    ("CudaTypeName", "HipTypeName"),
    ("DeviceRepr", "DeviceRepr"),
    ("Ptx", "CodeObject"),
    ("CublasError", "HipblasError"),
    ("CudaBlas", "HipBlas"),
    ("CublasLtError", "HipblasLtError"),
    ("CudaBlasLT", "HipBlasLt"),
    ("CurandError", "HiprandError"),
    ("CudaRng", "HipRand"),
    ("NvrtcError", "HipRtcError"),
    ("CufftError", "HipfftError"),
    ("CudaFft", "HipFft"),
    ("NcclError", "NcclError"),
    ("CuTensor", "HipTensor"),
    ("CutensorError", "HiptensorError"),
    ("CusolverError", "HipsolverError"),
    ("DnHandle", "HipsolverHandle"),
    ("CusparseError", "HipsparseError"),
];

const SAFE_PREFIXES: &[(&str, &str)] = &[
    ("CublasLt", "HipblasLt"),
    ("CublasLT", "HipblasLt"),
    ("Cublas", "Hipblas"),
    ("CudaBlasLT", "HipBlasLt"),
    ("CudaBlas", "HipBlas"),
    ("Cuda", "Hip"),
    ("Curand", "Hiprand"),
    ("Nvrtc", "Hiprtc"),
    ("Cufft", "Hipfft"),
    ("Cusolver", "Hipsolver"),
    ("Cusparse", "Hipsparse"),
    ("CuTensor", "HipTensor"),
];

/// Loaded HIPIFY CUDA -> HIP mapping table.
#[derive(Clone, Debug, Default)]
pub struct NameMap {
    /// domain -> (cuda_name -> hip_name)
    by_domain: BTreeMap<String, BTreeMap<String, String>>,
}

impl NameMap {
    /// Loads `data/hipify_map.tsv` from disk.
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read HIPIFY map {}", path.display()))?;
        Ok(Self::from_tsv(&text))
    }

    /// Parses a HIPIFY TSV string directly (also used by unit tests).
    pub fn from_tsv(text: &str) -> Self {
        let mut by_domain: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        for line in text.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() >= 7 && !cols[6].is_empty() {
                by_domain
                    .entry(cols[0].to_string())
                    .or_default()
                    .insert(cols[1].to_string(), cols[6].to_string());
            }
        }
        Self { by_domain }
    }

    pub fn is_version_constant(name: &str) -> bool {
        VERSION_CONSTANTS.contains(&name)
    }

    /// Maps a cudarc FFI symbol in `compat_mod` (`"driver"`, `"cutensor"`, ...)
    /// to `(hip_name, rule_label)`.
    pub fn map_ffi(
        &self,
        compat_mod: &str,
        name: &str,
        primary_domains: &[&str],
    ) -> (String, &'static str) {
        for &(m, cu, hip) in MODULE_OVERRIDES {
            if m == compat_mod && cu == name {
                return (hip.to_string(), "module-override");
            }
        }
        for &(cu, hip) in GLOBAL_OVERRIDES {
            if cu == name {
                return (hip.to_string(), "override");
            }
        }
        for &d in primary_domains {
            if let Some(hip) = self.by_domain.get(d).and_then(|m| m.get(name)) {
                return (hip.clone(), "hipify");
            }
        }
        for &d in ALL_DOMAINS {
            if primary_domains.contains(&d) {
                continue;
            }
            if let Some(hip) = self.by_domain.get(d).and_then(|m| m.get(name)) {
                return (hip.clone(), "hipify");
            }
        }
        if let Some(renamed) = prefix_rename(compat_mod, name) {
            return (renamed, "prefix");
        }
        (name.to_string(), "identity")
    }

    /// Maps an enum variant in `compat_mod`, applying module-specific rules
    /// (such as `cutensor`'s `CUDA_(R|C)_ -> HIPTENSOR_\1_`) when HIPIFY misses.
    pub fn map_variant(
        &self,
        compat_mod: &str,
        variant: &str,
        primary_domains: &[&str],
        hip_variants: &BTreeSet<String>,
    ) -> String {
        let (mapped, _) = self.map_ffi(compat_mod, variant, primary_domains);
        if hip_variants.contains(&mapped) {
            return mapped;
        }
        if compat_mod == "cutensor" {
            if let Some(rest) = variant.strip_prefix("CUDA_R_") {
                let alt = format!("HIPTENSOR_R_{rest}");
                if hip_variants.contains(&alt) {
                    return alt;
                }
            } else if let Some(rest) = variant.strip_prefix("CUDA_C_") {
                let alt = format!("HIPTENSOR_C_{rest}");
                if hip_variants.contains(&alt) {
                    return alt;
                }
            }
        }
        mapped
    }

    /// Maps a safe/result tier type, trait, or function name.
    pub fn map_safe(&self, compat_mod: &str, name: &str, primary_domains: &[&str]) -> String {
        if compat_mod == "cublaslt" && name == "CublasError" {
            return "HipblasLtError".to_string();
        }
        for &(cu, hip) in SAFE_OVERRIDES {
            if cu == name {
                return hip.to_string();
            }
        }
        for &(pre, rep) in SAFE_PREFIXES {
            if let Some(rest) = name.strip_prefix(pre) {
                return format!("{rep}{rest}");
            }
        }
        if looks_like_ffi_ident(name) {
            return self.map_ffi(compat_mod, name, primary_domains).0;
        }
        name.to_string()
    }
}

fn looks_like_ffi_ident(name: &str) -> bool {
    [
        "CU", "cu", "cuda", "cublas", "nccl", "nvrtc", "cutensor", "cufft", "curand", "cusolver",
        "cusparse",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

/// Family-based prefix substitution when HIPIFY lacks an entry.
pub fn prefix_rename(compat_mod: &str, name: &str) -> Option<String> {
    let rules: &[(&str, &str)] = match compat_mod {
        "driver" => &[
            ("cuMem", "hipMem"),
            ("CUmem", "hipMem"),
            ("cuda", "hip"),
            ("CUDA_", "HIP_"),
        ],
        "runtime" => &[("cuda", "hip"), ("CUDA_", "HIP_")],
        "cublas" | "cublaslt" => &[
            ("cublasLt", "hipblasLt"),
            ("cublas", "hipblas"),
            ("CUBLASLT_", "HIPBLASLT_"),
            ("CUBLAS_", "HIPBLAS_"),
        ],
        "cusolver" => &[("cusolver", "hipsolver"), ("CUSOLVER_", "HIPSOLVER_")],
        "cusparse" => &[("cusparse", "hipsparse"), ("CUSPARSE_", "HIPSPARSE_")],
        "curand" => &[("curand", "hiprand"), ("CURAND_", "HIPRAND_")],
        "cufft" => &[("cufft", "hipfft"), ("CUFFT_", "HIPFFT_")],
        "cutensor" => &[("cutensor", "hiptensor"), ("CUTENSOR_", "HIPTENSOR_")],
        "nvrtc" => &[("nvrtc", "hiprtc"), ("NVRTC_", "HIPRTC_")],
        "nccl" => &[],
        _ => &[],
    };
    for &(prefix, rep) in rules {
        if let Some(rest) = name.strip_prefix(prefix) {
            return Some(format!("{rep}{rest}"));
        }
    }
    None
}

/// Returns whether `name` is an internal bindgen/generator tag excluded from
/// the public compat surface and parity counts.
pub fn is_internal_ffi_name(name: &str, is_fn: bool) -> bool {
    if name.ends_with("_st")
        || name.ends_with("_enum")
        || name.ends_with("_union")
        || name.ends_with("_struct")
        || name.contains("__bindgen_ty")
    {
        return true;
    }
    if !is_fn
        && let Some((_, tail)) = name.rsplit_once("_v")
        && !tail.is_empty()
        && tail.chars().all(|c| c.is_ascii_digit())
    {
        return true;
    }
    false
}

/// Normalizes C primitive spellings to their canonical Rust scalar type name.
pub fn canonical_primitive(tok: &str) -> Option<&'static str> {
    match tok {
        "c_int" | "i32" => Some("i32"),
        "c_uint" | "u32" => Some("u32"),
        "c_char" | "c_schar" | "i8" => Some("i8"),
        "c_uchar" | "u8" => Some("u8"),
        "c_short" | "i16" => Some("i16"),
        "c_ushort" | "u16" => Some("u16"),
        "c_long" | "c_longlong" | "i64" => Some("i64"),
        "c_ulong" | "c_ulonglong" | "u64" => Some("u64"),
        "c_float" | "f32" => Some("f32"),
        "c_double" | "f64" => Some("f64"),
        "isize" => Some("isize"),
        "usize" => Some("usize"),
        "bool" => Some("bool"),
        "i128" => Some("i128"),
        "u128" => Some("u128"),
        _ => None,
    }
}

pub fn is_rust_keyword_or_prim(tok: &str) -> bool {
    canonical_primitive(tok).is_some()
        || matches!(
            tok,
            "c_void"
                | "fn"
                | "unsafe"
                | "extern"
                | "mut"
                | "const"
                | "where"
                | "Self"
                | "self"
                | "dyn"
                | "impl"
                | "str"
                | "Option"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrides_take_precedence_over_hipify_and_prefix() {
        let map = NameMap::from_tsv(
            "# comment\n\
             CUDA_Driver_API_functions->HIP\tcuMemcpyHtoD_v2\t\t\t\t\thipMemcpyHtoD\n",
        );
        assert_eq!(
            map.map_ffi("driver", "culib", &[DRIVER_DOMAIN]),
            ("lib".to_string(), "override")
        );
        assert_eq!(
            map.map_ffi("cutensor", "cudaDataType_t", &["CUTENSOR_API->HIP"]),
            ("hiptensorDataType_t".to_string(), "module-override")
        );
        assert_eq!(
            map.map_ffi("driver", "cudaDataType_t", &[DRIVER_DOMAIN]),
            ("hipDataType".to_string(), "override")
        );
        assert_eq!(
            map.map_ffi("driver", "cuMemcpyHtoD_v2", &[DRIVER_DOMAIN]),
            ("hipMemcpyHtoD".to_string(), "hipify")
        );
        assert_eq!(
            map.map_ffi("cublas", "cublasSgemm_v2", &["CUBLAS_API->HIP"]),
            ("hipblasSgemm_v2".to_string(), "prefix")
        );
    }

    #[test]
    fn cutensor_variant_rule_maps_data_types() {
        let map = NameMap::default();
        let hip_vars: BTreeSet<String> = ["HIPTENSOR_R_32F", "HIPTENSOR_C_64F"]
            .into_iter()
            .map(String::from)
            .collect();
        assert_eq!(
            map.map_variant("cutensor", "CUDA_R_32F", &["CUTENSOR_API->HIP"], &hip_vars),
            "HIPTENSOR_R_32F"
        );
        assert_eq!(
            map.map_variant("cutensor", "CUDA_C_64F", &["CUTENSOR_API->HIP"], &hip_vars),
            "HIPTENSOR_C_64F"
        );
    }

    #[test]
    fn version_constants_are_identified() {
        assert!(NameMap::is_version_constant("CUDA_VERSION"));
        assert!(NameMap::is_version_constant("CUDART_VERSION"));
        assert!(!NameMap::is_version_constant("CU_EVENT_WAIT_DEFAULT"));
    }

    #[test]
    fn internal_name_filter_keeps_v2_functions_and_drops_tags() {
        assert!(!is_internal_ffi_name("cublasSgemm_v2", true));
        assert!(is_internal_ffi_name("CUdeviceptr_v2", false));
        assert!(is_internal_ffi_name("CUevent_st", false));
        assert!(is_internal_ffi_name("CUresult_enum", false));
        assert!(is_internal_ffi_name("Foo__bindgen_ty_1", false));
    }
}
