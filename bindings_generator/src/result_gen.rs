//! Generates a module's `result.rs` from its merged `sys`.
//!
//! Large libraries (hipsolver, hipsparse, and the native roc* layers) have
//! hundreds of uniform entry points: every call returns a status code. The
//! thin wrapper tier for those modules is mechanical — same name, same
//! signature, status mapped to `Result` — so it is generated here instead of
//! hand-maintained. Modules keep the option of a hand-written `result.rs` by
//! not setting `result_status_type`.

use anyhow::{Context, Result};
use proc_macro2::TokenStream;
use quote::quote;
use syn::Item;

use crate::modules::ModuleConfig;

/// One parsed `sys` function with its cfg gate.
struct SysFn {
    gate: Option<TokenStream>,
    name: String,
    params: Vec<TokenStream>,
    args: Vec<TokenStream>,
    ret: Option<String>,
}

/// Resolves the status enum ident and its return-type alias from `sys`:
/// `rocblas_status` is an alias of the `rocblas_status_` enum.
fn resolve_status(
    status_type: &str,
    sys_path: &std::path::Path,
) -> Result<(String, Option<String>)> {
    let content = std::fs::read_to_string(sys_path)
        .with_context(|| format!("failed to read {}", sys_path.display()))?;
    let file = syn::parse_file(&content)
        .with_context(|| format!("failed to parse {}", sys_path.display()))?;
    let mut declared = String::new();
    let mut ret_alias = None;
    for item in &file.items {
        match item {
            syn::Item::Enum(item_enum) => {
                let name = item_enum.ident.to_string();
                let strip = |value: &str| value.trim_end_matches('_').to_string();
                if name == status_type || strip(&name) == strip(status_type) {
                    if declared.is_empty() {
                        declared = name;
                    }
                }
            }
            syn::Item::Use(item_use) => {
                // `pub use self::rocblas_status_ as rocblas_status;` or a
                // plain cross-module re-export whose last segment matches.
                match &item_use.tree {
                    syn::UseTree::Rename(rename) => {
                        // `use self::rocblas_status_ as rocblas_status`:
                        // `ident` is the source, `rename` the new name.
                        let source = rename.ident.to_string();
                        let target = rename.rename.to_string();
                        if target == status_type {
                            ret_alias = Some(target);
                            if declared.is_empty() {
                                declared = source;
                            }
                        }
                    }
                    tree => {
                        let mut last = tree;
                        while let syn::UseTree::Path(path) = last {
                            last = &path.tree;
                        }
                        match last {
                            syn::UseTree::Rename(rename) => {
                                let source = rename.ident.to_string();
                                let target = rename.rename.to_string();
                                if target == status_type {
                                    ret_alias = Some(target);
                                    if declared.is_empty() {
                                        declared = source;
                                    }
                                }
                            }
                            syn::UseTree::Name(name) => {
                                if name.ident == status_type {
                                    declared = status_type.to_string();
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if std::env::var("HIPRC_DEBUG_STATUS").is_ok() {
        eprintln!("resolve_status({status_type}): declared={declared:?} alias={ret_alias:?}");
    }
    anyhow::ensure!(
        !declared.is_empty(),
        "status type {status_type} not found in {}",
        sys_path.display()
    );
    Ok((declared, ret_alias))
}

/// Parses a `sys/mod.rs` and returns the status enum's variants, if declared.
fn parse_status_variants(status_type: &str, sys_path: &std::path::Path) -> Result<Vec<String>> {
    let content = std::fs::read_to_string(sys_path)
        .with_context(|| format!("failed to read {}", sys_path.display()))?;
    let file = syn::parse_file(&content)
        .with_context(|| format!("failed to parse {}", sys_path.display()))?;
    let mut variants = Vec::new();
    for item in file.items {
        let syn::Item::Enum(item_enum) = item else {
            continue;
        };
        let name = item_enum.ident.to_string();
        let strip = |value: &str| value.trim_end_matches('_').to_string();
        if name == status_type || strip(&name) == strip(status_type) {
            for variant in &item_enum.variants {
                variants.push(variant.ident.to_string());
            }
        }
    }
    Ok(variants)
}

/// Parses `sys/mod.rs` and returns the module's functions plus the status
/// enum's variants, in declaration order; the enum may live in a reuse
/// owner's sys, in which case the qualified module path is also returned.
fn parse_sys(
    module: &ModuleConfig,
    sys_path: &std::path::Path,
    owners: &std::collections::BTreeMap<&'static str, crate::merge::ModuleItems>,
) -> Result<(
    Vec<SysFn>,
    Vec<String>,
    Option<String>,
    String,
    Option<String>,
)> {
    let status_type = module
        .result_status_type
        .expect("parse_sys requires result_status_type");

    // Resolve the status enum location: own sys first, then reuse owners.
    let (enum_name, ret_alias) = resolve_status(status_type, sys_path)?;
    let status_type = enum_name.as_str();
    let mut status_path = None;
    let mut variants = parse_status_variants(status_type, sys_path)?;
    if variants.is_empty() {
        for reuse in module.reuse {
            let owner_path = std::path::Path::new("src")
                .join(reuse.owner)
                .join("sys")
                .join("mod.rs");
            variants = parse_status_variants(status_type, &owner_path)?;
            if !variants.is_empty() {
                status_path = Some(format!("crate::{}::sys", reuse.owner));
                break;
            }
        }
    }
    anyhow::ensure!(
        !variants.is_empty(),
        "{}: status enum {status_type} not found in sys or reuse owners",
        module.name
    );

    let content = std::fs::read_to_string(sys_path)
        .with_context(|| format!("failed to read {}", sys_path.display()))?;
    let file = syn::parse_file(&content)
        .with_context(|| format!("failed to parse {}", sys_path.display()))?;

    let mut functions = Vec::new();
    for item in file.items {
        match item {
            Item::Fn(func) => {
                let name = func.sig.ident.to_string();
                if !name.starts_with(module.name) {
                    continue;
                }
                if func.sig.unsafety.is_none() || func.sig.asyncness.is_some() {
                    continue;
                }
                let gate = func.attrs.iter().find(|attr| attr.path().is_ident("cfg"));
                let mut params = Vec::new();
                let mut args = Vec::new();
                for arg in &func.sig.inputs {
                    let syn::FnArg::Typed(pat_type) = arg else {
                        anyhow::bail!("{}: receiver in sys fn {name}", module.name);
                    };
                    let syn::Pat::Ident(pat_ident) = &*pat_type.pat else {
                        anyhow::bail!("{}: non-ident param in sys fn {name}", module.name);
                    };
                    let ident = &pat_ident.ident;
                    let ty = &pat_type.ty;
                    params.push(quote! { #ident: #ty });
                    args.push(quote! { #ident });
                }
                let ret = match &func.sig.output {
                    syn::ReturnType::Default => None,
                    syn::ReturnType::Type(_, ty) => Some(quote!(#ty).to_string()),
                };
                functions.push(SysFn {
                    gate: gate.map(|attr| quote!(#attr)),
                    name,
                    params,
                    args,
                    ret,
                });
            }
            _ => {}
        }
    }
    Ok((functions, variants, status_path, enum_name, ret_alias))
}

/// Generates `src/<module>/result.rs` from `sys/mod.rs`.
pub fn generate_result(
    module: &ModuleConfig,
    sys_path: &std::path::Path,
    owners: &std::collections::BTreeMap<&'static str, crate::merge::ModuleItems>,
) -> Result<()> {
    let config_status = module
        .result_status_type
        .expect("generate_result requires result_status_type");
    let (functions, variants, status_path, status_type, ret_alias) =
        parse_sys(module, sys_path, owners)?;
    let success_variant = variants
        .iter()
        .find(|variant| variant.to_uppercase().contains("SUCCESS"))
        .with_context(|| format!("{}: no SUCCESS variant in {status_type}", module.name))?;

    let status: TokenStream = status_type
        .parse()
        .map_err(|error: proc_macro2::LexError| {
            anyhow::anyhow!("failed to parse status type {status_type}: {error}")
        })?;
    let _ = config_status;
    let camel_name = camel(module.name);
    let error_ident = quote::format_ident!("{camel_name}Error");
    let result_ident = quote::format_ident!("{camel_name}Result");
    let success = quote::format_ident!("{success_variant}");
    let status_mod: TokenStream = status_path
        .clone()
        .unwrap_or_else(|| "sys".to_string())
        .parse()
        .map_err(|error: proc_macro2::LexError| {
            anyhow::anyhow!("failed to parse status module path {status_path:?}: {error}")
        })?;

    let mut wrappers = Vec::new();
    for func in &functions {
        let name = quote::format_ident!("{}", func.name);
        let params = &func.params;
        let args = &func.args;
        let gate = &func.gate;
        let ret = func.ret.as_deref().unwrap_or("");
        let is_status = ret == status_type || ret_alias.as_deref() == Some(ret);
        let ret_ty = if is_status {
            quote! { -> #result_ident<()> }
        } else if let Some(ret) = &func.ret {
            let ty: TokenStream = ret.parse().map_err(|error: proc_macro2::LexError| {
                anyhow::anyhow!("failed to parse return of {}: {error}", func.name)
            })?;
            quote! { -> #ty }
        } else {
            quote! {}
        };
        let body = quote! { unsafe { sys::#name(#(#args),*) } };
        let body = if is_status {
            quote! { #body.result() }
        } else {
            body
        };
        let doc = format!("Thin wrapper over [`sys::{}`].", func.name);
        wrappers.push(quote! {
            #gate
            #[doc = #doc]
            pub unsafe fn #name(#(#params),*) #ret_ty {
                #body
            }
        });
    }

    let mut description_arms = Vec::new();
    for variant in &variants {
        let ident = quote::format_ident!("{variant}");
        let text = variant_display(variant);
        description_arms.push(quote! { #status_mod::#status::#ident => #text });
    }

    let out_path = sys_path
        .parent()
        .and_then(|parent| parent.parent())
        .expect("sys/mod.rs lives in src/<module>/sys")
        .join("result.rs");

    let source = quote! {
        //! Generated result wrappers over [`sys`].
        //!
        //! One wrapper per `sys` entry point: same name, same signature, the
        //! status return mapped to [`Result`]. Regenerate with
        //! `cargo run -p bindings_generator`; do not hand-edit.
        #![allow(clippy::missing_safety_doc)]
        #![allow(clippy::too_many_arguments)]
        // The C entry points and their parameter names are mirrored verbatim.
        #![allow(non_snake_case)]
        // Single-variant gates mirror the sys gates verbatim.
        #![allow(unexpected_cfgs)]
        #![allow(clippy::non_minimal_cfg)]

        use super::sys;
        // The glob brings reused types (hipStream_t, hipblas enums, ...) into
        // scope; wrapper bodies call through the qualified `sys::` path, so
        // the identically named sys entry points never shadow.
        use super::sys::*;

        pub type #result_ident<T> = core::result::Result<T, #error_ident>;

        /// A status code from the library.
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct #error_ident(pub #status_mod::#status);

        impl #error_ident {
            /// Treats the success variant as `Ok(())`.
            pub fn result(self) -> #result_ident<()> {
                if self.0 == #status_mod::#status::#success {
                    core::result::Result::Ok(())
                } else {
                    core::result::Result::Err(self)
                }
            }

            /// The raw status code.
            #[must_use]
            pub fn code(&self) -> #status_mod::#status {
                self.0
            }

            /// The status variant name, in words.
            #[must_use]
            pub fn description(&self) -> &'static str {
                match self.0 {
                    #(#description_arms,)*
                }
            }
        }

        impl std::fmt::Debug for #error_ident {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(
                    f,
                    "{}({:?}: {})",
                    stringify!(#error_ident),
                    self.0,
                    self.description()
                )
            }
        }

        impl std::fmt::Display for #error_ident {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.description())
            }
        }

        impl std::error::Error for #error_ident {}

        pub(crate) trait StatusExt {
            fn result(self) -> #result_ident<()>;
        }

        impl StatusExt for #status_mod::#status {
            fn result(self) -> #result_ident<()> {
                #error_ident(self).result()
            }
        }

        #(#wrappers)*
    };

    let formatted = prettyplease::unparse(&syn::parse2::<syn::File>(source)?);
    std::fs::write(&out_path, formatted)
        .with_context(|| format!("failed to write {}", out_path.display()))?;
    Ok(())
}

/// Converts `hipsolver` to `Hipsolver`.
fn camel(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for part in name.split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

/// Converts `HIPSPARSE_STATUS_NOT_INITIALIZED` to `not initialized`.
fn variant_display(variant: &str) -> String {
    let stripped = variant.rsplit_once('_').map_or(variant, |(prefix, _)| {
        // Drop the trailing STATUS/ERROR segment only when it names the
        // group (e.g. HIPSOLVER_STATUS_SUCCESS keeps SUCCESS as the words).
        if prefix.ends_with("STATUS") || prefix.ends_with("ERROR") {
            variant
        } else {
            variant
        }
    });
    stripped
        .split('_')
        .filter(|word| *word != "STATUS")
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}
