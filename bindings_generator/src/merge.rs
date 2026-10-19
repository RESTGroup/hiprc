//! Turns raw bindgen output into a `sys` module with dynamic-loading
//! adapters and ABI-node gates.

use anyhow::{Context, Result};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use syn::{FnArg, ForeignItemFn, Item, Pat};

use crate::abi::{HeaderHistory, SymbolNodes};
use crate::modules::ModuleConfig;

include!("../../releases.rs");

/// Builds a per-symbol adapter that resolves lazily under dynamic loading and
/// falls back to a plain `extern "C"` declaration otherwise.
fn build_adapter(func: &ForeignItemFn, gate: Option<&'static [&'static str]>) -> TokenStream {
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

    let gate_tokens = match gate {
        Some(features) => quote! { #[cfg(any(#(feature = #features),*))] },
        None => quote! {},
    };

    quote! {
        #gate_tokens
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

/// Returns the cfg gate for a feature, or `None` when every node exposes it.
fn gate_features(feature: &str) -> Option<&'static [&'static str]> {
    let features = features_from(feature);
    (features.len() != ABI_NODES.len()).then_some(features)
}

fn parse_rocm_minor(version: &str) -> Option<(u32, u32)> {
    let mut parts = version.split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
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

pub struct MergeOptions<'a> {
    pub module: &'a ModuleConfig,
    pub rocm_version: &'a str,
    pub symbol_nodes: Option<&'a SymbolNodes>,
    pub history: Option<&'a HeaderHistory>,
}

pub fn merge_bindings(
    bindgen_file: &Path,
    output_file: &Path,
    options: &MergeOptions<'_>,
) -> Result<()> {
    let content = fs::read_to_string(bindgen_file)
        .with_context(|| format!("failed to read {}", bindgen_file.display()))?;
    let file = syn::parse_file(&content)
        .with_context(|| format!("failed to parse {}", bindgen_file.display()))?;

    let mut type_items: BTreeMap<String, TokenStream> = BTreeMap::new();
    let mut misc_items: Vec<TokenStream> = Vec::new();
    let mut functions: BTreeMap<String, ForeignItemFn> = BTreeMap::new();

    for item in file.items {
        match item {
            Item::ForeignMod(foreign_mod) => {
                for foreign_item in foreign_mod.items {
                    match foreign_item {
                        syn::ForeignItem::Fn(func) => {
                            functions.insert(func.sig.ident.to_string(), func);
                        }
                        other => eprintln!(
                            "warning: unhandled foreign item in {}: {}",
                            options.module.name,
                            other.to_token_stream()
                        ),
                    }
                }
            }
            Item::Struct(item) => {
                type_items.insert(item.ident.to_string(), item.into_token_stream());
            }
            Item::Enum(item) => {
                type_items.insert(item.ident.to_string(), item.into_token_stream());
            }
            Item::Union(item) => {
                type_items.insert(item.ident.to_string(), item.into_token_stream());
            }
            Item::Type(item) => {
                type_items.insert(item.ident.to_string(), item.into_token_stream());
            }
            Item::Const(item) => {
                type_items.insert(item.ident.to_string(), item.into_token_stream());
            }
            Item::Impl(item) => {
                misc_items.push(item.into_token_stream());
            }
            Item::Use(item) => {
                misc_items.push(item.into_token_stream());
            }
            Item::Static(item) => {
                type_items.insert(item.ident.to_string(), item.into_token_stream());
            }
            other => eprintln!(
                "warning: unhandled item in {}: {}",
                options.module.name,
                other.to_token_stream()
            ),
        }
    }

    let mut adapters = Vec::with_capacity(functions.len());
    for (name, func) in &functions {
        if is_blocked(name, options.module.block_functions) {
            continue;
        }
        let gate = match options.symbol_nodes {
            Some(nodes) => {
                let node = nodes.get(name).copied();
                let node = match node {
                    Some(node) => node,
                    None => {
                        eprintln!(
                            "warning: {} symbol `{name}` has no ELF version node; gating at the floor",
                            options.module.name
                        );
                        (4, 2)
                    }
                };
                let feature = feature_for_hip_node(node.0, node.1);
                gate_features(feature)
            }
            None => match options.history {
                Some(history) if history.has_header(options.module.header) => {
                    // Unknown introductions (newer than the snapshots) are
                    // assumed to be present in the local header set.
                    history
                        .introduction(options.module.header, name)
                        .or_else(|| parse_rocm_minor(options.rocm_version))
                        .map(|(major, minor)| feature_for_rocm(major, minor))
                        .and_then(gate_features)
                }
                _ => None,
            },
        };
        adapters.push(build_adapter(func, gate));
    }

    let type_items: Vec<_> = type_items.into_values().collect();

    let logical_lib = options.module.logical_lib;
    let rocm_version = options.rocm_version;
    let header = options.module.header;
    let sonames = options.module.sonames;

    let output = quote! {
        // AUTOGENERATED by bindings_generator from ROCm headers. Do not edit.
        #![allow(non_camel_case_types)]
        #![allow(non_snake_case)]
        #![allow(dead_code)]
        #![allow(clippy::all)]

        /// ROCm version these bindings were generated from.
        pub const BINDINGS_ROCM_VERSION: &str = #rocm_version;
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
