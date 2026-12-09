//! Generates the committed `sys` bindings from ROCm header snapshots.
//!
//! Usage (from the workspace root):
//!
//! ```text
//! cargo run -p bindings_generator -- \
//!     --headers-dir ~/rocm/downloads/hiprc-rocm-headers
//! ```
//!
//! The snapshots are produced by `scripts/fetch-rocm-headers.sh`; no ROCm
//! installation is needed to generate bindings.

use anyhow::{Context, Result};
use bindgen::{Builder, EnumVariation};
use clap::Parser;
use std::path::{Path, PathBuf};

mod merge;
mod modules;
mod snapshots;

use crate::modules::MODULES;

#[derive(Parser)]
#[command(
    version,
    about = "Generates hiprc sys bindings from ROCm header snapshots"
)]
struct Args {
    /// Directory containing `manifest.tsv` and per-release include trees.
    #[arg(long)]
    headers_dir: Option<PathBuf>,

    /// Generate only the named module (hip, hiprtc, hipblas, hipblaslt, hiprand).
    #[arg(long)]
    only: Option<String>,

    /// Print the resolved snapshot set, then exit.
    #[arg(long)]
    print_env: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("bindings_generator lives in the workspace");
    let headers_dir = args
        .headers_dir
        .or_else(|| std::env::var_os("HIPRC_HEADERS_DIR").map(PathBuf::from))
        .context(
            "no header snapshots; pass --headers-dir or set HIPRC_HEADERS_DIR \
             (create them with scripts/fetch-rocm-headers.sh)",
        )?;
    let snapshots = snapshots::load(&headers_dir)?;
    println!("header snapshots: {}", headers_dir.display());
    for snapshot in &snapshots {
        println!("  {} ({})", snapshot.label, snapshot.include.display());
    }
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
        merge::merge_bindings(module, &selected, &raw_files, &output)?;
        println!("wrote {}", output.display());
    }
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

    if module.pre_v7_hip_complex && snapshot.version.0 < 7 {
        builder = builder.clang_arg("-DROCM_MATHLIBS_API_USE_HIP_COMPLEX=1");
    }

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

    if module.pre_v7_hip_complex && snapshot.version.0 < 7 {
        normalize_pre_v7_hip_complex(output)?;
    }

    Ok(())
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
    std::fs::write(output, normalized)
        .with_context(|| format!("failed to write {}", output.display()))?;
    Ok(())
}
