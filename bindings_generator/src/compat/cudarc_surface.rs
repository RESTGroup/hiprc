//! `syn`-based Rust surface scanner and `#[cfg]` evaluator for cudarc and hiprc.

use anyhow::{Context, Result};
use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use syn::spanned::Spanned;
use syn::{Attribute, Expr, File, Item, Meta, Type};

use crate::releases::{AbiFamily, DTK_NODES, ROCM_NODES};

/// Bitset over hiprc's ABI nodes (`ROCM_NODES` then `DTK_NODES`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeMask(pub u16);

impl NodeMask {
    pub const EMPTY: Self = Self(0);

    pub fn all_hiprc() -> Self {
        let n = ROCM_NODES.len() + DTK_NODES.len();
        debug_assert!(n <= 16);
        Self(((1u32 << n) - 1) as u16)
    }

    pub fn for_hip_module(module: &str) -> Self {
        let all = Self::all_hiprc();
        if module == "hiptensor" {
            // hipTensor C API exists from ROCm 7.2 onward; absent on DTK.
            let mut mask = 0u16;
            for (i, node) in ROCM_NODES.iter().enumerate() {
                if node.version >= (7, 2) {
                    mask |= 1 << i;
                }
            }
            Self(mask)
        } else {
            all
        }
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Nodes of `self` that are not in `other`.
    pub fn minus(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub fn intersect(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    pub fn feature_names(self) -> Vec<&'static str> {
        let mut out = Vec::new();
        for (i, node) in ROCM_NODES.iter().enumerate() {
            if (self.0 & (1 << i)) != 0 {
                out.push(node.feature);
            }
        }
        let offset = ROCM_NODES.len();
        for (i, node) in DTK_NODES.iter().enumerate() {
            if (self.0 & (1 << (offset + i))) != 0 {
                out.push(node.feature);
            }
        }
        out
    }

    /// Concise human-readable summary for the parity report.
    pub fn describe(self, module_mask: Self) -> String {
        let eff = self.intersect(module_mask);
        if eff.is_empty() {
            return "none".to_string();
        }
        if eff == module_mask {
            return if module_mask == Self::all_hiprc() {
                "all".to_string()
            } else {
                Self::format_ranges(eff)
            };
        }
        Self::format_ranges(eff)
    }

    fn format_ranges(mask: Self) -> String {
        let mut parts = Vec::new();
        let rocm_bits: Vec<usize> = (0..ROCM_NODES.len())
            .filter(|i| (mask.0 & (1 << i)) != 0)
            .collect();
        if !rocm_bits.is_empty() {
            parts.push(compact_indices(&rocm_bits, |i| ROCM_NODES[i].feature));
        }
        let offset = ROCM_NODES.len();
        let dtk_bits: Vec<usize> = (0..DTK_NODES.len())
            .filter(|i| (mask.0 & (1 << (offset + i))) != 0)
            .collect();
        if !dtk_bits.is_empty() {
            parts.push(compact_indices(&dtk_bits, |i| DTK_NODES[i].feature));
        }
        parts.join(", ")
    }
}

fn compact_indices(indices: &[usize], name: impl Fn(usize) -> &'static str) -> String {
    let mut runs = Vec::new();
    let mut start = indices[0];
    let mut prev = indices[0];
    for &idx in &indices[1..] {
        if idx == prev + 1 {
            prev = idx;
        } else {
            runs.push((start, prev));
            start = idx;
            prev = idx;
        }
    }
    runs.push((start, prev));
    runs.into_iter()
        .map(|(a, b)| {
            if a == b {
                name(a).to_string()
            } else {
                format!("{}..{}", name(a), name(b))
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Non-ABI feature gates preserved verbatim on generated compat items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExtraGates {
    pub dynamic_loading: bool,
    pub f16: bool,
    pub hiprtc: bool,
    pub unix: bool,
}

impl ExtraGates {
    pub fn intersect(self, other: Self) -> Self {
        Self {
            dynamic_loading: self.dynamic_loading && other.dynamic_loading,
            f16: self.f16 && other.f16,
            hiprtc: self.hiprtc && other.hiprtc,
            unix: self.unix && other.unix,
        }
    }
}

/// Formats minimal `#[cfg(...)]` attributes for `nodes` (relative to
/// `module_mask`) and `extra` gates, avoiding `clippy::non_minimal_cfg`.
pub fn format_cfg_attrs(nodes: NodeMask, module_mask: NodeMask, extra: ExtraGates) -> Vec<String> {
    let mut attrs = Vec::new();
    let eff = nodes.intersect(module_mask);
    if eff.is_empty() {
        attrs.push("#[cfg(any())]".to_string());
    } else if eff != module_mask {
        let feats = eff.feature_names();
        if feats.len() == 1 {
            attrs.push(format!("#[cfg(feature = \"{}\")]", feats[0]));
        } else {
            let list = feats
                .iter()
                .map(|f| format!("feature = \"{f}\""))
                .collect::<Vec<_>>()
                .join(", ");
            attrs.push(format!("#[cfg(any({list}))]"));
        }
    }
    if extra.dynamic_loading {
        attrs.push("#[cfg(feature = \"dynamic-loading\")]".to_string());
    }
    if extra.f16 {
        attrs.push("#[cfg(feature = \"f16\")]".to_string());
    }
    if extra.hiprtc {
        attrs.push("#[cfg(feature = \"hiprtc\")]".to_string());
    }
    if extra.unix {
        attrs.push("#[cfg(unix)]".to_string());
    }
    attrs
}

/// Parsed `#[cfg(...)]` boolean expression.
#[derive(Clone, Debug)]
pub enum CfgExpr {
    All(Vec<CfgExpr>),
    Any(Vec<CfgExpr>),
    Not(Box<CfgExpr>),
    NameValue(String, String),
    Flag(String),
}

impl CfgExpr {
    pub fn from_meta(meta: &Meta) -> Option<Self> {
        match meta {
            Meta::Path(p) => Some(Self::Flag(p.get_ident()?.to_string())),
            Meta::NameValue(nv) => {
                let key = nv.path.get_ident()?.to_string();
                let val = match &nv.value {
                    Expr::Lit(lit) => match &lit.lit {
                        syn::Lit::Str(s) => s.value(),
                        _ => return None,
                    },
                    _ => return None,
                };
                Some(Self::NameValue(key, val))
            }
            Meta::List(list) => {
                let ident = list.path.get_ident()?.to_string();
                let nested: syn::punctuated::Punctuated<Meta, syn::Token![,]> = list
                    .parse_args_with(syn::punctuated::Punctuated::parse_terminated)
                    .ok()?;
                let children: Vec<Self> = nested.iter().filter_map(Self::from_meta).collect();
                match ident.as_str() {
                    "all" => Some(Self::All(children)),
                    "any" => Some(Self::Any(children)),
                    "not" => children.into_iter().next().map(|c| Self::Not(Box::new(c))),
                    _ => None,
                }
            }
        }
    }

    pub fn eval(&self, env: &CfgEnv<'_>) -> bool {
        match self {
            Self::All(xs) => xs.iter().all(|x| x.eval(env)),
            Self::Any(xs) => xs.iter().any(|x| x.eval(env)),
            Self::Not(x) => !x.eval(env),
            Self::Flag(flag) => match flag.as_str() {
                "unix" => env.unix,
                _ => false,
            },
            Self::NameValue(k, v) => match k.as_str() {
                "feature" => env.features.contains(v.as_str()),
                "hiprc_family" => env.hiprc_family == Some(v.as_str()),
                "target_os" => v == "linux",
                "target_arch" => v == "x86_64",
                "target_pointer_width" => v == "64",
                "target_env" => v == "gnu",
                "target_family" => v == "unix",
                "target_vendor" => v == "unknown",
                "target_endian" => v == "little",
                "target_abi" => v.is_empty(),
                "target_has_atomic" => v == "64",
                _ => false,
            },
        }
    }
}

pub struct CfgEnv<'a> {
    pub features: &'a BTreeSet<String>,
    pub hiprc_family: Option<&'a str>,
    pub unix: bool,
}

fn parse_cfg_attrs(attrs: &[Attribute]) -> Vec<CfgExpr> {
    attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .filter_map(|a| {
            let meta = a.parse_args::<Meta>().ok()?;
            CfgExpr::from_meta(&meta)
        })
        .collect()
}

fn eval_chain(chain: &[CfgExpr], env: &CfgEnv<'_>) -> bool {
    chain.iter().all(|c| c.eval(env))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemKind {
    Type,
    Struct,
    Union,
    Enum,
    Const,
    Static,
    Fn,
    Trait,
}

impl ItemKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Type => "type",
            Self::Struct => "struct",
            Self::Union => "union",
            Self::Enum => "enum",
            Self::Const => "const",
            Self::Static => "static",
            Self::Fn => "fn",
            Self::Trait => "trait",
        }
    }
}

/// Function or method signature parsed via `syn`.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct FnSig {
    pub is_unsafe: bool,
    pub is_const: bool,
    pub is_async: bool,
    pub is_extern: bool,
    pub generics: String,
    pub where_clause: String,
    pub params: Vec<(String, String)>,
    pub ret: Option<String>,
    pub raw: String,
}

/// One scanned top-level public item definition.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ScannedItem {
    pub module: String,
    pub name: String,
    pub kind: ItemKind,
    pub nodes: NodeMask,
    pub extra: ExtraGates,
    pub cudarc_nodes: Vec<String>,
    pub repr: Option<String>,
    /// For `type`: RHS type string. For `const`/`static`: type string.
    pub ty: String,
    /// For `const`: initializer expression string.
    pub value: String,
    /// For `struct`/`union`: `(field_name, field_type, field_nodes)`.
    /// For `enum`: `(variant_name, discriminant_or_empty, item_nodes)`.
    pub fields: Vec<(String, String, NodeMask)>,
    pub is_opaque: bool,
    pub is_tuple_struct: bool,
    pub fn_sig: Option<FnSig>,
    pub trait_methods: Vec<(String, FnSig)>,
    pub trait_supertraits: String,
    pub trait_generics: String,
}

/// Associated constant declared in an `impl Type { pub const ... }` block.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct AssocConst {
    pub name: String,
    pub ty: String,
    pub value: String,
    pub nodes: NodeMask,
    pub extra: ExtraGates,
}

/// Scanned `impl` block (inherent or trait).
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ScannedImpl {
    pub module: String,
    pub self_ty: String,
    pub trait_ty: Option<String>,
    pub generics: String,
    pub nodes: NodeMask,
    pub extra: ExtraGates,
    pub methods: Vec<(String, FnSig, NodeMask, ExtraGates)>,
    pub assoc_consts: Vec<AssocConst>,
}

/// `pub use` re-export recorded at a module.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ScannedUse {
    pub module: String,
    pub alias: String,
    pub target: String,
    pub nodes: NodeMask,
    pub extra: ExtraGates,
}

/// Complete scanned API surface of a crate (cudarc or hiprc).
#[derive(Clone, Debug, Default)]
pub struct CrateSurface {
    /// `(module, name)` -> all active definitions (may be >1 for cfg-split items).
    pub items: BTreeMap<(String, String), Vec<ScannedItem>>,
    /// `(module, alias)` -> target paths (excluding globs).
    pub uses: BTreeMap<(String, String), Vec<ScannedUse>>,
    /// `module` -> glob targets (`pub use foo::*;`).
    pub globs: BTreeMap<String, Vec<ScannedUse>>,
    /// All scanned impl blocks, keyed by module.
    pub impls: BTreeMap<String, Vec<ScannedImpl>>,
}

impl CrateSurface {
    /// Scans hiprc's `src/` tree against all 10 ABI nodes from `releases.rs`.
    pub fn scan_hiprc(src_dir: &Path) -> Result<Self> {
        let mut scanner = Scanner::new_hiprc(src_dir);
        let lib = src_dir.join("lib.rs");
        scanner.scan_file(&lib, "", &[])?;
        Ok(scanner.surface)
    }

    /// Scans a cudarc source directory against every `cuda-*` (and newest
    /// `nccl-*` / `cutensor-*`) feature declared in its `Cargo.toml`.
    pub fn scan_cudarc(cudarc_dir: &Path) -> Result<Self> {
        let cargo_toml = cudarc_dir.join("Cargo.toml");
        let features = parse_cudarc_version_features(&cargo_toml)?;
        let src_dir = cudarc_dir.join("src");
        let mut scanner = Scanner::new_cudarc(&src_dir, features);
        let lib = src_dir.join("lib.rs");
        scanner.scan_file(&lib, "", &[])?;
        Ok(scanner.surface)
    }

    /// Resolves `(module, name)` through `pub use` aliases (non-glob and glob).
    pub fn resolve(&self, module: &str, name: &str) -> Option<(String, Vec<ScannedItem>)> {
        let mut seen = BTreeSet::new();
        self.resolve_inner(module, name, &mut seen)
    }

    fn resolve_inner(
        &self,
        module: &str,
        name: &str,
        seen: &mut BTreeSet<(String, String)>,
    ) -> Option<(String, Vec<ScannedItem>)> {
        let key = (module.to_string(), name.to_string());
        if !seen.insert(key.clone()) {
            return None;
        }
        let result = self.resolve_inner_body(module, name, seen);
        seen.remove(&key);
        result
    }

    fn resolve_inner_body(
        &self,
        module: &str,
        name: &str,
        seen: &mut BTreeSet<(String, String)>,
    ) -> Option<(String, Vec<ScannedItem>)> {
        // Merge direct `items` and cfg-disjoint `pub use` branches sharing the same name
        // (e.g. ROCm `pub enum` + DTK `pub use self::*_enum as ...`).
        let mut merged: Vec<ScannedItem> = Vec::new();
        let mut target_mod = String::new();
        if let Some(defs) = self.items.get(&(module.to_string(), name.to_string())) {
            target_mod = module.to_string();
            merged.extend(defs.iter().cloned());
        }
        if let Some(uses) = self.uses.get(&(module.to_string(), name.to_string())) {
            for u in uses {
                if let Some((tm, tn)) = split_use_target(module, &u.target)
                    && let Some((found_mod, defs)) = self.resolve_inner(&tm, &tn, seen)
                {
                    if target_mod.is_empty() {
                        target_mod = found_mod;
                    }
                    for mut d in defs {
                        d.nodes = d.nodes.intersect(u.nodes);
                        d.extra = ExtraGates {
                            dynamic_loading: d.extra.dynamic_loading || u.extra.dynamic_loading,
                            f16: d.extra.f16 || u.extra.f16,
                            hiprtc: d.extra.hiprtc || u.extra.hiprtc,
                            unix: d.extra.unix || u.extra.unix,
                        };
                        if !d.nodes.is_empty() {
                            merged.push(d);
                        }
                    }
                }
            }
        }
        if !merged.is_empty() {
            return Some((target_mod, merged));
        }
        if let Some(globs) = self.globs.get(module) {
            for g in globs {
                let target_mod = resolve_glob_module(module, &g.target);
                if let Some((found_mod, defs)) = self.resolve_inner(&target_mod, name, seen) {
                    let filtered: Vec<ScannedItem> = defs
                        .into_iter()
                        .filter_map(|mut d| {
                            d.nodes = d.nodes.intersect(g.nodes);
                            d.extra = ExtraGates {
                                dynamic_loading: d.extra.dynamic_loading || g.extra.dynamic_loading,
                                f16: d.extra.f16 || g.extra.f16,
                                hiprtc: d.extra.hiprtc || g.extra.hiprtc,
                                unix: d.extra.unix || g.extra.unix,
                            };
                            (!d.nodes.is_empty()).then_some(d)
                        })
                        .collect();
                    if !filtered.is_empty() {
                        return Some((found_mod, filtered));
                    }
                }
            }
        }
        None
    }

    /// Resolves `name` across a list of candidate modules in priority order.
    ///
    /// When an earlier module re-exports a symbol from a defining module that is
    /// also in `modules`, resolve from the defining module directly so narrowed
    /// cross-module `pub use` gates cannot drop ABI nodes.
    pub fn lookup(&self, name: &str, modules: &[&str]) -> Option<(String, Vec<ScannedItem>)> {
        for m in modules {
            if let Some((found_mod, defs)) = self.resolve(m, name) {
                if found_mod != *m
                    && modules.contains(&found_mod.as_str())
                    && let Some(direct) = self.resolve(&found_mod, name)
                {
                    return Some(direct);
                }
                return Some((found_mod, defs));
            }
        }
        None
    }

    /// Follows single-path `type X = Y;` aliases to the underlying definition.
    pub fn base(&self, module: &str, name: &str) -> Option<(String, Vec<ScannedItem>)> {
        self.base_inner(module, name, 0)
    }

    fn base_inner(
        &self,
        module: &str,
        name: &str,
        depth: usize,
    ) -> Option<(String, Vec<ScannedItem>)> {
        let (dm, defs) = self.resolve(module, name)?;
        if depth < 8
            && let Some(first) = defs.first()
            && first.kind == ItemKind::Type
            && is_plain_path(&first.ty)
        {
            let target = strip_crate_prefix(&first.ty);
            if let Some((tm, tn)) = split_use_target(&dm, &target)
                && let Some(b) = self.base_inner(&tm, &tn, depth + 1)
            {
                return Some(b);
            }
        }
        Some((dm, defs))
    }

    /// All names directly exported by `module` (declared items + non-glob `pub use`).
    pub fn direct_exports(&self, module: &str) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        for (m, n) in self.items.keys() {
            if m == module {
                names.insert(n.clone());
            }
        }
        for (m, a) in self.uses.keys() {
            if m == module {
                names.insert(a.clone());
            }
        }
        names
    }

    /// All exported items of `module`, expanding `pub use submod::*;` globs.
    pub fn flattened_exports(&self, module: &str) -> BTreeMap<String, (String, Vec<ScannedItem>)> {
        let mut out = BTreeMap::new();
        let mut visited_mods = BTreeSet::new();
        self.collect_flattened(module, &mut visited_mods, &mut out);
        out
    }

    fn collect_flattened(
        &self,
        module: &str,
        visited_mods: &mut BTreeSet<String>,
        out: &mut BTreeMap<String, (String, Vec<ScannedItem>)>,
    ) {
        if !visited_mods.insert(module.to_string()) {
            return;
        }
        for ((m, n), defs) in &self.items {
            if m == module {
                out.entry(n.clone())
                    .or_insert_with(|| (m.clone(), defs.clone()));
            }
        }
        for ((m, alias), uses) in &self.uses {
            if m == module && !out.contains_key(alias) {
                for u in uses {
                    if let Some((tm, tn)) = split_use_target(module, &u.target)
                        && let Some(found) = self.resolve(&tm, &tn)
                    {
                        out.insert(alias.clone(), found);
                        break;
                    }
                }
            }
        }
        if let Some(globs) = self.globs.get(module) {
            for g in globs {
                let target_mod = resolve_glob_module(module, &g.target);
                self.collect_flattened(&target_mod, visited_mods, out);
            }
        }
    }

    /// Returns `(has_bitor, assoc_consts)` for a type defined in `module`.
    pub fn bitfield_info(&self, module: &str, type_name: &str) -> (bool, Vec<AssocConst>) {
        let mut has_bitor = false;
        let mut consts = Vec::new();
        if let Some(impls) = self.impls.get(module) {
            for imp in impls {
                let self_base = bare_type_ident(&imp.self_ty);
                if self_base != type_name {
                    continue;
                }
                if let Some(tr) = &imp.trait_ty {
                    if tr.contains("BitOr") {
                        has_bitor = true;
                    }
                } else {
                    consts.extend(imp.assoc_consts.iter().cloned());
                }
            }
        }
        (has_bitor, consts)
    }

    /// Returns all inherent methods for the given module subtrees (each prefix
    /// covers the module and its submodules).
    pub fn subtree_inherent_methods(
        &self,
        prefixes: &[&str],
    ) -> BTreeMap<String, BTreeMap<String, FnSig>> {
        let mut out: BTreeMap<String, BTreeMap<String, FnSig>> = BTreeMap::new();
        for (m, impls) in &self.impls {
            if !prefixes.iter().any(|p| module_in_subtree(m, p)) {
                continue;
            }
            for imp in impls {
                if imp.trait_ty.is_some() {
                    continue;
                }
                let ty_key = bare_type_ident(&imp.self_ty).to_string();
                let entry = out.entry(ty_key).or_default();
                for (name, sig, _, _) in &imp.methods {
                    entry.entry(name.clone()).or_insert_with(|| sig.clone());
                }
            }
        }
        out
    }

    /// Inherent methods of the one type named `ty` in the crate, with the module
    /// tree owning it; `None` when the name is implemented in several trees.
    pub fn crate_inherent_methods(&self, ty: &str) -> Option<(String, BTreeMap<String, FnSig>)> {
        let mut owner: Option<String> = None;
        let mut methods: BTreeMap<String, FnSig> = BTreeMap::new();
        for (m, impls) in &self.impls {
            for imp in impls {
                if imp.trait_ty.is_some() || bare_type_ident(&imp.self_ty) != ty {
                    continue;
                }
                let root = m.split("::").take(2).collect::<Vec<_>>().join("::");
                match &owner {
                    None => owner = Some(root),
                    Some(o) if *o == root => {}
                    Some(_) => return None,
                }
                for (name, sig, _, _) in &imp.methods {
                    methods.entry(name.clone()).or_insert_with(|| sig.clone());
                }
            }
        }
        owner.map(|o| (o, methods))
    }
}

pub fn module_in_subtree(module: &str, prefix: &str) -> bool {
    module == prefix || module.starts_with(&format!("{prefix}::"))
}

pub fn bare_type_ident(ty: &str) -> &str {
    let before_gen = ty.split('<').next().unwrap_or(ty).trim();
    before_gen.rsplit("::").next().unwrap_or(before_gen).trim()
}

fn is_plain_path(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() {
        return false;
    }
    s.split("::").all(|seg| {
        let seg = seg.trim();
        !seg.is_empty() && seg.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

fn strip_crate_prefix(s: &str) -> String {
    let mut s = s.trim().to_string();
    for p in ["crate::", "self::", "::"] {
        if let Some(rest) = s.strip_prefix(p) {
            s = rest.to_string();
        }
    }
    s
}

fn split_use_target(current_mod: &str, target: &str) -> Option<(String, String)> {
    let mut parts: Vec<&str> = target.split("::").filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }
    let name = parts.pop()?.to_string();
    if parts.is_empty() {
        return Some((current_mod.to_string(), name));
    }
    let first = parts[0];
    if first == "crate" {
        let m = parts[1..].join("::");
        return Some((m, name));
    }
    if first == "self" {
        let rest = parts[1..].join("::");
        let m = if rest.is_empty() {
            current_mod.to_string()
        } else if current_mod.is_empty() {
            rest
        } else {
            format!("{current_mod}::{rest}")
        };
        return Some((m, name));
    }
    if first == "super" {
        let mut cur: Vec<&str> = if current_mod.is_empty() {
            vec![]
        } else {
            current_mod.split("::").collect()
        };
        let mut idx = 0;
        while idx < parts.len() && parts[idx] == "super" {
            cur.pop();
            idx += 1;
        }
        cur.extend_from_slice(&parts[idx..]);
        return Some((cur.join("::"), name));
    }
    // Check if the path is relative to the current module (e.g. `core::HipContext` in `hip::safe`).
    let m = parts.join("::");
    if !current_mod.is_empty() && !matches!(first, "std" | "core" | "alloc") {
        let rel = format!("{current_mod}::{m}");
        // Callers can fall back; try relative if first segment is not a crate root module.
        if !matches!(
            first,
            "hip"
                | "hipblas"
                | "hipblas_common"
                | "hipblaslt"
                | "hipfft"
                | "hiprand"
                | "hiprtc"
                | "hipsolver"
                | "hipsparse"
                | "hiptensor"
                | "rccl"
                | "types"
                | "driver"
                | "runtime"
                | "cublas"
                | "cublaslt"
                | "cusolver"
                | "cusparse"
                | "curand"
                | "cufft"
                | "cutensor"
                | "nvrtc"
                | "nccl"
        ) {
            return Some((rel, name));
        }
    }
    Some((m, name))
}

fn resolve_glob_module(current_mod: &str, target: &str) -> String {
    let trimmed = target.strip_suffix("::*").unwrap_or(target);
    let parts: Vec<&str> = trimmed.split("::").filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return current_mod.to_string();
    }
    match parts[0] {
        "crate" => parts[1..].join("::"),
        "self" => {
            let rest = parts[1..].join("::");
            if rest.is_empty() {
                current_mod.to_string()
            } else if current_mod.is_empty() {
                rest
            } else {
                format!("{current_mod}::{rest}")
            }
        }
        "super" => {
            let mut cur: Vec<&str> = if current_mod.is_empty() {
                vec![]
            } else {
                current_mod.split("::").collect()
            };
            let mut idx = 0;
            while idx < parts.len() && parts[idx] == "super" {
                cur.pop();
                idx += 1;
            }
            cur.extend_from_slice(&parts[idx..]);
            cur.join("::")
        }
        _ => {
            if current_mod.is_empty() {
                parts.join("::")
            } else {
                format!("{current_mod}::{}", parts.join("::"))
            }
        }
    }
}

/// Parses cudarc's `Cargo.toml` to collect all `cuda-*`, `nccl-*`, and
/// `cutensor-*` version features in declaration order (oldest first).
fn parse_cudarc_version_features(cargo_toml: &Path) -> Result<Vec<String>> {
    let text = std::fs::read_to_string(cargo_toml)
        .with_context(|| format!("failed to read {}", cargo_toml.display()))?;
    let mut in_features = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_features = t == "[features]";
            continue;
        }
        if !in_features || t.starts_with('#') || t.is_empty() {
            continue;
        }
        if let Some((key, _)) = t.split_once('=') {
            let k = key.trim();
            let is_ver = |prefix: &str| {
                k.strip_prefix(prefix).is_some_and(|rest| {
                    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
                })
            };
            if is_ver("cuda-") || is_ver("nccl-") || is_ver("cutensor-") {
                out.push(k.to_string());
            }
        }
    }
    Ok(out)
}

enum ScanMode {
    Hiprc,
    Cudarc {
        cuda_nodes: Vec<String>,
        nccl_nodes: Vec<String>,
        cutensor_nodes: Vec<String>,
    },
}

struct Scanner {
    mode: ScanMode,
    surface: CrateSurface,
}

impl Scanner {
    fn new_hiprc(_src_dir: &Path) -> Self {
        Self {
            mode: ScanMode::Hiprc,
            surface: CrateSurface::default(),
        }
    }

    fn new_cudarc(_src_dir: &Path, features: Vec<String>) -> Self {
        let cuda_nodes: Vec<String> = features
            .iter()
            .filter(|f| f.starts_with("cuda-"))
            .cloned()
            .collect();
        let nccl_nodes: Vec<String> = features
            .iter()
            .filter(|f| f.starts_with("nccl-"))
            .cloned()
            .collect();
        let cutensor_nodes: Vec<String> = features
            .iter()
            .filter(|f| f.starts_with("cutensor-"))
            .cloned()
            .collect();
        Self {
            mode: ScanMode::Cudarc {
                cuda_nodes,
                nccl_nodes,
                cutensor_nodes,
            },
            surface: CrateSurface::default(),
        }
    }

    fn eval_hiprc_cfg(&self, chain: &[CfgExpr]) -> Option<(NodeMask, ExtraGates)> {
        let base_feats: BTreeSet<String> = [
            "hip",
            "hiprtc",
            "hipblas",
            "hipblas_common",
            "hipblaslt",
            "hipfft",
            "hiprand",
            "hiptensor",
            "hipsolver",
            "hipsparse",
            "rccl",
            "roctx",
            "hipfile",
            "hipsparselt",
            "rocblas",
            "rocsolver",
            "miopen",
            "rocprofiler",
            "dynamic-loading",
            "f16",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        let eval_with =
            |node_feat: &str, family: AbiFamily, drop_feat: Option<&str>, unix: bool| -> bool {
                let mut feats = base_feats.clone();
                feats.insert(node_feat.to_string());
                if let Some(d) = drop_feat {
                    feats.remove(d);
                }
                let env = CfgEnv {
                    features: &feats,
                    hiprc_family: Some(family.label()),
                    unix,
                };
                eval_chain(chain, &env)
            };

        let mut mask = 0u16;
        let mut first_active: Option<(&str, AbiFamily)> = None;
        for (i, node) in ROCM_NODES.iter().enumerate() {
            if eval_with(node.feature, node.family, None, true) {
                mask |= 1 << i;
                first_active.get_or_insert((node.feature, node.family));
            }
        }
        let offset = ROCM_NODES.len();
        for (i, node) in DTK_NODES.iter().enumerate() {
            if eval_with(node.feature, node.family, None, true) {
                mask |= 1 << (offset + i);
                first_active.get_or_insert((node.feature, node.family));
            }
        }
        let (probe_feat, probe_fam) = first_active?;
        let extra = ExtraGates {
            dynamic_loading: !eval_with(probe_feat, probe_fam, Some("dynamic-loading"), true),
            f16: !eval_with(probe_feat, probe_fam, Some("f16"), true),
            hiprtc: !eval_with(probe_feat, probe_fam, Some("hiprtc"), true),
            unix: !eval_with(probe_feat, probe_fam, None, false),
        };
        Some((NodeMask(mask), extra))
    }

    fn eval_cudarc_cfg(
        &self,
        chain: &[CfgExpr],
        modpath: &str,
    ) -> Option<(Vec<String>, ExtraGates)> {
        let ScanMode::Cudarc {
            cuda_nodes,
            nccl_nodes,
            cutensor_nodes,
        } = &self.mode
        else {
            unreachable!()
        };
        let base_feats: BTreeSet<String> = [
            "driver",
            "runtime",
            "cublas",
            "cublaslt",
            "cusolver",
            "cusparse",
            "curand",
            "cufft",
            "cutensor",
            "nvrtc",
            "nccl",
            "dynamic-loading",
            "std",
            "f16",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        // Pick the version axis relevant to the current cudarc module.
        let top = modpath.split("::").next().unwrap_or("");
        let axis: &[String] = if top == "nccl" && !nccl_nodes.is_empty() {
            nccl_nodes
        } else if top == "cutensor" && !cutensor_nodes.is_empty() {
            cutensor_nodes
        } else {
            cuda_nodes
        };

        let mut active_nodes = Vec::new();
        let eval_axis = |drop_feat: Option<&str>| -> Vec<String> {
            let mut hits = Vec::new();
            if axis.is_empty() {
                let mut feats = base_feats.clone();
                if let Some(d) = drop_feat {
                    feats.remove(d);
                }
                let env = CfgEnv {
                    features: &feats,
                    hiprc_family: None,
                    unix: true,
                };
                if eval_chain(chain, &env) {
                    hits.push("all".to_string());
                }
                return hits;
            }
            for node in axis {
                let mut feats = base_feats.clone();
                feats.insert(node.clone());
                if top != "nccl"
                    && let Some(newest) = nccl_nodes.last()
                {
                    feats.insert(newest.clone());
                }
                if top != "cutensor"
                    && let Some(newest) = cutensor_nodes.last()
                {
                    feats.insert(newest.clone());
                }
                if (top == "nccl" || top == "cutensor")
                    && let Some(newest) = cuda_nodes.last()
                {
                    feats.insert(newest.clone());
                }
                if let Some(d) = drop_feat {
                    feats.remove(d);
                }
                let env = CfgEnv {
                    features: &feats,
                    hiprc_family: None,
                    unix: true,
                };
                if eval_chain(chain, &env) {
                    hits.push(node.clone());
                }
            }
            hits
        };

        active_nodes.extend(eval_axis(None));
        if active_nodes.is_empty() {
            return None;
        }
        let extra = ExtraGates {
            dynamic_loading: eval_axis(Some("dynamic-loading")).is_empty(),
            f16: eval_axis(Some("f16")).is_empty(),
            hiprtc: false,
            unix: false,
        };
        Some((active_nodes, extra))
    }

    fn eval_cfg(
        &self,
        chain: &[CfgExpr],
        modpath: &str,
    ) -> Option<(NodeMask, Vec<String>, ExtraGates)> {
        match &self.mode {
            ScanMode::Hiprc => {
                let (mask, extra) = self.eval_hiprc_cfg(chain)?;
                Some((mask, Vec::new(), extra))
            }
            ScanMode::Cudarc { .. } => {
                let (nodes, extra) = self.eval_cudarc_cfg(chain, modpath)?;
                Some((NodeMask::all_hiprc(), nodes, extra))
            }
        }
    }

    fn should_skip_top_module(&self, name: &str) -> bool {
        match &self.mode {
            ScanMode::Hiprc => matches!(
                name,
                "import_as_cuda"
                    | "roctx"
                    | "hipfile"
                    | "hipsparselt"
                    | "rocblas"
                    | "rocsolver"
                    | "miopen"
                    | "rocprofiler"
            ),
            ScanMode::Cudarc { .. } => matches!(
                name,
                "cudnn" | "nvtx" | "cufile" | "cupti" | "cusolvermg" | "tests"
            ),
        }
    }

    fn scan_file(&mut self, file: &Path, modpath: &str, chain: &[CfgExpr]) -> Result<()> {
        let src = std::fs::read_to_string(file)
            .with_context(|| format!("failed to read {}", file.display()))?;
        let ast: File =
            syn::parse_file(&src).with_context(|| format!("failed to parse {}", file.display()))?;
        let is_root = file
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| matches!(n, "mod.rs" | "lib.rs" | "main.rs"));
        let dir = if is_root {
            file.parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf()
        } else {
            file.with_extension("")
        };
        for item in &ast.items {
            self.scan_item(item, &dir, modpath, chain)?;
        }
        Ok(())
    }

    fn scan_item(
        &mut self,
        item: &Item,
        dir: &Path,
        modpath: &str,
        chain: &[CfgExpr],
    ) -> Result<()> {
        let attrs = item_attrs(item);
        let mut cfg = chain.to_vec();
        cfg.extend(parse_cfg_attrs(attrs));

        // Skip `#[cfg(test)]` modules/items early.
        if cfg
            .iter()
            .any(|c| matches!(c, CfgExpr::Flag(f) if f == "test"))
        {
            return Ok(());
        }

        match item {
            Item::Mod(m) => {
                let name = m.ident.to_string();
                if modpath.is_empty() && self.should_skip_top_module(&name) {
                    return Ok(());
                }
                if name == "tests" {
                    return Ok(());
                }
                let full = join_mod(modpath, &name);
                // Only walk modules that are active under our cfg environment.
                if self.eval_cfg(&cfg, &full).is_none() {
                    return Ok(());
                }
                if let Some((_, items)) = &m.content {
                    for it in items {
                        self.scan_item(it, dir, &full, &cfg)?;
                    }
                } else if let Some(path) = resolve_mod_file(dir, m) {
                    self.scan_file(&path, &full, &cfg)?;
                }
            }
            Item::Use(u) => {
                if !matches!(u.vis, syn::Visibility::Public(_)) {
                    return Ok(());
                }
                let Some((nodes, _, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                let mut aliases = Vec::new();
                collect_use_tree(&u.tree, "", &mut aliases);
                for (alias, target) in aliases {
                    let rec = ScannedUse {
                        module: modpath.to_string(),
                        alias: alias.clone(),
                        target,
                        nodes,
                        extra,
                    };
                    if alias == "*" {
                        self.surface
                            .globs
                            .entry(modpath.to_string())
                            .or_default()
                            .push(rec);
                    } else {
                        self.surface
                            .uses
                            .entry((modpath.to_string(), alias))
                            .or_default()
                            .push(rec);
                    }
                }
            }
            Item::Type(t) => {
                if !matches!(t.vis, syn::Visibility::Public(_)) {
                    return Ok(());
                }
                let Some((nodes, cu_nodes, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                let name = t.ident.to_string();
                self.push_item(ScannedItem {
                    module: modpath.to_string(),
                    name,
                    kind: ItemKind::Type,
                    nodes,
                    extra,
                    cudarc_nodes: cu_nodes,
                    repr: None,
                    ty: format_ty(&t.ty),
                    value: String::new(),
                    fields: vec![],
                    is_opaque: false,
                    is_tuple_struct: false,
                    fn_sig: None,
                    trait_methods: vec![],
                    trait_supertraits: String::new(),
                    trait_generics: format_generics(&t.generics),
                });
            }
            Item::Struct(s) => {
                if !matches!(s.vis, syn::Visibility::Public(_)) {
                    return Ok(());
                }
                let Some((nodes, cu_nodes, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                let name = s.ident.to_string();
                let (fields, is_tuple) = match &s.fields {
                    syn::Fields::Named(f) => (self.scan_named_fields(f, &cfg, modpath), false),
                    syn::Fields::Unnamed(f) => (
                        f.unnamed
                            .iter()
                            .map(|x| (String::new(), format_ty(&x.ty), nodes))
                            .collect(),
                        true,
                    ),
                    syn::Fields::Unit => (vec![], false),
                };
                let is_opaque = !fields.is_empty()
                    && !is_tuple
                    && fields.iter().all(|(n, _, _)| n.starts_with('_'));
                self.push_item(ScannedItem {
                    module: modpath.to_string(),
                    name,
                    kind: ItemKind::Struct,
                    nodes,
                    extra,
                    cudarc_nodes: cu_nodes,
                    repr: parse_repr(&s.attrs),
                    ty: String::new(),
                    value: String::new(),
                    fields,
                    is_opaque,
                    is_tuple_struct: is_tuple,
                    fn_sig: None,
                    trait_methods: vec![],
                    trait_supertraits: String::new(),
                    trait_generics: format_generics(&s.generics),
                });
            }
            Item::Union(u) => {
                if !matches!(u.vis, syn::Visibility::Public(_)) {
                    return Ok(());
                }
                let Some((nodes, cu_nodes, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                let name = u.ident.to_string();
                let fields = self.scan_named_fields(&u.fields, &cfg, modpath);
                let is_opaque =
                    !fields.is_empty() && fields.iter().all(|(n, _, _)| n.starts_with('_'));
                self.push_item(ScannedItem {
                    module: modpath.to_string(),
                    name,
                    kind: ItemKind::Union,
                    nodes,
                    extra,
                    cudarc_nodes: cu_nodes,
                    repr: parse_repr(&u.attrs),
                    ty: String::new(),
                    value: String::new(),
                    fields,
                    is_opaque,
                    is_tuple_struct: false,
                    fn_sig: None,
                    trait_methods: vec![],
                    trait_supertraits: String::new(),
                    trait_generics: format_generics(&u.generics),
                });
            }
            Item::Enum(e) => {
                if !matches!(e.vis, syn::Visibility::Public(_)) {
                    return Ok(());
                }
                let Some((nodes, cu_nodes, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                let name = e.ident.to_string();
                let fields = e
                    .variants
                    .iter()
                    .filter_map(|v| {
                        let mut vcfg = cfg.clone();
                        vcfg.extend(parse_cfg_attrs(&v.attrs));
                        let (vnodes, _, _) = self.eval_cfg(&vcfg, modpath)?;
                        let disc = v
                            .discriminant
                            .as_ref()
                            .map(|(_, ex)| format_expr(ex))
                            .unwrap_or_default();
                        Some((v.ident.to_string(), disc, vnodes))
                    })
                    .collect();
                self.push_item(ScannedItem {
                    module: modpath.to_string(),
                    name,
                    kind: ItemKind::Enum,
                    nodes,
                    extra,
                    cudarc_nodes: cu_nodes,
                    repr: parse_repr(&e.attrs),
                    ty: String::new(),
                    value: String::new(),
                    fields,
                    is_opaque: false,
                    is_tuple_struct: false,
                    fn_sig: None,
                    trait_methods: vec![],
                    trait_supertraits: String::new(),
                    trait_generics: format_generics(&e.generics),
                });
            }
            Item::Const(c) => {
                if !matches!(c.vis, syn::Visibility::Public(_)) {
                    return Ok(());
                }
                let Some((nodes, cu_nodes, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                self.push_item(ScannedItem {
                    module: modpath.to_string(),
                    name: c.ident.to_string(),
                    kind: ItemKind::Const,
                    nodes,
                    extra,
                    cudarc_nodes: cu_nodes,
                    repr: None,
                    ty: format_ty(&c.ty),
                    value: format_expr(&c.expr),
                    fields: vec![],
                    is_opaque: false,
                    is_tuple_struct: false,
                    fn_sig: None,
                    trait_methods: vec![],
                    trait_supertraits: String::new(),
                    trait_generics: String::new(),
                });
            }
            Item::Static(s) => {
                if !matches!(s.vis, syn::Visibility::Public(_)) {
                    return Ok(());
                }
                let Some((nodes, cu_nodes, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                self.push_item(ScannedItem {
                    module: modpath.to_string(),
                    name: s.ident.to_string(),
                    kind: ItemKind::Static,
                    nodes,
                    extra,
                    cudarc_nodes: cu_nodes,
                    repr: None,
                    ty: format_ty(&s.ty),
                    value: String::new(),
                    fields: vec![],
                    is_opaque: false,
                    is_tuple_struct: false,
                    fn_sig: None,
                    trait_methods: vec![],
                    trait_supertraits: String::new(),
                    trait_generics: String::new(),
                });
            }
            Item::Fn(f) => {
                if !matches!(f.vis, syn::Visibility::Public(_)) {
                    return Ok(());
                }
                let Some((nodes, cu_nodes, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                self.push_item(ScannedItem {
                    module: modpath.to_string(),
                    name: f.sig.ident.to_string(),
                    kind: ItemKind::Fn,
                    nodes,
                    extra,
                    cudarc_nodes: cu_nodes,
                    repr: None,
                    ty: String::new(),
                    value: String::new(),
                    fields: vec![],
                    is_opaque: false,
                    is_tuple_struct: false,
                    fn_sig: Some(extract_fn_sig(&f.sig)),
                    trait_methods: vec![],
                    trait_supertraits: String::new(),
                    trait_generics: String::new(),
                });
            }
            Item::ForeignMod(fm) => {
                for fi in &fm.items {
                    if let syn::ForeignItem::Fn(f) = fi {
                        if !matches!(f.vis, syn::Visibility::Public(_)) {
                            continue;
                        }
                        let mut fcfg = cfg.clone();
                        fcfg.extend(parse_cfg_attrs(&f.attrs));
                        let Some((nodes, cu_nodes, extra)) = self.eval_cfg(&fcfg, modpath) else {
                            continue;
                        };
                        let mut sig = extract_fn_sig(&f.sig);
                        sig.is_unsafe = true;
                        sig.is_extern = true;
                        self.push_item(ScannedItem {
                            module: modpath.to_string(),
                            name: f.sig.ident.to_string(),
                            kind: ItemKind::Fn,
                            nodes,
                            extra,
                            cudarc_nodes: cu_nodes,
                            repr: None,
                            ty: String::new(),
                            value: String::new(),
                            fields: vec![],
                            is_opaque: false,
                            is_tuple_struct: false,
                            fn_sig: Some(sig),
                            trait_methods: vec![],
                            trait_supertraits: String::new(),
                            trait_generics: String::new(),
                        });
                    }
                }
            }
            Item::Trait(t) => {
                if !matches!(t.vis, syn::Visibility::Public(_)) {
                    return Ok(());
                }
                let Some((nodes, cu_nodes, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                let mut methods = Vec::new();
                for it in &t.items {
                    if let syn::TraitItem::Fn(f) = it {
                        let mut mcfg = cfg.clone();
                        mcfg.extend(parse_cfg_attrs(&f.attrs));
                        if self.eval_cfg(&mcfg, modpath).is_some() {
                            methods.push((f.sig.ident.to_string(), extract_fn_sig(&f.sig)));
                        }
                    }
                }
                let sup = t
                    .supertraits
                    .iter()
                    .map(|b| path_str(b.to_token_stream()))
                    .collect::<Vec<_>>()
                    .join(" + ");
                self.push_item(ScannedItem {
                    module: modpath.to_string(),
                    name: t.ident.to_string(),
                    kind: ItemKind::Trait,
                    nodes,
                    extra,
                    cudarc_nodes: cu_nodes,
                    repr: None,
                    ty: String::new(),
                    value: String::new(),
                    fields: vec![],
                    is_opaque: false,
                    is_tuple_struct: false,
                    fn_sig: None,
                    trait_methods: methods,
                    trait_supertraits: sup,
                    trait_generics: format_generics(&t.generics),
                });
            }
            Item::Impl(im) => {
                let Some((nodes, _, extra)) = self.eval_cfg(&cfg, modpath) else {
                    return Ok(());
                };
                let self_ty = format_ty(&im.self_ty);
                let trait_ty = im
                    .trait_
                    .as_ref()
                    .map(|(_, p, _)| path_str(p.to_token_stream()));
                let mut methods = Vec::new();
                let mut assoc_consts = Vec::new();
                for it in &im.items {
                    match it {
                        syn::ImplItem::Fn(f) => {
                            if trait_ty.is_none() && !matches!(f.vis, syn::Visibility::Public(_)) {
                                continue;
                            }
                            let mut mcfg = cfg.clone();
                            mcfg.extend(parse_cfg_attrs(&f.attrs));
                            if let Some((mnodes, _, mextra)) = self.eval_cfg(&mcfg, modpath) {
                                methods.push((
                                    f.sig.ident.to_string(),
                                    extract_fn_sig(&f.sig),
                                    mnodes,
                                    mextra,
                                ));
                            }
                        }
                        syn::ImplItem::Const(c) => {
                            if trait_ty.is_none() && !matches!(c.vis, syn::Visibility::Public(_)) {
                                continue;
                            }
                            let mut ccfg = cfg.clone();
                            ccfg.extend(parse_cfg_attrs(&c.attrs));
                            if let Some((cnodes, _, cextra)) = self.eval_cfg(&ccfg, modpath) {
                                assoc_consts.push(AssocConst {
                                    name: c.ident.to_string(),
                                    ty: format_ty(&c.ty),
                                    value: format_expr(&c.expr),
                                    nodes: cnodes,
                                    extra: cextra,
                                });
                            }
                        }
                        _ => {}
                    }
                }
                self.surface
                    .impls
                    .entry(modpath.to_string())
                    .or_default()
                    .push(ScannedImpl {
                        module: modpath.to_string(),
                        self_ty,
                        trait_ty,
                        generics: format_generics(&im.generics),
                        nodes,
                        extra,
                        methods,
                        assoc_consts,
                    });
            }
            _ => {}
        }
        Ok(())
    }

    fn scan_named_fields(
        &self,
        fs: &syn::FieldsNamed,
        parent_cfg: &[CfgExpr],
        modpath: &str,
    ) -> Vec<(String, String, NodeMask)> {
        fs.named
            .iter()
            .filter_map(|f| {
                let mut fcfg = parent_cfg.to_vec();
                fcfg.extend(parse_cfg_attrs(&f.attrs));
                let (fnodes, _, _) = self.eval_cfg(&fcfg, modpath)?;
                let name = f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default();
                Some((name, format_ty(&f.ty), fnodes))
            })
            .collect()
    }

    fn push_item(&mut self, item: ScannedItem) {
        self.surface
            .items
            .entry((item.module.clone(), item.name.clone()))
            .or_default()
            .push(item);
    }
}

fn item_attrs(item: &Item) -> &[Attribute] {
    match item {
        Item::Mod(i) => &i.attrs,
        Item::Use(i) => &i.attrs,
        Item::Type(i) => &i.attrs,
        Item::Struct(i) => &i.attrs,
        Item::Enum(i) => &i.attrs,
        Item::Union(i) => &i.attrs,
        Item::Const(i) => &i.attrs,
        Item::Static(i) => &i.attrs,
        Item::Fn(i) => &i.attrs,
        Item::Trait(i) => &i.attrs,
        Item::Impl(i) => &i.attrs,
        Item::ForeignMod(i) => &i.attrs,
        _ => &[],
    }
}

fn resolve_mod_file(dir: &Path, m: &syn::ItemMod) -> Option<PathBuf> {
    for attr in &m.attrs {
        if attr.path().is_ident("path")
            && let Meta::NameValue(nv) = &attr.meta
            && let Expr::Lit(lit) = &nv.value
            && let syn::Lit::Str(s) = &lit.lit
        {
            return Some(dir.join(s.value()));
        }
    }
    let name = m.ident.to_string();
    let direct = dir.join(format!("{name}.rs"));
    if direct.is_file() {
        return Some(direct);
    }
    let nested = dir.join(&name).join("mod.rs");
    if nested.is_file() {
        return Some(nested);
    }
    None
}

fn join_mod(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        format!("{prefix}::{name}")
    }
}

fn collect_use_tree(tree: &syn::UseTree, prefix: &str, out: &mut Vec<(String, String)>) {
    match tree {
        syn::UseTree::Path(p) => {
            collect_use_tree(&p.tree, &format!("{prefix}{}::", p.ident), out);
        }
        syn::UseTree::Name(n) => {
            let ident = n.ident.to_string();
            out.push((ident.clone(), format!("{prefix}{ident}")));
        }
        syn::UseTree::Rename(r) => {
            out.push((r.rename.to_string(), format!("{prefix}{}", r.ident)));
        }
        syn::UseTree::Glob(_) => {
            out.push(("*".to_string(), format!("{prefix}*")));
        }
        syn::UseTree::Group(g) => {
            for t in &g.items {
                collect_use_tree(t, prefix, out);
            }
        }
    }
}

fn parse_repr(attrs: &[Attribute]) -> Option<String> {
    attrs
        .iter()
        .find(|a| a.path().is_ident("repr"))
        .and_then(|a| a.parse_args::<TokenStream>().ok())
        .map(|ts| ts.to_string().replace(' ', ""))
}

fn oneline(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn unparse_items(items: Vec<Item>) -> String {
    prettyplease::unparse(&File {
        shebang: None,
        attrs: vec![],
        items,
    })
}

pub fn format_ty(t: &Type) -> String {
    let src = unparse_items(vec![Item::Type(syn::ItemType {
        attrs: vec![],
        vis: syn::Visibility::Inherited,
        type_token: Default::default(),
        ident: syn::Ident::new("_T", t.span()),
        generics: Default::default(),
        eq_token: Default::default(),
        ty: Box::new(t.clone()),
        semi_token: Default::default(),
    })]);
    let s = oneline(&src);
    s.strip_prefix("type _T = ")
        .and_then(|s| s.strip_suffix(';'))
        .unwrap_or(&s)
        .trim()
        .to_string()
}

pub fn format_expr(e: &Expr) -> String {
    let src = unparse_items(vec![Item::Const(syn::ItemConst {
        attrs: vec![],
        vis: syn::Visibility::Inherited,
        const_token: Default::default(),
        ident: syn::Ident::new("_E", e.span()),
        generics: Default::default(),
        colon_token: Default::default(),
        ty: Box::new(syn::parse_quote!(())),
        eq_token: Default::default(),
        expr: Box::new(e.clone()),
        semi_token: Default::default(),
    })]);
    let s = oneline(&src);
    s.strip_prefix("const _E: () = ")
        .and_then(|s| s.strip_suffix(';'))
        .unwrap_or(&s)
        .trim()
        .to_string()
}

pub fn format_generics(g: &syn::Generics) -> String {
    if g.params.is_empty() && g.where_clause.is_none() {
        return String::new();
    }
    let src = unparse_items(vec![Item::Struct(syn::ItemStruct {
        attrs: vec![],
        vis: syn::Visibility::Inherited,
        struct_token: Default::default(),
        ident: syn::Ident::new("_S", g.span()),
        generics: g.clone(),
        fields: syn::Fields::Unit,
        semi_token: Some(Default::default()),
    })]);
    let s = oneline(&src);
    s.strip_prefix("struct _S")
        .and_then(|s| s.strip_suffix(';'))
        .unwrap_or(&s)
        .trim()
        .trim_end_matches(',')
        .to_string()
}

pub fn extract_fn_sig(sig: &syn::Signature) -> FnSig {
    let mut params = Vec::new();
    for arg in &sig.inputs {
        match arg {
            syn::FnArg::Receiver(r) => {
                let mut rs = String::new();
                if let Some((_, lt)) = &r.reference {
                    rs.push('&');
                    if let Some(l) = lt {
                        rs.push_str(&l.to_string());
                        rs.push(' ');
                    }
                }
                if r.mutability.is_some() {
                    rs.push_str("mut ");
                }
                rs.push_str("self");
                if r.colon_token.is_some() {
                    rs.push_str(": ");
                    rs.push_str(&format_ty(&r.ty));
                }
                params.push(("self".to_string(), rs));
            }
            syn::FnArg::Typed(p) => {
                let pname = if matches!(&*p.pat, syn::Pat::Rest(_)) {
                    "...".to_string()
                } else {
                    path_str(p.pat.to_token_stream())
                };
                let pty = if matches!(&*p.pat, syn::Pat::Rest(_)) {
                    "...".to_string()
                } else {
                    format_ty(&p.ty)
                };
                params.push((pname, pty));
            }
        }
    }
    let ret = match &sig.output {
        syn::ReturnType::Default => None,
        syn::ReturnType::Type(_, t) => Some(format_ty(t)),
    };
    let where_clause = sig
        .generics
        .where_clause
        .as_ref()
        .map(|w| oneline(&path_str(w.to_token_stream())))
        .unwrap_or_default();
    let generics = {
        let mut g = sig.generics.clone();
        g.where_clause = None;
        format_generics(&g)
    };
    let raw = format!(
        "{}fn {}{}({}){}",
        if sig.unsafety.is_some() {
            "unsafe "
        } else {
            ""
        },
        sig.ident,
        generics,
        params
            .iter()
            .map(|(n, t)| if n == "self" {
                t.clone()
            } else {
                format!("{n}: {t}")
            })
            .collect::<Vec<_>>()
            .join(", "),
        ret.as_ref().map(|r| format!(" -> {r}")).unwrap_or_default()
    );
    FnSig {
        is_unsafe: sig.unsafety.is_some(),
        is_const: sig.constness.is_some(),
        is_async: sig.asyncness.is_some(),
        is_extern: sig.abi.is_some(),
        generics,
        where_clause,
        params,
        ret,
        raw,
    }
}

pub fn path_str(ts: TokenStream) -> String {
    let mut out = String::new();
    let toks: Vec<TokenTree> = ts.into_iter().collect();
    for (i, t) in toks.iter().enumerate() {
        let s = match t {
            TokenTree::Ident(id) => id.to_string(),
            TokenTree::Literal(l) => l.to_string(),
            TokenTree::Punct(p) => p.as_char().to_string(),
            TokenTree::Group(g) => {
                let (o, c) = match g.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Brace => ("{ ", " }"),
                    Delimiter::None => ("", ""),
                };
                format!("{o}{}{c}", path_str(g.stream()))
            }
        };
        if i > 0 {
            let prev = &toks[i - 1];
            let glue = match prev {
                TokenTree::Punct(p) => {
                    p.spacing() == Spacing::Joint
                        || matches!(p.as_char(), ':' | '<' | '&' | '*' | '(')
                }
                _ => false,
            };
            let starts_punct = s.starts_with([',', '>', ';', ':', ')', ']']);
            if !glue && !starts_punct {
                out.push(' ');
            }
        }
        out.push_str(&s);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan_hiprc(tag: &str, src: &str) -> (std::path::PathBuf, CrateSurface) {
        let dir = std::env::temp_dir().join(format!("hiprc-surface-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/lib.rs"), src).unwrap();
        let surface = CrateSurface::scan_hiprc(&dir.join("src")).unwrap();
        (dir, surface)
    }

    fn nodes_of(defs: &[ScannedItem]) -> NodeMask {
        defs.iter()
            .fold(NodeMask::EMPTY, |acc, d| acc.union(d.nodes))
    }

    #[test]
    fn empty_node_sets_get_an_explicit_never_cfg() {
        assert_eq!(
            format_cfg_attrs(
                NodeMask::EMPTY,
                NodeMask::all_hiprc(),
                ExtraGates::default()
            ),
            vec!["#[cfg(any())]".to_string()]
        );
        assert!(
            format_cfg_attrs(
                NodeMask::all_hiprc(),
                NodeMask::all_hiprc(),
                ExtraGates::default()
            )
            .is_empty()
        );
    }

    #[test]
    fn split_enum_and_reexport_definitions_are_unioned() {
        let (dir, s) = scan_hiprc(
            "split",
            "pub mod hip {\n\
             \x20   pub mod sys {\n\
             \x20       #[cfg(feature = \"rocm-10020\")]\n\
             \x20       pub enum hipFoo { hipFooA = 0 }\n\
             \x20       #[cfg(feature = \"dtk-26100\")]\n\
             \x20       pub mod foo_enum { pub enum hipFooEnum { HIP_FOO_A = 0 } }\n\
             \x20       #[cfg(feature = \"dtk-26100\")]\n\
             \x20       pub use self::foo_enum::hipFooEnum as hipFoo;\n\
             \x20   }\n\
             }\n",
        );
        let (found, defs) = s.lookup("hipFoo", &["hip::sys"]).expect("resolved");
        assert_eq!(found, "hip::sys");
        let feats = nodes_of(&defs).feature_names();
        assert!(
            feats.contains(&"rocm-10020") && feats.contains(&"dtk-26100"),
            "{feats:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lookup_prefers_the_defining_module_over_narrowed_reexports() {
        let (dir, s) = scan_hiprc(
            "narrow",
            "pub mod hipblas {\n\
             \x20   pub mod sys { pub enum libraryPropertyType_t { major = 0 } }\n\
             }\n\
             pub mod cusparse {\n\
             \x20   pub mod sys {\n\
             \x20       #[cfg(feature = \"dtk-26100\")]\n\
             \x20       pub use crate::hipblas::sys::libraryPropertyType_t;\n\
             \x20   }\n\
             }\n",
        );
        let (found, defs) = s
            .lookup("libraryPropertyType_t", &["cusparse::sys", "hipblas::sys"])
            .expect("resolved");
        assert_eq!(found, "hipblas::sys");
        assert_eq!(nodes_of(&defs), NodeMask::all_hiprc());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
