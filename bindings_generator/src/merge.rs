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
use syn::visit_mut::{self, VisitMut};
use syn::{Attribute, FnArg, ForeignItemFn, Item, Pat};

use crate::modules::ModuleConfig;
use crate::snapshots::Snapshot;

use crate::releases::*;

/// Removes trailing commas from function signatures, bare function-pointer
/// inputs, and generic arguments so bindgen output from different headers can
/// share one declaration.
struct NormalizeTrailingCommas;

impl VisitMut for NormalizeTrailingCommas {
    fn visit_signature_mut(&mut self, sig: &mut syn::Signature) {
        sig.inputs.pop_punct();
        visit_mut::visit_signature_mut(self, sig);
    }

    fn visit_type_bare_fn_mut(&mut self, ty: &mut syn::TypeBareFn) {
        ty.inputs.pop_punct();
        visit_mut::visit_type_bare_fn_mut(self, ty);
    }

    fn visit_angle_bracketed_generic_arguments_mut(
        &mut self,
        args: &mut syn::AngleBracketedGenericArguments,
    ) {
        args.args.pop_punct();
        visit_mut::visit_angle_bracketed_generic_arguments_mut(self, args);
    }
}

/// Builds a per-symbol adapter that resolves lazily under dynamic loading and
/// falls back to a plain `extern "C"` declaration otherwise.
///
/// Variadic declarations are rejected: a wrapper that silently drops the
/// `...` list changes the call ABI and is unsound. Blocklist such functions in
/// the module config when only their non-variadic surface is usable.
fn link_name(func: &ForeignItemFn) -> Option<String> {
    for attr in &func.attrs {
        if !attr.path().is_ident("link_name") {
            continue;
        }
        if let syn::Meta::NameValue(value) = &attr.meta
            && let syn::Expr::Lit(expr) = &value.value
            && let syn::Lit::Str(text) = &expr.lit
        {
            // bindgen prefixes verbatim (C++) symbols with U+0001.
            return Some(text.value().trim_start_matches('\u{1}').to_string());
        }
    }
    None
}

fn build_adapter(
    func: &ForeignItemFn,
    gate: &TokenStream,
    use_link_name: bool,
) -> Result<TokenStream> {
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
    let link_name = use_link_name.then(|| link_name(func)).flatten();
    let symbol = link_name.clone().unwrap_or_else(|| fn_name.to_string());
    let link_attr = link_name.map(|name| quote! { #[link_name = #name] });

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
                    #link_attr
                    fn #fn_name(#inputs) #output;
                }
                unsafe { #fn_name(#(#arg_names),*) }
            }
        }
    })
}

/// Per-family newest selected snapshot.
struct Axes {
    /// Index of the newest selected snapshot in each family.
    newest: BTreeMap<AbiFamily, usize>,
}

impl Axes {
    fn new(snapshots: &[Snapshot]) -> Self {
        let mut newest = BTreeMap::new();
        for family in [AbiFamily::Rocm, AbiFamily::Dtk] {
            let last = snapshots
                .iter()
                .enumerate()
                .rfind(|(_, snapshot)| snapshot.family == family);
            if let Some((index, _)) = last {
                newest.insert(family, index);
            }
        }
        Self { newest }
    }
}

/// Features covering the snapshots where one declaration is in effect.
///
/// A run is split at the family boundary, because ROCm and DTK are independent
/// version axes; identical declarations in both families share one emitted
/// item whose gate is the union of the per-family features. A family segment
/// that reaches the newest selected snapshot stays valid for every later
/// release of that family, so it expands to all features from its first
/// release. A segment that ends earlier was replaced or removed, and is
/// limited to its own features.
fn features_for(indices: &[usize], snapshots: &[Snapshot], axes: &Axes) -> Vec<&'static str> {
    let mut features: Vec<&'static str> = Vec::new();
    let mut start = 0;
    while start < indices.len() {
        let family = snapshots[indices[start]].family;
        let mut end = start + 1;
        while end < indices.len() && snapshots[indices[end]].family == family {
            end += 1;
        }
        let segment = &indices[start..end];
        let first = &snapshots[segment[0]];
        let first_feature = feature_for(family, first.version.0, first.version.1);
        // Runs that include the module's newest snapshot stay valid for every
        // later release of that family: there is no newer header to disprove
        // them, and modules whose snapshots lag (RCCL stops at 7.2) must keep
        // exposing their surface on newer nodes.
        let reaches_newest = segment.last() == axes.newest.get(&family);
        let segment_features: Vec<&'static str> = if reaches_newest {
            features_from(family, first_feature)
        } else {
            let mut listed: Vec<&'static str> = Vec::new();
            for &index in segment {
                let snapshot = &snapshots[index];
                let feature = feature_for(family, snapshot.version.0, snapshot.version.1);
                if !listed.contains(&feature) {
                    listed.push(feature);
                }
            }
            listed
        };
        for feature in segment_features {
            if !features.contains(&feature) {
                features.push(feature);
            }
        }
        start = end;
    }
    features
}

/// Features where a declaration is exposed, used to decide whether two
/// modules may declare the same type name under mutually exclusive gates.
fn declaration_features<T>(
    versions: &BTreeMap<usize, T>,
    snapshots: &[Snapshot],
    axes: &Axes,
) -> BTreeSet<String> {
    let indices: Vec<usize> = versions.keys().copied().collect();
    features_for(&indices, snapshots, axes)
        .into_iter()
        .map(str::to_string)
        .collect()
}

/// Parses the `feature = "..."` names out of a generated `#[cfg]` gate.
///
/// `None` means the declaration is ungated and therefore overlaps every
/// module; a non-empty gate that names no feature is treated the same way.
fn gate_feature_set(gate: &str) -> Option<BTreeSet<String>> {
    let mut features = BTreeSet::new();
    let mut rest = gate;
    while let Some(offset) = rest.find("feature = \"") {
        let start = offset + "feature = \"".len();
        let Some(end) = rest[start..].find('"') else {
            break;
        };
        features.insert(rest[start..start + end].to_string());
        rest = &rest[start + end + 1..];
    }
    (!features.is_empty()).then_some(features)
}

/// Features where an owner's declarations are exposed.
///
/// `None` means at least one declaration is ungated, so the owner provides
/// the type under every feature.
fn owner_features(declarations: &[(String, String)]) -> Option<BTreeSet<String>> {
    let mut features = BTreeSet::new();
    for (gate, _) in declarations {
        features.extend(gate_feature_set(gate)?);
    }
    Some(features)
}

/// The ABI-relevant shape of a function: name, parameter types, and return
/// type. Parameter names do not affect the C ABI, so declarations that differ
/// only in names can share one FFI entry.
fn signature_shape(func: &ForeignItemFn) -> String {
    let sig = &func.sig;
    let mut shape = sig.ident.to_string();
    for input in &sig.inputs {
        shape.push('|');
        match input {
            FnArg::Typed(typed) => shape.push_str(&typed.ty.to_token_stream().to_string()),
            FnArg::Receiver(_) => shape.push_str("self"),
        }
    }
    if let Some(variadic) = &sig.variadic {
        shape.push('|');
        shape.push_str(&variadic.to_token_stream().to_string());
    }
    shape.push_str("->");
    shape.push_str(&sig.output.to_token_stream().to_string());
    shape
}

/// Renames parameters to the newest declaration's names when the ABI shape is
/// identical. The token-stream merge then emits one entry for the whole run.
fn unify_function_shapes(functions: &mut BTreeMap<String, Versioned<ForeignItemFn>>) {
    for versions in functions.values_mut() {
        let mut canonical: BTreeMap<String, Vec<Option<syn::Ident>>> = BTreeMap::new();
        // Newest first: its parameter names are the ones users see.
        for item in versions.values_mut().rev() {
            let shape = signature_shape(item);
            let names: Vec<Option<syn::Ident>> = item
                .sig
                .inputs
                .iter()
                .map(|input| match input {
                    FnArg::Typed(typed) => match &*typed.pat {
                        Pat::Ident(pat) => Some(pat.ident.clone()),
                        _ => None,
                    },
                    FnArg::Receiver(_) => None,
                })
                .collect();
            let canonical_names = canonical.entry(shape).or_insert(names);
            for (input, name) in item.sig.inputs.iter_mut().zip(canonical_names.iter()) {
                if let (FnArg::Typed(typed), Some(name)) = (input, name)
                    && let Pat::Ident(pat) = &mut *typed.pat
                {
                    pat.ident = name.clone();
                }
            }
        }
    }
}

/// Emits the gate covering `features`; no gate when every ABI node is covered.
fn gate_for(features: &[&'static str]) -> TokenStream {
    if features.len() == feature_count() {
        quote! {}
    } else if features.len() == 1 {
        let feature = features[0];
        quote! { #[cfg(feature = #feature)] }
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
    let mut file =
        syn::parse_file(&content).with_context(|| format!("failed to parse {}", path.display()))?;
    NormalizeTrailingCommas.visit_file_mut(&mut file);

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

    let axes = Axes::new(snapshots);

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
        let mut file = syn::parse_file(&content)
            .with_context(|| format!("failed to parse {}", raw_file.display()))?;
        NormalizeTrailingCommas.visit_file_mut(&mut file);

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

    unify_function_shapes(&mut collected.functions);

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
    // A reuse entry may name a type that only some toolkit families declare
    // (DTK's hipRTC uses its own JIT enums before 26.10). Such an entry emits
    // no re-export; the module keeps its local declaration.
    reuse.retain(|name, _| name.ends_with('*') || collected.types.contains_key(name.as_str()));
    // Do not re-export from an owner that does not expose the type under every
    // feature this module supports. DTK's HIP owns the GL interop types while
    // rocprofiler-sdk (ROCm-only) declares the same names; each keeps its own.
    reuse.retain(|name, owner| {
        if name.ends_with('*') {
            return true;
        }
        let Some(declarations) = owners
            .get(owner.as_str())
            .and_then(|items| items.types.get(name))
        else {
            return true;
        };
        let own = declaration_features(&collected.types[name], snapshots, &axes);
        owner_features(declarations).is_none_or(|features| features.is_superset(&own))
    });

    let local_types: BTreeSet<&str> = module.local_types.iter().copied().collect();
    for name in &collected.type_names {
        if reuse.contains_key(name.as_str()) || local_types.contains(name.as_str()) {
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
            if let Some(owner_declarations) = items.types.get(name) {
                let own = declaration_features(&collected.types[name], snapshots, &axes);
                let overlaps = owner_declarations.iter().any(|(gate, _)| {
                    match gate_feature_set(gate) {
                        // Ungated declarations, or gates we cannot parse, are
                        // assumed to overlap.
                        None => true,
                        Some(features) => !features.is_disjoint(&own),
                    }
                });
                anyhow::ensure!(
                    !overlaps,
                    "{}: `{name}` duplicates a type owned by `{owner}`; \
                     add it to the reuse table or exclude it from the bindings",
                    module.name
                );
            }
        }
    }

    let mut reuse_items = Vec::new();
    let mut type_items = Vec::new();
    for (name, versions) in &collected.types {
        let runs = runs(versions);
        let wildcard_matched = wildcard_reuse.iter().any(|matched| matched == name);
        let owner_declares = owners
            .get(reuse.get(name.as_str()).map(String::as_str).unwrap_or(""))
            .is_some_and(|owner| owner.provides(name));
        if let Some(owner) = reuse
            .get(name.as_str())
            .filter(|_| owner_declares || !wildcard_matched)
        {
            let mut current = Vec::new();
            let owner_ident = format_ident!("{}", owner);
            let name_ident = format_ident!("{}", name);
            for (indices, item) in &runs {
                let gate = gate_for(&features_for(indices, snapshots, &axes));
                current.push((gate.to_string(), item.to_string()));
                reuse_items.push(quote! {
                    #gate pub use crate::#owner_ident::sys::#name_ident;
                });
            }
            check_reused(module, owner, name, &current, owners)?;
        } else {
            for (indices, item) in runs {
                let gate = gate_for(&features_for(&indices, snapshots, &axes));
                type_items.push(quote! { #gate #item });
            }
        }
    }

    let mut misc_items = Vec::new();
    for versions in collected.misc.values() {
        for (indices, item) in runs(versions) {
            let gate = gate_for(&features_for(&indices, snapshots, &axes));
            misc_items.push(quote! { #gate #item });
        }
    }

    let mut adapters = Vec::with_capacity(collected.functions.len());
    for (name, versions) in &collected.functions {
        if is_blocked(name, module.block_functions) {
            continue;
        }
        for (indices, func) in runs(versions) {
            let features = features_for(&indices, snapshots, &axes);
            // DTK exports the C++-mangled surface objects; ROCm exports the
            // unmangled names despite bindgen's link_name. Only trust
            // link_name outside a ROCm-only gate.
            let rocm_only = features.iter().all(|feature| feature.starts_with("rocm-"));
            let gate = gate_for(&features);
            adapters.push(build_adapter(func, &gate, !rocm_only)?);
        }
    }

    let rocm_labels: Vec<&str> = snapshots
        .iter()
        .filter(|snapshot| snapshot.family == AbiFamily::Rocm)
        .map(|snapshot| snapshot.label.as_str())
        .collect();
    let dtk_labels: Vec<&str> = snapshots
        .iter()
        .filter(|snapshot| snapshot.family == AbiFamily::Dtk)
        .map(|snapshot| {
            snapshot
                .label
                .strip_prefix("dtk-")
                .unwrap_or(snapshot.label.as_str())
        })
        .collect();
    let rocm_version = rocm_labels.last().copied().unwrap_or("");
    let rocm_versions = rocm_labels.join(", ");
    let dtk_version = dtk_labels.last().copied().unwrap_or("");
    let dtk_versions = dtk_labels.join(", ");

    let logical_lib = module.logical_lib;
    let header = module.header;
    let sonames = module.sonames;
    // DTK installs unversioned symlinks next to its versioned libraries. Try
    // those first so a DTK build cannot pick a ROCm soname of the same name
    // (notably `libamdhip64.so.7` and `libhiprtc.so.7`).
    let dtk_sonames: Vec<&str> = sonames
        .iter()
        .filter(|soname| !soname.contains(".so."))
        .chain(sonames.iter().filter(|soname| soname.contains(".so.")))
        .copied()
        .collect();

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
                    let sonames: &[&str] = if cfg!(hiprc_family = "dtk") {
                        &[#(#dtk_sonames),*]
                    } else {
                        &[#(#sonames),*]
                    };
                    let choices = crate::get_lib_name_candidates(#logical_lib, sonames);
                    choices
                        .iter()
                        .any(|choice| ::libloading::Library::new(choice).is_ok())
                }

                #[cfg(feature = "dynamic-loading")]
                pub unsafe fn lib() -> &'static ::libloading::Library {
                    static LIB: OnceLock<::libloading::Library> = OnceLock::new();
                    LIB.get_or_init(|| {
                        let sonames: &[&str] = if cfg!(hiprc_family = "dtk") {
                            &[#(#dtk_sonames),*]
                        } else {
                            &[#(#sonames),*]
                        };
                        let choices = crate::get_lib_name_candidates(#logical_lib, sonames);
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
        #![allow(non_camel_case_types)]
        #![allow(non_snake_case)]
        #![allow(dead_code)]
        #![allow(clippy::all)]

        /// Newest ROCm version these bindings were generated from.
        pub const BINDINGS_ROCM_VERSION: &str = #rocm_version;
        /// ROCm header snapshots these bindings were generated from.
        pub const BINDINGS_ROCM_VERSIONS: &str = #rocm_versions;
        /// Newest DTK version these bindings were generated from.
        pub const BINDINGS_DTK_VERSION: &str = #dtk_version;
        /// DTK header snapshots these bindings were generated from.
        pub const BINDINGS_DTK_VERSIONS: &str = #dtk_versions;
        /// Header these bindings were generated from.
        pub const BINDINGS_HEADER: &str = #header;

        #load_harness

        #(#reuse_items)*

        #(#type_items)*

        #(#misc_items)*

        #(#adapters)*

        #lib_harness
    };

    let mut source = output.to_string();
    source.insert_str(
        0,
        "// AUTOGENERATED by bindings_generator from toolkit header snapshots. Do not edit.\n",
    );
    crate::write_atomic(output_file, source)?;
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
        let err = build_adapter(&func, &TokenStream::new(), true).expect_err("must reject `...`");
        assert!(err.to_string().contains("variadic function `f`"));
    }

    #[test]
    fn abi_node_features_are_arithmetic() {
        for family in [AbiFamily::Rocm, AbiFamily::Dtk] {
            let family_nodes = nodes(family);
            for node in family_nodes {
                let expected = format!(
                    "{}-{:05}",
                    family.label(),
                    node.version.0 * 1000 + node.version.1 * 10
                );
                assert_eq!(node.feature, expected);
            }
            assert!(
                family_nodes
                    .windows(2)
                    .all(|pair| pair[0].version < pair[1].version)
            );
            for (index, node) in family_nodes.iter().enumerate() {
                let expected: Vec<_> = family_nodes[index..]
                    .iter()
                    .map(|node| node.feature)
                    .collect();
                assert_eq!(features_from(family, node.feature), expected);
            }
        }
    }

    #[test]
    fn runs_are_gated_per_family() {
        let snapshot = |family, version, label: &str| Snapshot {
            label: label.to_string(),
            family,
            version,
            hip_version: version,
            include: PathBuf::new(),
        };
        let snapshots = [
            snapshot(AbiFamily::Rocm, (7, 0, 0), "7.0.0"),
            snapshot(AbiFamily::Rocm, (7, 2, 0), "7.2.0"),
            snapshot(AbiFamily::Dtk, (26, 10, 0), "dtk-26.10"),
        ];
        let axes = Axes::new(&snapshots);
        // A run that includes each family's newest snapshot extends forward
        // within that family, independently.
        assert_eq!(
            features_for(&[1, 2], &snapshots, &axes),
            vec![
                "rocm-07020",
                "rocm-07140",
                "rocm-10000",
                "rocm-10010",
                "rocm-10020",
                "dtk-26100",
            ]
        );
        // A run that ends before the newest snapshot is limited to its own
        // features (the declaration was replaced or removed later).
        assert_eq!(features_for(&[0], &snapshots, &axes), vec!["rocm-07000"]);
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
        assert!(build_adapter(&func, &TokenStream::new(), true).is_ok());
    }

    #[test]
    fn dtk_link_name_is_stripped_and_used() {
        let func: syn::ForeignItemFn =
            syn::parse_str(r#"#[link_name = "\u{1}_Z22hipCreateSurfaceObject"] fn f(x: i32);"#)
                .expect("parse");
        let adapter = build_adapter(&func, &TokenStream::new(), true)
            .expect("adapter")
            .to_string();
        assert!(adapter.contains("_Z22hipCreateSurfaceObject"));
        assert!(!adapter.contains('\u{1}'));
    }

    #[test]
    fn rocm_adapter_ignores_link_name() {
        let func: syn::ForeignItemFn =
            syn::parse_str(r#"#[link_name = "_Z3foov"] fn f(x: i32);"#).expect("parse");
        let adapter = build_adapter(&func, &TokenStream::new(), false)
            .expect("adapter")
            .to_string();
        assert!(!adapter.contains("_Z3foov"));
    }

    #[test]
    fn parameter_names_unify_within_one_shape() {
        let mut functions: BTreeMap<String, Versioned<ForeignItemFn>> = BTreeMap::new();
        let mut versions = BTreeMap::new();
        versions.insert(
            0,
            syn::parse_str::<ForeignItemFn>("fn f(old: i32);").expect("parse"),
        );
        versions.insert(
            1,
            syn::parse_str::<ForeignItemFn>("fn f(new: i32);").expect("parse"),
        );
        functions.insert("f".to_string(), versions);
        unify_function_shapes(&mut functions);
        let versions = &functions["f"];
        assert_eq!(
            versions[&0].to_token_stream().to_string(),
            versions[&1].to_token_stream().to_string()
        );
        assert!(versions[&0].to_token_stream().to_string().contains("new"));
    }

    #[test]
    fn trailing_commas_are_removed_from_function_shapes() {
        let mut func: syn::ForeignItemFn = syn::parse_str("fn f(x: i32,);").expect("parse");
        NormalizeTrailingCommas.visit_foreign_item_fn_mut(&mut func);
        assert!(!func.sig.inputs.trailing_punct());

        let mut ty: syn::Type = syn::parse_str("unsafe extern \"C\" fn(x: i32,)").expect("parse");
        NormalizeTrailingCommas.visit_type_mut(&mut ty);
        let syn::Type::BareFn(bare_fn) = ty else {
            panic!("expected a bare function type");
        };
        assert!(!bare_fn.inputs.trailing_punct());

        let mut ty: syn::Type =
            syn::parse_str("Option<unsafe extern \"C\" fn(x: i32),>").expect("parse");
        NormalizeTrailingCommas.visit_type_mut(&mut ty);
        let syn::Type::Path(path) = ty else {
            panic!("expected a path type");
        };
        let syn::PathArguments::AngleBracketed(args) =
            &path.path.segments.last().expect("segment").arguments
        else {
            panic!("expected generic arguments");
        };
        assert!(!args.args.trailing_punct());
    }
}
