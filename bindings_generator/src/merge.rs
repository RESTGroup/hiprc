//! Merges per-release bindgen output into one gated `sys` module.
//!
//! Each item is emitted once per contiguous run of releases that declare it
//! identically, gated by the `rocm-*` features that expose those releases.

use anyhow::{Context, Result};
use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::{Attribute, FnArg, ForeignItemFn, Item, Pat};

use crate::modules::ModuleConfig;
use crate::snapshots::Snapshot;

include!("../../releases.rs");

/// Builds a per-symbol adapter that resolves lazily under dynamic loading and
/// falls back to a plain `extern "C"` declaration otherwise.
///
/// Variadic declarations are rejected: a wrapper that silently drops the
/// `...` list changes the call ABI and is unsound. Blocklist such functions in
/// the module config when only their non-variadic surface is usable.
fn build_adapter(func: &ForeignItemFn, gate: &TokenStream) -> Result<TokenStream> {
    let sig = &func.sig;
    let fn_name = &sig.ident;
    let inputs = &sig.inputs;
    let output = &sig.output;
    anyhow::ensure!(
        sig.variadic.is_none(),
        "variadic function `{fn_name}` cannot be wrapped; add it to the \
         module `block_functions` or bind it manually"
    );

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

    Ok(quote! {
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
    })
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

/// Type declarations of a generated `sys` module, keyed by name.
///
/// Each entry holds one `(cfg gate, declaration)` pair per versioned run; the
/// gate is empty when the declaration is ungated.
#[derive(Default, Debug)]
pub struct ModuleItems {
    /// Type declarations by name, gated per snapshot.
    pub types: BTreeMap<String, Vec<(String, String)>>,
    /// Cross-module re-exports (`pub use crate::X::sys::NAME;`) by name.
    pub reexports: BTreeMap<String, String>,
}

impl ModuleItems {
    /// Whether the module declares the type outright or re-exports it.
    fn provides(&self, name: &str) -> bool {
        self.types.contains_key(name) || self.reexports.contains_key(name)
    }
}

/// Parses `use crate::<module>::sys::<name>;` into `(module, name)`.
fn parse_reexport(tree: &syn::UseTree) -> Option<(String, String)> {
    let syn::UseTree::Path(crate_path) = tree else {
        return None;
    };
    if crate_path.ident != "crate" {
        return None;
    }
    let syn::UseTree::Path(module) = &*crate_path.tree else {
        return None;
    };
    let syn::UseTree::Path(sys) = &*module.tree else {
        return None;
    };
    if sys.ident != "sys" {
        return None;
    }
    let syn::UseTree::Name(name) = &*sys.tree else {
        return None;
    };
    Some((
        name.ident.to_string(),
        format!("crate::{}::sys::{}", module.ident, name.ident),
    ))
}

/// Parses a generated `sys` module into its type declarations.
pub fn collect_module_items(path: &Path) -> Result<ModuleItems> {
    let content =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    let file =
        syn::parse_file(&content).with_context(|| format!("failed to parse {}", path.display()))?;

    let mut items = ModuleItems::default();
    for item in file.items {
        if let Item::Use(item_use) = &item {
            // `pub use crate::X::sys::NAME;` borrows NAME from module X; the
            // chain resolves transitively when a reuser claims it.
            if let Some((name, path)) = parse_reexport(&item_use.tree) {
                items.reexports.insert(name, path);
            }
            continue;
        }
        let Some((name, attrs, declaration)) = split_type_item(item) else {
            continue;
        };
        let (gates, others): (Vec<_>, Vec<_>) = attrs
            .into_iter()
            .partition(|attr| attr.path().is_ident("cfg"));
        let gate = quote!(#(#gates)*).to_string();
        let body = quote!(#(#others)* #declaration).to_string();
        items.types.entry(name).or_default().push((gate, body));
    }
    Ok(items)
}

/// Splits a type declaration into its name, attributes, and body tokens.
fn split_type_item(item: Item) -> Option<(String, Vec<Attribute>, TokenStream)> {
    match item {
        Item::Struct(mut item) => {
            let name = item.ident.to_string();
            let attrs = std::mem::take(&mut item.attrs);
            Some((name, attrs, item.into_token_stream()))
        }
        Item::Enum(mut item) => {
            let name = item.ident.to_string();
            let attrs = std::mem::take(&mut item.attrs);
            Some((name, attrs, item.into_token_stream()))
        }
        Item::Union(mut item) => {
            let name = item.ident.to_string();
            let attrs = std::mem::take(&mut item.attrs);
            Some((name, attrs, item.into_token_stream()))
        }
        Item::Type(mut item) => {
            let name = item.ident.to_string();
            let attrs = std::mem::take(&mut item.attrs);
            Some((name, attrs, item.into_token_stream()))
        }
        _ => None,
    }
}

/// Whether an impl block targets a type owned by another module.
fn targets_reused_type(
    item: &syn::ItemImpl,
    reuse: &BTreeMap<String, String>,
    wildcard_prefixes: &[(&str, &str)],
    owners: &BTreeMap<&'static str, ModuleItems>,
) -> bool {
    let syn::Type::Path(path) = item.self_ty.as_ref() else {
        return false;
    };
    let name = match path.path.segments.last() {
        Some(segment) => segment.ident.to_string(),
        None => return false,
    };
    if reuse.contains_key(&name) {
        return true;
    }
    wildcard_prefixes.iter().any(|(prefix, owner)| {
        name.starts_with(prefix)
            && owners
                .get(owner)
                .is_some_and(|items| items.provides(name.as_str()))
    })
}

/// Verifies that a reused declaration matches the owner's generated item.
fn check_reused(
    module: &ModuleConfig,
    owner: &str,
    name: &str,
    current: &[(String, String)],
    owners: &BTreeMap<&'static str, ModuleItems>,
) -> Result<()> {
    let owner_items = owners.get(owner).with_context(|| {
        format!(
            "{}: reuse owner `{owner}` has no generated bindings; generate `{owner}` first",
            module.name
        )
    })?;
    let Some(owner_runs) = owner_items.types.get(name) else {
        // An owner that itself re-exports the name defines the chain, so
        // there is nothing to compare.
        anyhow::ensure!(
            owner_items.reexports.contains_key(name),
            "{}: reused type `{name}` is not provided by `{owner}`",
            module.name
        );
        return Ok(());
    };
    // Only the declaration bodies must match; the re-export keeps the
    // reusing module's own snapshot gate, which may be narrower than the
    // owner's (hipTensor starts at ROCm 7.2, hipfile at 7.14). The reuser's
    // bodies must be a subset of the owner's: same coverage yields equality,
    // narrower coverage is checked per body.
    let owner_bodies: Vec<&String> = owner_runs.iter().map(|(_, body)| body).collect();
    for (gate, body) in current.iter() {
        anyhow::ensure!(
            owner_bodies.contains(&body),
            "{}: reused type `{name}` differs from `{owner}`'s declaration \
             (gate {gate}); regenerate `{owner}` or stop reusing it",
            module.name
        );
    }
    Ok(())
}

type Versioned<T> = BTreeMap<usize, T>;

#[derive(Default)]
struct Collected {
    /// Named items: structs, enums, unions, aliases, constants, statics.
    types: BTreeMap<String, Versioned<TokenStream>>,
    /// Names of the declared types (not constants or statics).
    type_names: BTreeSet<String>,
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

    fn add_type(&mut self, name: String, index: usize, tokens: TokenStream, module: &str) {
        self.type_names.insert(name.clone());
        self.add_named(name, index, tokens, module);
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
    owners: &BTreeMap<&'static str, ModuleItems>,
) -> Result<()> {
    anyhow::ensure!(
        snapshots.len() == raw_files.len(),
        "snapshot and binding counts differ"
    );

    let mut reuse: BTreeMap<String, String> = module
        .reuse
        .iter()
        .flat_map(|reuse| {
            reuse
                .types
                .iter()
                .map(move |name| (name.to_string(), reuse.owner.to_string()))
        })
        .collect();

    let wildcard_prefixes: Vec<(&str, &str)> = module
        .reuse
        .iter()
        .flat_map(|reuse| {
            reuse
                .types
                .iter()
                .filter(|name| name.ends_with('*'))
                .map(move |pattern| (pattern.trim_end_matches('*'), reuse.owner))
        })
        .collect();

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
                    collected.add_type(
                        item.ident.to_string(),
                        index,
                        item.into_token_stream(),
                        module.name,
                    );
                }
                Item::Enum(item) => {
                    collected.add_type(
                        item.ident.to_string(),
                        index,
                        item.into_token_stream(),
                        module.name,
                    );
                }
                Item::Union(item) => {
                    collected.add_type(
                        item.ident.to_string(),
                        index,
                        item.into_token_stream(),
                        module.name,
                    );
                }
                Item::Type(item) => {
                    collected.add_type(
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
                    if !targets_reused_type(&item, &reuse, &wildcard_prefixes, owners) {
                        collected.add_anonymous(item.into_token_stream(), index);
                    }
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

    // Wildcard entries (`rocblas_*`) map every collected name with that
    // prefix to the owner; exact entries must exist.
    let mut wildcard_reuse: Vec<String> = Vec::new();
    for name in collected.types.keys() {
        for (prefix, owner) in &wildcard_prefixes {
            if name.starts_with(prefix) {
                // First matching pattern wins; reuse order defines priority.
                wildcard_reuse.push(name.clone());
                reuse.insert(name.clone(), (*owner).to_string());
                break;
            }
        }
    }
    for (name, _) in reuse.iter().filter(|(name, _)| !name.ends_with('*')) {
        anyhow::ensure!(
            collected.types.contains_key(name.as_str()),
            "{}: reuse table lists `{name}` but the module does not declare it",
            module.name
        );
    }

    for name in &collected.type_names {
        if reuse.contains_key(name.as_str()) {
            continue;
        }
        for (owner, items) in owners {
            if *owner == module.name {
                // A module's earlier sys snapshot of itself is not a
                // conflicting owner when regenerating.
                continue;
            }
            if items.reexports.contains_key(name.as_str()) {
                // The owner itself borrows the name; follow the chain.
                continue;
            }
            anyhow::ensure!(
                !items.types.contains_key(name),
                "{}: `{name}` duplicates a type owned by `{owner}`; \
                 add it to the reuse table or exclude it from the bindings",
                module.name
            );
        }
    }

    let mut reuse_items = Vec::new();
    let mut type_items = Vec::new();
    let body_skip: std::collections::BTreeSet<&str> =
        module.reuse_body_skip.iter().copied().collect();
    for (name, versions) in &collected.types {
        let runs = runs(versions);
        let wildcard_matched = wildcard_reuse.iter().any(|matched| matched == name);
        let owner_declares = owners
            .get(reuse.get(name.as_str()).map(String::as_str).unwrap_or(""))
            .is_some_and(|owner| owner.provides(name));
        let skip_bodies = body_skip.contains(name.as_str());
        if let Some(owner) = reuse
            .get(name.as_str())
            .filter(|_| owner_declares || !wildcard_matched || skip_bodies)
        {
            let mut current = Vec::new();
            let owner_ident = format_ident!("{}", owner);
            let name_ident = format_ident!("{}", name);
            for (indices, item) in &runs {
                let gate = gate_for(indices, snapshots);
                current.push((gate.to_string(), item.to_string()));
                reuse_items.push(quote! {
                    #gate pub use crate::#owner_ident::sys::#name_ident;
                });
            }
            if !skip_bodies {
                check_reused(module, owner, name, &current, owners)?;
            }
        } else {
            for (indices, item) in runs {
                let gate = gate_for(&indices, snapshots);
                type_items.push(quote! { #gate #item });
            }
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
            adapters.push(build_adapter(func, &gate)?);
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

    // Type-only modules (such as hipblas-common) declare no functions and
    // must not claim a library.
    let (load_harness, lib_harness) = if collected.functions.is_empty() {
        (quote! {}, quote! {})
    } else {
        (
            quote! {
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
            },
            quote! {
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
            },
        )
    };

    let output = quote! {
        // AUTOGENERATED by bindings_generator from ROCm headers. Do not edit.
        #![allow(non_camel_case_types)]
        #![allow(non_snake_case)]
        #![allow(dead_code)]
        #![allow(clippy::all)]
        // `double2` is a transparent wrapper over an x86_64 SIMD type, which
        // keeps the C extended-vector ABI per the `repr(transparent)` guarantee.
        #![allow(improper_ctypes)]

        /// Newest ROCm version these bindings were generated from.
        pub const BINDINGS_ROCM_VERSION: &str = #rocm_version;
        /// ROCm header snapshots these bindings were generated from.
        pub const BINDINGS_ROCM_VERSIONS: &str = #rocm_versions;
        /// Header these bindings were generated from.
        pub const BINDINGS_HEADER: &str = #header;

        #load_harness

        #(#reuse_items)*

        #(#type_items)*

        #(#misc_items)*

        #(#adapters)*

        #lib_harness
    };

    if let Some(parent) = output_file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_file, output.to_string())?;
    rustfmt_in_place(output_file);
    Ok(())
}

/// Formats a generated file in place; generated output stays rustfmt-clean.
pub(crate) fn rustfmt_in_place(path: &Path) {
    let status = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(path)
        .status();
    if let Ok(status) = status
        && !status.success()
    {
        eprintln!(
            "warning: rustfmt failed on {} (output is still valid Rust)",
            path.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variadic_functions_are_rejected() {
        let func: syn::ForeignItemFn = syn::parse_str("fn f(x: i32, ...);").expect("parse");
        let err = build_adapter(&func, &TokenStream::new()).expect_err("must reject `...`");
        assert!(err.to_string().contains("variadic function `f`"));
    }

    #[test]
    fn abi_node_features_are_arithmetic() {
        for node in ABI_NODES {
            let expected = format!("rocm-{:05}", node.rocm.0 * 1000 + node.rocm.1 * 10);
            assert_eq!(node.feature, expected);
        }
        assert!(ABI_NODES.windows(2).all(|pair| pair[0].rocm < pair[1].rocm));
        for (index, _) in ABI_NODES.iter().enumerate() {
            let expected: Vec<_> = ABI_NODES[index..].iter().map(|n| n.feature).collect();
            assert_eq!(FEATURES_FROM[index], expected);
        }
    }

    #[test]
    fn parses_cross_module_reexports() {
        let item: syn::ItemUse =
            syn::parse_str("pub use crate::hip::sys::hipStream_t;").expect("parse");
        assert_eq!(
            parse_reexport(&item.tree),
            Some((
                "hipStream_t".to_string(),
                "crate::hip::sys::hipStream_t".to_string()
            ))
        );
        let item: syn::ItemUse = syn::parse_str("pub use crate::hip::sys;").expect("parse");
        assert_eq!(parse_reexport(&item.tree), None);
    }

    #[test]
    fn non_variadic_functions_are_wrapped() {
        let func: syn::ForeignItemFn = syn::parse_str("fn f(x: i32);").expect("parse");
        assert!(build_adapter(&func, &TokenStream::new()).is_ok());
    }
}
