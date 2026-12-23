//! Generates the committed `sys` bindings from ROCm header snapshots.
//!
//! Usage (from the repository root):
//!
//! ```text
//! cargo run --manifest-path bindings_generator/Cargo.toml -- \
//!     --headers-dir ~/rocm/downloads/hiprc-rocm-headers
//! ```
//!
//! The snapshots are produced by `scripts/fetch-rocm-headers.sh`; no ROCm
//! installation is needed to generate bindings.

use anyhow::{Context, Result};
use bindgen::{Builder, EnumVariation};
use clap::Parser;
use proc_macro2::TokenTree;
use quote::{ToTokens, quote};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod canonical;
mod compat;
mod merge;
mod modules;
#[path = "../../releases.rs"]
mod releases;
mod result_gen;
mod snapshots;

use crate::modules::{MODULES, ModuleConfig, PreV7Rewrite};
use crate::releases::AbiFamily;

/// Writes `contents` to a sibling temporary file and renames it into place.
pub(crate) fn write_atomic(path: &Path, contents: impl AsRef<[u8]>) -> Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)
        .with_context(|| format!("failed to create {}", parent.display()))?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .with_context(|| format!("invalid output path {}", path.display()))?;
    let temp = parent.join(format!(".{name}.tmp-{}", std::process::id()));
    std::fs::write(&temp, contents)
        .with_context(|| format!("failed to write {}", temp.display()))?;
    if let Err(error) = std::fs::rename(&temp, path) {
        let _ = std::fs::remove_file(&temp);
        return Err(error).with_context(|| format!("failed to replace {}", path.display()));
    }
    Ok(())
}

#[derive(Parser)]
#[command(
    version,
    about = "Generates hiprc sys bindings from ROCm header snapshots"
)]
struct Args {
    /// Directory containing `manifest.tsv` and per-release include trees.
    #[arg(long)]
    headers_dir: Option<PathBuf>,

    /// Generate `src/import_as_cuda` and `docs/compat/cudarc-<version>.md` from
    /// a pinned cudarc source directory (runs only this pass; no header
    /// snapshots or bindgen). Also read from `HIPRC_CUDARC_DIR`.
    #[arg(long)]
    compat_cudarc: Option<PathBuf>,

    /// Generate only the named module (hip, hipblas_common, hiprtc, hipblas,
    /// hipblaslt, hipfft, hiprand, hiptensor, hipsolver, hipsparse, hipsparselt,
    /// rocblas, rocsolver, miopen, rocprofiler, rccl, roctx; or in
    /// `--compat-cudarc` mode: driver, runtime, cublas, cublaslt, cusolver,
    /// cusparse, curand, cufft, cutensor, nvrtc, nccl, types).
    #[arg(long)]
    only: Option<String>,

    /// Print the resolved snapshot set, then exit.
    #[arg(long)]
    print_env: bool,
}

/// Reads a directory from the environment, rejecting empty values.
fn env_dir(name: &str) -> Result<Option<PathBuf>> {
    match std::env::var_os(name) {
        None => Ok(None),
        Some(v) if v.is_empty() => {
            anyhow::bail!("{name} is set but empty; unset it or pass a directory")
        }
        Some(v) => Ok(Some(PathBuf::from(v))),
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("bindings_generator lives under the hiprc repository root");

    // CLI flags win over the environment; the two passes never mix.
    let compat_dir = if let Some(dir) = args.compat_cudarc {
        anyhow::ensure!(
            args.headers_dir.is_none(),
            "--compat-cudarc cannot be combined with --headers-dir"
        );
        Some(dir)
    } else if args.headers_dir.is_some() {
        None
    } else {
        let env_cudarc = env_dir("HIPRC_CUDARC_DIR")?;
        anyhow::ensure!(
            env_cudarc.is_none() || std::env::var_os("HIPRC_HEADERS_DIR").is_none(),
            "both HIPRC_HEADERS_DIR and HIPRC_CUDARC_DIR are set; \
             pass --headers-dir or --compat-cudarc to choose the pass"
        );
        env_cudarc
    };

    if let Some(cudarc_dir) = compat_dir {
        let (version, sha256) = compat::validate_cudarc_dir(&cudarc_dir)?;
        println!(
            "cudarc source: {} (cudarc {version}, tarball sha256 {sha256})",
            cudarc_dir.display()
        );
        if args.print_env {
            return Ok(());
        }
        return compat::run(repo_root, &cudarc_dir, args.only.as_deref());
    }

    let headers_dir = match args.headers_dir {
        Some(dir) => dir,
        None => env_dir("HIPRC_HEADERS_DIR")?.context(
            "no header snapshots; pass --headers-dir or set HIPRC_HEADERS_DIR \
             (create them with scripts/fetch-rocm-headers.sh), or pass --compat-cudarc",
        )?,
    };
    let snapshots = snapshots::load(&headers_dir)?;
    println!("header snapshots: {}", headers_dir.display());
    for snapshot in &snapshots {
        println!("  {} ({})", snapshot.label, snapshot.include.display());
    }
    if args.print_env {
        return Ok(());
    }

    let mut owners: BTreeMap<&'static str, merge::ModuleItems> = BTreeMap::new();

    for module in module_order(MODULES)? {
        if let Some(only) = &args.only
            && module.name != only.as_str()
        {
            continue;
        }

        for reuse in module.reuse {
            if !owners.contains_key(reuse.owner) {
                let path = repo_root
                    .join("src")
                    .join(reuse.owner)
                    .join("sys")
                    .join("mod.rs");
                let items = merge::collect_module_items(&path).with_context(|| {
                    format!(
                        "cannot validate `{}` reuse against `{}`; generate it first",
                        module.name, reuse.owner
                    )
                })?;
                owners.insert(reuse.owner, items);
            }
        }

        let wrapper = repo_root
            .join("src")
            .join(module.name)
            .join("sys")
            .join("wrapper.h");
        anyhow::ensure!(
            wrapper.is_file(),
            "missing wrapper header {}",
            wrapper.display()
        );

        let raw_dir = repo_root.join("target").join("bindings");
        std::fs::create_dir_all(&raw_dir)?;

        let selected = snapshots::select_for_module(&snapshots, module.header);
        anyhow::ensure!(
            !selected.is_empty(),
            "no header snapshot provides {}",
            module.header
        );
        println!(
            "  {}: {}",
            module.name,
            selected
                .iter()
                .map(|snapshot| snapshot.label.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );

        let mut raw_files = Vec::with_capacity(selected.len());
        for snapshot in &selected {
            let raw_file = raw_dir.join(format!("{}-{}.rs", module.name, snapshot.label));
            run_bindgen(module, &wrapper, snapshot, &raw_file)?;
            raw_files.push(raw_file);
        }

        let output = repo_root
            .join("src")
            .join(module.name)
            .join("sys")
            .join("mod.rs");
        merge::merge_bindings(module, &selected, &raw_files, &output, &owners)?;
        owners.insert(module.name, merge::collect_module_items(&output)?);
        if module.result_status_type.is_some() {
            result_gen::generate_result(module, &output, repo_root)?;
            println!(
                "wrote {}",
                repo_root
                    .join("src")
                    .join(module.name)
                    .join("result.rs")
                    .display()
            );
        }
        println!("wrote {}", output.display());
    }
    Ok(())
}

/// Orders modules so every reuse owner is generated before its reusers.
fn module_order(all: &[modules::ModuleConfig]) -> Result<Vec<&modules::ModuleConfig>> {
    let mut order = Vec::new();
    for module in all {
        visit_module(module, all, &mut Vec::new(), &mut order)?;
    }
    Ok(order)
}

fn visit_module<'a>(
    module: &'a modules::ModuleConfig,
    all: &'a [modules::ModuleConfig],
    visiting: &mut Vec<&'static str>,
    order: &mut Vec<&'a modules::ModuleConfig>,
) -> Result<()> {
    if order.iter().any(|done| std::ptr::eq(*done, module)) {
        return Ok(());
    }
    anyhow::ensure!(
        !visiting.contains(&module.name),
        "cycle in reuse ownership at `{}`",
        module.name
    );
    visiting.push(module.name);
    for reuse in module.reuse {
        let owner = all
            .iter()
            .find(|candidate| candidate.name == reuse.owner)
            .with_context(|| {
                format!(
                    "{}: reuse owner `{}` is not a configured module",
                    module.name, reuse.owner
                )
            })?;
        visit_module(owner, all, visiting, order)?;
    }
    visiting.pop();
    order.push(module);
    Ok(())
}

fn run_bindgen(
    module: &modules::ModuleConfig,
    wrapper: &Path,
    snapshot: &snapshots::Snapshot,
    output: &Path,
) -> Result<()> {
    let mut builder = Builder::default()
        .header(wrapper.to_string_lossy())
        .clang_arg(format!("-I{}", snapshot.include.display()))
        .clang_arg("-D__HIP_PLATFORM_AMD__=1")
        // The 7.0-era hip fp8/bf16 headers carry device-only warp-sync
        // builtins and `_Float16` narrowing that C++ cannot parse; bindgen
        // needs only the type declarations, so the fp8 conversion header is
        // skipped outright and the device builtin blocks are disabled.
        .clang_arg("-DHIP_DISABLE_WARP_SYNC_BUILTINS=1")
        .clang_arg("-D_HIP_INCLUDE_HIP_AMD_DETAIL_HIP_FP8_H_")
        .clang_arg("-x")
        .clang_arg("c++")
        .clang_arg("-std=c++17")
        .default_enum_style(EnumVariation::Rust {
            non_exhaustive: false,
        })
        .derive_default(false)
        .derive_eq(true)
        .derive_hash(true)
        .derive_ord(true)
        .generate_comments(false)
        .layout_tests(false)
        .allowlist_recursively(true);

    if module.pre_v7_rewrite == PreV7Rewrite::HipComplex && snapshot.hip_version.0 < 7 {
        builder = builder.clang_arg("-DROCM_MATHLIBS_API_USE_HIP_COMPLEX=1");
    }

    for pattern in module.allow_functions {
        builder = builder.allowlist_function(pattern);
    }
    for pattern in module.block_functions {
        builder = builder.blocklist_function(pattern);
    }
    for pattern in module.block_types {
        builder = builder.blocklist_type(pattern);
    }
    for pattern in effective_bitfield_enums(module) {
        builder = builder.bitfield_enum(pattern);
    }
    for pattern in module.allow_types {
        builder = builder.allowlist_type(pattern);
    }
    for pattern in module.allow_vars {
        builder = builder.allowlist_var(pattern);
    }

    builder
        .generate()
        .with_context(|| format!("bindgen failed for module {}", module.name))?
        .write_to_file(output)
        .with_context(|| format!("failed to write {}", output.display()))?;

    normalize_vector_types(output)?;

    if snapshot.hip_version.0 < 7 {
        normalize_pre_v7(module.pre_v7_rewrite, output)?;
    }

    // DTK 26.10 packages HIP 7.2 but keeps the pre-7.0 hipBLASLt FP8 field
    // spelling; normalize it regardless of the HIP version.
    if module.pre_v7_rewrite == PreV7Rewrite::HipBlasLtFp8 {
        normalize_pre_v7_hipblaslt_fp8(output)?;
    }

    if snapshot.family == AbiFamily::Dtk {
        normalize_dtk(module, output)?;
    }

    if module.name == "hiprand" {
        normalize_half_copy(output)?;
    }

    canonical::normalize(module, snapshot, output)?;

    strip_unused_opaque_arrays(output)?;

    Ok(())
}

/// Returns `bitfield_enums` for `module` and its transitive reuse owners so
/// reused bitfield types keep identical representations across modules.
fn effective_bitfield_enums(module: &ModuleConfig) -> Vec<&'static str> {
    fn collect(module: &ModuleConfig, out: &mut Vec<&'static str>) {
        for &pattern in module.bitfield_enums {
            if !out.contains(&pattern) {
                out.push(pattern);
            }
        }
        for reuse in module.reuse {
            if let Some(owner) = MODULES.iter().find(|m| m.name == reuse.owner) {
                collect(owner, out);
            }
        }
    }
    let mut out = Vec::new();
    collect(module, &mut out);
    out
}

/// Replaces bindgen's opaque-array fallbacks for HIP C++ vector templates
/// (`float2`, `double2`, `uint3`) with ABI-correct structs.
///
/// Bindgen turns `HIP_vector_type<T, N>` into `__BindgenOpaqueArray*` byte/word
/// arrays, which have integer SysV ABI class instead of SSE for `float2` and
/// `double2`. Both C++ `HIP_vector_base<double, 2>` (the 7.0+ `alignas(16)`
/// struct and the 6.4/DTK union) pass in two XMM registers on x86_64, matching
/// a flat `#[repr(C, align(16))]` struct of two `f64` fields.
fn normalize_vector_types(output: &Path) -> Result<()> {
    const FLOAT_OLD: &str = "pub type float2 = __BindgenOpaqueArray8<[u8; 8usize]>;";
    const DOUBLE_OLD: &str = "pub type double2 = __BindgenOpaqueArray16<[u8; 16usize]>;";
    const UINT3_OLD: &str = "pub type uint3 = __BindgenOpaqueArray<[u32; 3usize]>;";

    let text = std::fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let has_float = text.contains(FLOAT_OLD);
    let has_double = text.contains(DOUBLE_OLD);
    let has_uint3 = text.contains(UINT3_OLD);
    anyhow::ensure!(
        has_float == has_double,
        "{}: found only one of the HIP vector typedefs; bindgen output changed",
        output.display()
    );
    if !has_float && !has_uint3 {
        return Ok(());
    }

    let float_new = "\
/// HIP `float2`, the storage behind `hipFloatComplex`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C, align(8))]
pub struct float2 {
    pub x: f32,
    pub y: f32,
}";
    let double_new = "\
/// HIP `double2`, the storage behind `hipDoubleComplex`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C, align(16))]
pub struct double2 {
    pub x: f64,
    pub y: f64,
}

impl double2 {
    /// Builds a `double2` from its two lanes.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Returns the first lane.
    pub const fn x(self) -> f64 {
        self.x
    }

    /// Returns the second lane.
    pub const fn y(self) -> f64 {
        self.y
    }
}";
    let uint3_new = "\
/// HIP `uint3`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(C)]
pub struct uint3 {
    pub x: ::std::os::raw::c_uint,
    pub y: ::std::os::raw::c_uint,
    pub z: ::std::os::raw::c_uint,
}";
    let normalized = text
        .replace(FLOAT_OLD, float_new)
        .replace(DOUBLE_OLD, double_new)
        .replace(UINT3_OLD, uint3_new);
    anyhow::ensure!(
        !normalized.contains(FLOAT_OLD)
            && !normalized.contains(DOUBLE_OLD)
            && !normalized.contains(UINT3_OLD),
        "{}: HIP vector typedef normalization did not replace every occurrence",
        output.display()
    );
    write_atomic(output, normalized)?;
    Ok(())
}

/// Adds `Copy` and `Clone` to `hiprand`'s trivial `__half` wrapper.
///
/// Bindgen omits `Copy`/`Clone` because `hip_fp16_gcc.h` declares C++
/// assignment operators on `struct __half`, even though the layout is a single
/// `unsigned short` and `std::is_trivially_copyable_v<__half>` is true.
fn normalize_half_copy(output: &Path) -> Result<()> {
    let text = std::fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let mut file =
        syn::parse_file(&text).with_context(|| format!("failed to parse {}", output.display()))?;
    let mut found = false;
    for item in &mut file.items {
        let syn::Item::Struct(item_struct) = item else {
            continue;
        };
        if item_struct.ident != "__half" {
            continue;
        }
        let syn::Fields::Named(fields) = &item_struct.fields else {
            anyhow::bail!("{}: unexpected `__half` field shape", output.display());
        };
        anyhow::ensure!(
            fields.named.len() == 1
                && fields.named[0].ident.as_ref().is_some_and(|id| id == "__x")
                && fields.named[0].ty.to_token_stream().to_string()
                    == ":: std :: os :: raw :: c_ushort",
            "{}: `__half` layout changed; verify Copy soundness",
            output.display()
        );
        let has_copy = item_struct.attrs.iter().any(|attr| {
            attr.path().is_ident("derive") && attr.to_token_stream().to_string().contains("Copy")
        });
        if !has_copy {
            let mut updated = false;
            for attr in &mut item_struct.attrs {
                if attr.path().is_ident("derive") {
                    let mut traits: syn::punctuated::Punctuated<syn::Path, syn::Token![,]> =
                        attr.parse_args_with(syn::punctuated::Punctuated::parse_terminated)?;
                    traits.push(syn::parse_quote!(Copy));
                    traits.push(syn::parse_quote!(Clone));
                    *attr = syn::parse_quote!(#[derive(#traits)]);
                    updated = true;
                    break;
                }
            }
            if !updated {
                item_struct
                    .attrs
                    .push(syn::parse_quote!(#[derive(Copy, Clone)]));
            }
        }
        found = true;
        break;
    }
    anyhow::ensure!(
        found,
        "{}: could not find `pub struct __half`",
        output.display()
    );
    write_atomic(output, quote!(#file).to_string())?;
    Ok(())
}

/// Drops bindgen's `__BindgenOpaqueArray*` helper definitions when normalization
/// has replaced every reference to them.
fn strip_unused_opaque_arrays(output: &Path) -> Result<()> {
    const HELPERS: [&str; 3] = [
        "__BindgenOpaqueArray",
        "__BindgenOpaqueArray8",
        "__BindgenOpaqueArray16",
    ];
    let text = std::fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    if !HELPERS.iter().any(|name| text.contains(name)) {
        return Ok(());
    }

    let mut file =
        syn::parse_file(&text).with_context(|| format!("failed to parse {}", output.display()))?;

    let helper_of = |item: &syn::Item| -> Option<&'static str> {
        match item {
            syn::Item::Struct(s) => HELPERS.iter().copied().find(|&h| s.ident == h),
            syn::Item::Impl(imp) => {
                let syn::Type::Path(path) = imp.self_ty.as_ref() else {
                    return None;
                };
                let ident = &path.path.segments.last()?.ident;
                HELPERS.iter().copied().find(|&h| ident == h)
            }
            _ => None,
        }
    };

    fn stream_contains_ident(stream: proc_macro2::TokenStream, target: &str) -> bool {
        stream.into_iter().any(|tt| match tt {
            TokenTree::Ident(id) => id == target,
            TokenTree::Group(group) => stream_contains_ident(group.stream(), target),
            _ => false,
        })
    }

    let mut unused = Vec::new();
    for &helper in &HELPERS {
        let referenced = file.items.iter().any(|item| {
            helper_of(item) != Some(helper) && stream_contains_ident(item.to_token_stream(), helper)
        });
        if !referenced {
            unused.push(helper);
        }
    }
    if unused.is_empty() {
        return Ok(());
    }

    let before = file.items.len();
    file.items
        .retain(|item| !helper_of(item).is_some_and(|h| unused.contains(&h)));
    if file.items.len() != before {
        write_atomic(output, quote!(#file).to_string())?;
    }
    Ok(())
}

/// Applies the ABI-equivalent pre-7.0 shape rewrite for a module.
fn normalize_pre_v7(rewrite: PreV7Rewrite, output: &Path) -> Result<()> {
    match rewrite {
        PreV7Rewrite::None => Ok(()),
        PreV7Rewrite::HipComplex => normalize_pre_v7_hip_complex(output),
        PreV7Rewrite::HipRuntime => normalize_pre_v7_hip_runtime(output),
        PreV7Rewrite::HipRtc => normalize_pre_v7_hiprtc(output),
        PreV7Rewrite::HipBlasLtFp8 => normalize_pre_v7_hipblaslt_fp8(output),
    }
}

/// Rewrites the pre-7.0 hipBLAS complex typedefs to the 7.0+ names.
///
/// The header switch makes the old names aliases of the HIP complex types;
/// removing the aliases and renaming their uses lets the merge collapse
/// identical pre-7.0 and 7.0+ declarations into one ungated item.
fn normalize_pre_v7_hip_complex(output: &Path) -> Result<()> {
    let text = std::fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let mut normalized = String::with_capacity(text.len());
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("pub type hipblasComplex =")
            || trimmed.starts_with("pub type hipblasDoubleComplex =")
        {
            continue;
        }
        normalized.push_str(line);
        normalized.push('\n');
    }
    let normalized = normalized
        .replace("hipblasDoubleComplex", "hipDoubleComplex")
        .replace("hipblasComplex", "hipComplex");
    write_atomic(output, normalized)?;
    Ok(())
}

/// Rewrites pre-7.0 hip runtime pointer and signedness differences to the
/// 7.0+ shape.
fn normalize_pre_v7_hip_runtime(output: &Path) -> Result<()> {
    rewrite_function(
        output,
        "hipMemcpyHtoD",
        &[(
            "src: *mut ::std::os::raw::c_void",
            "src: *const ::std::os::raw::c_void",
        )],
    )?;
    rewrite_function(
        output,
        "hipMemcpyHtoDAsync",
        &[(
            "src: *mut ::std::os::raw::c_void",
            "src: *const ::std::os::raw::c_void",
        )],
    )?;
    // The trailing comma matches the 7.0+ declaration's token stream.
    rewrite_function(
        output,
        "hipCtxGetApiVersion",
        &[
            (
                "apiVersion: *mut ::std::os::raw::c_int,",
                "apiVersion: *mut ::std::os::raw::c_uint,",
            ),
            (
                "apiVersion: *mut ::std::os::raw::c_int",
                "apiVersion: *mut ::std::os::raw::c_uint,",
            ),
        ],
    )
}

/// Normalizes DTK-only ABI-equivalent shapes to the ROCm spelling.
///
/// DTK 26.10 packages HIP 7.2 but keeps `int*` for `hipCtxGetApiVersion` and
/// `const` pointers for two peer-copy/graph entry points. These are
/// ABI-equivalent; normalizing them lets one FFI entry cover both toolkits.
fn normalize_dtk(module: &ModuleConfig, output: &Path) -> Result<()> {
    if module.name != "hip" {
        return Ok(());
    }
    // DTK 26.10 omits the trailing comma that the pre-7.0 declarations and
    // ROCm 7.x carry; add it so both toolkits merge into one token stream.
    rewrite_function_optional(
        output,
        "hipCtxGetApiVersion",
        &[
            (
                "apiVersion: *mut ::std::os::raw::c_int,",
                "apiVersion: *mut ::std::os::raw::c_uint,",
            ),
            (
                "apiVersion: *mut ::std::os::raw::c_int\n",
                "apiVersion: *mut ::std::os::raw::c_uint,\n",
            ),
            (
                "apiVersion: *mut ::std::os::raw::c_int)",
                "apiVersion: *mut ::std::os::raw::c_uint,)",
            ),
        ],
    )?;
    rewrite_function_optional(
        output,
        "hipMemcpy3DPeer",
        &[(
            "p: *const hipMemcpy3DPeerParms",
            "p: *mut hipMemcpy3DPeerParms",
        )],
    )?;
    rewrite_function_optional(
        output,
        "hipMemcpy3DPeerAsync",
        &[(
            "p: *const hipMemcpy3DPeerParms",
            "p: *mut hipMemcpy3DPeerParms",
        )],
    )?;
    rewrite_function_optional(
        output,
        "hipGraphBatchMemOpNodeSetParams",
        &[(
            "pNodeParams: *const hipBatchMemOpNodeParams",
            "pNodeParams: *mut hipBatchMemOpNodeParams",
        )],
    )?;
    // DTK 25.04/26.04 expose these stream-attribute aliases; DTK 26.10 uses
    // the underlying names. Both are ABI-identical.
    for function in ["hipStreamGetAttribute", "hipStreamSetAttribute"] {
        rewrite_function_optional(
            output,
            function,
            &[
                ("hStream: hipStream_t", "stream: hipStream_t"),
                ("hipStreamAttrID", "hipLaunchAttributeID"),
                ("*mut hipStreamAttrValue", "*mut hipLaunchAttributeValue"),
                (
                    "*const hipStreamAttrValue",
                    "*const hipLaunchAttributeValue",
                ),
            ],
        )?;
    }
    // DTK 26.10 adds const to the source pointer; the older DTK headers do
    // not, and constness does not change the call ABI.
    for function in ["hipMemcpyHtoD_spt", "hipMemcpyHtoDAsync_spt"] {
        rewrite_function_optional(
            output,
            function,
            &[(
                "srcHost: *const ::std::os::raw::c_void",
                "srcHost: *mut ::std::os::raw::c_void",
            )],
        )?;
    }
    // `hipDevice_t` is an `int` alias, and `hipDeviceptr_t` is `*mut c_void`.
    rewrite_function_optional(
        output,
        "hipMipmappedArrayGetMemoryRequirements",
        &[("device: ::std::os::raw::c_int", "device: hipDevice_t")],
    )?;
    for function in ["hipLibraryGetGlobal", "hipLibraryGetManaged"] {
        rewrite_function_optional(
            output,
            function,
            &[(
                "dptr: *mut hipDeviceptr_t",
                "dptr: *mut *mut ::std::os::raw::c_void",
            )],
        )?;
    }
    Ok(())
}

/// Rewrites pre-7.0 hipRTC `const`-qualified pointer differences to the
/// 7.0+ shape.
fn normalize_pre_v7_hiprtc(output: &Path) -> Result<()> {
    rewrite_function(
        output,
        "hiprtcCompileProgram",
        &[(
            "options: *mut *const ::std::os::raw::c_char",
            "options: *const *const ::std::os::raw::c_char",
        )],
    )?;
    rewrite_function(
        output,
        "hiprtcCreateProgram",
        &[
            (
                "headers: *mut *const ::std::os::raw::c_char",
                "headers: *const *const ::std::os::raw::c_char",
            ),
            (
                "includeNames: *mut *const ::std::os::raw::c_char",
                "includeNames: *const *const ::std::os::raw::c_char",
            ),
        ],
    )
}

/// Renames the pre-7.0 hipBLASLt FP8 scalar field to the 7.0+ name.
fn normalize_pre_v7_hipblaslt_fp8(output: &Path) -> Result<()> {
    for name in [
        "hipblaslt_f8",
        "hipblaslt_f8_fnuz",
        "hipblaslt_bf8",
        "hipblaslt_bf8_fnuz",
    ] {
        rewrite_struct_field_optional(output, name, "pub data: u8", "pub __x: u8")?;
    }
    Ok(())
}

/// Replaces one or more exact substrings inside a generated function
/// declaration, failing when the function is absent or unchanged.
fn rewrite_function(output: &Path, function: &str, replacements: &[(&str, &str)]) -> Result<()> {
    rewrite_function_impl(output, function, replacements, true)
}

/// Like [`rewrite_function`], but does nothing when the function or the old
/// shape is absent.
fn rewrite_function_optional(
    output: &Path,
    function: &str,
    replacements: &[(&str, &str)],
) -> Result<()> {
    rewrite_function_impl(output, function, replacements, false)
}

fn rewrite_function_impl(
    output: &Path,
    function: &str,
    replacements: &[(&str, &str)],
    required: bool,
) -> Result<()> {
    let text = std::fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let needle = format!("pub fn {function}(");
    let mut normalized = String::with_capacity(text.len());
    let mut rest = text.as_str();
    let mut found = false;
    while let Some(offset) = rest.find(&needle) {
        let (prefix, tail) = rest.split_at(offset);
        normalized.push_str(prefix);
        let end = declaration_end(tail)?;
        let mut declaration = tail[..end].to_string();
        let mut changed = false;
        for (old, new) in replacements {
            if declaration.contains(old) {
                declaration = declaration.replace(old, new);
                changed = true;
            }
        }
        if required {
            anyhow::ensure!(
                changed,
                "normalization did not match {function} in {}",
                output.display()
            );
        }
        normalized.push_str(&declaration);
        found = true;
        rest = &tail[end..];
    }
    if required {
        anyhow::ensure!(
            found,
            "normalization could not find {function} in {}",
            output.display()
        );
    }
    normalized.push_str(rest);
    write_atomic(output, normalized)?;
    Ok(())
}

/// Replaces one exact field declaration inside a generated struct, failing
/// when the struct or field is absent.
#[allow(dead_code)]
fn rewrite_struct_field(output: &Path, name: &str, old: &str, new: &str) -> Result<()> {
    rewrite_struct_field_impl(output, name, old, new, true)
}

/// Like [`rewrite_struct_field`], but does nothing when the struct or the old
/// field is absent.
fn rewrite_struct_field_optional(output: &Path, name: &str, old: &str, new: &str) -> Result<()> {
    rewrite_struct_field_impl(output, name, old, new, false)
}

fn rewrite_struct_field_impl(
    output: &Path,
    name: &str,
    old: &str,
    new: &str,
    required: bool,
) -> Result<()> {
    let text = std::fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let needle = format!("pub struct {name} {{");
    let Some(offset) = text.find(&needle) else {
        anyhow::ensure!(
            !required,
            "could not find struct {name} in {}",
            output.display()
        );
        return Ok(());
    };
    let start = offset + needle.len();
    let end = struct_end(&text[start..])? + start;
    let mut body = text[start..end].to_string();
    if !body.contains(old) {
        anyhow::ensure!(
            !required,
            "normalization did not match {name} in {}",
            output.display()
        );
        return Ok(());
    }
    body = body.replace(old, new);
    let normalized = format!("{}{}{}", &text[..start], body, &text[end..]);
    write_atomic(output, normalized)?;
    Ok(())
}

/// Returns the byte offset just past the declaration's terminating semicolon.
fn declaration_end(text: &str) -> Result<usize> {
    let mut depth = 0usize;
    for (index, ch) in text.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                anyhow::ensure!(depth > 0, "unbalanced delimiters in generated declaration");
                depth -= 1;
            }
            ';' if depth == 0 => return Ok(index + 1),
            _ => {}
        }
    }
    anyhow::bail!("unterminated generated declaration")
}

/// Returns the byte offset of the closing brace of a generated struct body.
fn struct_end(text: &str) -> Result<usize> {
    let mut depth = 1usize;
    for (index, ch) in text.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(index);
                }
            }
            _ => {}
        }
    }
    anyhow::bail!("unterminated generated struct")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str, contents: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("hiprc-{name}-{}.rs", std::process::id()));
        std::fs::write(&path, contents).expect("write scratch file");
        path
    }

    #[test]
    fn reuse_owners_precede_reusers() {
        let order = module_order(MODULES).expect("module order");
        for (index, module) in order.iter().enumerate() {
            for reuse in module.reuse {
                let owner = order
                    .iter()
                    .position(|candidate| candidate.name == reuse.owner)
                    .expect("owner present");
                assert!(
                    owner < index,
                    "{} must be generated before {}",
                    reuse.owner,
                    module.name
                );
            }
        }
    }

    #[test]
    fn vector_typedefs_become_c_layout_structs() {
        let path = scratch(
            "vector-types",
            "pub struct __BindgenOpaqueArray8<T>(pub T);\n\
             pub struct __BindgenOpaqueArray16<T>(pub T);\n\
             impl<T: Copy + Default, const N: usize> Default for __BindgenOpaqueArray8<[T; N]> {\n\
                 fn default() -> Self { Self([<T as Default>::default(); N]) }\n\
             }\n\
             impl<T: Copy + Default, const N: usize> Default for __BindgenOpaqueArray16<[T; N]> {\n\
                 fn default() -> Self { Self([<T as Default>::default(); N]) }\n\
             }\n\
             pub type float2 = __BindgenOpaqueArray8<[u8; 8usize]>;\n\
             pub type double2 = __BindgenOpaqueArray16<[u8; 16usize]>;\n",
        );
        normalize_vector_types(&path).expect("normalize");
        strip_unused_opaque_arrays(&path).expect("strip opaque arrays");
        let text = std::fs::read_to_string(&path).expect("read scratch file");
        assert!(text.contains("pub struct float2"));
        assert!(text.contains("align (8)") || text.contains("align(8)"));
        assert!(text.contains("pub struct double2"));
        assert!(text.contains("align (16)") || text.contains("align(16)"));
        assert!(text.contains("pub x : f64") || text.contains("pub x: f64"));
        assert!(!text.contains("__m128d"));
        assert!(!text.contains("__BindgenOpaqueArray8"));
        assert!(!text.contains("__BindgenOpaqueArray16"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn uint3_typedef_becomes_c_layout_struct() {
        let path = scratch(
            "uint3-type",
            "pub struct __BindgenOpaqueArray<T>(pub T);\n\
             pub type uint3 = __BindgenOpaqueArray<[u32; 3usize]>;\n",
        );
        normalize_vector_types(&path).expect("normalize");
        strip_unused_opaque_arrays(&path).expect("strip opaque arrays");
        let text = std::fs::read_to_string(&path).expect("read scratch file");
        assert!(text.contains("pub struct uint3"));
        assert!(!text.contains("__BindgenOpaqueArray"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn referenced_opaque_array_helper_is_retained() {
        let path = scratch(
            "live-opaque-array",
            "pub struct __BindgenOpaqueArray<T>(pub T);\n\
             pub type custom_vec = __BindgenOpaqueArray<[u32; 4usize]>;\n",
        );
        strip_unused_opaque_arrays(&path).expect("strip opaque arrays");
        let text = std::fs::read_to_string(&path).expect("read scratch file");
        assert!(text.contains("pub struct __BindgenOpaqueArray"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn half_struct_gains_copy_and_clone() {
        let path = scratch(
            "half-copy",
            "#[repr(C)]\n\
             #[derive(Debug, Hash, PartialOrd, Ord, PartialEq, Eq)]\n\
             pub struct __half {\n\
                 pub __x: ::std::os::raw::c_ushort,\n\
             }\n",
        );
        normalize_half_copy(&path).expect("normalize half");
        let text = std::fs::read_to_string(&path).expect("read scratch file");
        assert!(text.contains("Copy"));
        assert!(text.contains("Clone"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn modules_without_vector_typedefs_are_untouched() {
        let original = "pub struct hipStream_t {\n    _unused: [u8; 0],\n}\n";
        let path = scratch("no-vector-types", original);
        normalize_vector_types(&path).expect("no-op normalize");
        assert_eq!(
            std::fs::read_to_string(&path).expect("read scratch file"),
            original
        );
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn unpaired_vector_typedefs_are_rejected() {
        let path = scratch(
            "unpaired-vector-types",
            "pub type float2 = __BindgenOpaqueArray8<[u8; 8usize]>;\n",
        );
        assert!(normalize_vector_types(&path).is_err());
        std::fs::remove_file(&path).ok();
    }
}
