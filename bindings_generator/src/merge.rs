//! Merges per-release bindgen output into one gated `sys` module.
//!
//! Each item is emitted once per contiguous run of releases that declare it
//! identically, gated by the `rocm-*` features that expose those releases.

use anyhow::{Context, Result};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::{FnArg, ForeignItemFn, Item, Pat};

use crate::modules::ModuleConfig;
use crate::snapshots::Snapshot;

include!("../../releases.rs");

/// Builds a per-symbol adapter that resolves lazily under dynamic loading and
/// falls back to a plain `extern "C"` declaration otherwise.
fn build_adapter(func: &ForeignItemFn, gate: &TokenStream) -> TokenStream {
    let sig = &func.sig;
    let fn_name = &sig.ident;
    let inputs = &sig.inputs;
    let output = &sig.output;

    let (arg_names, arg_types): (Vec<_>, Vec<_>) = inputs
        .iter()
        .filter_map(|arg| {
            let FnArg::Typed(pat_type) = arg else {
                return None;
            };
            let Pat::Ident(pat_ident) = pat_type.pat.as_ref() else {
                return None;
            };
            Some((pat_ident.ident.clone(), pat_type.ty.clone()))
        })
        .unzip();
    let symbol = fn_name.to_string();

    quote! {
        #gate
        pub unsafe fn #fn_name(#inputs) #output {
            #[cfg(feature = "dynamic-loading")]
            {
                type _F = unsafe extern "C" fn(#(#arg_types),*) #output;
                static _S: OnceLock<_F> = OnceLock::new();
                let _f = _S.get_or_init(|| unsafe { load::<_F>(#symbol) });
                unsafe { _f(#(#arg_names),*) }
            }
            #[cfg(not(feature = "dynamic-loading"))]
            {
                unsafe extern "C" {
                    fn #fn_name(#inputs) #output;
                }
                unsafe { #fn_name(#(#arg_names),*) }
            }
        }
    }
}

/// Gate covering the releases where one declaration is in effect.
///
/// A run that reaches the newest snapshot stays valid for every later
/// release, so it expands to all features from its first release. A run that
/// ends earlier was replaced or removed, and is limited to its own features.
fn gate_for(indices: &[usize], snapshots: &[Snapshot]) -> TokenStream {
    let (major, minor, _) = snapshots[indices[0]].version;
    let feature_at = |index: usize| {
        let (major, minor, _) = snapshots[index].version;
        feature_for_rocm(major, minor)
    };

    let reaches_newest = *indices.last().expect("run is not empty") == snapshots.len() - 1;
    let features: Vec<&'static str> = if reaches_newest {
        features_from(feature_for_rocm(major, minor)).to_vec()
    } else {
        let mut features: Vec<&'static str> = Vec::new();
        for &index in indices {
            let feature = feature_at(index);
            if !features.contains(&feature) {
                features.push(feature);
            }
        }
        features
    };

    if features.len() == ABI_NODES.len() {
        quote! {}
    } else {
        quote! { #[cfg(any(#(feature = #features),*))] }
    }
}

/// Splits declarations into runs of consecutive snapshots that agree.
fn runs<T: ToTokens>(items: &BTreeMap<usize, T>) -> Vec<(Vec<usize>, &T)> {
    let mut runs: Vec<(Vec<usize>, &T, String)> = Vec::new();
    for (&index, item) in items {
        let tokens = item.to_token_stream().to_string();
        match runs.last_mut() {
            Some((indices, _, previous)) if *previous == tokens => indices.push(index),
            _ => runs.push((vec![index], item, tokens)),
        }
    }
    runs.into_iter()
        .map(|(indices, item, _)| (indices, item))
        .collect()
}

/// Matches the subset of regex used in module blocklists (`^prefix.*` or exact).
fn is_blocked(name: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|pattern| {
        if let Some(prefix) = pattern.strip_prefix('^').and_then(|p| p.strip_suffix(".*")) {
            name.starts_with(prefix)
        } else {
            name == *pattern
        }
    })
}

type Versioned<T> = BTreeMap<usize, T>;

#[derive(Default)]
struct Collected {
    /// Named items: structs, enums, unions, aliases, constants, statics.
    types: BTreeMap<String, Versioned<TokenStream>>,
    /// Anonymous items: `impl` blocks and `use` re-exports.
    misc: BTreeMap<String, Versioned<TokenStream>>,
    functions: BTreeMap<String, Versioned<ForeignItemFn>>,
}

impl Collected {
    fn add_named(&mut self, name: String, index: usize, tokens: TokenStream, module: &str) {
        let entry = self.types.entry(name).or_default();
        if entry.insert(index, tokens).is_some() {
            eprintln!("warning: duplicate type item in {module} for snapshot {index}");
        }
    }

    fn add_anonymous(&mut self, tokens: TokenStream, index: usize) {
        let key = tokens.to_string();
        self.misc.entry(key).or_default().insert(index, tokens);
    }
}

pub fn merge_bindings(
    module: &ModuleConfig,
    snapshots: &[Snapshot],
    raw_files: &[PathBuf],
    output_file: &Path,
) -> Result<()> {
    anyhow::ensure!(
        snapshots.len() == raw_files.len(),
        "snapshot and binding counts differ"
    );

    let mut collected = Collected::default();
    for (index, raw_file) in raw_files.iter().enumerate() {
        let content = fs::read_to_string(raw_file)
            .with_context(|| format!("failed to read {}", raw_file.display()))?;
        let file = syn::parse_file(&content)
            .with_context(|| format!("failed to parse {}", raw_file.display()))?;

        for item in file.items {
            match item {
                Item::ForeignMod(foreign_mod) => {
                    for foreign_item in foreign_mod.items {
                        match foreign_item {
                            syn::ForeignItem::Fn(func) => {
                                collected
                                    .functions
                                    .entry(func.sig.ident.to_string())
                                    .or_default()
                                    .insert(index, func);
                            }
                            other => eprintln!(
                                "warning: unhandled foreign item in {}: {}",
                                module.name,
                                other.to_token_stream()
                            ),
                        }
                    }
                }
                Item::Struct(item) => {
                    collected.add_named(
                        item.ident.to_string(),
                        index,
                        item.into_token_stream(),
                        module.name,
                    );
                }
                Item::Enum(item) => {
                    collected.add_named(
                        item.ident.to_string(),
                        index,
                        item.into_token_stream(),
                        module.name,
                    );
                }
                Item::Union(item) => {
                    collected.add_named(
                        item.ident.to_string(),
                        index,
                        item.into_token_stream(),
                        module.name,
                    );
                }
                Item::Type(item) => {
                    collected.add_named(
                        item.ident.to_string(),
                        index,
                        item.into_token_stream(),
                        module.name,
                    );
                }
                Item::Const(item) => {
                    collected.add_named(
                        item.ident.to_string(),
                        index,
                        item.into_token_stream(),
                        module.name,
                    );
                }
                Item::Static(item) => {
                    collected.add_named(
                        item.ident.to_string(),
                        index,
                        item.into_token_stream(),
                        module.name,
                    );
                }
                Item::Impl(item) => {
                    collected.add_anonymous(item.into_token_stream(), index);
                }
                Item::Use(item) => {
                    collected.add_anonymous(item.into_token_stream(), index);
                }
                other => eprintln!(
                    "warning: unhandled item in {}: {}",
                    module.name,
                    other.to_token_stream()
                ),
            }
        }
    }

    let mut type_items = Vec::new();
    for versions in collected.types.values() {
        for (indices, item) in runs(versions) {
            let gate = gate_for(&indices, snapshots);
            type_items.push(quote! { #gate #item });
        }
    }

    let mut misc_items = Vec::new();
    for versions in collected.misc.values() {
        for (indices, item) in runs(versions) {
            let gate = gate_for(&indices, snapshots);
            misc_items.push(quote! { #gate #item });
        }
    }

    let mut adapters = Vec::with_capacity(collected.functions.len());
    for (name, versions) in &collected.functions {
        if is_blocked(name, module.block_functions) {
            continue;
        }
        for (indices, func) in runs(versions) {
            let gate = gate_for(&indices, snapshots);
            adapters.push(build_adapter(func, &gate));
        }
    }

    let newest = snapshots.last().expect("snapshots is not empty");
    let rocm_version = &newest.label;
    let rocm_versions = snapshots
        .iter()
        .map(|snapshot| snapshot.label.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    let logical_lib = module.logical_lib;
    let header = module.header;
    let sonames = module.sonames;

    let output = quote! {
        // AUTOGENERATED by bindings_generator from ROCm headers. Do not edit.
        #![allow(non_camel_case_types)]
        #![allow(non_snake_case)]
        #![allow(dead_code)]
        #![allow(clippy::all)]

        /// Newest ROCm version these bindings were generated from.
        pub const BINDINGS_ROCM_VERSION: &str = #rocm_version;
        /// ROCm header snapshots these bindings were generated from.
        pub const BINDINGS_ROCM_VERSIONS: &str = #rocm_versions;
        /// Header these bindings were generated from.
        pub const BINDINGS_HEADER: &str = #header;

        #[cfg(feature = "dynamic-loading")]
        use std::sync::OnceLock;

        #[cfg(feature = "dynamic-loading")]
        fn load<F: Copy>(name: &str) -> F {
            unsafe {
                *lib()
                    .get::<F>(name.as_bytes())
                    .unwrap_or_else(|e| panic!("Missing symbol {name}: {e}"))
            }
        }

        #(#type_items)*

        #(#misc_items)*

        #(#adapters)*

        #[cfg(feature = "dynamic-loading")]
        pub unsafe fn is_lib_present() -> bool {
            let choices = crate::get_lib_name_candidates(#logical_lib, &[#(#sonames),*]);
            choices
                .iter()
                .any(|choice| ::libloading::Library::new(choice).is_ok())
        }

        #[cfg(feature = "dynamic-loading")]
        pub unsafe fn lib() -> &'static ::libloading::Library {
            static LIB: OnceLock<::libloading::Library> = OnceLock::new();
            LIB.get_or_init(|| {
                let choices = crate::get_lib_name_candidates(#logical_lib, &[#(#sonames),*]);
                for choice in choices.iter() {
                    if let Ok(lib) = ::libloading::Library::new(choice) {
                        return lib;
                    }
                }
                crate::panic_no_lib_found(#logical_lib, &choices);
            })
        }
    };

    if let Some(parent) = output_file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_file, output.to_string())?;
    let status = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(output_file)
        .status();
    if let Ok(status) = status
        && !status.success()
    {
        eprintln!(
            "warning: rustfmt failed on {} (output is still valid Rust)",
            output_file.display()
        );
    }
    Ok(())
}
