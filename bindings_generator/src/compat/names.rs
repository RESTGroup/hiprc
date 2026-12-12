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
    ("CUTENSOR_STATUS_CUDA_ERROR", "HIPTENSOR_STATUS_HIP_ERROR"),
    ("CUTENSOR_STATUS_CUBLAS_ERROR", "HIPTENSOR_STATUS_CK_ERROR"),
];

/// Enum variants excluded from HIPIFY mapping because HIPIFY maps them to a
/// semantically different or collapsed HIP variant.
const DENYLISTED_VARIANTS: &[&str] = &[
    // Distinct licensing error collapsed onto HIPBLAS_STATUS_UNKNOWN.
    "CUBLAS_STATUS_LICENSE_ERROR",
    // Boolean query mapped to count-returning hipDeviceAttributeAsyncEngineCount.
    "CU_DEVICE_ATTRIBUTE_GPU_OVERLAP",
    "cudaDevAttrGpuOverlap",
    // Distinct 2D/3D surface/texture axes collapsed onto a single HIP attribute
    // (runtime names and the driver enum variants they alias).
    "cudaDevAttrMaxSurface2DHeight",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_SURFACE2D_HEIGHT",
    "cudaDevAttrMaxSurface2DWidth",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_SURFACE2D_WIDTH",
    "cudaDevAttrMaxSurface2DLayeredHeight",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_SURFACE2D_LAYERED_HEIGHT",
    "cudaDevAttrMaxSurface2DLayeredWidth",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_SURFACE2D_LAYERED_WIDTH",
    "cudaDevAttrMaxSurface3DDepth",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_SURFACE3D_DEPTH",
    "cudaDevAttrMaxSurface3DHeight",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_SURFACE3D_HEIGHT",
    "cudaDevAttrMaxSurface3DWidth",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_SURFACE3D_WIDTH",
    "cudaDevAttrMaxTexture2DGatherHeight",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_GATHER_HEIGHT",
    "cudaDevAttrMaxTexture2DGatherWidth",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_GATHER_WIDTH",
    "cudaDevAttrMaxTexture2DArrayHeight",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_ARRAY_HEIGHT",
    "cudaDevAttrMaxTexture2DArrayWidth",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_ARRAY_WIDTH",
    "cudaDevAttrMaxTexture2DLayeredHeight",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_LAYERED_HEIGHT",
    "cudaDevAttrMaxTexture2DLayeredWidth",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_LAYERED_WIDTH",
    "cudaDevAttrMaxTexture2DLinearHeight",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_LINEAR_HEIGHT",
    "cudaDevAttrMaxTexture2DLinearPitch",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_LINEAR_PITCH",
    "cudaDevAttrMaxTexture2DLinearWidth",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_LINEAR_WIDTH",
    "cudaDevAttrMaxTexture2DMipmappedHeight",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_MIPMAPPED_HEIGHT",
    "cudaDevAttrMaxTexture2DMipmappedWidth",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE2D_MIPMAPPED_WIDTH",
    "cudaDevAttrMaxTexture3DDepthAlt",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE3D_DEPTH_ALTERNATE",
    "cudaDevAttrMaxTexture3DHeightAlt",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE3D_HEIGHT_ALTERNATE",
    "cudaDevAttrMaxTexture3DWidthAlt",
    "CU_DEVICE_ATTRIBUTE_MAXIMUM_TEXTURE3D_WIDTH_ALTERNATE",
    // CUDA 13 swapped the values of these two names onto one HIP attribute.
    "CU_DEVICE_ATTRIBUTE_CAN_USE_STREAM_WAIT_VALUE_NOR",
    "CU_DEVICE_ATTRIBUTE_CAN_USE_STREAM_WAIT_VALUE_NOR_V1",
    "CU_DEVICE_ATTRIBUTE_CAN_USE_STREAM_WAIT_VALUE_NOR_V2",
];

/// Variants whose HIPIFY fallback collapses them onto generic error codes when
/// the exact prefix-renamed HIP variant is absent on the current ABI node.
const NO_HIPIFY_FALLBACK_VARIANTS: &[&str] = &[
    "CUSOLVER_STATUS_IRS_INTERNAL_ERROR",
    "CUSOLVER_STATUS_IRS_PARAMS_INVALID",
    "CUSOLVER_STATUS_IRS_NOT_SUPPORTED",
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

    /// Parses a HIPIFY TSV string directly (3-column `domain\tcuda\thip` or
    /// 7+-column raw HIPIFY tables).
    pub fn from_tsv(text: &str) -> Self {
        let mut by_domain: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        for line in text.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            let hip = if cols.len() >= 7 {
                cols[6]
            } else if cols.len() >= 3 {
                cols[2]
            } else {
                ""
            };
            if !hip.is_empty() {
                by_domain
                    .entry(cols[0].to_string())
                    .or_default()
                    .insert(cols[1].to_string(), hip.to_string());
            }
        }
        Self { by_domain }
    }

    pub fn is_version_constant(name: &str) -> bool {
        VERSION_CONSTANTS.contains(&name)
    }

    /// Returns a reason when a cudarc FFI item is explicitly withheld because
    /// the HIP counterpart is a non-goal, deprecated stub, or semantic trap.
    pub fn denylisted_ffi_reason(
        compat_mod: &str,
        name: &str,
        is_fn: bool,
    ) -> Option<&'static str> {
        if compat_mod == "nvrtc" && matches!(name, "nvrtcGetCUBIN" | "nvrtcGetCUBINSize") {
            return Some(
                "hiprtcGetBitcode returns unlinked LLVM IR (needs -fgpu-rdc), not a loadable code object",
            );
        }
        if is_fn
            && compat_mod == "driver"
            && (name.starts_with("cuCtx") || name.starts_with("cuDevicePrimaryCtx"))
        {
            return Some("CUDA context APIs are a non-goal on HIP");
        }
        if is_fn
            && matches!(compat_mod, "driver" | "runtime")
            && matches!(
                name,
                "cuProfilerStart" | "cuProfilerStop" | "cudaProfilerStart" | "cudaProfilerStop"
            )
        {
            return Some("deprecated HIP stub returning hipErrorNotSupported");
        }
        None
    }

    pub fn is_denylisted_variant(variant: &str) -> bool {
        DENYLISTED_VARIANTS.contains(&variant)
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

    /// Maps an enum variant in `compat_mod`, preferring exact HIP variant names
    /// over lossy HIPIFY fallbacks and rejecting denylisted variants.
    pub fn map_variant(
        &self,
        compat_mod: &str,
        variant: &str,
        primary_domains: &[&str],
        hip_variants: &BTreeSet<String>,
    ) -> Option<String> {
        let exact = |cand: String| hip_variants.contains(&cand).then_some(cand);
        for &(m, cu, hip) in MODULE_OVERRIDES {
            if m == compat_mod && cu == variant && hip_variants.contains(hip) {
                return Some(hip.to_string());
            }
        }
        for &(cu, hip) in GLOBAL_OVERRIDES {
            if cu == variant && hip_variants.contains(hip) {
                return Some(hip.to_string());
            }
        }
        if let Some(v) = exact(variant.to_string()) {
            return Some(v);
        }
        // Prefer an exact prefix-renamed variant present on this ABI node over
        // HIPIFY's ROCm-only approximate collapses (e.g. DTK HIPSOLVER_STATUS_IRS_*).
        if let Some(p) = prefix_rename(compat_mod, variant)
            && let Some(v) = exact(p)
        {
            return Some(v);
        }
        if compat_mod == "driver"
            && let Some(rest) = variant.strip_prefix("CU_")
            && let Some(v) = exact(format!("HIP_{rest}"))
        {
            return Some(v);
        }
        if compat_mod == "cutensor"
            && let Some(p) = match variant.strip_prefix("CUDA_R_") {
                Some(rest) => Some(format!("HIPTENSOR_R_{rest}")),
                None => variant
                    .strip_prefix("CUDA_C_")
                    .map(|rest| format!("HIPTENSOR_C_{rest}")),
            }
            && let Some(v) = exact(p)
        {
            return Some(v);
        }
        // Explicitly withheld names stay withheld, whatever a heuristic finds.
        if Self::is_denylisted_variant(variant) {
            return None;
        }
        if let Some(p) = exact_variant_candidate(compat_mod, variant)
            && let Some(v) = exact(p)
        {
            return Some(v);
        }
        if NO_HIPIFY_FALLBACK_VARIANTS.contains(&variant) {
            return None;
        }
        let (mapped, _) = self.map_ffi(compat_mod, variant, primary_domains);
        exact(mapped)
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

/// cudarc names that legitimately share one HIP variant with another cudarc
/// name: CUDA-side aliases of one value, as `(hip type, cudarc name)`.
pub const MANY_TO_ONE_ALLOWLIST: &[(&str, &str)] = &[
    ("hipblasGemmAlgo_t", "CUBLAS_GEMM_DFALT"),
    ("hipblasOperation_t", "CUBLAS_OP_HERMITAN"),
    ("hipsparseCsr2CscAlg_t", "CUSPARSE_CSR2CSC_ALG1"),
    ("hipDataType", "CUDA_R_8F_UE4M3"),
];

/// Exact HIP spelling of a driver (`CU_DEVICE_ATTRIBUTE_X_Y`) or runtime
/// (`cudaDevAttrXY`) device-attribute name as `hipDeviceAttributeXY`.
pub fn exact_variant_candidate(compat_mod: &str, variant: &str) -> Option<String> {
    let pascal = match compat_mod {
        "driver" => {
            let rest = variant.strip_prefix("CU_DEVICE_ATTRIBUTE_")?;
            let mut out = String::with_capacity(rest.len());
            for word in rest.split('_').filter(|w| !w.is_empty()) {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    out.extend(first.to_uppercase());
                    out.push_str(&chars.as_str().to_lowercase());
                }
            }
            out
        }
        "runtime" => variant.strip_prefix("cudaDevAttr")?.to_string(),
        _ => return None,
    };
    Some(format!("hipDeviceAttribute{pascal}"))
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
            Some("HIPTENSOR_R_32F".to_string())
        );
        assert_eq!(
            map.map_variant("cutensor", "CUDA_C_64F", &["CUTENSOR_API->HIP"], &hip_vars),
            Some("HIPTENSOR_C_64F".to_string())
        );
    }

    #[test]
    fn denylisted_and_exact_variants_behave_safely() {
        let map = NameMap::from_tsv(
            "CUDA_Runtime_API_functions->HIP\tcudaDevAttrMaxSurface2DWidth\thipDeviceAttributeMaxSurface2D\n\
             CUSOLVER_API->HIP\tCUSOLVER_STATUS_IRS_PARAMS_INVALID\tHIPSOLVER_STATUS_INVALID_VALUE\n",
        );
        let attr_vars: BTreeSet<String> = ["hipDeviceAttributeMaxSurface2D"]
            .into_iter()
            .map(String::from)
            .collect();
        assert_eq!(
            map.map_variant(
                "runtime",
                "cudaDevAttrMaxSurface2DWidth",
                &[RUNTIME_DOMAIN],
                &attr_vars
            ),
            None
        );

        // Withheld names stay withheld even when an exact spelling exists.
        let nor_vars: BTreeSet<String> = ["hipDeviceAttributeCanUseStreamWaitValueNor"]
            .into_iter()
            .map(String::from)
            .collect();
        assert_eq!(
            map.map_variant(
                "driver",
                "CU_DEVICE_ATTRIBUTE_CAN_USE_STREAM_WAIT_VALUE_NOR",
                &[DRIVER_DOMAIN],
                &nor_vars
            ),
            None
        );

        // On DTK, exact HIPSOLVER_STATUS_IRS_PARAMS_INVALID wins over HIPIFY's approximate collapse.
        let dtk_vars: BTreeSet<String> = [
            "HIPSOLVER_STATUS_INVALID_VALUE",
            "HIPSOLVER_STATUS_IRS_PARAMS_INVALID",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        assert_eq!(
            map.map_variant(
                "cusolver",
                "CUSOLVER_STATUS_IRS_PARAMS_INVALID",
                &["CUSOLVER_API->HIP"],
                &dtk_vars
            ),
            Some("HIPSOLVER_STATUS_IRS_PARAMS_INVALID".to_string())
        );

        // On ROCm (no IRS variant), lossy HIPIFY collapse is blocked.
        let rocm_vars: BTreeSet<String> = ["HIPSOLVER_STATUS_INVALID_VALUE"]
            .into_iter()
            .map(String::from)
            .collect();
        assert_eq!(
            map.map_variant(
                "cusolver",
                "CUSOLVER_STATUS_IRS_PARAMS_INVALID",
                &["CUSOLVER_API->HIP"],
                &rocm_vars
            ),
            None
        );
    }

    #[test]
    fn denylisted_ffi_items_are_withheld() {
        assert!(NameMap::denylisted_ffi_reason("nvrtc", "nvrtcGetCUBIN", true).is_some());
        assert!(NameMap::denylisted_ffi_reason("driver", "cuCtxCreate_v2", true).is_some());
        assert!(
            NameMap::denylisted_ffi_reason("driver", "cuDevicePrimaryCtxRelease_v2", true)
                .is_some()
        );
        assert!(NameMap::denylisted_ffi_reason("driver", "cuProfilerStart", true).is_some());
        assert!(NameMap::denylisted_ffi_reason("driver", "CUctx_flags", false).is_none());
    }

    #[test]
    fn device_attribute_names_have_exact_candidates() {
        let exact = |m: &'static str, v: &str| exact_variant_candidate(m, v);
        assert_eq!(
            exact("driver", "CU_DEVICE_ATTRIBUTE_GPU_OVERLAP").as_deref(),
            Some("hipDeviceAttributeGpuOverlap")
        );
        assert_eq!(
            exact("runtime", "cudaDevAttrClockRate").as_deref(),
            Some("hipDeviceAttributeClockRate")
        );
        assert!(exact("cublas", "cudaDevAttrClockRate").is_none());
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
