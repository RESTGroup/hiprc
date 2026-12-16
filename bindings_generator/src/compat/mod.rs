//! Generates hiprc's `import_as_cuda` compatibility module and parity report.
//!
//! Invoked via:
//! ```text
//! cargo run --manifest-path bindings_generator/Cargo.toml -- \
//!     --compat-cudarc <cudarc source dir>   # or HIPRC_CUDARC_DIR
//! ```

use anyhow::{Context, Result, bail, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub mod cudarc_surface;
pub mod ffi;
pub mod names;
pub mod report;
pub mod result;
pub mod safe;
pub mod table;

use cudarc_surface::{CrateSurface, NodeMask, format_cfg_attrs};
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
        reason: "returns `usize::try_from(hiptensorGetHiprtVersion()).unwrap_or(0)`",
    },
    // driver::result
    HandWrittenAdapter {
        module: "driver",
        tier: "result",
        item: "DriverError",
        reason: "re-export of `hip::result::HipError`",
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
        reason: "forwards to `hip::result::event::create_with_flags`",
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
        item: "stream::null",
        reason: "returns the HIP default-stream handle",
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
    // cusolver::safe
    HandWrittenAdapter {
        module: "cusolver",
        tier: "safe",
        item: "DnHandle::cu",
        reason: "feature-gated CUDA-named raw accessor forwarding to `raw_handle()`",
    },
    // nvrtc::result + safe
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "result",
        item: "NvrtcError",
        reason: "re-export of `hiprtc::result::HipRtcError`",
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
        reason: "re-export of `hip::safe::CodeObject` (construction uses its inherent methods)",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "Ptx::to_src",
        reason: "reads source text or panics on binary HSACO code object",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "CompileOptions",
        reason: "cudarc option struct translated to hipRTC/Clang flags",
    },
    HandWrittenAdapter {
        module: "nvrtc",
        tier: "safe",
        item: "CompileError",
        reason: "cudarc error enum with the five hiprtc failure stages",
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
        reason: "translates `CompileOptions` and drives `nvrtc::result` directly",
    },
];

/// The one cudarc release whose names `import_as_cuda` mirrors.
pub const CUDARC_PIN: &str = "0.19.10";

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
    if let Some(m) = only {
        let valid = m == "types" || COMPAT_MODULES.iter().any(|s| s.cudarc_mod == m);
        ensure!(
            valid,
            "unknown compat module `{m}` (expected one of: driver, runtime, cublas, cublaslt, cusolver, cusparse, curand, cufft, cutensor, nvrtc, nccl, types)"
        );
    }

    let (cudarc_version, cudarc_sha256) = validate_cudarc_dir(cudarc_dir)?;
    validate_hand_written_adapters(repo_root, translations, adapters)?;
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
    struct ModuleOut {
        sys: String,
        result: result::ResultModuleOutput,
        safe: Option<String>,
        counts: (usize, usize, usize),
    }
    let mut outputs: Vec<ModuleOut> = Vec::new();

    // Analyze every module first so validation fails before any file is written.
    for spec in COMPAT_MODULES {
        let ffi_out = ffi_ctx.process_module(spec, &mut variant_impls)?;
        let res_out = result::process_module(spec, &cudarc, &hiprc, name_map, adapters);
        let safe_out =
            safe::process_module(spec, &cudarc, &hiprc, name_map, translations, adapters);
        let counts = (ffi_out.rows.len(), res_out.rows.len(), safe_out.rows.len());
        all_rows.extend(ffi_out.rows);
        all_rows.extend(res_out.rows.iter().cloned());
        all_rows.extend(safe_out.rows);
        verify_hand_written_subs(&out_root, spec.cudarc_mod, &res_out.handwritten_sub_aliases)?;
        outputs.push(ModuleOut {
            sys: ffi_out.code,
            result: res_out,
            safe: safe_out.code,
            counts,
        });
    }
    dedupe_variant_consts(&mut variant_impls, &hiprc);
    validate_variant_collisions(&variant_impls)?;

    let (types_code, types_rows) = safe::process_types(&cudarc, &hiprc, name_map);
    all_rows.extend(types_rows);

    for (spec, out) in COMPAT_MODULES.iter().zip(&outputs) {
        if only.is_some() && only != Some(spec.cudarc_mod) {
            continue;
        }
        let mod_dir = out_root.join(spec.cudarc_mod);
        write_and_fmt(&mod_dir.join("sys_gen.rs"), &out.sys)?;
        write_optional(&mod_dir.join("result_gen.rs"), out.result.code.as_deref())?;
        write_optional(&mod_dir.join("safe_gen.rs"), out.safe.as_deref())?;
        println!(
            "  {}: {} sys, {} result, {} safe rows",
            spec.cudarc_mod, out.counts.0, out.counts.1, out.counts.2
        );
    }
    if only.is_none() || only == Some("types") {
        write_and_fmt(&out_root.join("types_gen.rs"), &types_code)?;
    }
    if only.is_none() {
        let mod_rs = render_root_mod_rs(&cudarc_version);
        write_and_fmt(&out_root.join("mod.rs"), &mod_rs)?;
    }

    // Cross-module outputs are always refreshed so `--only` cannot leave them stale.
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

    Ok(())
}

fn write_optional(path: &Path, code: Option<&str>) -> Result<()> {
    match code {
        Some(code) => write_and_fmt(path, code),
        None => match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e).with_context(|| format!("failed to remove {}", path.display())),
        },
    }
}

fn write_and_fmt(path: &Path, contents: &str) -> Result<()> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let formatted = match Command::new("rustfmt")
        .args(["--edition", "2024"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e).context("failed to spawn rustfmt"),
        Ok(mut child) => {
            child
                .stdin
                .take()
                .expect("rustfmt stdin is piped")
                .write_all(contents.as_bytes())
                .context("failed to write to rustfmt stdin")?;
            let out = child.wait_with_output().context("rustfmt wait failed")?;
            if !out.status.success() {
                bail!(
                    "rustfmt rejected {}:\n{}",
                    path.display(),
                    String::from_utf8_lossy(&out.stderr)
                );
            }
            Some(String::from_utf8(out.stdout).context("rustfmt output is not UTF-8")?)
        }
    };
    crate::write_atomic(path, formatted.as_deref().unwrap_or(contents))
}

/// Checks that `cudarc_dir` holds exactly the pinned cudarc release with provenance.
pub fn validate_cudarc_dir(cudarc_dir: &Path) -> Result<(String, String)> {
    ensure!(
        cudarc_dir.join("Cargo.toml").is_file() && cudarc_dir.join("src/lib.rs").is_file(),
        "invalid cudarc source directory {} (missing Cargo.toml or src/lib.rs)",
        cudarc_dir.display()
    );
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
    let version = version.with_context(|| {
        format!(
            "cannot read package version from {}/Cargo.toml",
            cudarc_dir.display()
        )
    })?;
    ensure!(
        version == CUDARC_PIN,
        "cudarc source at {} is version {version}, but this generator pins cudarc {CUDARC_PIN}; \
         update `CUDARC_PIN`, `scripts/fetch-cudarc-source.sh` and the decision record together",
        cudarc_dir.display()
    );

    let source_path = cudarc_dir.join("SOURCE");
    let source = std::fs::read_to_string(&source_path).with_context(|| {
        format!(
            "missing {}; extract cudarc with scripts/fetch-cudarc-source.sh",
            source_path.display()
        )
    })?;
    let sha256 = source
        .lines()
        .find_map(|l| l.strip_prefix("sha256:").map(|v| v.trim().to_string()))
        .with_context(|| format!("{} has no `sha256:` line", source_path.display()))?;
    ensure!(
        sha256.len() == 64 && sha256.bytes().all(|b| b.is_ascii_hexdigit()),
        "malformed sha256 `{sha256}` in {}",
        source_path.display()
    );
    Ok((version, sha256.to_ascii_lowercase()))
}

fn is_pub(vis: &syn::Visibility) -> bool {
    matches!(vis, syn::Visibility::Public(_))
}

fn use_names(tree: &syn::UseTree, out: &mut Vec<String>) {
    match tree {
        syn::UseTree::Name(n) => out.push(n.ident.to_string()),
        syn::UseTree::Rename(r) => out.push(r.rename.to_string()),
        syn::UseTree::Path(p) => use_names(&p.tree, out),
        syn::UseTree::Group(g) => g.items.iter().for_each(|t| use_names(t, out)),
        syn::UseTree::Glob(_) => {}
    }
}

/// Public items declared by a hand-written compat file: `item` for free items
/// and re-export aliases, `Type::method` for inherent methods, `sub::item`
/// inside inline modules.
fn hand_written_pub_items(path: &Path) -> Result<Vec<String>> {
    fn walk(items: &[syn::Item], prefix: &str, top: bool, out: &mut Vec<String>) {
        for item in items {
            match item {
                syn::Item::Use(u) if top && is_pub(&u.vis) => use_names(&u.tree, out),
                syn::Item::Mod(m) => {
                    if let Some((_, inner)) = &m.content {
                        walk(inner, &format!("{}{}::", prefix, m.ident), false, out);
                    }
                }
                syn::Item::Impl(imp) => {
                    if imp.trait_.is_some() {
                        continue;
                    }
                    let syn::Type::Path(ty) = imp.self_ty.as_ref() else {
                        continue;
                    };
                    let Some(seg) = ty.path.segments.last() else {
                        continue;
                    };
                    for member in &imp.items {
                        if let syn::ImplItem::Fn(f) = member
                            && is_pub(&f.vis)
                        {
                            out.push(format!("{prefix}{}::{}", seg.ident, f.sig.ident));
                        }
                    }
                }
                syn::Item::Fn(i) if is_pub(&i.vis) => out.push(format!("{prefix}{}", i.sig.ident)),
                syn::Item::Struct(i) if is_pub(&i.vis) => out.push(format!("{prefix}{}", i.ident)),
                syn::Item::Enum(i) if is_pub(&i.vis) => out.push(format!("{prefix}{}", i.ident)),
                syn::Item::Trait(i) if is_pub(&i.vis) => out.push(format!("{prefix}{}", i.ident)),
                syn::Item::Type(i) if is_pub(&i.vis) => out.push(format!("{prefix}{}", i.ident)),
                syn::Item::Const(i) if is_pub(&i.vis) => out.push(format!("{prefix}{}", i.ident)),
                syn::Item::Static(i) if is_pub(&i.vis) => out.push(format!("{prefix}{}", i.ident)),
                syn::Item::Union(i) if is_pub(&i.vis) => out.push(format!("{prefix}{}", i.ident)),
                _ => {}
            }
        }
    }
    let src = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let file: syn::File =
        syn::parse_file(&src).with_context(|| format!("failed to parse {}", path.display()))?;
    let mut out = Vec::new();
    walk(&file.items, "", true, &mut out);
    Ok(out)
}

/// Verifies that every hand-written compat file declares only registered
/// adapters or translation-table bridge traits, and that no adapter is stale.
fn validate_hand_written_adapters(
    repo_root: &Path,
    translations: &[table::Translation],
    adapters: &[HandWrittenAdapter],
) -> Result<()> {
    for spec in COMPAT_MODULES {
        let mod_dir = repo_root.join("src/import_as_cuda").join(spec.cudarc_mod);
        let mut actual: BTreeSet<(String, String)> = BTreeSet::new();
        let mut has_hand_written = false;
        for tier in ["sys", "result", "safe", "mod"] {
            let path = mod_dir.join(format!("{tier}.rs"));
            if !path.is_file() {
                continue;
            }
            has_hand_written = true;
            for item in hand_written_pub_items(&path)? {
                let declared = adapters
                    .iter()
                    .any(|a| a.module == spec.cudarc_mod && a.tier == tier && a.item == item);
                let bridged = tier == "safe"
                    && translations.iter().any(|tr| {
                        tr.modules.contains(&spec.cudarc_mod)
                            && tr.traits.iter().any(|tb| tb.cudarc == item)
                    });
                ensure!(
                    declared || bridged,
                    "undeclared hand-written item `{}::{tier}::{item}`: register it in \
                     HAND_WRITTEN_ADAPTERS or move the behavior into the generated layer",
                    spec.cudarc_mod
                );
                actual.insert((tier.to_string(), item));
            }
        }
        if !has_hand_written {
            continue;
        }
        for a in adapters.iter().filter(|a| a.module == spec.cudarc_mod) {
            ensure!(
                actual.contains(&(a.tier.to_string(), a.item.to_string())),
                "stale adapter `{}::{}::{}`: no hand-written file declares it",
                spec.cudarc_mod,
                a.tier,
                a.item
            );
        }
    }
    Ok(())
}

/// A hand-written `result.rs` that owns a cudarc submodule must provide every
/// alias the generator would otherwise have emitted into `result_gen.rs`.
fn verify_hand_written_subs(out_root: &Path, compat_mod: &str, deferred: &[String]) -> Result<()> {
    if deferred.is_empty() {
        return Ok(());
    }
    let path = out_root.join(compat_mod).join("result.rs");
    let src = std::fs::read_to_string(&path).with_context(|| {
        format!(
            "hand-written `{}` is required because adapters own `{compat_mod}::result` submodules",
            path.display()
        )
    })?;
    let file: syn::File =
        syn::parse_file(&src).with_context(|| format!("failed to parse {}", path.display()))?;
    let mut scopes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for item in deferred {
        let (sub, name) = item.split_once("::").unwrap_or(("", item));
        let names = scopes
            .entry(sub.to_string())
            .or_insert_with(|| sub_items(&file, sub));
        ensure!(
            names.contains(name),
            "`{}` must provide `{compat_mod}::result::{item}` itself: `result_gen.rs` skips \
             submodules owned by hand-written adapters",
            path.display()
        );
    }
    Ok(())
}

/// Public functions and re-exports declared directly in inline module `sub`.
fn sub_items(file: &syn::File, sub: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let items: &[syn::Item] = if sub.is_empty() {
        &file.items
    } else {
        let found = file.items.iter().find(|i| match i {
            syn::Item::Mod(m) => m.ident == sub,
            _ => false,
        });
        let Some(syn::Item::Mod(m)) = found else {
            return names;
        };
        m.content
            .as_ref()
            .map_or(&[][..], |(_, inner)| inner.as_slice())
    };
    for item in items {
        match item {
            syn::Item::Use(u) => {
                let mut found = Vec::new();
                use_names(&u.tree, &mut found);
                names.extend(found);
            }
            syn::Item::Fn(f) if is_pub(&f.vis) => {
                names.insert(f.sig.ident.to_string());
            }
            _ => {}
        }
    }
    names
}

/// Type identity of a block's type on each ABI node: `(defining type, nodes)`.
/// hiprc renames types on some nodes (`hipFoo_enum as hipFoo` on DTK).
fn type_identity(
    hiprc: &CrateSurface,
    cache: &mut BTreeMap<(String, String), Vec<(String, NodeMask)>>,
    key: &(String, String),
) -> Vec<(String, NodeMask)> {
    if let Some(v) = cache.get(key) {
        return v.clone();
    }
    let v = hiprc
        .resolve(&key.0, &key.1)
        .map(|(_, defs)| {
            defs.iter()
                .map(|d| (d.name.clone(), d.nodes))
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|| vec![(key.1.clone(), NodeMask::all_hiprc())]);
    cache.insert(key.clone(), v.clone());
    v
}

/// An associated const reaches every alias of its type, so a cudarc name is
/// emitted once per ABI node and defining hiprc type: blocks later in key
/// order yield the nodes an earlier block already covers.
fn dedupe_variant_consts(
    impls: &mut BTreeMap<(String, String), VariantImplBlock>,
    hiprc: &CrateSurface,
) {
    let mut slots: Vec<((String, String), (String, String))> = Vec::new();
    for (key, block) in impls.iter() {
        for ckey in block.consts.keys() {
            slots.push((key.clone(), ckey.clone()));
        }
    }
    slots.sort_by_key(|(key, ckey)| (ckey.0.clone(), key.clone(), ckey.1.clone()));
    let mut cache: BTreeMap<(String, String), Vec<(String, NodeMask)>> = BTreeMap::new();
    let mut taken: BTreeMap<(String, String), NodeMask> = BTreeMap::new();
    for (key, ckey) in &slots {
        let nodes = impls[key].consts[ckey].nodes;
        let mut keep = NodeMask::EMPTY;
        for (def_name, def_nodes) in type_identity(hiprc, &mut cache, key) {
            let overlap = nodes.intersect(def_nodes);
            let t = taken
                .entry((ckey.0.clone(), def_name))
                .or_insert(NodeMask::EMPTY);
            keep = keep.union(overlap.minus(*t));
            *t = t.union(overlap);
        }
        let consts = &mut impls.get_mut(key).expect("iterated key").consts;
        if keep.is_empty() {
            consts.remove(ckey);
        } else {
            consts.get_mut(ckey).expect("iterated key").nodes = keep;
        }
    }
}

/// Two cudarc names may share one HIP variant only when cudarc gives them the
/// same value (true aliases) or the pair is a known CUDA-side alias.
fn validate_variant_collisions(impls: &BTreeMap<(String, String), VariantImplBlock>) -> Result<()> {
    let mut violations = Vec::new();
    for block in impls.values() {
        let mut by_hip: BTreeMap<&str, Vec<&ffi::VariantConst>> = BTreeMap::new();
        for vc in block.consts.values() {
            by_hip.entry(&vc.hip_variant).or_default().push(vc);
        }
        for group in by_hip.into_values() {
            for pair in group.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if a.nodes.intersect(b.nodes).is_empty() {
                    continue;
                }
                let known = |n: &str| {
                    names::MANY_TO_ONE_ALLOWLIST
                        .iter()
                        .any(|(t, name)| *t == block.hip_type && *name == n)
                };
                let same_value = matches!((a.cu_value, b.cu_value), (Some(x), Some(y)) if x == y);
                if !(same_value || known(&a.cu_name) || known(&b.cu_name)) {
                    violations.push(format!(
                        "`{}::{}`: `{}` and `{}` both map to `{}` on overlapping ABI nodes \
                         with different CUDA values ({:?} vs {:?}); denylist one of them",
                        block.hip_module,
                        block.hip_type,
                        a.cu_name,
                        b.cu_name,
                        a.hip_variant,
                        a.cu_value,
                        b.cu_value
                    ));
                }
            }
        }
    }
    if violations.is_empty() {
        Ok(())
    } else {
        bail!(
            "lossy variant collisions ({}):\n  {}",
            violations.len(),
            violations.join("\n  ")
        )
    }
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
         //! A crate written against cudarc switches with one cfg-gated alias per\n\
         //! module that imports `cudarc::…`; a `use` does not reach submodules.\n\
         //!\n\
         //! ```\n\
         //! #[cfg(feature = \"cuda\")]\n\
         //! use cudarc;\n\
         //! #[cfg(not(feature = \"cuda\"))]\n\
         //! use hiprc::import_as_cuda as cudarc;\n\
         //!\n\
         //! // Every existing `use cudarc::…` line below the alias stays unchanged.\n\
         //! #[cfg(feature = \"hip\")]\n\
         //! use cudarc::driver::safe::CudaContext;\n\
         //! ```\n\
         //!\n\
         //! The names can also be spelled `hiprc::import_as_cuda::…`.\n\
         //!\n\
         //! # Semantic differences\n\
         //!\n\
         //! Names and signatures do not imply CUDA behavior. HIP has no CUDA\n\
         //! contexts, and peer access is device-scoped rather than context-scoped.\n\
         //! The default stream follows HIP's ordering rules; cross-device event\n\
         //! ordering is not CUDA's. `docs/compat/cudarc-{cudarc_version}.md`\n\
         //! records these exceptions separately from the symbol table.\n\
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
    use cudarc_surface::{CrateSurface, NodeMask};
    use std::path::PathBuf;

    const FAKE_SHA: &str = "deadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef";

    fn adapter(module: &'static str, tier: &'static str, item: &'static str) -> HandWrittenAdapter {
        HandWrittenAdapter {
            module,
            tier,
            item,
            reason: "test",
        }
    }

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
        std::fs::write(
            cu.join("SOURCE"),
            format!("version: 0.19.10\nsha256: {FAKE_SHA}\n"),
        )
        .unwrap();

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
        #[repr(C)]
        pub struct CUDA_RESOURCE_DESC {
            pub res: CUDA_RESOURCE_DESC__bindgen_ty_1,
        }
        #[repr(C)]
        pub union CUDA_RESOURCE_DESC__bindgen_ty_1 {
            pub linear: CUDA_RESOURCE_DESC__bindgen_ty_1__bindgen_ty_2,
        }
        #[repr(C)]
        pub struct CUDA_RESOURCE_DESC__bindgen_ty_1__bindgen_ty_2 {
            pub devPtr: CUdeviceptr,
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
        #[repr(C)]
        pub struct hipResourceDesc {
            pub res: hipResourceDesc__bindgen_ty_1,
        }
        #[repr(C)]
        pub union hipResourceDesc__bindgen_ty_1 {
            pub linear: hipResourceDesc__bindgen_ty_1__bindgen_ty_2,
        }
        #[repr(C)]
        pub struct hipResourceDesc__bindgen_ty_1__bindgen_ty_2 {
            pub devPtr: hipDeviceptr_t,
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
CUDA_Driver_API_functions->HIP\tCUDA_RESOURCE_DESC\t\t\t\t\thipResourceDesc\n\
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
        // Rule T4 also looks through nested anonymous bindgen records.
        assert!(
            sys_gen.contains("pub use crate::hip::sys::hipResourceDesc as CUDA_RESOURCE_DESC;")
        );
        assert!(report1.contains("| `CUDA_RESOURCE_DESC` | `shape-differs` |"));
        assert!(report1.contains("res.linear.devPtr"), "{report1}");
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
        assert!(report1.contains("| tarball sha256 | `deadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef` |"));

        // Second run must be byte-for-byte identical.
        run_with_inputs(&hip, &cu, None, &map, TRANSLATIONS, HAND_WRITTEN_ADAPTERS)
            .expect("second run");
        let report2 = std::fs::read_to_string(hip.join("docs/compat/cudarc-0.19.10.md")).unwrap();
        assert_eq!(report1, report2);

        // `--only` refreshes the selected module plus the cross-module outputs.
        run_with_inputs(
            &hip,
            &cu,
            Some("driver"),
            &map,
            TRANSLATIONS,
            HAND_WRITTEN_ADAPTERS,
        )
        .expect("only run");
        let vc2 =
            std::fs::read_to_string(hip.join("src/import_as_cuda/variant_consts.rs")).unwrap();
        assert_eq!(vc, vc2);

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn pin_and_provenance_are_enforced() {
        let (base, cu, _) = make_synthetic_workspace("pin");
        assert_eq!(validate_cudarc_dir(&cu).unwrap().1, FAKE_SHA);

        std::fs::write(
            cu.join("Cargo.toml"),
            "[package]\nname = \"cudarc\"\nversion = \"0.19.9\"\n",
        )
        .unwrap();
        let err = validate_cudarc_dir(&cu).unwrap_err().to_string();
        assert!(err.contains("pins cudarc 0.19.10"), "{err}");

        std::fs::write(
            cu.join("Cargo.toml"),
            "[package]\nname = \"cudarc\"\nversion = \"0.19.10\"\n[features]\ncuda-12060 = []\ncuda-13040 = []\n",
        )
        .unwrap();
        std::fs::write(cu.join("SOURCE"), "version: 0.19.10\nsha256: nope\n").unwrap();
        let err = validate_cudarc_dir(&cu).unwrap_err().to_string();
        assert!(err.contains("malformed sha256"), "{err}");

        std::fs::remove_file(cu.join("SOURCE")).unwrap();
        let err = validate_cudarc_dir(&cu).unwrap_err().to_string();
        assert!(err.contains("missing"), "{err}");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn hand_written_items_must_match_the_adapter_registry() {
        let (base, cu, hip) = make_synthetic_workspace("adapters");
        let dir = hip.join("src/import_as_cuda/driver");
        std::fs::create_dir_all(&dir).unwrap();
        let map = NameMap::default();
        let write = |body: &str| std::fs::write(dir.join("safe.rs"), body).unwrap();
        let run = |adapters: &[HandWrittenAdapter]| {
            run_with_inputs(&hip, &cu, None, &map, TRANSLATIONS, adapters)
                .map(|_| ())
                .map_err(|e| e.to_string())
        };

        // Public methods must be registered.
        write("impl CudaStream { pub fn cu_stream(&self) {} pub fn surprise(&self) {} }");
        let err = run(&[adapter("driver", "safe", "CudaStream::cu_stream")]).unwrap_err();
        assert!(
            err.contains("undeclared hand-written item `driver::safe::CudaStream::surprise`"),
            "{err}"
        );

        // Registered adapters must exist.
        write("impl CudaStream { pub fn cu_stream(&self) {} }");
        let err = run(&[
            adapter("driver", "safe", "CudaStream::cu_stream"),
            adapter("driver", "safe", "CudaEvent::cu_event"),
        ])
        .unwrap_err();
        assert!(
            err.contains("stale adapter `driver::safe::CudaEvent::cu_event`"),
            "{err}"
        );

        // Trait-impl methods and private items do not count.
        write(
            "pub trait DevicePtr<T> {}\n\
             impl<T> DevicePtr<T> for () {}\n\
             impl CudaStream { pub fn cu_stream(&self) {} fn hidden(&self) {} }",
        );
        run(&[adapter("driver", "safe", "CudaStream::cu_stream")]).expect("registered");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn hand_written_submodule_owns_its_aliases() {
        let (base, cu, hip) = make_synthetic_workspace("submodule");
        for (path, anchor, extra) in [
            (
                &cu,
                "pub struct DriverError(pub super::sys::CUresult);",
                "pub mod event {\n            pub unsafe fn cuEventRecord(flag: u32) -> super::super::sys::CUresult { loop {} }\n        }\n        ",
            ),
            (
                &hip,
                "pub struct HipError(pub super::sys::hipError_t);",
                "pub mod event {\n            pub unsafe fn hipEventRecord(flag: u32) -> super::super::sys::hipError_t { loop {} }\n        }\n        ",
            ),
        ] {
            let path = path.join("src/lib.rs");
            let src = std::fs::read_to_string(&path).unwrap();
            assert!(src.contains(anchor));
            std::fs::write(&path, src.replace(anchor, &format!("{extra}{anchor}"))).unwrap();
        }
        let map = NameMap::from_tsv(
            "CUDA_Driver_API_functions->HIP\tcuEventRecord\t\t\t\t\thipEventRecord\n\
             CUDA_Driver_API_functions->HIP\tCUresult\t\t\t\t\thipError_t\n",
        );
        let adapters = [adapter("driver", "result", "event::record")];
        let hw = hip.join("src/import_as_cuda/driver/result.rs");
        std::fs::create_dir_all(hw.parent().unwrap()).unwrap();

        let err = run_with_inputs(&hip, &cu, None, &map, TRANSLATIONS, &adapters)
            .unwrap_err()
            .to_string();
        assert!(err.contains("hand-written"), "{err}");

        std::fs::write(&hw, "pub mod event {\n    pub fn record() {}\n}\n").unwrap();
        let err = run_with_inputs(&hip, &cu, None, &map, TRANSLATIONS, &adapters)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("must provide `driver::result::event::cuEventRecord`"),
            "{err}"
        );

        std::fs::write(
            &hw,
            "pub mod event {\n    pub fn record() {}\n    pub use crate::hip::result::event::hipEventRecord as cuEventRecord;\n}\n",
        )
        .unwrap();
        run_with_inputs(&hip, &cu, None, &map, TRANSLATIONS, &adapters).expect("re-exported");
        let res_gen =
            std::fs::read_to_string(hip.join("src/import_as_cuda/driver/result_gen.rs")).unwrap();
        assert!(!res_gen.contains("pub mod event"), "{res_gen}");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn lossy_variant_collisions_are_rejected() {
        use ffi::{VariantConst, VariantImplBlock};
        let vc = |cu: &'static str, hip: &'static str, value: i128| VariantConst {
            cu_name: cu.to_string(),
            hip_variant: hip.to_string(),
            nodes: NodeMask::all_hiprc(),
            cu_value: Some(value),
        };
        let key = ("hip::sys".to_string(), "hipDeviceAttribute_t".to_string());
        let mut impls = BTreeMap::new();
        impls.insert(
            key.clone(),
            VariantImplBlock {
                hip_module: "hip::sys".to_string(),
                hip_type: "hipDeviceAttribute_t".to_string(),
                type_nodes: NodeMask::all_hiprc(),
                module_mask: NodeMask::all_hiprc(),
                consts: [
                    (
                        (
                            "CU_DEVICE_ATTRIBUTE_GPU_OVERLAP".to_string(),
                            "hipDeviceAttributeAsyncEngineCount".to_string(),
                        ),
                        vc(
                            "CU_DEVICE_ATTRIBUTE_GPU_OVERLAP",
                            "hipDeviceAttributeAsyncEngineCount",
                            27,
                        ),
                    ),
                    (
                        (
                            "cudaDevAttrAsyncEngineCount".to_string(),
                            "hipDeviceAttributeAsyncEngineCount".to_string(),
                        ),
                        vc(
                            "cudaDevAttrAsyncEngineCount",
                            "hipDeviceAttributeAsyncEngineCount",
                            16,
                        ),
                    ),
                ]
                .into_iter()
                .collect(),
            },
        );
        let err = validate_variant_collisions(&impls).unwrap_err().to_string();
        assert!(err.contains("lossy variant collision"), "{err}");

        // Driver/runtime twins of one value may share the HIP variant.
        impls.get_mut(&key).unwrap().consts.clear();
        impls.get_mut(&key).unwrap().consts.insert(
            (
                "CU_DEVICE_ATTRIBUTE_CLOCK_RATE".to_string(),
                "hipDeviceAttributeClockRate".to_string(),
            ),
            vc(
                "CU_DEVICE_ATTRIBUTE_CLOCK_RATE",
                "hipDeviceAttributeClockRate",
                13,
            ),
        );
        impls.get_mut(&key).unwrap().consts.insert(
            (
                "cudaDevAttrClockRate".to_string(),
                "hipDeviceAttributeClockRate".to_string(),
            ),
            vc("cudaDevAttrClockRate", "hipDeviceAttributeClockRate", 13),
        );
        validate_variant_collisions(&impls).expect("twins");
    }

    #[test]
    fn associated_consts_are_emitted_once_per_type_identity() {
        use ffi::{VariantConst, VariantImplBlock};
        let dir = std::env::temp_dir().join(format!("hiprc-dedupe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            "pub mod hip {\n\
             \x20   pub mod sys {\n\
             \x20       #[cfg(feature = \"rocm-10020\")]\n\
             \x20       pub enum hipFoo { hipFooA = 0 }\n\
             \x20       #[cfg(feature = \"dtk-26100\")]\n\
             \x20       pub enum hipFoo_enum { HIP_FOO_A = 0 }\n\
             \x20       #[cfg(feature = \"dtk-26100\")]\n\
             \x20       pub use self::hipFoo_enum as hipFoo;\n\
             \x20   }\n\
             }\n",
        )
        .unwrap();
        let hiprc = CrateSurface::scan_hiprc(&dir.join("src")).unwrap();
        let _ = std::fs::remove_dir_all(&dir);

        let vc = |cu: &'static str, hip: &'static str, nodes: NodeMask| VariantConst {
            cu_name: cu.to_string(),
            hip_variant: hip.to_string(),
            nodes,
            cu_value: Some(0),
        };
        let mut impls = BTreeMap::new();
        for (ty, (hip, nodes)) in [
            ("hipFoo", ("hipFooA", NodeMask::all_hiprc())),
            ("hipFoo_enum", ("HIP_FOO_A", NodeMask::all_hiprc())),
        ] {
            let mut consts = BTreeMap::new();
            consts.insert(
                ("CU_FOO_A".to_string(), hip.to_string()),
                vc("CU_FOO_A", hip, nodes),
            );
            impls.insert(
                ("hip::sys".to_string(), ty.to_string()),
                VariantImplBlock {
                    hip_module: "hip::sys".to_string(),
                    hip_type: ty.to_string(),
                    type_nodes: nodes,
                    module_mask: nodes,
                    consts,
                },
            );
        }
        dedupe_variant_consts(&mut impls, &hiprc);
        let rendered = render_variant_consts_rs(&impls);
        assert_eq!(
            rendered.matches("pub const CU_FOO_A: Self").count(),
            1,
            "{rendered}"
        );
    }
}
