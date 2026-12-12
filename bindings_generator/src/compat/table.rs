//! Explicit translation table and its rules (T1-T7).
//!
//! Specialized translation beyond pure aliasing exists only through the table
//! declared here. See `docs/decisions/2026-12-12-cudarc-compat-layer.md`.

use anyhow::{Context, Result, bail, ensure};

use super::cudarc_surface::{
    CrateSurface, ExtraGates, FnSig, ItemKind, NodeMask, ScannedItem, format_cfg_attrs,
};
use super::names::{canonical_primitive, is_rust_keyword_or_prim};

/// Admitted translation shapes (closed set; Rule T2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// An integer alias (`c_ulonglong`) standing in for a hiprc pointer type
    /// that cudarc binds as an integer.
    IntegerAlias,
}

impl Shape {
    pub fn label(self) -> &'static str {
        match self {
            Self::IntegerAlias => "integer-alias",
        }
    }
}

/// Safe-tier trait re-shaped to bridge a translated type (Rule T5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraitBridge {
    pub cudarc: &'static str,
    pub hip: &'static str,
}

/// One type-level translation entry (Rule T1, T3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Translation {
    pub cudarc: &'static str,
    pub hip: &'static str,
    pub shape: Shape,
    pub modules: &'static [&'static str],
    pub traits: &'static [TraitBridge],
}

/// The single translation table for `import_as_cuda` (Rule T7).
pub const TRANSLATIONS: &[Translation] = &[Translation {
    cudarc: "CUdeviceptr",
    hip: "hipDeviceptr_t",
    shape: Shape::IntegerAlias,
    modules: &["driver"],
    traits: &[
        TraitBridge {
            cudarc: "DevicePtr",
            hip: "DevicePtr",
        },
        TraitBridge {
            cudarc: "DevicePtrMut",
            hip: "DevicePtrMut",
        },
    ],
}];

/// Lookup for a translation entry active in `(compat_mod, cudarc_name)`.
pub fn find_in_slice<'a>(
    table: &'a [Translation],
    compat_mod: &str,
    cudarc_name: &str,
) -> Option<&'a Translation> {
    table
        .iter()
        .find(|t| t.cudarc == cudarc_name && t.modules.contains(&compat_mod))
}

/// Returns all translation entries applicable to `compat_mod`.
pub fn for_module<'a>(table: &'a [Translation], compat_mod: &str) -> Vec<&'a Translation> {
    table
        .iter()
        .filter(|t| t.modules.contains(&compat_mod))
        .collect()
}

/// Validates every entry in `table` against the scanned cudarc and hiprc
/// surfaces (Rules T1-T5).
pub fn validate_table(
    table: &[Translation],
    cudarc: &CrateSurface,
    hiprc: &CrateSurface,
    module_hip_map: impl Fn(&str) -> Option<&'static str>,
) -> Result<()> {
    for entry in table {
        ensure!(
            !entry.modules.is_empty(),
            "translation `{}` has no modules",
            entry.cudarc
        );
        for &compat_mod in entry.modules {
            let hip_mod = module_hip_map(compat_mod).with_context(|| {
                format!(
                    "translation `{}` names unknown compat module `{compat_mod}`",
                    entry.cudarc
                )
            })?;
            let cu_sys = format!("{compat_mod}::sys");
            let hip_sys = format!("{hip_mod}::sys");

            // Rule T1: entry must name a type on both sides, never a function.
            let (_, cu_defs) = cudarc.base(&cu_sys, entry.cudarc).with_context(|| {
                format!(
                    "translation `{}` not found in cudarc `{cu_sys}`",
                    entry.cudarc
                )
            })?;
            let cu_def = &cu_defs[0];
            ensure!(
                cu_def.kind == ItemKind::Type,
                "translation `{}` in `{cu_sys}` must be a type alias, found `{}` (Rule T1)",
                entry.cudarc,
                cu_def.kind.label()
            );

            let (_, hip_defs) = hiprc.base(&hip_sys, entry.hip).with_context(|| {
                format!("translation `{}` not found in hiprc `{hip_sys}`", entry.hip)
            })?;
            let hip_def = &hip_defs[0];
            ensure!(
                hip_def.kind == ItemKind::Type,
                "translation `{}` in `{hip_sys}` must be a type alias, found `{}` (Rule T1)",
                entry.hip,
                hip_def.kind.label()
            );

            match entry.shape {
                Shape::IntegerAlias => {
                    let cu_prim = single_type_ident(&cu_def.ty)
                        .and_then(canonical_primitive)
                        .filter(|p| matches!(*p, "u64" | "i64" | "usize" | "isize"));
                    ensure!(
                        cu_prim.is_some(),
                        "translation `{}` ({}) requires cudarc integer alias, found `{}`",
                        entry.cudarc,
                        entry.shape.label(),
                        cu_def.ty
                    );
                    ensure!(
                        is_raw_pointer_type(&hip_def.ty),
                        "translation `{}` ({}) requires hiprc pointer alias, found `{}`",
                        entry.hip,
                        entry.shape.label(),
                        hip_def.ty
                    );
                }
            }

            // Rule T5: bridged traits must exist on both sides and differ only in the translated type.
            let cu_safe = format!("{compat_mod}::safe");
            let hip_safe = format!("{hip_mod}::safe");
            let cu_exports = cudarc.flattened_exports(&cu_safe);
            let hip_exports = hiprc.flattened_exports(&hip_safe);
            for tb in entry.traits {
                let (_, cu_tdefs) = cu_exports.get(tb.cudarc).with_context(|| {
                    format!(
                        "translation `{}` trait `{}` missing in cudarc `{cu_safe}`",
                        entry.cudarc, tb.cudarc
                    )
                })?;
                let (_, hip_tdefs) = hip_exports.get(tb.hip).with_context(|| {
                    format!(
                        "translation `{}` trait `{}` missing in hiprc `{hip_safe}`",
                        entry.cudarc, tb.hip
                    )
                })?;
                let cu_tr = &cu_tdefs[0];
                let hip_tr = &hip_tdefs[0];
                ensure!(
                    cu_tr.kind == ItemKind::Trait && hip_tr.kind == ItemKind::Trait,
                    "translation `{}` bridge `{}` <-> `{}` must name traits",
                    entry.cudarc,
                    tb.cudarc,
                    tb.hip
                );
                validate_bridged_trait(entry, tb, cu_tr, hip_tr)?;
            }
        }
    }
    Ok(())
}

fn validate_bridged_trait(
    entry: &Translation,
    tb: &TraitBridge,
    cu_tr: &ScannedItem,
    hip_tr: &ScannedItem,
) -> Result<()> {
    ensure!(
        cu_tr.trait_methods.len() == hip_tr.trait_methods.len(),
        "bridged trait `{}` <-> `{}` method count mismatch ({} vs {})",
        tb.cudarc,
        tb.hip,
        cu_tr.trait_methods.len(),
        hip_tr.trait_methods.len()
    );
    for (name, cu_sig) in &cu_tr.trait_methods {
        let Some((_, hip_sig)) = hip_tr.trait_methods.iter().find(|(hn, _)| hn == name) else {
            bail!(
                "bridged trait `{}` method `{name}` missing on hiprc `{}`",
                tb.cudarc,
                tb.hip
            );
        };
        ensure!(
            cu_sig.params.len() == hip_sig.params.len(),
            "bridged trait `{}`::{name} arity mismatch",
            tb.cudarc
        );
        // Check that after normalizing Cuda->Hip and replacing the translated
        // pointer type, the return types match.
        let cu_ret = normalize_bridge_type(cu_sig.ret.as_deref().unwrap_or(""), entry);
        let hip_ret = normalize_bridge_type(hip_sig.ret.as_deref().unwrap_or(""), entry);
        ensure!(
            cu_ret == hip_ret,
            "bridged trait `{}`::{name} return type differs beyond `{}`: `{cu_ret}` vs `{hip_ret}`",
            tb.cudarc,
            entry.cudarc
        );
    }
    Ok(())
}

fn normalize_bridge_type(s: &str, entry: &Translation) -> String {
    let s = s
        .replace("::core::ffi::", "")
        .replace("::std::ffi::", "")
        .replace("::std::os::raw::", "")
        .replace("core::ffi::", "")
        .replace("std::ffi::", "")
        .replace("std::os::raw::", "")
        .replace("sys::", "")
        .replace("super::", "")
        .replace("CudaStream", "HipStream")
        .replace("*mut c_void", "__PTR__")
        .replace("*const c_void", "__PTR__")
        .replace(entry.cudarc, "__PTR__")
        .replace(entry.hip, "__PTR__");
    // Strip lifetime spellings so `'a` and `'_` compare equal.
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\'' {
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push_str("'_");
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn single_type_ident(ty: &str) -> Option<&str> {
    let cleaned = ty
        .trim()
        .strip_prefix("::core::ffi::")
        .or_else(|| ty.trim().strip_prefix("::std::os::raw::"))
        .or_else(|| ty.trim().strip_prefix("core::ffi::"))
        .or_else(|| ty.trim().strip_prefix("std::os::raw::"))
        .unwrap_or(ty.trim());
    if cleaned
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        Some(cleaned)
    } else {
        None
    }
}

pub fn is_raw_pointer_type(ty: &str) -> bool {
    let t = ty.trim();
    t.starts_with("*mut ") || t.starts_with("*const ")
}

/// How one parameter of a translated `sys` function converts between `CUdeviceptr`
/// and the underlying hiprc parameter type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamConv {
    /// Pass through unchanged.
    Pass,
    /// `CUdeviceptr` -> `hipDeviceptr_t` (`*mut c_void`) by value.
    IntToMutPtr,
    /// `CUdeviceptr` -> `*const c_void` by value.
    IntToConstPtr,
    /// `*mut CUdeviceptr` -> `*mut hipDeviceptr_t` (`*mut *mut c_void`) via `.cast()`.
    MutPtrCast,
    /// `*const CUdeviceptr` -> `*const hipDeviceptr_t` via `.cast()`.
    ConstPtrCast,
}

/// Emits the type alias and compile-time size/alignment assertions for one
/// `Translation` entry (Rule T3).
pub fn emit_type_definition(entry: &Translation, hip_sys_mod: &str) -> String {
    match entry.shape {
        Shape::IntegerAlias => {
            format!(
                "pub type {cu} = ::core::ffi::c_ulonglong;\n\
                 const _: () = assert!(\n\
                     ::core::mem::size_of::<{cu}>() == ::core::mem::size_of::<crate::{hip_sys_mod}::{hip}>()\n\
                 );\n\
                 const _: () = assert!(\n\
                     ::core::mem::size_of::<{cu}>() == ::core::mem::size_of::<usize>()\n\
                 );\n\
                 const _: () = assert!(\n\
                     ::core::mem::align_of::<{cu}>() == ::core::mem::align_of::<crate::{hip_sys_mod}::{hip}>()\n\
                 );",
                cu = entry.cudarc,
                hip = entry.hip,
            )
        }
    }
}

/// Emits a generated wrapper function for a translated `sys` entry point (Rule T4).
#[allow(clippy::too_many_arguments)]
pub fn emit_fn_wrapper(
    entry: &Translation,
    cu_fn_name: &str,
    hip_sys_mod: &str,
    hip_fn_name: &str,
    hip_sig: &FnSig,
    convs: &[ParamConv],
    nodes: NodeMask,
    module_mask: NodeMask,
    extra: ExtraGates,
) -> String {
    let mut lines = Vec::new();
    for attr in format_cfg_attrs(nodes, module_mask, extra) {
        lines.push(attr);
    }
    lines.push("#[allow(clippy::missing_safety_doc, clippy::too_many_arguments)]".to_string());

    let mut params_code = Vec::new();
    let mut args_code = Vec::new();
    for ((raw_name, hip_ty), &conv) in hip_sig.params.iter().zip(convs.iter()) {
        let pname = sanitize_param_name(raw_name);
        match conv {
            ParamConv::Pass => {
                let q = qualify_hip_type(hip_ty, hip_sys_mod);
                params_code.push(format!("{pname}: {q}"));
                args_code.push(pname);
            }
            ParamConv::IntToMutPtr => {
                params_code.push(format!("{pname}: {}", entry.cudarc));
                args_code.push(format!(
                    "::core::ptr::with_exposed_provenance_mut({pname} as usize)"
                ));
            }
            ParamConv::IntToConstPtr => {
                params_code.push(format!("{pname}: {}", entry.cudarc));
                args_code.push(format!(
                    "::core::ptr::with_exposed_provenance({pname} as usize)"
                ));
            }
            ParamConv::MutPtrCast => {
                params_code.push(format!("{pname}: *mut {}", entry.cudarc));
                args_code.push(format!("{pname}.cast()"));
            }
            ParamConv::ConstPtrCast => {
                params_code.push(format!("{pname}: *const {}", entry.cudarc));
                args_code.push(format!("{pname}.cast()"));
            }
        }
    }
    let ret_code = hip_sig
        .ret
        .as_ref()
        .map(|r| format!(" -> {}", qualify_hip_type(r, hip_sys_mod)))
        .unwrap_or_default();

    lines.push(format!(
        "pub unsafe fn {cu_fn_name}({}){ret_code} {{",
        params_code.join(", ")
    ));
    lines.push(format!(
        "    unsafe {{ crate::{hip_sys_mod}::{hip_fn_name}({}) }}",
        args_code.join(", ")
    ));
    lines.push("}".to_string());
    lines.join("\n")
}

fn sanitize_param_name(name: &str) -> String {
    match name {
        "type" | "in" | "match" | "ref" | "mod" | "fn" | "as" | "box" | "move" | "loop" => {
            format!("r#{name}")
        }
        "" => "_arg".to_string(),
        other => other.to_string(),
    }
}

/// Qualifies unqualified hiprc type identifiers with `crate::<hip_sys_mod>::`
/// while leaving primitives, `::core::ffi::*`, `::std::*`, and keywords intact.
pub fn qualify_hip_type(ty: &str, hip_sys_mod: &str) -> String {
    let normalized = ty
        .replace("::std::os::raw::", "::core::ffi::")
        .replace("std::os::raw::", "::core::ffi::");
    let mut out = String::with_capacity(normalized.len() + 32);
    let chars: Vec<char> = normalized.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            let preceded_by_colon =
                start >= 2 && chars[start - 1] == ':' && chars[start - 2] == ':';
            let followed_by_colon = i + 1 < chars.len() && chars[i] == ':' && chars[i + 1] == ':';
            let is_path_root =
                matches!(ident.as_str(), "core" | "std" | "crate" | "super" | "self");
            if preceded_by_colon
                || followed_by_colon
                || is_path_root
                || is_rust_keyword_or_prim(&ident)
            {
                out.push_str(&ident);
            } else {
                out.push_str(&format!("crate::{hip_sys_mod}::{ident}"));
            }
        } else {
            out.push(ch);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn write_fixture(name: &str, cu_src: &str, hip_src: &str) -> (PathBuf, PathBuf) {
        let base =
            std::env::temp_dir().join(format!("hiprc-compat-table-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let cu = base.join("cudarc");
        let hip = base.join("hiprc");
        std::fs::create_dir_all(cu.join("src")).unwrap();
        std::fs::create_dir_all(hip.join("src")).unwrap();
        std::fs::write(
            cu.join("Cargo.toml"),
            "[package]\nname = \"cudarc\"\nversion = \"0.19.10\"\n[features]\ncuda-13040 = []\n",
        )
        .unwrap();
        std::fs::write(cu.join("src/lib.rs"), cu_src).unwrap();
        std::fs::write(hip.join("src/lib.rs"), hip_src).unwrap();
        (cu, hip)
    }

    #[test]
    fn valid_integer_alias_entry_passes_validation() {
        let (cu, hip) = write_fixture(
            "valid",
            "pub mod driver {\n\
               pub mod sys { pub type CUdeviceptr = ::core::ffi::c_ulonglong; }\n\
               pub mod safe {\n\
                 pub struct CudaStream;\n\
                 pub struct SyncOnDrop<'a>(&'a ());\n\
                 pub trait DevicePtr<T> { fn device_ptr<'a>(&'a self, stream: &'a CudaStream) -> (super::sys::CUdeviceptr, SyncOnDrop<'a>); }\n\
                 pub trait DevicePtrMut<T> { fn device_ptr_mut<'a>(&'a mut self, stream: &'a CudaStream) -> (super::sys::CUdeviceptr, SyncOnDrop<'a>); }\n\
               }\n\
             }\n",
            "pub mod hip {\n\
               pub mod sys { pub type hipDeviceptr_t = *mut ::std::os::raw::c_void; }\n\
               pub mod safe {\n\
                 pub struct HipStream;\n\
                 pub struct SyncOnDrop<'a>(&'a ());\n\
                 pub trait DevicePtr<T> { fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut core::ffi::c_void, SyncOnDrop<'a>); }\n\
                 pub trait DevicePtrMut<T> { fn device_ptr_mut<'a>(&'a mut self, stream: &'a HipStream) -> (*mut core::ffi::c_void, SyncOnDrop<'a>); }\n\
               }\n\
             }\n",
        );
        let cu_s = CrateSurface::scan_cudarc(&cu).unwrap();
        let hip_s = CrateSurface::scan_hiprc(&hip.join("src")).unwrap();
        validate_table(TRANSLATIONS, &cu_s, &hip_s, |m| {
            (m == "driver").then_some("hip")
        })
        .expect("valid table");
        let _ = std::fs::remove_dir_all(cu.parent().unwrap());
    }

    #[test]
    fn function_entry_in_translation_table_is_rejected() {
        let (cu, hip) = write_fixture(
            "fn-reject",
            "pub mod driver { pub mod sys { pub unsafe fn cuFoo() {} } pub mod safe {} }\n",
            "pub mod hip { pub mod sys { pub unsafe fn hipFoo() {} } pub mod safe {} }\n",
        );
        let bad = &[Translation {
            cudarc: "cuFoo",
            hip: "hipFoo",
            shape: Shape::IntegerAlias,
            modules: &["driver"],
            traits: &[],
        }];
        let cu_s = CrateSurface::scan_cudarc(&cu).unwrap();
        let hip_s = CrateSurface::scan_hiprc(&hip.join("src")).unwrap();
        let err = validate_table(bad, &cu_s, &hip_s, |m| (m == "driver").then_some("hip"))
            .unwrap_err()
            .to_string();
        assert!(err.contains("Rule T1"), "unexpected error: {err}");
        let _ = std::fs::remove_dir_all(cu.parent().unwrap());
    }

    #[test]
    fn non_pointer_hip_type_is_rejected() {
        let (cu, hip) = write_fixture(
            "non-ptr",
            "pub mod driver { pub mod sys { pub type CUdeviceptr = u64; } pub mod safe {} }\n",
            "pub mod hip { pub mod sys { pub type hipDeviceptr_t = u64; } pub mod safe {} }\n",
        );
        let bad = &[Translation {
            cudarc: "CUdeviceptr",
            hip: "hipDeviceptr_t",
            shape: Shape::IntegerAlias,
            modules: &["driver"],
            traits: &[],
        }];
        let cu_s = CrateSurface::scan_cudarc(&cu).unwrap();
        let hip_s = CrateSurface::scan_hiprc(&hip.join("src")).unwrap();
        let err = validate_table(bad, &cu_s, &hip_s, |m| (m == "driver").then_some("hip"))
            .unwrap_err()
            .to_string();
        assert!(err.contains("pointer alias"), "unexpected error: {err}");
        let _ = std::fs::remove_dir_all(cu.parent().unwrap());
    }

    #[test]
    fn emitted_wrapper_converts_value_and_out_ptr_and_asserts_size() {
        let entry = &TRANSLATIONS[0];
        let def = emit_type_definition(entry, "hip::sys");
        assert!(def.contains("pub type CUdeviceptr = ::core::ffi::c_ulonglong;"));
        assert!(def.contains(
            "size_of::<CUdeviceptr>() == ::core::mem::size_of::<crate::hip::sys::hipDeviceptr_t>()"
        ));
        assert!(def.contains("size_of::<CUdeviceptr>() == ::core::mem::size_of::<usize>()"));
        assert!(def.contains("align_of::<CUdeviceptr>()"));

        let sig = FnSig {
            is_unsafe: true,
            is_const: false,
            is_async: false,
            is_extern: false,
            generics: String::new(),
            where_clause: String::new(),
            params: vec![
                ("pbase".into(), "*mut hipDeviceptr_t".into()),
                ("dptr".into(), "hipDeviceptr_t".into()),
                ("stream".into(), "hipStream_t".into()),
            ],
            ret: Some("hipError_t".into()),
            raw: String::new(),
        };
        let code = emit_fn_wrapper(
            entry,
            "cuMemGetAddressRange_v2",
            "hip::sys",
            "hipMemGetAddressRange",
            &sig,
            &[
                ParamConv::MutPtrCast,
                ParamConv::IntToMutPtr,
                ParamConv::Pass,
            ],
            NodeMask::all_hiprc(),
            NodeMask::all_hiprc(),
            ExtraGates::default(),
        );
        assert!(code.contains("pbase: *mut CUdeviceptr"));
        assert!(code.contains("dptr: CUdeviceptr"));
        assert!(code.contains("stream: crate::hip::sys::hipStream_t"));
        assert!(code.contains("-> crate::hip::sys::hipError_t"));
        assert!(code.contains("pbase.cast()"));
        assert!(code.contains("::core::ptr::with_exposed_provenance_mut(dptr as usize)"));
    }
}
