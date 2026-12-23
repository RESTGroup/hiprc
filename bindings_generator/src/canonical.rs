//! Canonicalizes ABI-equivalent type spellings before the merge pass.

use anyhow::{Context, Result, bail};
use quote::quote;
use std::collections::HashSet;
use std::path::Path;
use syn::Type;

use crate::modules::ModuleConfig;
use crate::releases::AbiFamily;
use crate::snapshots::Snapshot;
use crate::write_atomic;

#[derive(Clone, Copy)]
struct AliasRule {
    module: &'static str,
    source: &'static str,
    canonical: &'static str,
}

#[derive(Clone, Copy)]
struct ScopedAliasRule {
    module: &'static str,
    function_prefix: &'static str,
    source: &'static str,
    canonical: &'static str,
}

#[derive(Clone, Copy)]
struct AddedAlias {
    module: &'static str,
    alias: &'static str,
    target: &'static str,
    family: Option<AbiFamily>,
    declaration: &'static str,
}

#[derive(Clone, Copy)]
struct ParamRule {
    module: &'static str,
    function: &'static str,
    param_index: usize,
    params: usize,
    old: &'static str,
    new: &'static str,
    /// Type that must exist in the raw file before this rewrite is applied.
    requires_type: Option<&'static str>,
}

const ALIAS_RULES: &[AliasRule] = &[
    AliasRule {
        module: "hipsolver",
        source: "hipblasFillMode_t",
        canonical: "hipsolverFillMode_t",
    },
    AliasRule {
        module: "hipsolver",
        source: "hipblasOperation_t",
        canonical: "hipsolverOperation_t",
    },
    AliasRule {
        module: "hipsolver",
        source: "hipblasSideMode_t",
        canonical: "hipsolverSideMode_t",
    },
    AliasRule {
        module: "hipsolver",
        source: "hipblasDiagType_t",
        canonical: "hipsolverDiagType_t",
    },
    AliasRule {
        module: "hipsolver",
        source: "hipblasDirectMode_t",
        canonical: "hipsolverDirectMode_t",
    },
    AliasRule {
        module: "hipsolver",
        source: "hipblasStorevMode_t",
        canonical: "hipsolverStorevMode_t",
    },
    AliasRule {
        module: "hip",
        source: "hipDevResourceDesc",
        canonical: "hipDevResourceDesc_t",
    },
    AliasRule {
        module: "hip",
        source: "hipGreenCtx",
        canonical: "hipExecutionCtx_t",
    },
];

const SCOPED_ALIAS_RULES: &[ScopedAliasRule] = &[ScopedAliasRule {
    module: "hipsolver",
    function_prefix: "hipsolverDn",
    source: "hipsolverHandle_t",
    canonical: "hipsolverDnHandle_t",
}];

const ADDED_ALIASES: &[AddedAlias] = &[
    AddedAlias {
        module: "hipsolver",
        alias: "hipsolverDiagType_t",
        target: "hipblasDiagType_t",
        family: Some(AbiFamily::Dtk),
        declaration: "pub use self::hipblasDiagType_t as hipsolverDiagType_t;",
    },
    AddedAlias {
        module: "hip",
        alias: "hipDevResourceDesc_t",
        target: "hipDevResourceDesc",
        family: Some(AbiFamily::Dtk),
        declaration: "pub type hipDevResourceDesc_t = hipDevResourceDesc;",
    },
    AddedAlias {
        module: "hip",
        alias: "hipExecutionCtx_t",
        target: "hipGreenCtx",
        family: Some(AbiFamily::Dtk),
        declaration: "pub type hipExecutionCtx_t = hipGreenCtx;",
    },
];

const PARAM_RULES: &[ParamRule] = &[
    // hipSOLVER: ROCm's newest headers are the canonical spelling.
    ParamRule {
        module: "hipsolver",
        function: "hipsolverDnXgetrs",
        param_index: 6,
        params: 13,
        old: "*mut ::std::os::raw::c_void",
        new: "*const ::std::os::raw::c_void",
        requires_type: None,
    },
    ParamRule {
        module: "hipsolver",
        function: "hipsolverDnXgetrs",
        param_index: 8,
        params: 13,
        old: "*mut i64",
        new: "*const i64",
        requires_type: None,
    },
    ParamRule {
        module: "hipsolver",
        function: "hipsolverDnXlarft",
        param_index: 7,
        params: 19,
        old: "*const ::std::os::raw::c_void",
        new: "*mut ::std::os::raw::c_void",
        requires_type: None,
    },
    ParamRule {
        module: "hipsolver",
        function: "hipsolverDnXlarft",
        param_index: 10,
        params: 19,
        old: "*const ::std::os::raw::c_void",
        new: "*mut ::std::os::raw::c_void",
        requires_type: None,
    },
    ParamRule {
        module: "hipsolver",
        function: "hipsolverDnXsyevd_bufferSize",
        param_index: 6,
        params: 13,
        old: "*mut ::std::os::raw::c_void",
        new: "*const ::std::os::raw::c_void",
        requires_type: None,
    },
    ParamRule {
        module: "hipsolver",
        function: "hipsolverDnXsyevd_bufferSize",
        param_index: 9,
        params: 13,
        old: "*mut ::std::os::raw::c_void",
        new: "*const ::std::os::raw::c_void",
        requires_type: None,
    },
    ParamRule {
        module: "hipsolver",
        function: "hipsolverDnXsytrs",
        param_index: 5,
        params: 16,
        old: "*mut ::std::os::raw::c_void",
        new: "*const ::std::os::raw::c_void",
        requires_type: None,
    },
    ParamRule {
        module: "hipsolver",
        function: "hipsolverDnXsytrs_bufferSize",
        param_index: 5,
        params: 13,
        old: "*mut ::std::os::raw::c_void",
        new: "*const ::std::os::raw::c_void",
        requires_type: None,
    },
    // rocSOLVER follows the newer ROCm spelling for `ipiv`.
    ParamRule {
        module: "rocsolver",
        function: "rocsolver_ssytrs",
        param_index: 6,
        params: 9,
        old: "*const rocblas_int",
        new: "*mut rocblas_int",
        requires_type: Some("rocblas_int"),
    },
    ParamRule {
        module: "rocsolver",
        function: "rocsolver_dsytrs",
        param_index: 6,
        params: 9,
        old: "*const rocblas_int",
        new: "*mut rocblas_int",
        requires_type: Some("rocblas_int"),
    },
    ParamRule {
        module: "rocsolver",
        function: "rocsolver_csytrs",
        param_index: 6,
        params: 9,
        old: "*const rocblas_int",
        new: "*mut rocblas_int",
        requires_type: Some("rocblas_int"),
    },
    ParamRule {
        module: "rocsolver",
        function: "rocsolver_zsytrs",
        param_index: 6,
        params: 9,
        old: "*const rocblas_int",
        new: "*mut rocblas_int",
        requires_type: Some("rocblas_int"),
    },
    // hipSPARSE const-correctness changes use the existing `Const*Descr_t` aliases.
    ParamRule {
        module: "hipsparse",
        function: "hipsparseConstrainedGeMM",
        param_index: 4,
        params: 10,
        old: "hipsparseDnMatDescr_t",
        new: "hipsparseConstDnMatDescr_t",
        requires_type: Some("hipsparseConstDnMatDescr_t"),
    },
    ParamRule {
        module: "hipsparse",
        function: "hipsparseConstrainedGeMM",
        param_index: 5,
        params: 10,
        old: "hipsparseDnMatDescr_t",
        new: "hipsparseConstDnMatDescr_t",
        requires_type: Some("hipsparseConstDnMatDescr_t"),
    },
    ParamRule {
        module: "hipsparse",
        function: "hipsparseConstrainedGeMM_bufferSize",
        param_index: 4,
        params: 10,
        old: "hipsparseDnMatDescr_t",
        new: "hipsparseConstDnMatDescr_t",
        requires_type: Some("hipsparseConstDnMatDescr_t"),
    },
    ParamRule {
        module: "hipsparse",
        function: "hipsparseConstrainedGeMM_bufferSize",
        param_index: 5,
        params: 10,
        old: "hipsparseDnMatDescr_t",
        new: "hipsparseConstDnMatDescr_t",
        requires_type: Some("hipsparseConstDnMatDescr_t"),
    },
    ParamRule {
        module: "hipsparse",
        function: "hipsparseCreateConstSlicedEll",
        param_index: 0,
        params: 13,
        old: "*mut hipsparseSpMatDescr_t",
        new: "*mut hipsparseConstSpMatDescr_t",
        requires_type: Some("hipsparseConstSpMatDescr_t"),
    },
    // ROCm spells the device id as `int`; DTK spells it as `hipDevice_t`.
    ParamRule {
        module: "hip",
        function: "hipGreenCtxCreate",
        param_index: 2,
        params: 4,
        old: "hipDevice_t",
        new: "::std::os::raw::c_int",
        requires_type: None,
    },
];

/// Applies the canonicalization rules to one raw bindings file.
pub(crate) fn normalize(module: &ModuleConfig, snapshot: &Snapshot, output: &Path) -> Result<()> {
    if !has_rules(module.name) {
        return Ok(());
    }
    let text = std::fs::read_to_string(output)
        .with_context(|| format!("failed to read {}", output.display()))?;
    let mut file =
        syn::parse_file(&text).with_context(|| format!("failed to parse {}", output.display()))?;
    if normalize_file(module.name, snapshot.family, &mut file)? {
        write_atomic(output, prettyplease::unparse(&file))?;
    }
    Ok(())
}

fn has_rules(module: &str) -> bool {
    ALIAS_RULES.iter().any(|rule| rule.module == module)
        || SCOPED_ALIAS_RULES.iter().any(|rule| rule.module == module)
        || ADDED_ALIASES.iter().any(|rule| rule.module == module)
        || PARAM_RULES.iter().any(|rule| rule.module == module)
}

fn normalize_file(module: &str, family: AbiFamily, file: &mut syn::File) -> Result<bool> {
    let mut available = collect_type_names(file);
    let mut changed = false;

    for rule in ADDED_ALIASES.iter().filter(|rule| rule.module == module) {
        if rule.family.is_some_and(|expected| expected != family) {
            continue;
        }
        if !available.contains(rule.target) || available.contains(rule.alias) {
            continue;
        }
        let item: syn::Item = syn::parse_str(rule.declaration)
            .with_context(|| format!("invalid alias declaration `{}`", rule.declaration))?;
        file.items.push(item);
        available.insert(rule.alias.to_string());
        changed = true;
    }

    let global_aliases: Vec<(&str, &str)> = ALIAS_RULES
        .iter()
        .filter(|rule| rule.module == module && available.contains(rule.canonical))
        .map(|rule| (rule.source, rule.canonical))
        .collect();

    for item in &mut file.items {
        let syn::Item::ForeignMod(foreign_mod) = item else {
            continue;
        };
        for foreign_item in &mut foreign_mod.items {
            let syn::ForeignItem::Fn(func) = foreign_item else {
                continue;
            };
            let name = func.sig.ident.to_string();
            let mut aliases = global_aliases.clone();
            for rule in SCOPED_ALIAS_RULES.iter().filter(|rule| {
                rule.module == module
                    && name.starts_with(rule.function_prefix)
                    && available.contains(rule.canonical)
            }) {
                aliases.push((rule.source, rule.canonical));
            }
            changed |= rewrite_signature_aliases(&mut func.sig, &aliases);

            for rule in PARAM_RULES
                .iter()
                .filter(|rule| rule.module == module && rule.function == name)
            {
                ensure_param_count(&func.sig, rule)?;
                if let Some(required) = rule.requires_type {
                    ensure_type_available(&available, required, rule)?;
                }
                apply_param_rule(&mut func.sig, rule, &mut changed)?;
            }
        }
    }

    Ok(changed)
}

fn ensure_param_count(sig: &syn::Signature, rule: &ParamRule) -> Result<()> {
    if sig.inputs.len() != rule.params {
        bail!(
            "{}: expected {} parameters, found {}",
            rule.function,
            rule.params,
            sig.inputs.len()
        );
    }
    Ok(())
}

fn ensure_type_available(
    available: &HashSet<String>,
    required: &str,
    rule: &ParamRule,
) -> Result<()> {
    if !available.contains(required) {
        bail!(
            "{}: required canonical type `{required}` is not defined",
            rule.function
        );
    }
    Ok(())
}

fn apply_param_rule(sig: &mut syn::Signature, rule: &ParamRule, changed: &mut bool) -> Result<()> {
    let arg = sig
        .inputs
        .iter_mut()
        .nth(rule.param_index)
        .with_context(|| format!("{}: missing parameter {}", rule.function, rule.param_index))?;
    let syn::FnArg::Typed(pat_type) = arg else {
        bail!(
            "{}: parameter {} is not typed",
            rule.function,
            rule.param_index
        );
    };
    let current = type_tokens(&pat_type.ty);
    let canonical = type_tokens_from_str(rule.new)?;
    if current == canonical {
        return Ok(());
    }
    let old = type_tokens_from_str(rule.old)?;
    if current != old {
        bail!(
            "{}: parameter {} has unexpected type `{}` (expected `{}` or `{}`)",
            rule.function,
            rule.param_index,
            current,
            rule.old,
            rule.new
        );
    }
    *pat_type.ty = syn::parse_str(rule.new)
        .with_context(|| format!("invalid canonical type `{}`", rule.new))?;
    *changed = true;
    Ok(())
}

fn rewrite_signature_aliases(sig: &mut syn::Signature, aliases: &[(&str, &str)]) -> bool {
    let mut changed = false;
    for input in &mut sig.inputs {
        if let syn::FnArg::Typed(pat_type) = input {
            changed |= rewrite_type_aliases(pat_type.ty.as_mut(), aliases);
        }
    }
    if let syn::ReturnType::Type(_, ty) = &mut sig.output {
        changed |= rewrite_type_aliases(ty.as_mut(), aliases);
    }
    changed
}

fn rewrite_type_aliases(ty: &mut Type, aliases: &[(&str, &str)]) -> bool {
    match ty {
        Type::Path(type_path) if type_path.qself.is_none() => {
            if let Some(ident) = type_path.path.get_ident() {
                let ident_name = ident.to_string();
                for (alias, canonical) in aliases {
                    if *alias == ident_name.as_str() {
                        *ty = syn::parse_str(canonical).expect("static canonical type");
                        return true;
                    }
                }
            }
            let mut changed = false;
            for segment in &mut type_path.path.segments {
                if let syn::PathArguments::AngleBracketed(args) = &mut segment.arguments {
                    for arg in &mut args.args {
                        if let syn::GenericArgument::Type(inner) = arg {
                            changed |= rewrite_type_aliases(inner, aliases);
                        }
                    }
                }
            }
            changed
        }
        Type::Ptr(ptr) => rewrite_type_aliases(&mut ptr.elem, aliases),
        Type::Reference(reference) => rewrite_type_aliases(&mut reference.elem, aliases),
        Type::Array(array) => rewrite_type_aliases(&mut array.elem, aliases),
        Type::Slice(slice) => rewrite_type_aliases(&mut slice.elem, aliases),
        Type::Tuple(tuple) => {
            let mut changed = false;
            for elem in &mut tuple.elems {
                changed |= rewrite_type_aliases(elem, aliases);
            }
            changed
        }
        Type::Paren(paren) => rewrite_type_aliases(&mut paren.elem, aliases),
        Type::Group(group) => rewrite_type_aliases(&mut group.elem, aliases),
        Type::BareFn(bare_fn) => {
            let mut changed = false;
            for input in &mut bare_fn.inputs {
                changed |= rewrite_type_aliases(&mut input.ty, aliases);
            }
            if let syn::ReturnType::Type(_, output) = &mut bare_fn.output {
                changed |= rewrite_type_aliases(output, aliases);
            }
            changed
        }
        _ => false,
    }
}

fn type_tokens(ty: &Type) -> String {
    quote!(#ty).to_string().split_whitespace().collect()
}

fn type_tokens_from_str(text: &str) -> Result<String> {
    let ty: Type = syn::parse_str(text).with_context(|| format!("invalid type `{text}`"))?;
    Ok(type_tokens(&ty))
}

fn collect_type_names(file: &syn::File) -> HashSet<String> {
    let mut names = HashSet::new();
    for item in &file.items {
        match item {
            syn::Item::Type(item) => {
                names.insert(item.ident.to_string());
            }
            syn::Item::Enum(item) => {
                names.insert(item.ident.to_string());
            }
            syn::Item::Struct(item) => {
                names.insert(item.ident.to_string());
            }
            syn::Item::Union(item) => {
                names.insert(item.ident.to_string());
            }
            syn::Item::Use(item_use) => collect_use_names(&item_use.tree, &mut names),
            _ => {}
        }
    }
    names
}

fn collect_use_names(tree: &syn::UseTree, names: &mut HashSet<String>) {
    match tree {
        syn::UseTree::Path(path) => collect_use_names(&path.tree, names),
        syn::UseTree::Name(name) => {
            names.insert(name.ident.to_string());
        }
        syn::UseTree::Rename(rename) => {
            names.insert(rename.rename.to_string());
        }
        syn::UseTree::Group(group) => {
            for item in &group.items {
                collect_use_names(item, names);
            }
        }
        syn::UseTree::Glob(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(source: &str) -> syn::File {
        syn::parse_file(source).expect("test source parses")
    }

    fn signature<'a>(file: &'a syn::File, name: &str) -> &'a syn::Signature {
        for item in &file.items {
            if let syn::Item::ForeignMod(foreign_mod) = item {
                for foreign_item in &foreign_mod.items {
                    if let syn::ForeignItem::Fn(func) = foreign_item
                        && func.sig.ident == name
                    {
                        return &func.sig;
                    }
                }
            }
        }
        panic!("function {name} not found");
    }

    fn param_type(file: &syn::File, name: &str, index: usize) -> String {
        let arg = signature(file, name).inputs.iter().nth(index).unwrap();
        let syn::FnArg::Typed(pat_type) = arg else {
            panic!("parameter {index} is not typed");
        };
        type_tokens(&pat_type.ty)
    }

    #[test]
    fn hipsolver_uses_module_owned_aliases_on_both_families() {
        let source = r#"
            pub enum hipblasFillMode_t { HIPBLAS_FILL_MODE_UPPER = 121 }
            pub enum hipblasOperation_t { HIPBLAS_OP_N = 111 }
            pub enum hipblasSideMode_t { HIPBLAS_SIDE_LEFT = 141 }
            pub type hipsolverHandle_t = *mut ::std::os::raw::c_void;
            pub type hipsolverDnHandle_t = hipsolverHandle_t;
            pub use self::hipblasFillMode_t as hipsolverFillMode_t;
            pub use self::hipblasOperation_t as hipsolverOperation_t;
            pub use self::hipblasSideMode_t as hipsolverSideMode_t;
            unsafe extern "C" {
                pub fn hipsolverDnFoo(
                    handle: hipsolverHandle_t,
                    mode: hipblasFillMode_t,
                    op: hipblasOperation_t,
                    side: hipblasSideMode_t,
                ) -> hipblasFillMode_t;
            }
        "#;
        for family in [AbiFamily::Rocm, AbiFamily::Dtk] {
            let mut file = parse(source);
            assert!(normalize_file("hipsolver", family, &mut file).unwrap());
            assert_eq!(
                param_type(&file, "hipsolverDnFoo", 0),
                "hipsolverDnHandle_t"
            );
            assert_eq!(
                param_type(&file, "hipsolverDnFoo", 1),
                "hipsolverFillMode_t"
            );
            assert_eq!(
                param_type(&file, "hipsolverDnFoo", 2),
                "hipsolverOperation_t"
            );
            assert_eq!(
                param_type(&file, "hipsolverDnFoo", 3),
                "hipsolverSideMode_t"
            );
            let return_type = match &signature(&file, "hipsolverDnFoo").output {
                syn::ReturnType::Type(_, ty) => type_tokens(ty),
                syn::ReturnType::Default => "()".to_string(),
            };
            assert_eq!(return_type, "hipsolverFillMode_t");
        }
    }

    #[test]
    fn hipsolver_diag_alias_is_added_for_dtk() {
        let source = r#"
            pub enum hipblasDiagType_t { HIPBLAS_DIAG_NON_UNIT = 131 }
            unsafe extern "C" {
                pub fn hipsolverDnXtrtri(
                    handle: hipsolverDnHandle_t,
                    uplo: hipsolverFillMode_t,
                    diag: hipblasDiagType_t,
                ) -> ();
            }
        "#;
        let mut file = parse(source);
        assert!(normalize_file("hipsolver", AbiFamily::Dtk, &mut file).unwrap());
        assert!(collect_type_names(&file).contains("hipsolverDiagType_t"));
        assert_eq!(
            param_type(&file, "hipsolverDnXtrtri", 2),
            "hipsolverDiagType_t"
        );
    }

    #[test]
    fn hipsolver_const_rules_normalize_dtk_and_are_idempotent() {
        let source = r#"
            pub type hipsolverHandle_t = *mut ::std::os::raw::c_void;
            pub type hipsolverDnHandle_t = hipsolverHandle_t;
            unsafe extern "C" {
                pub fn hipsolverDnXgetrs(
                    handle: hipsolverHandle_t,
                    params: hipsolverDnParams_t,
                    trans: hipsolverOperation_t,
                    n: i64,
                    nrhs: i64,
                    dataTypeA: hipDataType,
                    A: *mut ::std::os::raw::c_void,
                    lda: i64,
                    devIpiv: *mut i64,
                    dataTypeB: hipDataType,
                    B: *mut ::std::os::raw::c_void,
                    ldb: i64,
                    devInfo: *mut ::std::os::raw::c_int,
                ) -> hipsolverStatus_t;
            }
        "#;
        let mut file = parse(source);
        assert!(normalize_file("hipsolver", AbiFamily::Dtk, &mut file).unwrap());
        assert_eq!(
            param_type(&file, "hipsolverDnXgetrs", 6),
            "*const::std::os::raw::c_void"
        );
        assert_eq!(param_type(&file, "hipsolverDnXgetrs", 8), "*consti64");
        assert!(!normalize_file("hipsolver", AbiFamily::Dtk, &mut file).unwrap());
    }

    #[test]
    fn hipsolver_reverse_const_rule_uses_rocm_newest_shape() {
        let mut params: Vec<String> = (0..19).map(|i| format!("p{i}: i64")).collect();
        params[0] = "handle: hipsolverHandle_t".to_string();
        params[7] = "V: *const ::std::os::raw::c_void".to_string();
        params[10] = "tau: *const ::std::os::raw::c_void".to_string();
        let function = format!(
            "unsafe extern \"C\" {{ pub fn hipsolverDnXlarft({}) -> (); }}",
            params.join(", ")
        );
        let source = format!(
            "pub type hipsolverHandle_t = *mut ::std::os::raw::c_void;\n\
             pub type hipsolverDnHandle_t = hipsolverHandle_t;\n\
             {function}"
        );
        let mut file = parse(&source);
        assert!(normalize_file("hipsolver", AbiFamily::Dtk, &mut file).unwrap());
        assert_eq!(
            param_type(&file, "hipsolverDnXlarft", 7),
            "*mut::std::os::raw::c_void"
        );
        assert_eq!(
            param_type(&file, "hipsolverDnXlarft", 10),
            "*mut::std::os::raw::c_void"
        );
    }

    #[test]
    fn hipsolver_alias_is_skipped_when_target_is_missing() {
        let source = r#"
            pub enum hipblasFillMode_t { HIPBLAS_FILL_MODE_UPPER = 121 }
            unsafe extern "C" {
                pub fn hipsolverFoo(mode: hipblasFillMode_t) -> ();
            }
        "#;
        let mut file = parse(source);
        assert!(!normalize_file("hipsolver", AbiFamily::Dtk, &mut file).unwrap());
        assert_eq!(param_type(&file, "hipsolverFoo", 0), "hipblasFillMode_t");
    }

    #[test]
    fn hipsolver_unexpected_shape_is_an_error() {
        let source = r#"
            unsafe extern "C" {
                pub fn hipsolverDnXgetrs(
                    p0: i64, p1: i64, p2: i64, p3: i64, p4: i64, p5: i64,
                    A: *const f32, p7: i64, p8: i64, p9: i64, p10: i64,
                    p11: i64, p12: i64,
                ) -> ();
            }
        "#;
        let mut file = parse(source);
        assert!(normalize_file("hipsolver", AbiFamily::Dtk, &mut file).is_err());
    }

    #[test]
    fn rocsolver_sytrs_constness_matches_rocm() {
        let mut params: Vec<String> = (0..9).map(|i| format!("p{i}: i64")).collect();
        params[6] = "ipiv: *const rocblas_int".to_string();
        let function = format!(
            "unsafe extern \"C\" {{ pub fn rocsolver_ssytrs({}) -> (); }}",
            params.join(", ")
        );
        let source = format!("pub type rocblas_int = i32;\n{function}");
        let mut file = parse(&source);
        assert!(normalize_file("rocsolver", AbiFamily::Dtk, &mut file).unwrap());
        assert_eq!(param_type(&file, "rocsolver_ssytrs", 6), "*mutrocblas_int");
    }

    #[test]
    fn required_canonical_type_must_be_defined() {
        let mut params: Vec<String> = (0..9).map(|i| format!("p{i}: i64")).collect();
        params[6] = "ipiv: *const rocblas_int".to_string();
        let function = format!(
            "unsafe extern \"C\" {{ pub fn rocsolver_ssytrs({}) -> (); }}",
            params.join(", ")
        );
        let mut file = parse(&function);
        let error = normalize_file("rocsolver", AbiFamily::Dtk, &mut file).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("required canonical type `rocblas_int`"),
            "{error}"
        );
    }

    #[test]
    fn hipsparse_const_descriptors_use_existing_const_aliases() {
        let mut params: Vec<String> = (0..10).map(|i| format!("p{i}: i64")).collect();
        params[4] = "A: hipsparseDnMatDescr_t".to_string();
        params[5] = "B: hipsparseDnMatDescr_t".to_string();
        let function = format!(
            "unsafe extern \"C\" {{ pub fn hipsparseConstrainedGeMM({}) -> (); }}",
            params.join(", ")
        );
        let source = format!(
            "pub type hipsparseDnMatDescr_t = *mut ::std::os::raw::c_void;\n\
             pub type hipsparseConstDnMatDescr_t = *const ::std::os::raw::c_void;\n\
             {function}"
        );
        let mut file = parse(&source);
        assert!(normalize_file("hipsparse", AbiFamily::Dtk, &mut file).unwrap());
        assert_eq!(
            param_type(&file, "hipsparseConstrainedGeMM", 4),
            "hipsparseConstDnMatDescr_t"
        );
        assert_eq!(
            param_type(&file, "hipsparseConstrainedGeMM", 5),
            "hipsparseConstDnMatDescr_t"
        );
    }

    #[test]
    fn existing_alias_is_not_duplicated() {
        let source = r#"
            pub enum hipblasDiagType_t { HIPBLAS_DIAG_NON_UNIT = 131 }
            pub use self::hipblasDiagType_t as hipsolverDiagType_t;
        "#;
        let mut file = parse(source);
        let items = file.items.len();
        assert!(!normalize_file("hipsolver", AbiFamily::Dtk, &mut file).unwrap());
        assert_eq!(file.items.len(), items);
    }

    #[test]
    fn hip_handle_aliases_are_backported_for_dtk() {
        let source = r#"
            pub type hipDevResourceDesc = *mut hipDevResourceDesc_st;
            pub type hipGreenCtx = *mut hipGreenCtx_st;
            pub type hipDevice_t = ::std::os::raw::c_int;
            unsafe extern "C" {
                pub fn hipDevResourceGenerateDesc(
                    desc: *mut hipDevResourceDesc,
                    resource: *mut hipDevResource,
                    count: ::std::os::raw::c_uint,
                ) -> ();
                pub fn hipGreenCtxCreate(
                    ctx: *mut hipGreenCtx,
                    desc: hipDevResourceDesc,
                    device: hipDevice_t,
                    flags: ::std::os::raw::c_uint,
                ) -> ();
            }
        "#;
        let mut file = parse(source);
        assert!(normalize_file("hip", AbiFamily::Dtk, &mut file).unwrap());
        let types = collect_type_names(&file);
        assert!(types.contains("hipDevResourceDesc_t"));
        assert!(types.contains("hipExecutionCtx_t"));
        assert_eq!(
            param_type(&file, "hipDevResourceGenerateDesc", 0),
            "*muthipDevResourceDesc_t"
        );
        assert_eq!(
            param_type(&file, "hipGreenCtxCreate", 0),
            "*muthipExecutionCtx_t"
        );
        assert_eq!(
            param_type(&file, "hipGreenCtxCreate", 1),
            "hipDevResourceDesc_t"
        );
        assert_eq!(
            param_type(&file, "hipGreenCtxCreate", 2),
            "::std::os::raw::c_int"
        );
    }

    #[test]
    fn semantic_enum_difference_is_not_rewritten() {
        let source = r#"
            pub enum hipblasDatatype_t { HIPBLAS_R_32F = 0 }
            pub enum hipDataType { HIP_R_32F = 0 }
            unsafe extern "C" {
                pub fn hipsolverFoo(value: hipblasDatatype_t) -> hipDataType;
            }
        "#;
        let mut file = parse(source);
        assert!(!normalize_file("hipsolver", AbiFamily::Dtk, &mut file).unwrap());
        assert_eq!(param_type(&file, "hipsolverFoo", 0), "hipblasDatatype_t");
    }
}
