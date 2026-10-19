//! Generates the committed `sys` bindings from a local ROCm installation.
//!
//! Usage (from the workspace root):
//!
//! ```text
//! cargo run -p bindings_generator -- --rocm-root /opt/rocm/core-7.14
//! ```

use anyhow::{Context, Result};
use bindgen::{Builder, EnumVariation};
use clap::Parser;
use std::path::{Path, PathBuf};

mod abi;
mod merge;
mod modules;

use crate::merge::MergeOptions;
use crate::modules::MODULES;

#[derive(Parser)]
#[command(version, about = "Generates hiprc sys bindings from ROCm headers")]
struct Args {
    /// ROCm installation root containing `include/` and `lib/`.
    #[arg(long)]
    rocm_root: Option<PathBuf>,

    /// Generate only the named module (hip, hiprtc, hipblas, hipblaslt, hiprand).
    #[arg(long)]
    only: Option<String>,

    /// Directory with a `manifest.tsv` of historical header sets, used to gate
    /// functions by the release that introduced them.
    #[arg(long)]
    history_dir: Option<PathBuf>,

    /// Print the resolved root and version, then exit.
    #[arg(long)]
    print_env: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("bindings_generator lives in the workspace");
    let root = resolve_root(args.rocm_root)?;
    let include_dir = root.join("include");
    let lib_dir = root.join("lib");
    anyhow::ensure!(
        include_dir.join("hip/hip_runtime_api.h").is_file(),
        "{} does not look like a ROCm installation (missing hip/hip_runtime_api.h)",
        root.display()
    );
    let version = read_hip_version(&include_dir)?;
    let history_dir = args
        .history_dir
        .or_else(|| std::env::var_os("HIPRC_HEADERS_DIR").map(PathBuf::from));
    let history = match &history_dir {
        Some(dir) => Some(abi::HeaderHistory::load(dir)?),
        None => None,
    };
    println!("ROCm root: {}", root.display());
    println!("HIP version: {version}");
    if args.print_env {
        return Ok(());
    }

    for module in MODULES {
        if let Some(only) = &args.only
            && module.name != only.as_str()
        {
            continue;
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
        let raw_file = raw_dir.join(format!("{}.rs", module.name));
        run_bindgen(module, &wrapper, &include_dir, &raw_file)?;

        let symbol_nodes = match module.elf_gate_lib {
            Some(soname) => {
                let lib = lib_dir.join(soname);
                if lib.exists() {
                    Some(abi::read_symbol_nodes(&lib)?)
                } else {
                    eprintln!(
                        "warning: {} not found; generating {} bindings without ABI gates",
                        lib.display(),
                        module.name
                    );
                    None
                }
            }
            None => None,
        };

        let output = repo_root
            .join("src")
            .join(module.name)
            .join("sys")
            .join("mod.rs");
        merge::merge_bindings(
            &raw_file,
            &output,
            &MergeOptions {
                module,
                rocm_version: &version,
                symbol_nodes: symbol_nodes.as_ref(),
                history: history.as_ref(),
            },
        )?;
        println!("wrote {}", output.display());
    }
    Ok(())
}

fn run_bindgen(
    module: &modules::ModuleConfig,
    wrapper: &Path,
    include_dir: &Path,
    output: &Path,
) -> Result<()> {
    let mut builder = Builder::default()
        .header(wrapper.to_string_lossy())
        .clang_arg(format!("-I{}", include_dir.display()))
        .clang_arg("-D__HIP_PLATFORM_AMD__=1")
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

    for pattern in module.allow_functions {
        builder = builder.allowlist_function(pattern);
    }
    for pattern in module.block_functions {
        builder = builder.blocklist_function(pattern);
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
    Ok(())
}

fn resolve_root(explicit: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(root) = explicit {
        return Ok(root);
    }
    for var in ["HIPRC_ROCM_ROOT", "HIP_PATH", "ROCM_PATH"] {
        if let Ok(root) = std::env::var(var)
            && Path::new(&root)
                .join("include/hip/hip_runtime_api.h")
                .is_file()
        {
            return Ok(PathBuf::from(root));
        }
    }

    let mut best: Option<(u32, u32, u32, PathBuf)> = None;
    let opt_root = Path::new("/opt/rocm");
    let mut candidates = vec![opt_root.to_path_buf()];
    if let Ok(entries) = std::fs::read_dir(opt_root) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.starts_with("core-") && entry.path().is_dir() {
                candidates.push(entry.path());
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir("/opt") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.starts_with("rocm-") || name.starts_with("rocm.") {
                candidates.push(entry.path());
            }
        }
    }

    for candidate in candidates {
        if !candidate.join("include/hip/hip_runtime_api.h").is_file() {
            continue;
        }
        let Ok(version) = read_hip_version(&candidate.join("include")) else {
            continue;
        };
        let parsed = parse_version(&version).unwrap_or((0, 0, 0));
        if best
            .as_ref()
            .is_none_or(|(major, minor, patch, _)| parsed > (*major, *minor, *patch))
        {
            best = Some((parsed.0, parsed.1, parsed.2, candidate));
        }
    }

    best.map(|(_, _, _, path)| path).with_context(|| {
        "no ROCm installation found; pass --rocm-root or set HIPRC_ROCM_ROOT".to_string()
    })
}

fn read_hip_version(include_dir: &Path) -> Result<String> {
    let header = include_dir.join("hip/hip_version.h");
    let content = std::fs::read_to_string(&header)
        .with_context(|| format!("failed to read {}", header.display()))?;
    let major = parse_define(&content, "HIP_VERSION_MAJOR").unwrap_or(0);
    let minor = parse_define(&content, "HIP_VERSION_MINOR").unwrap_or(0);
    let patch = parse_define(&content, "HIP_VERSION_PATCH").unwrap_or(0);
    Ok(format!("{major}.{minor}.{patch}"))
}

fn parse_define(content: &str, name: &str) -> Option<u32> {
    for line in content.lines().map(str::trim) {
        if let Some(value) = line.strip_prefix("#define").map(str::trim)
            && let Some(value) = value.strip_prefix(name).map(str::trim)
            && let Ok(value) = value.parse()
        {
            return Some(value);
        }
    }
    None
}

fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}
