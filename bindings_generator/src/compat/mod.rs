//! Generates hiprc's `import_as_cuda` compatibility module and parity report.
//!
//! Invoked via:
//! ```text
//! cargo run --manifest-path bindings_generator/Cargo.toml -- \
//!     --compat-cudarc ~/rocm/downloads/hiprc-cudarc/cudarc-0.19.10
//! ```

use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;
use std::path::Path;

pub mod cudarc_surface;
pub mod ffi;
pub mod names;
pub mod report;
pub mod result;
pub mod safe;
pub mod table;

use cudarc_surface::{CrateSurface, format_cfg_attrs};
use ffi::{FfiContext, VariantImplBlock};
use names::{DRIVER_DOMAIN, NameMap, RUNTIME_DOMAIN};
use report::{ParityRow, ReportInput, render_report};
use table::{TRANSLATIONS, validate_table};

/// Configuration for one paired cudarc <-> hiprc module.
pub struct CompatModuleSpec {
    pub cudarc_mod: &'static str,
    pub hip_mod: &'static str,
    pub hip_feature: &'static str,
    pub hip_sys_search: &'static [&'static str],
    pub hipify_domains: &'static [&'static str],
    pub has_safe: bool,
}

/// The eleven paired CUDA <-> HIP modules in scope (plus standalone `types`).
pub const COMPAT_MODULES: &[CompatModuleSpec] = &[
    CompatModuleSpec {
        cudarc_mod: "driver",
        hip_mod: "hip",
        hip_feature: "hip",
        hip_sys_search: &["hip::sys", "hipblas::sys", "hipblas_common::sys"],
        hipify_domains: &[DRIVER_DOMAIN],
        has_safe: true,
    },
    CompatModuleSpec {
        cudarc_mod: "runtime",
        hip_mod: "hip",
        hip_feature: "hip",
        hip_sys_search: &["hip::sys", "hipblas::sys", "hipblas_common::sys"],
        hipify_domains: &[RUNTIME_DOMAIN, "cuComplex_API->HIP"],
        has_safe: false,
    },
    CompatModuleSpec {
        cudarc_mod: "cublas",
        hip_mod: "hipblas",
        hip_feature: "hipblas",
        hip_sys_search: &["hipblas::sys", "hipblas_common::sys", "hip::sys"],
        hipify_domains: &["CUBLAS_API->HIP"],
        has_safe: true,
    },
    CompatModuleSpec {
        cudarc_mod: "cublaslt",
        hip_mod: "hipblaslt",
        hip_feature: "hipblaslt",
        hip_sys_search: &[
            "hipblaslt::sys",
            "hipblas_common::sys",
            "hip::sys",
            "hipblas::sys",
        ],
        hipify_domains: &["CUBLAS_API->HIP"],
        has_safe: true,
    },
    CompatModuleSpec {
        cudarc_mod: "cusolver",
        hip_mod: "hipsolver",
        hip_feature: "hipsolver",
        hip_sys_search: &[
            "hipsolver::sys",
            "hipblas_common::sys",
            "hip::sys",
            "hipblas::sys",
        ],
        hipify_domains: &["CUSOLVER_API->HIP"],
        has_safe: true,
    },
    CompatModuleSpec {
        cudarc_mod: "cusparse",
        hip_mod: "hipsparse",
        hip_feature: "hipsparse",
        hip_sys_search: &[
            "hipsparse::sys",
            "hip::sys",
            "hipblas::sys",
            "hipblas_common::sys",
        ],
        hipify_domains: &["CUSPARSE_API->HIP"],
        has_safe: false,
    },
    CompatModuleSpec {
        cudarc_mod: "curand",
        hip_mod: "hiprand",
        hip_feature: "hiprand",
        hip_sys_search: &[
            "hiprand::sys",
            "hip::sys",
            "hipblas::sys",
            "hipblas_common::sys",
        ],
        hipify_domains: &["CURAND_API->HIP"],
        has_safe: true,
    },
    CompatModuleSpec {
        cudarc_mod: "cufft",
        hip_mod: "hipfft",
        hip_feature: "hipfft",
        hip_sys_search: &[
            "hipfft::sys",
            "hip::sys",
            "hipblas::sys",
            "hipblas_common::sys",
        ],
        hipify_domains: &["CUFFT_API->HIP"],
        has_safe: true,
    },
    CompatModuleSpec {
        cudarc_mod: "cutensor",
        hip_mod: "hiptensor",
        hip_feature: "hiptensor",
        hip_sys_search: &[
            "hiptensor::sys",
            "hip::sys",
            "hipblas::sys",
            "hipblas_common::sys",
        ],
        hipify_domains: &["CUTENSOR_API->HIP"],
        has_safe: false,
    },
    CompatModuleSpec {
        cudarc_mod: "nvrtc",
        hip_mod: "hiprtc",
        hip_feature: "hiprtc",
        hip_sys_search: &["hiprtc::sys", "hip::sys"],
        hipify_domains: &["CUDA_RTC_API->HIP"],
        has_safe: true,
    },
    CompatModuleSpec {
        cudarc_mod: "nccl",
        hip_mod: "rccl",
        hip_feature: "rccl",
        hip_sys_search: &["rccl::sys", "hip::sys"],
        hipify_domains: &[],
        has_safe: true,
    },
];

/// One declared hand-written adapter in `src/import_as_cuda/`.
///
/// Every item here is skipped during `*_gen.rs` emission and reported with
/// status `adapted` in the parity report.
pub struct HandWrittenAdapter {
    pub module: &'static str,
    pub tier: &'static str,
    pub item: &'static str,
    pub reason: &'static str,
}

/// Complete registry of hand-written adapters permitted by the decision record.
pub const HAND_WRITTEN_ADAPTERS: &[HandWrittenAdapter] = &[
    // cutensor::sys
    HandWrittenAdapter {
        module: "cutensor",
        tier: "sys",
        item: "cutensorGetCudartVersion",
        reason: "casts `hiptensorGetHiprtVersion() as usize`",
    },
    // driver::result
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "DriverError",
        reason: "re-export of `hip::result::HipError` alongside `CUresult::result()`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "CUresult::result",
        reason: "inherent `.result()` on `hipError_t` (hiprc uses trait `HipErrorCheck`)",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "malloc_async",
        reason: "returns `CUdeviceptr` (`u64`) converted from `hip::result::malloc_async`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "free_async",
        reason: "converts `CUdeviceptr` to pointer for `hip::result::free_async`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "memset_d8_async",
        reason: "converts `CUdeviceptr` and byte value for `hip::result::memset_async`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "memset_d8_sync",
        reason: "converts `CUdeviceptr` and byte value for `hip::result::memset`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "memcpy_htod_async",
        reason: "accepts `CUdeviceptr` and typed `&[T]` slice over `hip::result::memcpy_htod_async`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "memcpy_dtoh_async",
        reason: "accepts typed `&mut [T]` slice and `CUdeviceptr` over `hip::result::memcpy_dtoh_async`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "memcpy_dtod_async",
        reason: "converts `CUdeviceptr` endpoints for `hip::result::memcpy_dtod_async`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "event::create",
        reason: "accepts rebuilt `CUevent_flags` enum over `hipEventCreateWithFlags`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "event::record",
        reason: "forwards to `hip::result::event::record`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "event::destroy",
        reason: "forwards to `hip::result::event::destroy`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "stream::wait_event",
        reason: "accepts rebuilt `CUevent_wait_flags` enum over `hip::result::stream::wait_event`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "stream::destroy",
        reason: "forwards to `hip::result::stream::destroy`",
    },
    // driver::safe raw accessors
    HandWrittenAdapter {
        module: "driver",
        tier: "safe",
        item: "CudaStream::cu_stream",
        reason: "feature-gated CUDA-named raw accessor forwarding to `hip_stream()`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "safe",
        item: "CudaEvent::cu_event",
        reason: "feature-gated CUDA-named raw accessor forwarding to `hip_event()`",
    },
    HandWrittenAdapter {
        module: "driver",
        tier: "safe",
        item: "CudaFunction::cu_function",
        reason: "feature-gated CUDA-named raw accessor forwarding to `hip_function()`",
    },
    // cusolver::safe + mod
    HandWrittenAdapter {
        module: "cusolver",
        tier: "safe",
        item: "DnHandle::cu",
        reason: "feature-gated CUDA-named raw accessor forwarding to `raw_handle()`",
    },
    HandWrittenAdapter {
        module: "cusolver",
        tier: "safe",
        item: "Debug for DnHandle",
        reason: "matches cudarc's `#[derive(Debug)]` on `DnHandle`",
    },
    HandWrittenAdapter {
        module: "cusolver",
        tier: "mod",
        item: "culib",
        reason: "module-level dynamic-loading helper forwarding to `hipsolver::sys::lib`",
    },
    HandWrittenAdapter {
        module: "cusolver",
        tier: "mod",
        item: "is_culib_present",
        reason: "module-level dynamic-loading helper forwarding to `hipsolver::sys::is_lib_present`",
    },
    // nvrtc::result + safe + mod
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "result",
        item: "NvrtcError",
        reason: "re-export of `hiprtc::result::HipRtcError` alongside `nvrtcResult::result()`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "result",
        item: "nvrtcResult::result",
        reason: "inherent `.result()` on `hiprtcResult` (hiprc uses trait `HipRtcErrorCheck`)",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "result",
        item: "create_program",
        reason: "matches cudarc's `&CStr` program-creation signature over `nvrtcCreateProgram`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "result",
        item: "compile_program",
        reason: "matches cudarc's generic option-slice signature over `nvrtcCompileProgram`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "result",
        item: "destroy_program",
        reason: "matches cudarc's by-value `nvrtcProgram` signature over `nvrtcDestroyProgram`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "result",
        item: "get_program_log",
        reason: "matches cudarc's `Vec<c_char>` log buffer over `nvrtcGetProgramLog`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "Ptx",
        reason: "alias of `hip::safe::CodeObject` with cudarc-shaped helper methods",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "Ptx::from_src",
        reason: "constructs `CodeObject::Src`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "Ptx::from_binary",
        reason: "constructs `CodeObject::Bytes`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "Ptx::from_file",
        reason: "constructs `CodeObject::File`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "Ptx::to_src",
        reason: "reads source text or panics on binary code object",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "Ptx::as_bytes",
        reason: "returns compiled code-object bytes when present",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "CompileOptions",
        reason: "cudarc option struct forwarded to `hiprtc::safe::compile_with`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "CompileError",
        reason: "cudarc error enum wrapping `hiprtc::safe::CompileError`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "compile_ptx",
        reason: "calls `compile_ptx_with_opts` with default options",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "compile_ptx_with_opts",
        reason: "translates `CompileOptions` and forwards to `hiprtc::safe::compile_with`",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "mod",
        item: "is_culib_present",
        reason: "module-level dynamic-loading helper forwarding to `hiprtc::sys::is_lib_present`",
    },
];

/// Runs the `--compat-cudarc` generation pass.
pub fn run(repo_root: &Path, cudarc_dir: &Path, only: Option<&str>) -> Result<()> {
    let hipify_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/hipify_map.tsv");
    let name_map = NameMap::load(&hipify_path)?;
    run_with_inputs(
        repo_root,
        cudarc_dir,
        only,
        &name_map,
        TRANSLATIONS,
        HAND_WRITTEN_ADAPTERS,
    )
}

/// Parameterized entry point shared by the CLI and unit tests.
pub fn run_with_inputs(
    repo_root: &Path,
    cudarc_dir: &Path,
    only: Option<&str>,
    name_map: &NameMap,
    translations: &[table::Translation],
    adapters: &[HandWrittenAdapter],
) -> Result<()> {
    ensure!(
        cudarc_dir.join("Cargo.toml").is_file() && cudarc_dir.join("src/lib.rs").is_file(),
        "invalid cudarc source directory {} (missing Cargo.toml or src/lib.rs)",
        cudarc_dir.display()
    );
    if let Some(m) = only {
        let valid = m == "types" || COMPAT_MODULES.iter().any(|s| s.cudarc_mod == m);
        ensure!(
            valid,
            "unknown compat module `{m}` (expected one of: driver, runtime, cublas, cublaslt, cusolver, cusparse, curand, cufft, cutensor, nvrtc, nccl, types)"
        );
    }

    let (cudarc_version, cudarc_sha256) = read_cudarc_metadata(cudarc_dir)?;
    let cudarc = CrateSurface::scan_cudarc(cudarc_dir)?;
    let hiprc = CrateSurface::scan_hiprc(&repo_root.join("src"))?;

    validate_table(translations, &cudarc, &hiprc, |m| {
        COMPAT_MODULES
            .iter()
            .find(|s| s.cudarc_mod == m)
            .map(|s| s.hip_mod)
    })?;

    let ffi_ctx = FfiContext::build(
        &cudarc,
        &hiprc,
        name_map,
        translations,
        adapters,
        COMPAT_MODULES,
    );
    let out_root = repo_root.join("src/import_as_cuda");
    let mut variant_impls: BTreeMap<(String, String), VariantImplBlock> = BTreeMap::new();
    let mut all_rows: Vec<ParityRow> = Vec::new();

    for spec in COMPAT_MODULES {
        let emit_this = only.is_none() || only == Some(spec.cudarc_mod);
        let ffi_out = ffi_ctx.process_module(spec, &mut variant_impls)?;
        let res_out = result::process_module(spec, &cudarc, &hiprc, name_map, adapters);
        let safe_out =
            safe::process_module(spec, &cudarc, &hiprc, name_map, translations, adapters);

        if emit_this {
            let mod_dir = out_root.join(spec.cudarc_mod);
            let sys_gen_path = mod_dir.join("sys_gen.rs");
            write_and_fmt(&sys_gen_path, &ffi_out.code)?;

            if let Some(res_code) = &res_out.code {
                let res_gen_path = mod_dir.join("result_gen.rs");
                write_and_fmt(&res_gen_path, res_code)?;
            }
            if let Some(safe_code) = &safe_out.code {
                let safe_gen_path = mod_dir.join("safe_gen.rs");
                write_and_fmt(&safe_gen_path, safe_code)?;
            }
            println!(
                "  {}: {} sys, {} result, {} safe rows",
                spec.cudarc_mod,
                ffi_out.rows.len(),
                res_out.rows.len(),
                safe_out.rows.len()
            );
        }

        all_rows.extend(ffi_out.rows);
        all_rows.extend(res_out.rows);
        all_rows.extend(safe_out.rows);
    }

    let (types_code, types_rows) = safe::process_types(&cudarc, &hiprc, name_map);
    if only.is_none() || only == Some("types") {
        write_and_fmt(&out_root.join("types_gen.rs"), &types_code)?;
    }
    all_rows.extend(types_rows);

    if only.is_none() {
        let mod_rs = render_root_mod_rs(&cudarc_version);
        write_and_fmt(&out_root.join("mod.rs"), &mod_rs)?;

        let vc_rs = render_variant_consts_rs(&variant_impls);
        write_and_fmt(&out_root.join("variant_consts.rs"), &vc_rs)?;

        let report_md = render_report(&ReportInput {
            cudarc_version: &cudarc_version,
            cudarc_sha256: &cudarc_sha256,
            translations,
            rows: &all_rows,
        });
        let report_path = repo_root
            .join("docs/compat")
            .join(format!("cudarc-{cudarc_version}.md"));
        crate::write_atomic(&report_path, report_md)?;
        println!("wrote {}", report_path.display());
    }

    Ok(())
}

fn write_and_fmt(path: &Path, contents: &str) -> Result<()> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let formatted = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()
        .and_then(|mut child| {
            child.stdin.take()?.write_all(contents.as_bytes()).ok()?;
            let out = child.wait_with_output().ok()?;
            out.status
                .success()
                .then(|| String::from_utf8(out.stdout).ok())
                .flatten()
        });
    crate::write_atomic(path, formatted.as_deref().unwrap_or(contents))
}

fn read_cudarc_metadata(cudarc_dir: &Path) -> Result<(String, String)> {
    let cargo_toml = std::fs::read_to_string(cudarc_dir.join("Cargo.toml"))
        .with_context(|| format!("failed to read {}/Cargo.toml", cudarc_dir.display()))?;
    let mut in_pkg = false;
    let mut version = None;
    for line in cargo_toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_pkg = t == "[package]";
            continue;
        }
        if in_pkg
            && let Some((k, v)) = t.split_once('=')
            && k.trim() == "version"
        {
            version = Some(v.trim().trim_matches('"').to_string());
            break;
        }
    }
    let Some(version) = version else {
        bail!(
            "cannot read package version from {}/Cargo.toml",
            cudarc_dir.display()
        );
    };

    let sha256 = std::fs::read_to_string(cudarc_dir.join("SOURCE"))
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("sha256:").map(|v| v.trim().to_string()))
        })
        .unwrap_or_else(|| "local-source".to_string());
    Ok((version, sha256))
}

fn render_root_mod_rs(cudarc_version: &str) -> String {
    let mut out = format!(
        "// AUTOGENERATED by bindings_generator --compat-cudarc. Do not edit.\n\
         \n\
         //! cudarc-compatible names over hiprc, generated for cudarc {cudarc_version}.\n\
         //!\n\
         //! This module is generated by `bindings_generator` (`--compat-cudarc`);\n\
         //! do not edit it. The names are cudarc's; the types, values and behavior\n\
         //! are HIP's. `docs/compat/cudarc-{cudarc_version}.md` lists every difference.\n\
         //!\n\
         //! # No API stability\n\
         //!\n\
         //! This module follows one pinned cudarc release and promises no API\n\
         //! stability across hiprc releases, not even patch releases. The rest of the\n\
         //! crate keeps normal semver. Pin hiprc exactly if you use this module.\n\
         //!\n\
         //! # Using it from a crate written for cudarc\n\
         //!\n\
         //! Declare the alias in each module that imports `cudarc::…`; a `use` does\n\
         //! not reach submodules.\n\
         //!\n\
         //! ```\n\
         //! use hiprc::import_as_cuda as cudarc;\n\
         //! #[cfg(feature = \"hip\")]\n\
         //! use cudarc::driver::safe::CudaContext;\n\
         //! ```\n\
         \n\
         /// The cudarc release whose names this module follows.\n\
         pub const CUDARC_VERSION: &str = \"{cudarc_version}\";\n\
         \n\
         pub mod types;\n"
    );

    for spec in COMPAT_MODULES {
        out.push_str(&format!(
            "\n#[cfg(feature = \"{}\")]\npub mod {};\n",
            spec.hip_feature, spec.cudarc_mod
        ));
    }

    out.push_str("\nmod variant_consts;\n");
    out
}

fn hip_module_feature_cfg(hip_sys_mod: &str) -> &'static str {
    match hip_sys_mod.split("::").next().unwrap_or("") {
        "hip" => "#[cfg(feature = \"hip\")]",
        "hipblas" => "#[cfg(feature = \"hipblas\")]",
        "hipblas_common" => "#[cfg(any(feature = \"hipblas\", feature = \"hipblaslt\"))]",
        "hipblaslt" => "#[cfg(feature = \"hipblaslt\")]",
        "hipsolver" => "#[cfg(feature = \"hipsolver\")]",
        "hipsparse" => "#[cfg(feature = \"hipsparse\")]",
        "hiprand" => "#[cfg(feature = \"hiprand\")]",
        "hipfft" => "#[cfg(feature = \"hipfft\")]",
        "hiptensor" => "#[cfg(feature = \"hiptensor\")]",
        "hiprtc" => "#[cfg(feature = \"hiprtc\")]",
        "rccl" => "#[cfg(feature = \"rccl\")]",
        _ => "",
    }
}

fn render_variant_consts_rs(impls: &BTreeMap<(String, String), VariantImplBlock>) -> String {
    let mut out = String::from(
        "// AUTOGENERATED by bindings_generator --compat-cudarc. Do not edit.\n\
         //\n\
         // CUDA-named variants of hiprc enums and bitfield newtypes as associated\n\
         // constants. One impl per defining hiprc type (associated consts are\n\
         // crate-wide).\n\
         #![allow(non_upper_case_globals, dead_code)]\n\n",
    );

    for block in impls.values() {
        if block.consts.is_empty() {
            continue;
        }
        let feat_cfg = hip_module_feature_cfg(&block.hip_module);
        if !feat_cfg.is_empty() {
            out.push_str(feat_cfg);
            out.push('\n');
        }
        for attr in format_cfg_attrs(block.type_nodes, block.module_mask, Default::default()) {
            out.push_str(&attr);
            out.push('\n');
        }
        out.push_str("#[doc(hidden)]\n");
        out.push_str(&format!(
            "impl crate::{}::{} {{\n",
            block.hip_module, block.hip_type
        ));
        for vc in block.consts.values() {
            let eff = vc.nodes.intersect(block.type_nodes);
            for attr in format_cfg_attrs(eff, block.type_nodes, Default::default()) {
                out.push_str("    ");
                out.push_str(&attr);
                out.push('\n');
            }
            out.push_str(&format!(
                "    pub const {}: Self = Self::{};\n",
                vc.cu_name, vc.hip_variant
            ));
        }
        out.push_str("}\n\n");
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn make_synthetic_workspace(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let base =
            std::env::temp_dir().join(format!("hiprc-compat-e2e-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let cu = base.join("cudarc");
        let hip = base.join("hiprc");
        std::fs::create_dir_all(cu.join("src")).unwrap();
        std::fs::create_dir_all(hip.join("src")).unwrap();

        std::fs::write(
            cu.join("Cargo.toml"),
            "[package]\nname = \"cudarc\"\nversion = \"0.19.10\"\n[features]\ncuda-12060 = []\ncuda-13040 = []\n",
        )
        .unwrap();
        std::fs::write(cu.join("SOURCE"), "version: 0.19.10\nsha256: deadbeef\n").unwrap();

        std::fs::write(
            cu.join("src/lib.rs"),
            r#"
pub mod types {
    pub trait CudaTypeName {}
}
pub mod driver {
    pub mod sys {
        pub const CUDA_VERSION: u32 = 13040;
        pub const CU_CONST_DIFF: u32 = 1;
        pub type CUdeviceptr = ::core::ffi::c_ulonglong;
        #[repr(u32)]
        pub enum CUresult {
            CUDA_SUCCESS = 0,
            CUDA_ERROR_INVALID_VALUE = 1,
        }
        #[repr(u32)]
        pub enum CUevent_flags {
            CU_EVENT_DEFAULT = 0,
            CU_EVENT_DISABLE_TIMING = 2,
        }
        #[repr(transparent)]
        pub struct CUgraphInstantiate_flags(pub ::core::ffi::c_uint);
        impl CUgraphInstantiate_flags {
            pub const CUDA_GRAPH_INSTANTIATE_FLAG_UPLOAD: CUgraphInstantiate_flags = CUgraphInstantiate_flags(2);
        }
        impl ::core::ops::BitOr<CUgraphInstantiate_flags> for CUgraphInstantiate_flags {
            type Output = Self;
            fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
        }
        #[repr(C)]
        pub struct CUDA_MEMCPY2D {
            pub srcDevice: CUdeviceptr,
        }
        pub unsafe fn cuMemcpyHtoDAsync_v2(
            dstDevice: CUdeviceptr,
            srcHost: *const ::core::ffi::c_void,
            ByteCount: usize,
        ) -> CUresult { loop {} }
        #[cfg(feature = "dynamic-loading")]
        pub unsafe fn is_culib_present() -> bool { true }
    }
    pub mod result {
        pub struct DriverError(pub super::sys::CUresult);
        pub fn init() -> Result<(), DriverError> { Ok(()) }
    }
    pub mod safe {
        pub struct CudaContext;
        pub struct CudaStream;
        pub struct SyncOnDrop<'a>(&'a ());
        pub trait DevicePtr<T> {
            fn device_ptr<'a>(&'a self, stream: &'a CudaStream) -> (super::sys::CUdeviceptr, SyncOnDrop<'a>);
        }
        pub trait DevicePtrMut<T> {
            fn device_ptr_mut<'a>(&'a mut self, stream: &'a CudaStream) -> (super::sys::CUdeviceptr, SyncOnDrop<'a>);
        }
        impl CudaStream {
            pub fn cu_stream(&self) -> usize { 0 }
        }
    }
}
"#,
        )
        .unwrap();

        std::fs::write(
            hip.join("src/lib.rs"),
            r#"
pub mod types {
    pub trait HipTypeName {}
}
pub mod hip {
    pub mod sys {
        pub const hipConstDiff: u32 = 99;
        pub const hipEventDefault: u32 = 0;
        pub const hipEventDisableTiming: u32 = 2;
        pub type hipDeviceptr_t = *mut ::std::os::raw::c_void;
        #[cfg(any(feature = "rocm-06040", feature = "rocm-07000", feature = "rocm-07020", feature = "rocm-07140", feature = "rocm-10000", feature = "rocm-10010", feature = "rocm-10020", feature = "dtk-25040", feature = "dtk-26040", feature = "dtk-26100"))]
        #[repr(u32)]
        pub enum hipError_t {
            hipSuccess = 0,
            hipErrorInvalidValue = 1,
        }
        #[repr(u32)]
        pub enum hipGraphInstantiateFlags {
            hipGraphInstantiateFlagUpload = 2,
        }
        #[repr(C)]
        pub struct HIP_MEMCPY2D {
            pub srcDevice: hipDeviceptr_t,
        }
        pub unsafe fn hipMemcpyHtoDAsync(
            dst: hipDeviceptr_t,
            src: *const ::std::os::raw::c_void,
            sizeBytes: usize,
        ) -> hipError_t { loop {} }
        #[cfg(feature = "dynamic-loading")]
        pub unsafe fn is_lib_present() -> bool { true }
    }
    pub mod result {
        pub struct HipError(pub super::sys::hipError_t);
        pub type HipResult<T> = Result<T, HipError>;
        pub fn init() -> HipResult<()> { Ok(()) }
    }
    pub mod safe {
        pub struct HipContext;
        pub struct HipStream;
        pub struct SyncOnDrop<'a>(&'a ());
        pub trait DevicePtr<T> {
            fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut core::ffi::c_void, SyncOnDrop<'a>);
        }
        pub trait DevicePtrMut<T> {
            fn device_ptr_mut<'a>(&'a mut self, stream: &'a HipStream) -> (*mut core::ffi::c_void, SyncOnDrop<'a>);
        }
    }
}
"#,
        )
        .unwrap();

        (base, cu, hip)
    }

    #[test]
    fn end_to_end_synthetic_pass_and_idempotency() {
        let (base, cu, hip) = make_synthetic_workspace("full");
        let tsv = "\
CUDA_Driver_API_functions->HIP\tCU_CONST_DIFF\t\t\t\t\thipConstDiff\n\
CUDA_Driver_API_functions->HIP\tCUresult\t\t\t\t\thipError_t\n\
CUDA_Driver_API_functions->HIP\tCUDA_SUCCESS\t\t\t\t\thipSuccess\n\
CUDA_Driver_API_functions->HIP\tCUDA_ERROR_INVALID_VALUE\t\t\t\t\thipErrorInvalidValue\n\
CUDA_Driver_API_functions->HIP\tCU_EVENT_DEFAULT\t\t\t\t\thipEventDefault\n\
CUDA_Driver_API_functions->HIP\tCU_EVENT_DISABLE_TIMING\t\t\t\t\thipEventDisableTiming\n\
CUDA_Driver_API_functions->HIP\tCUgraphInstantiate_flags\t\t\t\t\thipGraphInstantiateFlags\n\
CUDA_Driver_API_functions->HIP\tCUDA_GRAPH_INSTANTIATE_FLAG_UPLOAD\t\t\t\t\thipGraphInstantiateFlagUpload\n\
CUDA_Driver_API_functions->HIP\tCUDA_MEMCPY2D\t\t\t\t\thipMemcpy2D\n\
CUDA_Driver_API_functions->HIP\tCUDA_MEMCPY2D\t\t\t\t\tHIP_MEMCPY2D\n\
CUDA_Driver_API_functions->HIP\tcuMemcpyHtoDAsync_v2\t\t\t\t\thipMemcpyHtoDAsync\n";
        let map = NameMap::from_tsv(tsv);

        run_with_inputs(&hip, &cu, None, &map, TRANSLATIONS, HAND_WRITTEN_ADAPTERS)
            .expect("first run");

        let sys_gen =
            std::fs::read_to_string(hip.join("src/import_as_cuda/driver/sys_gen.rs")).unwrap();
        let vc = std::fs::read_to_string(hip.join("src/import_as_cuda/variant_consts.rs")).unwrap();
        let report1 = std::fs::read_to_string(hip.join("docs/compat/cudarc-0.19.10.md")).unwrap();

        // Version constant withheld; differing-value const still mapped by name.
        assert!(!sys_gen.contains("CUDA_VERSION"));
        assert!(sys_gen.contains("pub use crate::hip::sys::hipConstDiff as CU_CONST_DIFF;"));
        // Translated type + size assert + generated wrapper.
        assert!(sys_gen.contains("pub type CUdeviceptr = ::core::ffi::c_ulonglong;"));
        assert!(sys_gen.contains("pub unsafe fn cuMemcpyHtoDAsync_v2("));
        // Struct referencing CUdeviceptr stays an alias (Rule T4) and is reported shape-differs.
        assert!(sys_gen.contains("pub use crate::hip::sys::HIP_MEMCPY2D as CUDA_MEMCPY2D;"));
        // Rebuilt flag enum + rebuilt bitfield newtype with BitOr.
        assert!(sys_gen.contains("pub enum CUevent_flags"));
        assert!(sys_gen.contains("pub struct CUgraphInstantiate_flags"));
        assert!(sys_gen.contains("impl ::core::ops::BitOr<CUgraphInstantiate_flags>"));
        // Dynamic-loading cfg preserved on is_culib_present.
        assert!(sys_gen.contains("#[cfg(feature = \"dynamic-loading\")]"));
        assert!(sys_gen.contains("pub use crate::hip::sys::is_lib_present as is_culib_present;"));
        // Associated consts emitted once in variant_consts.rs.
        assert!(vc.contains("pub const CUDA_SUCCESS: Self = Self::hipSuccess;"));
        // Report checks.
        assert!(report1.contains("| `CUDA_VERSION` | `missing` |"));
        assert!(report1.contains("| `CU_CONST_DIFF` | `aliased` |"));
        assert!(report1.contains("value differs: CUDA=1, HIP=99"));
        assert!(report1.contains("| `CUdeviceptr` | `translated` |"));
        assert!(report1.contains("| `cuMemcpyHtoDAsync_v2` | `translated` |"));
        assert!(report1.contains("| `CUDA_MEMCPY2D` | `shape-differs` |"));
        assert!(report1.contains("| `CUevent_flags` | `rebuilt-flag-type` |"));
        assert!(report1.contains("| `CUgraphInstantiate_flags` | `rebuilt-flag-type` |"));
        assert!(report1.contains("| `DevicePtr` | `translated` |"));
        assert!(report1.contains("| `CudaStream::cu_stream` | `adapted` |"));
        assert!(report1.contains("| tarball sha256 | `deadbeef` |"));

        // Second run must be byte-for-byte identical.
        run_with_inputs(&hip, &cu, None, &map, TRANSLATIONS, HAND_WRITTEN_ADAPTERS)
            .expect("second run");
        let report2 = std::fs::read_to_string(hip.join("docs/compat/cudarc-0.19.10.md")).unwrap();
        assert_eq!(report1, report2);

        let _ = std::fs::remove_dir_all(&base);
    }
}
