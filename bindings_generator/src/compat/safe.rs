//! `safe` tier and `types` comparison and alias generation (`safe_gen.rs`, `types_gen.rs`).

use std::collections::{BTreeMap, BTreeSet};

use super::cudarc_surface::{
    CrateSurface, FnSig, ItemKind, NodeMask, ScannedItem, bare_type_ident,
};
use super::names::NameMap;
use super::report::{ParityRow, ParityStatus};
use super::result::{HigherCmp, compare_higher_fn, emit_alias, generic_arity_mismatch};
use super::table::{Translation, for_module};
use super::{CompatModuleSpec, HandWrittenAdapter};

/// Output of analyzing and emitting one compat module's `safe` tier.
pub struct SafeModuleOutput {
    pub code: Option<String>,
    pub rows: Vec<ParityRow>,
}

/// Analyzes `<spec.cudarc_mod>::safe` against `<spec.hip_mod>::safe` (plus
/// `<spec.hip_mod>::result` and `types` for re-exported error/repr types) and
/// generates `safe_gen.rs`.
pub fn process_module(
    spec: &CompatModuleSpec,
    cudarc: &CrateSurface,
    hiprc: &CrateSurface,
    names: &NameMap,
    translations: &[Translation],
    adapters: &[HandWrittenAdapter],
) -> SafeModuleOutput {
    if !spec.has_safe {
        return SafeModuleOutput {
            code: None,
            rows: Vec::new(),
        };
    }

    let cu_safe = format!("{}::safe", spec.cudarc_mod);
    let hip_safe = format!("{}::safe", spec.hip_mod);
    let hip_result = format!("{}::result", spec.hip_mod);
    let module_mask = NodeMask::for_hip_module(spec.hip_mod);
    let mod_translations = for_module(translations, spec.cudarc_mod);

    let cu_exports = cudarc.flattened_exports(&cu_safe);
    let hip_safe_exports = hiprc.flattened_exports(&hip_safe);
    let hip_result_exports = hiprc.flattened_exports(&hip_result);
    let hip_types_exports = hiprc.flattened_exports("types");

    let mut aliases = Vec::new();
    let mut rows = Vec::new();
    let mut matched_types: BTreeMap<String, String> = BTreeMap::new();

    for (name, (_, cu_defs)) in &cu_exports {
        let Some(cu_def) = cu_defs.last() else {
            continue;
        };

        // 1. Bridged trait from the translation table (Rule T5: hand-written).
        if cu_def.kind == ItemKind::Trait
            && let Some((tr, tb)) = mod_translations.iter().find_map(|tr| {
                tr.traits
                    .iter()
                    .find(|tb| tb.cudarc == name)
                    .map(|tb| (*tr, tb))
            })
        {
            rows.push(ParityRow {
                module: spec.cudarc_mod.to_string(),
                tier: "safe".to_string(),
                item: name.clone(),
                status: ParityStatus::Translated,
                target_or_reason: format!(
                    "bridged trait over `{hip_safe}::{}` for `{}`",
                    tb.hip, tr.cudarc
                ),
                nodes: module_mask.describe(module_mask),
            });
            continue;
        }

        // 2. Hand-written safe adapter (e.g. `nvrtc::safe::{Ptx, CompileOptions, CompileError, compile_ptx*}`).
        if let Some(ad) = adapters
            .iter()
            .find(|a| a.module == spec.cudarc_mod && a.tier == "safe" && a.item == *name)
        {
            rows.push(ParityRow {
                module: spec.cudarc_mod.to_string(),
                tier: "safe".to_string(),
                item: name.clone(),
                status: ParityStatus::Adapted,
                target_or_reason: ad.reason.to_string(),
                nodes: module_mask.describe(module_mask),
            });
            let hip_cand = names.map_safe(spec.cudarc_mod, name, spec.hipify_domains);
            matched_types.insert(name.clone(), hip_cand);
            continue;
        }

        let hip_candidate = names.map_safe(spec.cudarc_mod, name, spec.hipify_domains);

        // Look up in hip safe -> hip result -> hip types.
        let found: Option<(&str, &(String, Vec<ScannedItem>))> = hip_safe_exports
            .get(&hip_candidate)
            .or_else(|| hip_safe_exports.get(name))
            .map(|e| (hip_safe.as_str(), e))
            .or_else(|| {
                hip_result_exports
                    .get(&hip_candidate)
                    .or_else(|| hip_result_exports.get(name))
                    .map(|e| (hip_result.as_str(), e))
            })
            .or_else(|| {
                hip_types_exports
                    .get(&hip_candidate)
                    .or_else(|| hip_types_exports.get(name))
                    .map(|e| ("types", e))
            });

        let Some((reexport_mod, (hdef_mod, hdefs))) = found else {
            rows.push(ParityRow {
                module: spec.cudarc_mod.to_string(),
                tier: "safe".to_string(),
                item: name.clone(),
                status: ParityStatus::Missing,
                target_or_reason: format!("no hiprc counterpart (`{hip_candidate}` absent)"),
                nodes: "—".to_string(),
            });
            continue;
        };
        let Some(hdef) = hdefs.last() else {
            continue;
        };
        let hnodes = hdefs
            .iter()
            .fold(NodeMask::EMPTY, |acc, d| acc.union(d.nodes));
        let hextra = hdefs
            .iter()
            .skip(1)
            .fold(hdefs[0].extra, |acc, d| acc.intersect(d.extra));
        let hip_actual = &hdef.name;

        match (cu_def.kind, hdef.kind) {
            (ItemKind::Trait, ItemKind::Trait) => {
                let mut diffs = Vec::new();
                for (mname, csig) in &cu_def.trait_methods {
                    let Some((_, hsig)) = hdef.trait_methods.iter().find(|(hn, _)| hn == mname)
                    else {
                        diffs.push(format!("method `{mname}` absent"));
                        continue;
                    };
                    if let HigherCmp::Differs(why) =
                        compare_higher_fn(spec, csig, hsig, hiprc, names, None)
                    {
                        diffs.push(format!("`{mname}`: {why}"));
                    }
                }
                if diffs.is_empty() {
                    aliases.push(emit_alias(
                        reexport_mod,
                        hip_actual,
                        name,
                        hnodes,
                        module_mask,
                        hextra,
                    ));
                    rows.push(ParityRow {
                        module: spec.cudarc_mod.to_string(),
                        tier: "safe".to_string(),
                        item: name.clone(),
                        status: ParityStatus::Aliased,
                        target_or_reason: format!("`{hdef_mod}::{hip_actual}`"),
                        nodes: hnodes.describe(module_mask),
                    });
                } else {
                    rows.push(ParityRow {
                        module: spec.cudarc_mod.to_string(),
                        tier: "safe".to_string(),
                        item: name.clone(),
                        status: ParityStatus::SignatureDiffers,
                        target_or_reason: format!(
                            "`{hdef_mod}::{hip_actual}`: {}",
                            diffs.join("; ")
                        ),
                        nodes: hnodes.describe(module_mask),
                    });
                }
            }
            (ItemKind::Fn, ItemKind::Fn) => {
                let (Some(csig), Some(hsig)) = (&cu_def.fn_sig, &hdef.fn_sig) else {
                    continue;
                };
                match compare_higher_fn(spec, csig, hsig, hiprc, names, None) {
                    HigherCmp::Match(note) => {
                        aliases.push(emit_alias(
                            reexport_mod,
                            hip_actual,
                            name,
                            hnodes,
                            module_mask,
                            hextra,
                        ));
                        let reason = if note.is_empty() {
                            format!("`{hdef_mod}::{hip_actual}`")
                        } else {
                            format!("`{hdef_mod}::{hip_actual}` ({note})")
                        };
                        rows.push(ParityRow {
                            module: spec.cudarc_mod.to_string(),
                            tier: "safe".to_string(),
                            item: name.clone(),
                            status: ParityStatus::Aliased,
                            target_or_reason: reason,
                            nodes: hnodes.describe(module_mask),
                        });
                    }
                    HigherCmp::Differs(why) => {
                        rows.push(ParityRow {
                            module: spec.cudarc_mod.to_string(),
                            tier: "safe".to_string(),
                            item: name.clone(),
                            status: ParityStatus::SignatureDiffers,
                            target_or_reason: format!("`{hdef_mod}::{hip_actual}`: {why}"),
                            nodes: hnodes.describe(module_mask),
                        });
                    }
                }
            }
            (ck, hk) if ck == hk => {
                if let Some(reason) =
                    generic_arity_mismatch(&cu_def.trait_generics, &hdef.trait_generics)
                {
                    rows.push(ParityRow {
                        module: spec.cudarc_mod.to_string(),
                        tier: "safe".to_string(),
                        item: name.clone(),
                        status: ParityStatus::ShapeDiffers,
                        target_or_reason: format!("`{hdef_mod}::{hip_actual}`: {reason}"),
                        nodes: hnodes.describe(module_mask),
                    });
                    continue;
                }
                aliases.push(emit_alias(
                    reexport_mod,
                    hip_actual,
                    name,
                    hnodes,
                    module_mask,
                    hextra,
                ));
                if matches!(ck, ItemKind::Struct | ItemKind::Enum) {
                    matched_types.insert(name.clone(), hip_actual.clone());
                }
                rows.push(ParityRow {
                    module: spec.cudarc_mod.to_string(),
                    tier: "safe".to_string(),
                    item: name.clone(),
                    status: ParityStatus::Aliased,
                    target_or_reason: format!("`{hdef_mod}::{hip_actual}`"),
                    nodes: hnodes.describe(module_mask),
                });
            }
            (ck, hk) => {
                rows.push(ParityRow {
                    module: spec.cudarc_mod.to_string(),
                    tier: "safe".to_string(),
                    item: name.clone(),
                    status: ParityStatus::ShapeDiffers,
                    target_or_reason: format!(
                        "`{hdef_mod}::{hip_actual}`: cudarc {} vs hiprc {}",
                        ck.label(),
                        hk.label()
                    ),
                    nodes: hnodes.describe(module_mask),
                });
            }
        }
    }

    // Compare inherent methods on cudarc safe types against hiprc safe types.
    let cu_methods = cudarc.subtree_inherent_methods(&[cu_safe.as_str()]);
    let hip_methods = hiprc.subtree_inherent_methods(&[hip_safe.as_str()]);
    let reported_items: BTreeSet<String> = rows.iter().map(|r| r.item.clone()).collect();

    for (cu_ty, methods) in &cu_methods {
        let cu_base = bare_type_ident(cu_ty);
        if !cu_exports.contains_key(cu_base) {
            continue;
        }
        let hip_ty = matched_types
            .get(cu_base)
            .cloned()
            .unwrap_or_else(|| names.map_safe(spec.cudarc_mod, cu_base, spec.hipify_domains));
        // A type aliased from another module (e.g. `hip::safe::CodeObject` for
        // `nvrtc::safe::Ptx`) brings its inherent methods along.
        let (howner, hmap): (String, Option<BTreeMap<String, FnSig>>) =
            if let Some(m) = hip_methods.get(&hip_ty) {
                (hip_safe.clone(), Some(m.clone()))
            } else {
                hiprc
                    .crate_inherent_methods(&hip_ty)
                    .map(|(owner, m)| (owner, Some(m)))
                    .unwrap_or((hip_safe.clone(), None))
            };
        let hmap = hmap.as_ref();

        for (mname, csig) in methods {
            let item_label = format!("{cu_base}::{mname}");
            if reported_items.contains(&item_label) {
                continue;
            }
            if let Some(ad) = adapters
                .iter()
                .find(|a| a.module == spec.cudarc_mod && a.tier == "safe" && a.item == item_label)
            {
                rows.push(ParityRow {
                    module: spec.cudarc_mod.to_string(),
                    tier: "safe".to_string(),
                    item: item_label,
                    status: ParityStatus::Adapted,
                    target_or_reason: ad.reason.to_string(),
                    nodes: module_mask.describe(module_mask),
                });
                continue;
            }
            let Some(hsig) = hmap.and_then(|m| m.get(mname)) else {
                rows.push(ParityRow {
                    module: spec.cudarc_mod.to_string(),
                    tier: "safe".to_string(),
                    item: item_label,
                    status: ParityStatus::Missing,
                    target_or_reason: format!("absent on `{howner}::{hip_ty}`"),
                    nodes: "—".to_string(),
                });
                continue;
            };
            match compare_higher_fn(spec, csig, hsig, hiprc, names, Some(&hip_ty)) {
                HigherCmp::Match(note) => {
                    let reason = if note.is_empty() {
                        format!("`{howner}::{hip_ty}::{mname}`")
                    } else {
                        format!("`{howner}::{hip_ty}::{mname}` ({note})")
                    };
                    rows.push(ParityRow {
                        module: spec.cudarc_mod.to_string(),
                        tier: "safe".to_string(),
                        item: item_label,
                        status: ParityStatus::Aliased,
                        target_or_reason: reason,
                        nodes: module_mask.describe(module_mask),
                    });
                }
                HigherCmp::Differs(why) => {
                    rows.push(ParityRow {
                        module: spec.cudarc_mod.to_string(),
                        tier: "safe".to_string(),
                        item: item_label,
                        status: ParityStatus::SignatureDiffers,
                        target_or_reason: format!("`{howner}::{hip_ty}::{mname}`: {why}"),
                        nodes: module_mask.describe(module_mask),
                    });
                }
            }
        }
    }

    // Record any extra safe/module-root adapters (e.g. `Debug for DnHandle`,
    // `cusolver::culib`).
    let seen_after: BTreeSet<String> = rows.iter().map(|r| r.item.clone()).collect();
    for ad in adapters {
        if ad.module == spec.cudarc_mod
            && (ad.tier == "safe" || ad.tier == "mod")
            && !seen_after.contains(ad.item)
        {
            rows.push(ParityRow {
                module: spec.cudarc_mod.to_string(),
                tier: ad.tier.to_string(),
                item: ad.item.to_string(),
                status: ParityStatus::Adapted,
                target_or_reason: ad.reason.to_string(),
                nodes: module_mask.describe(module_mask),
            });
        }
    }

    let code = if aliases.is_empty() {
        None
    } else {
        let mut s = format!(
            "// AUTOGENERATED by bindings_generator --compat-cudarc for `{}::safe`. Do not edit.\n\n",
            spec.cudarc_mod
        );
        for line in aliases {
            s.push_str(&line);
            s.push('\n');
        }
        Some(s)
    };

    SafeModuleOutput { code, rows }
}

/// Processes cudarc's top-level `types` module (`types_gen.rs`).
pub fn process_types(
    cudarc: &CrateSurface,
    hiprc: &CrateSurface,
    names: &NameMap,
) -> (String, Vec<ParityRow>) {
    let cu_exports = cudarc.flattened_exports("types");
    let hip_exports = hiprc.flattened_exports("types");
    let all = NodeMask::all_hiprc();

    let mut aliases = Vec::new();
    let mut rows = Vec::new();

    for (name, (_, cu_defs)) in &cu_exports {
        let Some(cu_def) = cu_defs.last() else {
            continue;
        };
        let hip_cand = names.map_safe("types", name, &[]);
        let found = hip_exports.get(&hip_cand).or_else(|| hip_exports.get(name));
        let Some((_, hdefs)) = found else {
            rows.push(ParityRow {
                module: "types".to_string(),
                tier: "types".to_string(),
                item: name.clone(),
                status: ParityStatus::Missing,
                target_or_reason: format!("no hiprc counterpart in `types` (`{hip_cand}` absent)"),
                nodes: "—".to_string(),
            });
            continue;
        };
        let hdef = hdefs.last().unwrap();
        let hnodes = hdefs
            .iter()
            .fold(NodeMask::EMPTY, |acc, d| acc.union(d.nodes));
        let hextra = hdefs
            .iter()
            .skip(1)
            .fold(hdefs[0].extra, |acc, d| acc.intersect(d.extra));

        if cu_def.kind == hdef.kind {
            aliases.push(emit_alias("types", &hdef.name, name, hnodes, all, hextra));
            rows.push(ParityRow {
                module: "types".to_string(),
                tier: "types".to_string(),
                item: name.clone(),
                status: ParityStatus::Aliased,
                target_or_reason: format!("`types::{}`", hdef.name),
                nodes: hnodes.describe(all),
            });
        } else {
            rows.push(ParityRow {
                module: "types".to_string(),
                tier: "types".to_string(),
                item: name.clone(),
                status: ParityStatus::ShapeDiffers,
                target_or_reason: format!(
                    "`types::{}`: cudarc {} vs hiprc {}",
                    hdef.name,
                    cu_def.kind.label(),
                    hdef.kind.label()
                ),
                nodes: hnodes.describe(all),
            });
        }
    }

    let mut code =
        "// AUTOGENERATED by bindings_generator --compat-cudarc for `types`. Do not edit.\n\n"
            .to_string();
    for line in aliases {
        code.push_str(&line);
        code.push('\n');
    }
    (code, rows)
}
