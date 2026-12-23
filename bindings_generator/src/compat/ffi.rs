//! FFI (`sys`) tier comparison and code emission for `import_as_cuda`.

use anyhow::{Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

use super::cudarc_surface::{
    CrateSurface, ExtraGates, FnSig, ItemKind, NodeMask, ScannedItem, bare_type_ident,
    format_cfg_attrs,
};
use super::names::{
    ALL_DOMAINS, NameMap, canonical_primitive, exact_variant_candidate, is_internal_ffi_name,
    is_rust_keyword_or_prim,
};
use super::report::{ParityRow, ParityStatus};
use super::table::{
    ParamConv, Translation, emit_fn_wrapper, emit_type_definition, find_in_slice, for_module,
};
use super::{CompatModuleSpec, HandWrittenAdapter};

/// Associated constant to emit into `variant_consts.rs` on a hiprc enum/bitfield.
#[derive(Clone, Debug)]
pub struct VariantConst {
    pub cu_name: String,
    pub hip_variant: String,
    pub nodes: NodeMask,
    /// Discriminant of the cudarc variant, when it is an integer literal.
    pub cu_value: Option<i128>,
}

/// Accumulated associated-constant block for one defining hiprc type.
///
/// Keyed by `(cu_name, hip_variant)` so disjoint ABI-family variant spellings
/// (e.g. ROCm camelCase vs DTK SCREAMING_SNAKE on `hipDevResourceType`) emit
/// separate cfg-gated associated constants without overwriting each other.
#[derive(Clone, Debug)]
pub struct VariantImplBlock {
    pub hip_module: String,
    pub hip_type: String,
    pub type_nodes: NodeMask,
    pub module_mask: NodeMask,
    pub consts: BTreeMap<(String, String), VariantConst>,
}

/// Output of analyzing and emitting one compat module's `sys` tier.
pub struct FfiModuleOutput {
    pub code: String,
    pub rows: Vec<ParityRow>,
}

/// Info about a cudarc flag enum that hiprc represents as integer constants.
#[derive(Clone, Debug)]
struct FlagPrimInfo {
    prim: String,
    /// cu_variant -> (hip_sys_module, hip_const_name, hip_value, const_nodes)
    variants: BTreeMap<String, (String, String, Option<i128>, NodeMask)>,
    all_variants_mapped: bool,
    value_mismatches: Vec<String>,
}

/// Precomputed global FFI context shared across modules.
pub struct FfiContext<'a> {
    pub cudarc: &'a CrateSurface,
    pub hiprc: &'a CrateSurface,
    pub names: &'a NameMap,
    pub translations: &'a [Translation],
    pub adapters: &'a [HandWrittenAdapter],
    cu_type_names: BTreeSet<String>,
    /// `(cu_mod, alias_name) -> base_type_name`
    cu_type_aliases: BTreeMap<(String, String), String>,
    /// `(cu_mod, enum_name) -> FlagPrimInfo`
    flag_prims: BTreeMap<(String, String), FlagPrimInfo>,
    /// `(hip_mod, hip_type) -> existing hiprc associated const names`
    hip_existing_assoc: BTreeMap<(String, String), BTreeSet<String>>,
}

impl<'a> FfiContext<'a> {
    pub fn build(
        cudarc: &'a CrateSurface,
        hiprc: &'a CrateSurface,
        names: &'a NameMap,
        translations: &'a [Translation],
        adapters: &'a [HandWrittenAdapter],
        specs: &[CompatModuleSpec],
    ) -> Self {
        let mut cu_type_names = BTreeSet::new();
        for ((m, name), defs) in &cudarc.items {
            if m.ends_with("::sys")
                && defs.iter().any(|d| {
                    matches!(
                        d.kind,
                        ItemKind::Type | ItemKind::Struct | ItemKind::Enum | ItemKind::Union
                    )
                })
            {
                cu_type_names.insert(name.clone());
            }
        }
        let mut cu_type_aliases = BTreeMap::new();
        for (m, alias) in cudarc.uses.keys() {
            if !m.ends_with("::sys") {
                continue;
            }
            if let Some((_, defs)) = cudarc.base(m, alias)
                && let Some(first) = defs.first()
                && matches!(
                    first.kind,
                    ItemKind::Type | ItemKind::Struct | ItemKind::Enum | ItemKind::Union
                )
            {
                cu_type_aliases.insert((m.clone(), alias.clone()), first.name.clone());
                cu_type_names.insert(alias.clone());
            }
        }

        // Collect associated consts hiprc already defines on its sys types so
        // `variant_consts.rs` never emits a duplicate.
        let mut hip_existing_assoc: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
        for (m, impls) in &hiprc.impls {
            if !m.ends_with("::sys") {
                continue;
            }
            for imp in impls {
                if imp.trait_ty.is_some() {
                    continue;
                }
                let ty = bare_type_ident(&imp.self_ty).to_string();
                let set = hip_existing_assoc.entry((m.clone(), ty)).or_default();
                for c in &imp.assoc_consts {
                    set.insert(c.name.clone());
                }
            }
        }

        // Discover cudarc flag enums whose variants hiprc exposes as plain
        // integer constants (e.g. `CUevent_flags` -> `hipEventDisableTiming: u32`).
        let mut flag_prims = BTreeMap::new();
        let all_hip_sys: Vec<String> = hiprc
            .items
            .keys()
            .map(|(m, _)| m.clone())
            .filter(|m| m.ends_with("::sys"))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let all_hip_sys_refs: Vec<&str> = all_hip_sys.iter().map(String::as_str).collect();

        for spec in specs {
            let cu_mod = format!("{}::sys", spec.cudarc_mod);
            for ((m, name), defs) in &cudarc.items {
                if m != &cu_mod {
                    continue;
                }
                let Some(def) = newest_def(defs) else {
                    continue;
                };
                if def.kind != ItemKind::Enum || def.fields.is_empty() {
                    continue;
                }
                // If hiprc already defines an enum/struct with the mapped name, skip.
                let (mapped_enum, _) = names.map_ffi(spec.cudarc_mod, name, spec.hipify_domains);
                if hiprc.lookup(&mapped_enum, spec.hip_sys_search).is_some() {
                    continue;
                }
                let mut variants = BTreeMap::new();
                let mut prim: Option<String> = None;
                let mut value_mismatches = Vec::new();
                for (vname, disc, _) in &def.fields {
                    let (hc_name, _) = names.map_ffi(spec.cudarc_mod, vname, ALL_DOMAINS);
                    let Some((hm, hdefs)) = hiprc.lookup(&hc_name, &all_hip_sys_refs) else {
                        continue;
                    };
                    if hdefs.iter().all(|d| d.kind == ItemKind::Const) {
                        let first = &hdefs[0];
                        let hty_toks = tokenize_type(&first.ty);
                        if hty_toks.len() == 1
                            && let Some(p) = canonical_primitive(&hty_toks[0])
                        {
                            let hval = parse_int(&first.value);
                            let cval = parse_int(disc);
                            if let (Some(cv), Some(hv)) = (cval, hval)
                                && cv != hv
                            {
                                value_mismatches.push(format!("{vname}={cv} vs {hc_name}={hv}"));
                            }
                            let cnodes = union_nodes(&hdefs);
                            variants.insert(vname.clone(), (hm, hc_name, hval, cnodes));
                            prim = Some(p.to_string());
                        }
                    }
                }
                if !variants.is_empty()
                    && let Some(p) = prim
                {
                    let all_mapped = variants.len() == def.fields.len();
                    let info = FlagPrimInfo {
                        prim: p,
                        variants,
                        all_variants_mapped: all_mapped,
                        value_mismatches,
                    };
                    flag_prims.insert((cu_mod.clone(), name.clone()), info.clone());
                    for ((am, alias), orig) in &cu_type_aliases {
                        if am == &cu_mod && orig == name {
                            flag_prims.insert((cu_mod.clone(), alias.clone()), info.clone());
                        }
                    }
                }
            }
        }

        Self {
            cudarc,
            hiprc,
            names,
            translations,
            adapters,
            cu_type_names,
            cu_type_aliases,
            flag_prims,
            hip_existing_assoc,
        }
    }

    /// Generates `<compat_mod>/sys_gen.rs` and parity rows for `spec`,
    /// accumulating associated constants into `variant_impls`.
    pub fn process_module(
        &self,
        spec: &CompatModuleSpec,
        variant_impls: &mut BTreeMap<(String, String), VariantImplBlock>,
    ) -> Result<FfiModuleOutput> {
        let cu_mod = format!("{}::sys", spec.cudarc_mod);
        let hip_primary_sys = format!("{}::sys", spec.hip_mod);
        let module_mask = NodeMask::for_hip_module(spec.hip_mod);
        let mod_translations = for_module(self.translations, spec.cudarc_mod);

        let exports = self.cudarc.direct_exports(&cu_mod);

        // First pass: evaluate every public cudarc item in this sys module.
        let mut plans: BTreeMap<String, ItemPlan> = BTreeMap::new();
        for name in &exports {
            let Some((cu_def_mod, cu_defs)) = self.cudarc.resolve(&cu_mod, name) else {
                continue;
            };
            let Some(cu_def) = newest_def(&cu_defs) else {
                continue;
            };
            let is_fn = cu_def.kind == ItemKind::Fn;
            if is_internal_ffi_name(name, is_fn) {
                continue;
            }
            if matches!(cu_def.kind, ItemKind::Struct | ItemKind::Union) && cu_def.is_opaque {
                continue;
            }
            // Check base opacity for typedefs to opaque structs (keep handle typedefs!).
            let plan = self.classify_item(
                spec,
                &cu_mod,
                &cu_def_mod,
                name,
                cu_def,
                &hip_primary_sys,
                module_mask,
                &mod_translations,
            )?;
            plans.insert(name.clone(), plan);
        }

        // Second pass (reachability): mark `shape-differs` types referenced by
        // emitted functions or structs so those functions remain callable with
        // cudarc type names (without any hand-maintained FORCE list).
        let mut referenced_types = BTreeSet::new();
        for plan in plans.values() {
            if plan.should_emit() {
                for tok in &plan.referenced_cu_types {
                    referenced_types.insert(tok.clone());
                }
            }
        }
        // Transitive closure over referenced types (e.g. struct field -> opaque algo struct).
        loop {
            let mut added = false;
            let current: Vec<String> = referenced_types.iter().cloned().collect();
            for t in current {
                if let Some(p) = plans.get(&t)
                    && p.can_alias_on_shape_differs()
                {
                    for dep in &p.referenced_cu_types {
                        if referenced_types.insert(dep.clone()) {
                            added = true;
                        }
                    }
                }
            }
            if !added {
                break;
            }
        }
        for (name, plan) in &mut plans {
            if plan.status == ParityStatus::ShapeDiffers
                && !plan.emit_alias
                && plan.can_alias_on_shape_differs()
                && referenced_types.contains(name)
            {
                plan.emit_alias = true;
                if !plan.reason.contains("aliased") {
                    plan.reason = format!("aliased for emitted signatures; {}", plan.reason);
                }
            }
        }

        // Rule T4 check: every emitted sys function whose cudarc or hip signature
        // references a translated type MUST have been emitted as a translated
        // wrapper, never as a raw `pub use` alias.
        for (name, plan) in &plans {
            if plan.kind == ItemKind::Fn && plan.emit_alias && !mod_translations.is_empty() {
                for tr in &mod_translations {
                    ensure!(
                        !plan.hip_sig_mentions_hip_type(tr.hip)
                            && !plan.referenced_cu_types.iter().any(|t| t == tr.cudarc),
                        "Rule T4 violation: `{}::sys::{name}` references `{}` / `{}` but was not wrapped",
                        spec.cudarc_mod,
                        tr.cudarc,
                        tr.hip
                    );
                }
            }
        }

        // Third pass: emit Rust source lines and parity rows.
        let mut emitted_names: BTreeSet<String> = BTreeSet::new();
        let mut body_items: Vec<String> = Vec::new();
        let mut rows: Vec<ParityRow> = Vec::new();

        for (name, plan) in &plans {
            rows.push(ParityRow {
                module: spec.cudarc_mod.to_string(),
                tier: "sys".to_string(),
                item: name.clone(),
                status: plan.status,
                target_or_reason: plan.reason.clone(),
                nodes: plan.nodes_summary.clone(),
            });

            match &plan.emission {
                Emission::None => {}
                Emission::PrimitiveAlias { prim } => {
                    if emitted_names.insert(name.clone()) {
                        body_items.push(format!("pub type {name} = {prim};"));
                    }
                }
                Emission::TranslatedType { entry, hip_sys_mod } => {
                    if emitted_names.insert(name.clone()) {
                        body_items.push(emit_type_definition(entry, hip_sys_mod));
                    }
                }
                Emission::TranslatedFns { wrappers } => {
                    if emitted_names.insert(name.clone()) {
                        for w in wrappers {
                            body_items.push(w.clone());
                        }
                    }
                }
                Emission::Alias {
                    hip_mod,
                    hip_name,
                    nodes,
                    extra,
                    variants,
                    base_hip_mod,
                    base_hip_name,
                    base_nodes,
                } => {
                    if !plan.emit_alias {
                        continue;
                    }
                    let mut eff_extra = *extra;
                    if spec.hip_feature == "hiprtc" {
                        eff_extra.hiprtc = false;
                    }
                    if emitted_names.insert(name.clone()) {
                        let cfgs = format_cfg_attrs(*nodes, module_mask, eff_extra);
                        let mut block = String::new();
                        for attr in cfgs {
                            block.push_str(&attr);
                            block.push('\n');
                        }
                        block.push_str(&format!("pub use crate::{hip_mod}::{hip_name} as {name};"));
                        body_items.push(block);
                    }
                    if !variants.is_empty() {
                        let key = (base_hip_mod.clone(), base_hip_name.clone());
                        let hip_base_mask = NodeMask::for_hip_module(
                            base_hip_mod.split("::").next().unwrap_or(spec.hip_mod),
                        );
                        let entry = variant_impls
                            .entry(key)
                            .or_insert_with(|| VariantImplBlock {
                                hip_module: base_hip_mod.clone(),
                                hip_type: base_hip_name.clone(),
                                type_nodes: *base_nodes,
                                module_mask: hip_base_mask,
                                consts: BTreeMap::new(),
                            });
                        entry.type_nodes = entry.type_nodes.union(*base_nodes);
                        for vc in variants {
                            let ckey = (vc.cu_name.clone(), vc.hip_variant.clone());
                            entry
                                .consts
                                .entry(ckey)
                                .and_modify(|existing| {
                                    existing.nodes = existing.nodes.union(vc.nodes);
                                })
                                .or_insert_with(|| vc.clone());
                        }
                    }
                }
                Emission::ConstAsVariant {
                    hip_mod,
                    hip_enum,
                    hip_variant,
                    nodes,
                } => {
                    if emitted_names.insert(name.clone()) {
                        let cfgs = format_cfg_attrs(*nodes, module_mask, Default::default());
                        let mut cblock = String::new();
                        for attr in cfgs {
                            cblock.push_str(&attr);
                            cblock.push('\n');
                        }
                        cblock.push_str(&format!(
                            "pub const {name}: crate::{hip_mod}::{hip_enum} = crate::{hip_mod}::{hip_enum}::{hip_variant};"
                        ));
                        body_items.push(cblock);
                    }
                }
                Emission::RebuiltFlagEnum { prim, variants } => {
                    if emitted_names.insert(name.clone()) {
                        // Gate the type by the union of its variants' nodes so no
                        // ABI node sees a zero-variant enum.
                        let type_nodes = variants
                            .values()
                            .fold(NodeMask::EMPTY, |acc, (_, _, n)| acc.union(*n));
                        let mut lines = Vec::new();
                        for attr in format_cfg_attrs(type_nodes, module_mask, Default::default()) {
                            lines.push(attr);
                        }
                        lines.push(format!("#[repr({prim})]"));
                        lines.push(
                            "#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]"
                                .to_string(),
                        );
                        lines.push(format!("pub enum {name} {{"));
                        for (vname, (hm, hc, vnodes)) in variants {
                            for attr in format_cfg_attrs(*vnodes, type_nodes, Default::default()) {
                                lines.push(format!("    {attr}"));
                            }
                            lines.push(format!("    {vname} = crate::{hm}::{hc},"));
                        }
                        lines.push("}".to_string());
                        body_items.push(lines.join("\n"));
                    }
                }
                Emission::RebuiltBitfield {
                    inner_ty,
                    consts,
                    type_nodes,
                } => {
                    if emitted_names.insert(name.clone()) {
                        let mut lines = Vec::new();
                        for attr in format_cfg_attrs(*type_nodes, module_mask, Default::default()) {
                            lines.push(attr);
                        }
                        lines.push("#[repr(transparent)]".to_string());
                        lines.push(
                            "#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]"
                                .to_string(),
                        );
                        lines.push(format!("pub struct {name}(pub {inner_ty});"));
                        for attr in format_cfg_attrs(*type_nodes, module_mask, Default::default()) {
                            lines.push(attr);
                        }
                        lines.push(format!("impl {name} {{"));
                        for (cname, expr, cnodes) in consts {
                            for attr in format_cfg_attrs(*cnodes, *type_nodes, Default::default()) {
                                lines.push(format!("    {attr}"));
                            }
                            lines.push(format!("    pub const {cname}: Self = Self({expr});"));
                        }
                        lines.push("}".to_string());
                        let impl_cfgs =
                            format_cfg_attrs(*type_nodes, module_mask, Default::default());
                        for impl_block in [
                            format!(
                                "impl ::core::ops::BitOr<{name}> for {name} {{\n\
                                 \x20   type Output = Self;\n\
                                 \x20   #[inline]\n\
                                 \x20   fn bitor(self, other: Self) -> Self {{ Self(self.0 | other.0) }}\n\
                                 }}"
                            ),
                            format!(
                                "impl ::core::ops::BitOrAssign for {name} {{\n\
                                 \x20   #[inline]\n\
                                 \x20   fn bitor_assign(&mut self, rhs: Self) {{ self.0 |= rhs.0; }}\n\
                                 }}"
                            ),
                            format!(
                                "impl ::core::ops::BitAnd<{name}> for {name} {{\n\
                                 \x20   type Output = Self;\n\
                                 \x20   #[inline]\n\
                                 \x20   fn bitand(self, other: Self) -> Self {{ Self(self.0 & other.0) }}\n\
                                 }}"
                            ),
                            format!(
                                "impl ::core::ops::BitAndAssign for {name} {{\n\
                                 \x20   #[inline]\n\
                                 \x20   fn bitand_assign(&mut self, rhs: Self) {{ self.0 &= rhs.0; }}\n\
                                 }}"
                            ),
                        ] {
                            for attr in &impl_cfgs {
                                lines.push(attr.clone());
                            }
                            lines.push(impl_block);
                        }
                        body_items.push(lines.join("\n"));
                    }
                }
            }
        }

        // Also harvest cudarc's own `impl E { pub const ALIAS: E = Self::VARIANT; }`
        // associated consts (e.g. `CU_MEM_LOCATION_TYPE_NONE`, error aliases).
        self.collect_cudarc_impl_consts(spec, &cu_mod, variant_impls);

        let mut code = format!(
            "// AUTOGENERATED by bindings_generator --compat-cudarc for `{}::sys`. Do not edit.\n\n",
            spec.cudarc_mod
        );
        for item in body_items {
            code.push_str(&item);
            code.push('\n');
        }
        Ok(FfiModuleOutput { code, rows })
    }

    #[allow(clippy::too_many_arguments)]
    fn classify_item(
        &self,
        spec: &CompatModuleSpec,
        cu_mod: &str,
        cu_def_mod: &str,
        name: &str,
        cu_def: &ScannedItem,
        hip_primary_sys: &str,
        module_mask: NodeMask,
        mod_translations: &[&Translation],
    ) -> Result<ItemPlan> {
        // 1. Hand-written adapter declared in `<m>/sys.rs` (e.g. `cutensorGetCudartVersion`).
        if let Some(ad) = self
            .adapters
            .iter()
            .find(|a| a.module == spec.cudarc_mod && a.tier == "sys" && a.item == name)
        {
            return Ok(ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::Adapted,
                reason: ad.reason.to_string(),
                nodes_summary: module_mask.describe(module_mask),
                emit_alias: false,
                emission: Emission::None,
                referenced_cu_types: vec![],
                hip_sig_raw: None,
            });
        }

        // 2. Version constants are never provided.
        if cu_def.kind == ItemKind::Const && NameMap::is_version_constant(name) {
            return Ok(ItemPlan::missing(
                cu_def.kind,
                "version constant not provided",
            ));
        }

        // 2b. Explicitly denylisted non-goal, deprecated-stub, or semantic-trap FFI items.
        if let Some(reason) =
            NameMap::denylisted_ffi_reason(spec.cudarc_mod, name, cu_def.kind == ItemKind::Fn)
        {
            return Ok(ItemPlan::missing(cu_def.kind, reason));
        }

        // 3. Translation table entry (e.g. `CUdeviceptr`).
        if let Some(entry) = find_in_slice(self.translations, spec.cudarc_mod, name) {
            return Ok(ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::Translated,
                reason: format!(
                    "translated via `{}` (`{}` ↔ `{hip_primary_sys}::{}`)",
                    entry.shape.label(),
                    entry.cudarc,
                    entry.hip
                ),
                nodes_summary: module_mask.describe(module_mask),
                emit_alias: false,
                emission: Emission::TranslatedType {
                    entry: *entry,
                    hip_sys_mod: hip_primary_sys.to_string(),
                },
                referenced_cu_types: vec![],
                hip_sig_raw: None,
            });
        }

        let (hip_name, _rule) = self
            .names
            .map_ffi(spec.cudarc_mod, name, spec.hipify_domains);

        // 4. Primitive typedef override (e.g. `cusolver_int_t` -> `c_int`).
        if cu_def.kind == ItemKind::Type
            && let Some(prim) = canonical_primitive(&hip_name)
        {
            return Ok(ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::Aliased,
                reason: format!("primitive alias `= {prim}`"),
                nodes_summary: module_mask.describe(module_mask),
                emit_alias: false,
                emission: Emission::PrimitiveAlias {
                    prim: prim.to_string(),
                },
                referenced_cu_types: vec![],
                hip_sig_raw: None,
            });
        }

        // 5. Rebuilt flag enum (`flags-as-consts` / `flags-subset`).
        if cu_def.kind == ItemKind::Enum
            && let Some(fp) = self.flag_prims.get(&(cu_mod.to_string(), name.to_string()))
            && self.hiprc.lookup(&hip_name, spec.hip_sys_search).is_none()
        {
            if !fp.value_mismatches.is_empty() {
                return Ok(ItemPlan::shape_differs(
                    cu_def.kind,
                    format!("flag values differ: {}", fp.value_mismatches.join("; ")),
                    None,
                ));
            }
            let variants: BTreeMap<String, (String, String, NodeMask)> = fp
                .variants
                .iter()
                .map(|(v, (hm, hc, _, vn))| (v.clone(), (hm.clone(), hc.clone(), *vn)))
                .collect();
            let note = if fp.all_variants_mapped {
                format!(
                    "rebuilt `#[repr({})]` enum from {}/{} hiprc consts",
                    fp.prim,
                    variants.len(),
                    cu_def.fields.len()
                )
            } else {
                format!(
                    "rebuilt `#[repr({})]` enum from {}/{} hiprc consts (subset)",
                    fp.prim,
                    variants.len(),
                    cu_def.fields.len()
                )
            };
            return Ok(ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::RebuiltFlagType,
                reason: note,
                nodes_summary: fp
                    .variants
                    .values()
                    .fold(NodeMask::EMPTY, |acc, (_, _, _, n)| acc.union(*n))
                    .describe(module_mask),
                emit_alias: false,
                emission: Emission::RebuiltFlagEnum {
                    prim: fp.prim.clone(),
                    variants,
                },
                referenced_cu_types: vec![],
                hip_sig_raw: None,
            });
        }

        // 6. Look up mapped name in hiprc.
        let hip_found = self.hiprc.lookup(&hip_name, spec.hip_sys_search);

        // 6a. Constant mapped to a hiprc const or enum variant (constants mapped by name).
        if cu_def.kind == ItemKind::Const {
            return Ok(self.classify_const(spec, cu_def, &hip_name, hip_found, module_mask));
        }

        let Some((hip_mod, hip_defs)) = hip_found else {
            return Ok(ItemPlan::missing(
                cu_def.kind,
                format!("no HIP counterpart (`{hip_name}` absent)"),
            ));
        };
        let hip_union_nodes = union_nodes(&hip_defs);
        let hip_extra = intersect_extra(&hip_defs);
        let nodes_summary = hip_union_nodes.describe(module_mask);

        // 7. Functions (including translated wrappers for `TRANSLATIONS`).
        if cu_def.kind == ItemKind::Fn {
            return self.classify_fn(
                spec,
                cu_mod,
                name,
                cu_def,
                &hip_mod,
                &hip_name,
                &hip_defs,
                module_mask,
                mod_translations,
            );
        }

        // 8. Types: resolve base definitions on both sides.
        let Some((cu_base_mod, cu_base_defs)) = self.cudarc.base(cu_def_mod, name) else {
            return Ok(ItemPlan::missing(cu_def.kind, "unresolved cudarc type"));
        };
        let Some((hip_base_mod, hip_base_defs)) = self.hiprc.base(&hip_mod, &hip_name) else {
            return Ok(ItemPlan::missing(cu_def.kind, "unresolved hiprc type"));
        };
        let cu_base = newest_def(&cu_base_defs).unwrap();
        let hip_base = newest_def(&hip_base_defs).unwrap();
        let base_nodes = union_nodes(&hip_base_defs);

        // 8a. Bitfield newtype in cudarc (`struct Foo(pub c_uint)` + `BitOr`).
        let (cu_is_bf, cu_bf_consts) = self.cudarc.bitfield_info(&cu_base_mod, &cu_base.name);
        let (hip_is_bf, hip_bf_consts) = self.hiprc.bitfield_info(&hip_base_mod, &hip_base.name);

        if cu_is_bf && hip_base.kind == ItemKind::Enum {
            // Rebuild cudarc's bitfield newtype struct (`CUgraphInstantiate_flags`)
            // over hiprc's enum variants.
            let mut hip_vmap: BTreeMap<String, NodeMask> = BTreeMap::new();
            for hdef in &hip_base_defs {
                for (vn, _, vnodes) in &hdef.fields {
                    let e = hip_vmap.entry(vn.clone()).or_insert(NodeMask::EMPTY);
                    *e = e.union(*vnodes);
                }
            }
            let hip_vset: BTreeSet<String> = hip_vmap.keys().cloned().collect();
            let mut consts = Vec::new();
            for c in &cu_bf_consts {
                let hvn = self.names.map_variant(
                    spec.cudarc_mod,
                    &c.name,
                    spec.hipify_domains,
                    &hip_vset,
                );
                if let Some(hvn) = hvn.filter(|hvn| hvn != &c.name)
                    && let Some(&vnodes) = hip_vmap.get(&hvn)
                {
                    consts.push((
                        c.name.clone(),
                        format!("crate::{hip_base_mod}::{}::{hvn} as u32", hip_base.name),
                        vnodes,
                    ));
                }
            }
            consts.sort_by(|a, b| a.0.cmp(&b.0));
            consts.dedup_by(|a, b| a.0 == b.0);
            return Ok(ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::RebuiltFlagType,
                reason: format!(
                    "rebuilt bitfield newtype over `{hip_base_mod}::{}` ({}/{} flags)",
                    hip_base.name,
                    consts.len(),
                    cu_bf_consts.len()
                ),
                nodes_summary,
                emit_alias: false,
                emission: Emission::RebuiltBitfield {
                    inner_ty: "::core::ffi::c_uint".to_string(),
                    consts,
                    type_nodes: base_nodes,
                },
                referenced_cu_types: vec![],
                hip_sig_raw: None,
            });
        }

        if (cu_is_bf || cu_base.kind == ItemKind::Enum) && hip_is_bf {
            // Both sides (or cudarc enum -> hiprc bitfield, e.g.
            // `CUmemAllocationHandleType` / `cudaMemAllocationHandleType`) map to
            // hiprc's bitfield newtype struct with renamed associated consts.
            let mut hip_cmap: BTreeMap<String, NodeMask> = BTreeMap::new();
            for c in &hip_bf_consts {
                let e = hip_cmap.entry(c.name.clone()).or_insert(NodeMask::EMPTY);
                *e = e.union(c.nodes);
            }
            let hip_cset: BTreeSet<String> = hip_cmap.keys().cloned().collect();
            let cu_named: Vec<(String, String)> = if cu_is_bf {
                cu_bf_consts
                    .iter()
                    .map(|c| (c.name.clone(), c.value.clone()))
                    .collect()
            } else {
                cu_base
                    .fields
                    .iter()
                    .map(|(n, d, _)| (n.clone(), d.clone()))
                    .collect()
            };
            let existing = self
                .hip_existing_assoc
                .get(&(hip_base_mod.clone(), hip_base.name.clone()));
            let mut variants = Vec::new();
            let mut absent = 0usize;
            for (cn, cval) in &cu_named {
                let hcn =
                    self.names
                        .map_variant(spec.cudarc_mod, cn, spec.hipify_domains, &hip_cset);
                let is_absent = hcn.is_none();
                if let Some(hcn) = hcn.filter(|hcn| hcn != cn)
                    && let Some(&cnodes) = hip_cmap.get(&hcn)
                    && !existing.is_some_and(|s| s.contains(cn))
                {
                    variants.push(VariantConst {
                        cu_name: cn.clone(),
                        hip_variant: hcn,
                        nodes: cnodes,
                        cu_value: const_int(cval),
                    });
                } else if is_absent {
                    absent += 1;
                }
            }
            let status = if !variants.is_empty() {
                ParityStatus::RenamedVariant
            } else {
                ParityStatus::Aliased
            };
            let mut reason = format!("`{hip_mod}::{hip_name}`");
            if absent > 0 {
                reason.push_str(&format!(" ({absent} CUDA flags absent in HIP)"));
            }
            return Ok(ItemPlan {
                kind: cu_def.kind,
                status,
                reason,
                nodes_summary,
                emit_alias: true,
                emission: Emission::Alias {
                    hip_mod,
                    hip_name,
                    nodes: hip_union_nodes,
                    extra: hip_extra,
                    variants,
                    base_hip_mod: hip_base_mod,
                    base_hip_name: hip_base.name.clone(),
                    base_nodes,
                },
                referenced_cu_types: vec![],
                hip_sig_raw: None,
            });
        }

        // 8b. Enum <-> Enum.
        if cu_base.kind == ItemKind::Enum && hip_base.kind == ItemKind::Enum {
            return Ok(self.classify_enum(
                spec,
                cu_def,
                cu_base,
                &hip_mod,
                &hip_name,
                hip_union_nodes,
                hip_extra,
                &hip_base_mod,
                &hip_base_defs,
                base_nodes,
                nodes_summary,
            ));
        }

        // 8c. Struct/Union <-> Struct/Union.
        if matches!(cu_base.kind, ItemKind::Struct | ItemKind::Union)
            && cu_base.kind == hip_base.kind
        {
            return Ok(self.classify_struct(
                spec,
                cu_mod,
                cu_def,
                cu_base,
                &hip_mod,
                &hip_name,
                hip_union_nodes,
                hip_extra,
                &hip_base_mod,
                hip_base,
                base_nodes,
                nodes_summary,
                mod_translations,
            ));
        }

        // 8d. Type <-> Type.
        if cu_base.kind == ItemKind::Type && hip_base.kind == ItemKind::Type {
            return Ok(self.classify_type_alias(
                spec,
                cu_mod,
                &cu_base_mod,
                cu_def,
                cu_base,
                &hip_mod,
                &hip_name,
                hip_union_nodes,
                hip_extra,
                &hip_base_mod,
                hip_base,
                base_nodes,
                nodes_summary,
            ));
        }

        // 8e. Mismatched item kinds (e.g. `cutensorComputeDescriptor_t`: ptr typedef vs enum).
        Ok(ItemPlan {
            kind: cu_def.kind,
            status: ParityStatus::ShapeDiffers,
            reason: format!(
                "`{hip_mod}::{hip_name}`: cudarc {} vs hiprc {}",
                cu_base.kind.label(),
                hip_base.kind.label()
            ),
            nodes_summary,
            emit_alias: false,
            emission: Emission::Alias {
                hip_mod,
                hip_name,
                nodes: hip_union_nodes,
                extra: hip_extra,
                variants: vec![],
                base_hip_mod: hip_base_mod,
                base_hip_name: hip_base.name.clone(),
                base_nodes,
            },
            referenced_cu_types: vec![],
            hip_sig_raw: None,
        })
    }

    fn classify_const(
        &self,
        spec: &CompatModuleSpec,
        cu_def: &ScannedItem,
        hip_name: &str,
        hip_found: Option<(String, Vec<ScannedItem>)>,
        module_mask: NodeMask,
    ) -> ItemPlan {
        // Lossy HIPIFY collapses of denylisted names are withheld.
        if NameMap::is_denylisted_variant(&cu_def.name) {
            return ItemPlan::missing(
                ItemKind::Const,
                format!("withheld: HIPIFY maps to `{hip_name}`, which has a different meaning"),
            );
        }
        // An exact HIP spelling present in hiprc otherwise wins over HIPIFY's name.
        let exact = exact_variant_candidate(spec.cudarc_mod, &cu_def.name)
            .filter(|c| c != hip_name)
            .filter(|c| self.hiprc.lookup(c, spec.hip_sys_search).is_some());
        let exact_found = exact
            .as_deref()
            .and_then(|c| self.hiprc.lookup(c, spec.hip_sys_search));
        let (hip_name, hip_found) = match (exact.as_deref(), exact_found) {
            (Some(c), Some(found)) => (c, Some(found)),
            _ => (hip_name, hip_found),
        };

        // Constants are mapped by name; differing numeric values are noted.
        if let Some((hm, hdefs)) = hip_found
            && let Some(first) = newest_def(&hdefs)
            && first.kind == ItemKind::Const
        {
            let hnodes = union_nodes(&hdefs);
            let hextra = intersect_extra(&hdefs);
            let cval = parse_int(&cu_def.value);
            let hval = parse_int(&first.value);
            let mut reason = format!("`{hm}::{hip_name}`");
            if let (Some(a), Some(b)) = (cval, hval)
                && a != b
            {
                reason.push_str(&format!(" (value differs: CUDA={a}, HIP={b})"));
            } else if cval.is_none() && cu_def.value != first.value {
                reason.push_str(&format!(
                    " (value differs: CUDA=`{}`, HIP=`{}`)",
                    cu_def.value, first.value
                ));
            }
            return ItemPlan {
                kind: ItemKind::Const,
                status: ParityStatus::Aliased,
                reason,
                nodes_summary: hnodes.describe(module_mask),
                emit_alias: true,
                emission: Emission::Alias {
                    hip_mod: hm.clone(),
                    hip_name: hip_name.to_string(),
                    nodes: hnodes,
                    extra: hextra,
                    variants: vec![],
                    base_hip_mod: hm,
                    base_hip_name: hip_name.to_string(),
                    base_nodes: hnodes,
                },
                referenced_cu_types: vec![],
                hip_sig_raw: None,
            };
        }

        // Check whether hiprc exposes the constant as an enum variant.
        for &hm in spec.hip_sys_search {
            for ((m, ename), defs) in &self.hiprc.items {
                if m != hm {
                    continue;
                }
                for d in defs {
                    if d.kind != ItemKind::Enum {
                        continue;
                    }
                    if let Some((_, hdisc, vnodes)) =
                        d.fields.iter().find(|(vn, _, _)| vn == hip_name)
                    {
                        let mut reason = format!("`{hm}::{ename}::{hip_name}` (const-as-variant)");
                        if let (Some(a), Some(b)) = (parse_int(&cu_def.value), parse_int(hdisc))
                            && a != b
                        {
                            reason.push_str(&format!(" (value differs: CUDA={a}, HIP={b})"));
                        }
                        return ItemPlan {
                            kind: ItemKind::Const,
                            status: ParityStatus::Aliased,
                            reason,
                            nodes_summary: vnodes.describe(module_mask),
                            emit_alias: false,
                            emission: Emission::ConstAsVariant {
                                hip_mod: hm.to_string(),
                                hip_enum: ename.clone(),
                                hip_variant: hip_name.to_string(),
                                nodes: *vnodes,
                            },
                            referenced_cu_types: vec![],
                            hip_sig_raw: None,
                        };
                    }
                }
            }
        }

        ItemPlan::missing(
            ItemKind::Const,
            format!("no HIP const or variant (`{hip_name}` absent)"),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn classify_fn(
        &self,
        spec: &CompatModuleSpec,
        cu_mod: &str,
        name: &str,
        cu_def: &ScannedItem,
        hip_mod: &str,
        hip_name: &str,
        hip_defs: &[ScannedItem],
        module_mask: NodeMask,
        mod_translations: &[&Translation],
    ) -> Result<ItemPlan> {
        let Some(cu_sig) = &cu_def.fn_sig else {
            return Ok(ItemPlan::missing(ItemKind::Fn, "missing cudarc signature"));
        };
        let referenced_cu_types = self.extract_cu_type_refs_from_fn(cu_mod, cu_sig);

        // Evaluate every cfg-split hip definition of this function across ABI nodes.
        let mut exact_nodes = NodeMask::EMPTY;
        let mut near_nodes = NodeMask::EMPTY;
        let mut near_kinds: BTreeSet<&'static str> = BTreeSet::new();
        let mut translated_wrappers: Vec<(
            Translation,
            FnSig,
            Vec<ParamConv>,
            NodeMask,
            ExtraGates,
        )> = Vec::new();
        let mut diff_reasons: Vec<String> = Vec::new();
        let mut extra_all: Option<ExtraGates> = None;

        for hdef in hip_defs {
            if hdef.kind != ItemKind::Fn {
                continue;
            }
            let Some(hip_sig) = &hdef.fn_sig else {
                continue;
            };
            match self.compare_fn_sig(spec, cu_mod, cu_sig, hip_mod, hip_sig, mod_translations) {
                FnCmp::Identical => {
                    exact_nodes = exact_nodes.union(hdef.nodes);
                    extra_all = Some(match extra_all {
                        None => hdef.extra,
                        Some(e) => e.intersect(hdef.extra),
                    });
                }
                FnCmp::NearIdentical(kinds) => {
                    near_nodes = near_nodes.union(hdef.nodes);
                    near_kinds.extend(kinds);
                    extra_all = Some(match extra_all {
                        None => hdef.extra,
                        Some(e) => e.intersect(hdef.extra),
                    });
                }
                FnCmp::Translated { entry, convs } => {
                    translated_wrappers.push((
                        entry,
                        hip_sig.clone(),
                        convs,
                        hdef.nodes,
                        hdef.extra,
                    ));
                }
                FnCmp::Differs(why) => {
                    if !diff_reasons.contains(&why) {
                        diff_reasons.push(why);
                    }
                }
            }
        }

        // Translated functions take precedence (Rule T4: all or none).
        if !translated_wrappers.is_empty() {
            let mut merged: Vec<(Translation, FnSig, Vec<ParamConv>, NodeMask, ExtraGates)> =
                Vec::new();
            let mut total_nodes = NodeMask::EMPTY;
            for (entry, hsig, convs, nodes, extra) in translated_wrappers {
                total_nodes = total_nodes.union(nodes);
                if let Some(prev) = merged
                    .iter_mut()
                    .find(|(_, ps, pc, _, _)| ps.raw == hsig.raw && pc == &convs)
                {
                    prev.3 = prev.3.union(nodes);
                    prev.4 = prev.4.intersect(extra);
                } else {
                    merged.push((entry, hsig, convs, nodes, extra));
                }
            }
            let mut wrappers = Vec::new();
            let entry_name = merged[0].0.cudarc;
            for (entry, hsig, convs, nodes, extra) in merged {
                wrappers.push(emit_fn_wrapper(
                    &entry,
                    name,
                    hip_mod,
                    hip_name,
                    &hsig,
                    &convs,
                    nodes,
                    module_mask,
                    extra,
                ));
            }
            return Ok(ItemPlan {
                kind: ItemKind::Fn,
                status: ParityStatus::Translated,
                reason: format!("wrapper over `{hip_mod}::{hip_name}` translating `{entry_name}`"),
                nodes_summary: total_nodes.describe(module_mask),
                emit_alias: false,
                emission: Emission::TranslatedFns { wrappers },
                referenced_cu_types,
                hip_sig_raw: Some(
                    hip_defs
                        .iter()
                        .filter_map(|d| d.fn_sig.as_ref().map(|s| s.raw.clone()))
                        .collect::<Vec<_>>()
                        .join(" | "),
                ),
            });
        }

        let matched_nodes = exact_nodes.union(near_nodes);
        if !matched_nodes.is_empty() {
            let mut reason = format!("`{hip_mod}::{hip_name}`");
            if !near_kinds.is_empty() {
                let ks: Vec<&str> = near_kinds.into_iter().collect();
                reason.push_str(&format!(" (near-identical: {})", ks.join(", ")));
            }
            return Ok(ItemPlan {
                kind: ItemKind::Fn,
                status: ParityStatus::Aliased,
                reason,
                nodes_summary: matched_nodes.describe(module_mask),
                emit_alias: true,
                emission: Emission::Alias {
                    hip_mod: hip_mod.to_string(),
                    hip_name: hip_name.to_string(),
                    nodes: matched_nodes,
                    extra: extra_all.unwrap_or_default(),
                    variants: vec![],
                    base_hip_mod: hip_mod.to_string(),
                    base_hip_name: hip_name.to_string(),
                    base_nodes: matched_nodes,
                },
                referenced_cu_types,
                hip_sig_raw: Some(
                    hip_defs
                        .iter()
                        .filter_map(|d| d.fn_sig.as_ref().map(|s| s.raw.clone()))
                        .collect::<Vec<_>>()
                        .join(" | "),
                ),
            });
        }

        Ok(ItemPlan {
            kind: ItemKind::Fn,
            status: ParityStatus::SignatureDiffers,
            reason: format!("`{hip_mod}::{hip_name}`: {}", diff_reasons.join("; ")),
            nodes_summary: union_nodes(hip_defs).describe(module_mask),
            emit_alias: false,
            emission: Emission::None,
            referenced_cu_types: vec![],
            hip_sig_raw: None,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn classify_enum(
        &self,
        spec: &CompatModuleSpec,
        cu_def: &ScannedItem,
        cu_base: &ScannedItem,
        hip_mod: &str,
        hip_name: &str,
        hip_nodes: NodeMask,
        hip_extra: ExtraGates,
        hip_base_mod: &str,
        hip_base_defs: &[ScannedItem],
        base_nodes: NodeMask,
        nodes_summary: String,
    ) -> ItemPlan {
        // Union variants across every cfg-gated definition of this hiprc enum.
        let mut hip_variants: BTreeMap<String, (Option<i128>, NodeMask)> = BTreeMap::new();
        for hdef in hip_base_defs {
            for (vn, disc, vnodes) in &hdef.fields {
                let val = parse_int(disc);
                hip_variants
                    .entry(vn.clone())
                    .and_modify(|(v, m)| {
                        *m = m.union(*vnodes);
                        if v.is_none() {
                            *v = val;
                        }
                    })
                    .or_insert((val, *vnodes));
            }
        }
        let existing = self
            .hip_existing_assoc
            .get(&(hip_base_mod.to_string(), hip_base_defs[0].name.clone()));

        // Match each cudarc variant against every cfg-gated hip definition so
        // ABI nodes spelling the HIP variant differently each get their own const.
        let mut variants = Vec::new();
        let mut absent = 0usize;
        let mut val_diffs = Vec::new();
        for (cn, cdisc, _) in &cu_base.fields {
            let mut matched: BTreeMap<String, (Option<i128>, NodeMask)> = BTreeMap::new();
            for hdef in hip_base_defs {
                let def_set: BTreeSet<String> =
                    hdef.fields.iter().map(|(vn, _, _)| vn.clone()).collect();
                let Some(hvn) =
                    self.names
                        .map_variant(spec.cudarc_mod, cn, spec.hipify_domains, &def_set)
                else {
                    continue;
                };
                if let Some((_, disc, vnodes)) = hdef.fields.iter().find(|(vn, _, _)| *vn == hvn) {
                    let e = matched.entry(hvn).or_insert((None, NodeMask::EMPTY));
                    e.1 = e.1.union(*vnodes);
                    e.0 = e.0.or_else(|| parse_int(disc));
                }
            }
            if matched.is_empty() {
                absent += 1;
                continue;
            }
            for (hvn, (hval, vnodes)) in &matched {
                if cn != hvn && !existing.is_some_and(|s| s.contains(cn)) {
                    variants.push(VariantConst {
                        cu_name: cn.clone(),
                        hip_variant: hvn.clone(),
                        nodes: *vnodes,
                        cu_value: parse_int(cdisc),
                    });
                }
                if let (Some(a), Some(b)) = (parse_int(cdisc), *hval)
                    && a != b
                {
                    val_diffs.push(format!("{cn}={a} vs {hvn}={b}"));
                }
            }
        }

        let status = if !variants.is_empty() {
            ParityStatus::RenamedVariant
        } else {
            ParityStatus::Aliased
        };
        let mut notes = Vec::new();
        if !variants.is_empty() {
            let renamed: BTreeSet<&str> = variants.iter().map(|v| v.cu_name.as_str()).collect();
            notes.push(format!("{} renamed", renamed.len()));
        }
        if absent > 0 {
            notes.push(format!("{absent} CUDA variants absent"));
        }
        if !val_diffs.is_empty() {
            let preview: Vec<&str> = val_diffs.iter().take(4).map(String::as_str).collect();
            let suffix = if val_diffs.len() > 4 {
                format!(", +{} more", val_diffs.len() - 4)
            } else {
                String::new()
            };
            notes.push(format!("values differ: {}{suffix}", preview.join(", ")));
        }
        let reason = if notes.is_empty() {
            format!("`{hip_mod}::{hip_name}`")
        } else {
            format!("`{hip_mod}::{hip_name}` ({})", notes.join("; "))
        };
        ItemPlan {
            kind: cu_def.kind,
            status,
            reason,
            nodes_summary,
            emit_alias: true,
            emission: Emission::Alias {
                hip_mod: hip_mod.to_string(),
                hip_name: hip_name.to_string(),
                nodes: hip_nodes,
                extra: hip_extra,
                variants,
                base_hip_mod: hip_base_mod.to_string(),
                base_hip_name: hip_base_defs[0].name.clone(),
                base_nodes,
            },
            referenced_cu_types: vec![],
            hip_sig_raw: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn classify_struct(
        &self,
        spec: &CompatModuleSpec,
        cu_mod: &str,
        cu_def: &ScannedItem,
        cu_base: &ScannedItem,
        hip_mod: &str,
        hip_name: &str,
        hip_nodes: NodeMask,
        hip_extra: ExtraGates,
        hip_base_mod: &str,
        hip_base: &ScannedItem,
        base_nodes: NodeMask,
        nodes_summary: String,
        mod_translations: &[&Translation],
    ) -> ItemPlan {
        let refs = self.extract_cu_type_refs_from_fields(cu_mod, &cu_base.fields);

        if cu_base.is_opaque && hip_base.is_opaque {
            return ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::Aliased,
                reason: format!("`{hip_mod}::{hip_name}` (opaque)"),
                nodes_summary,
                emit_alias: true,
                emission: Emission::Alias {
                    hip_mod: hip_mod.to_string(),
                    hip_name: hip_name.to_string(),
                    nodes: hip_nodes,
                    extra: hip_extra,
                    variants: vec![],
                    base_hip_mod: hip_base_mod.to_string(),
                    base_hip_name: hip_base.name.clone(),
                    base_nodes,
                },
                referenced_cu_types: refs,
                hip_sig_raw: None,
            };
        }
        if cu_base.is_opaque != hip_base.is_opaque {
            return ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::ShapeDiffers,
                reason: format!(
                    "`{hip_mod}::{hip_name}` ({} is opaque)",
                    if cu_base.is_opaque { "cudarc" } else { "hiprc" }
                ),
                nodes_summary,
                emit_alias: false,
                emission: Emission::Alias {
                    hip_mod: hip_mod.to_string(),
                    hip_name: hip_name.to_string(),
                    nodes: hip_nodes,
                    extra: hip_extra,
                    variants: vec![],
                    base_hip_mod: hip_base_mod.to_string(),
                    base_hip_name: hip_base.name.clone(),
                    base_nodes,
                },
                referenced_cu_types: refs,
                hip_sig_raw: None,
            };
        }

        // Rule T4: structs referencing a translated type (directly or through
        // nested anonymous bindgen records) stay aliases and are reported as
        // `shape-differs`.
        let mut translated_fields = Vec::new();
        for tr in mod_translations {
            let mut paths = Vec::new();
            self.collect_translated_fields(cu_mod, &cu_base.fields, tr.cudarc, "", 3, &mut paths);
            translated_fields.extend(
                paths
                    .into_iter()
                    .map(|p| (p, tr.cudarc.to_string(), tr.hip.to_string())),
            );
        }
        if !translated_fields.is_empty() {
            let fnames: Vec<String> = translated_fields
                .iter()
                .map(|(f, _, _)| f.clone())
                .collect();
            let (_, cu_t, hip_t) = &translated_fields[0];
            return ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::ShapeDiffers,
                reason: format!(
                    "aliased to `{hip_mod}::{hip_name}`; fields [{}] keep `{hip_t}` pointer instead of translated `{cu_t}`",
                    fnames.join(", ")
                ),
                nodes_summary,
                emit_alias: true,
                emission: Emission::Alias {
                    hip_mod: hip_mod.to_string(),
                    hip_name: hip_name.to_string(),
                    nodes: hip_nodes,
                    extra: hip_extra,
                    variants: vec![],
                    base_hip_mod: hip_base_mod.to_string(),
                    base_hip_name: hip_base.name.clone(),
                    base_nodes,
                },
                referenced_cu_types: refs,
                hip_sig_raw: None,
            };
        }

        let mut diffs = Vec::new();
        let mut near_kinds = BTreeSet::new();
        for (idx, ((cn, ct, _), (hn, ht, _))) in cu_base
            .fields
            .iter()
            .zip(hip_base.fields.iter())
            .enumerate()
        {
            if cn != hn {
                diffs.push(format!("f{idx} {cn} vs {hn}"));
                continue;
            }
            let ctoks = self.canon_cu_type(spec, cu_mod, ct);
            let htoks = self.canon_hip_type(spec, hip_base_mod, ht);
            if ctoks != htoks {
                if let Some(why) = near_equiv(&ctoks, &htoks) {
                    near_kinds.insert(why);
                } else {
                    diffs.push(format!("f{idx}:{cn} differs"));
                }
            }
        }
        if cu_base.fields.len() != hip_base.fields.len() {
            diffs.push(format!(
                "field count cu={} hip={}",
                cu_base.fields.len(),
                hip_base.fields.len()
            ));
        }

        if diffs.is_empty() {
            let reason = if near_kinds.is_empty() {
                format!("`{hip_mod}::{hip_name}`")
            } else {
                let ks: Vec<&str> = near_kinds.into_iter().collect();
                format!(
                    "`{hip_mod}::{hip_name}` (near-identical: {})",
                    ks.join(", ")
                )
            };
            return ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::Aliased,
                reason,
                nodes_summary,
                emit_alias: true,
                emission: Emission::Alias {
                    hip_mod: hip_mod.to_string(),
                    hip_name: hip_name.to_string(),
                    nodes: hip_nodes,
                    extra: hip_extra,
                    variants: vec![],
                    base_hip_mod: hip_base_mod.to_string(),
                    base_hip_name: hip_base.name.clone(),
                    base_nodes,
                },
                referenced_cu_types: refs,
                hip_sig_raw: None,
            };
        }

        ItemPlan {
            kind: cu_def.kind,
            status: ParityStatus::ShapeDiffers,
            reason: format!("`{hip_mod}::{hip_name}`: {}", diffs.join("; ")),
            nodes_summary,
            emit_alias: false,
            emission: Emission::Alias {
                hip_mod: hip_mod.to_string(),
                hip_name: hip_name.to_string(),
                nodes: hip_nodes,
                extra: hip_extra,
                variants: vec![],
                base_hip_mod: hip_base_mod.to_string(),
                base_hip_name: hip_base.name.clone(),
                base_nodes,
            },
            referenced_cu_types: refs,
            hip_sig_raw: None,
        }
    }

    /// Collects cudarc field paths that mention `cu_type`, descending into
    /// nested anonymous `__bindgen_ty_*` / `__bindgen_id_*` records.
    fn collect_translated_fields(
        &self,
        cu_mod: &str,
        fields: &[(String, String, NodeMask)],
        cu_type: &str,
        prefix: &str,
        depth: usize,
        out: &mut Vec<String>,
    ) {
        for (fname, fty, _) in fields {
            let toks = tokenize_type(fty);
            let path = format!("{prefix}{fname}");
            if toks.iter().any(|t| t == cu_type) {
                out.push(path);
                continue;
            }
            if depth == 0 {
                continue;
            }
            for tok in &toks {
                if !(tok.contains("__bindgen_ty") || tok.contains("__bindgen_id")) {
                    continue;
                }
                let Some((_, defs)) = self.cudarc.base(cu_mod, tok) else {
                    continue;
                };
                if matches!(defs[0].kind, ItemKind::Struct | ItemKind::Union) {
                    self.collect_translated_fields(
                        cu_mod,
                        &defs[0].fields,
                        cu_type,
                        &format!("{path}."),
                        depth - 1,
                        out,
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn classify_type_alias(
        &self,
        spec: &CompatModuleSpec,
        cu_mod: &str,
        cu_base_mod: &str,
        cu_def: &ScannedItem,
        cu_base: &ScannedItem,
        hip_mod: &str,
        hip_name: &str,
        hip_nodes: NodeMask,
        hip_extra: ExtraGates,
        hip_base_mod: &str,
        hip_base: &ScannedItem,
        base_nodes: NodeMask,
        nodes_summary: String,
    ) -> ItemPlan {
        let co = is_opaque_handle(self.cudarc, cu_base_mod, &cu_base.ty);
        let ho = is_opaque_handle(self.hiprc, hip_base_mod, &hip_base.ty);
        if co && ho {
            return ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::Aliased,
                reason: format!("`{hip_mod}::{hip_name}` (opaque handle)"),
                nodes_summary,
                emit_alias: true,
                emission: Emission::Alias {
                    hip_mod: hip_mod.to_string(),
                    hip_name: hip_name.to_string(),
                    nodes: hip_nodes,
                    extra: hip_extra,
                    variants: vec![],
                    base_hip_mod: hip_base_mod.to_string(),
                    base_hip_name: hip_base.name.clone(),
                    base_nodes,
                },
                referenced_cu_types: vec![],
                hip_sig_raw: None,
            };
        }

        let ctoks = self.canon_cu_type(spec, cu_mod, &cu_base.ty);
        let htoks = self.canon_hip_type(spec, hip_base_mod, &hip_base.ty);
        if ctoks == htoks || fn_ptr_types_equal(&ctoks, &htoks) {
            return ItemPlan {
                kind: cu_def.kind,
                status: ParityStatus::Aliased,
                reason: format!("`{hip_mod}::{hip_name}`"),
                nodes_summary,
                emit_alias: true,
                emission: Emission::Alias {
                    hip_mod: hip_mod.to_string(),
                    hip_name: hip_name.to_string(),
                    nodes: hip_nodes,
                    extra: hip_extra,
                    variants: vec![],
                    base_hip_mod: hip_base_mod.to_string(),
                    base_hip_name: hip_base.name.clone(),
                    base_nodes,
                },
                referenced_cu_types: vec![],
                hip_sig_raw: None,
            };
        }

        ItemPlan {
            kind: cu_def.kind,
            status: ParityStatus::ShapeDiffers,
            reason: format!(
                "`{hip_mod}::{hip_name}`: cu `{}` vs hip `{}`",
                ctoks.join(" "),
                htoks.join(" ")
            ),
            nodes_summary,
            emit_alias: false,
            emission: Emission::Alias {
                hip_mod: hip_mod.to_string(),
                hip_name: hip_name.to_string(),
                nodes: hip_nodes,
                extra: hip_extra,
                variants: vec![],
                base_hip_mod: hip_base_mod.to_string(),
                base_hip_name: hip_base.name.clone(),
                base_nodes,
            },
            referenced_cu_types: vec![],
            hip_sig_raw: None,
        }
    }

    fn compare_fn_sig(
        &self,
        spec: &CompatModuleSpec,
        cu_mod: &str,
        cu_sig: &FnSig,
        hip_mod: &str,
        hip_sig: &FnSig,
        mod_translations: &[&Translation],
    ) -> FnCmp {
        if cu_sig.params.len() != hip_sig.params.len() {
            return FnCmp::Differs(format!(
                "arity cu={} hip={}",
                cu_sig.params.len(),
                hip_sig.params.len()
            ));
        }
        let mut convs = Vec::with_capacity(cu_sig.params.len());
        let mut used_translation: Option<Translation> = None;
        let mut near_kinds = BTreeSet::new();
        let mut diffs = Vec::new();

        for (idx, ((_, cty), (_, hty))) in
            cu_sig.params.iter().zip(hip_sig.params.iter()).enumerate()
        {
            if let Some((tr, conv)) = match_translated_param(cty, hty, mod_translations) {
                used_translation = Some(tr);
                convs.push(conv);
                continue;
            }
            convs.push(ParamConv::Pass);
            let ct = self.canon_cu_type(spec, cu_mod, cty);
            let ht = self.canon_hip_type(spec, hip_mod, hty);
            if ct == ht {
                continue;
            }
            if let Some(why) = near_equiv(&ct, &ht) {
                near_kinds.insert(why);
            } else {
                diffs.push(format!(
                    "arg{idx} cu[{}] hip[{}]",
                    ct.join(" "),
                    ht.join(" ")
                ));
            }
        }

        let cr = cu_sig
            .ret
            .as_deref()
            .map(|r| self.canon_cu_type(spec, cu_mod, r))
            .unwrap_or_default();
        let hr = hip_sig
            .ret
            .as_deref()
            .map(|r| self.canon_hip_type(spec, hip_mod, r))
            .unwrap_or_default();
        if cr != hr {
            if let Some(why) = near_equiv(&cr, &hr) {
                near_kinds.insert(why);
            } else {
                diffs.push(format!("ret cu[{}] hip[{}]", cr.join(" "), hr.join(" ")));
            }
        }

        if !diffs.is_empty() {
            return FnCmp::Differs(diffs.join("; "));
        }
        if let Some(entry) = used_translation {
            return FnCmp::Translated { entry, convs };
        }
        if !near_kinds.is_empty() {
            return FnCmp::NearIdentical(near_kinds);
        }
        FnCmp::Identical
    }

    fn canon_hip_type(&self, spec: &CompatModuleSpec, hip_mod: &str, ty: &str) -> Vec<String> {
        tokenize_type(ty)
            .into_iter()
            .map(|tok| self.canon_hip_tok(spec, hip_mod, &tok))
            .collect()
    }

    fn canon_hip_tok(&self, spec: &CompatModuleSpec, hip_mod: &str, tok: &str) -> String {
        if let Some(p) = canonical_primitive(tok) {
            return p.to_string();
        }
        if !is_ident(tok) || is_rust_keyword_or_prim(tok) {
            return tok.to_string();
        }
        let found = self
            .hiprc
            .resolve(hip_mod, tok)
            .or_else(|| self.hiprc.lookup(tok, spec.hip_sys_search));
        let Some((dm, defs)) = found else {
            return tok.to_string();
        };
        let Some((bm, bdefs)) = self.hiprc.base(&dm, &defs[0].name) else {
            return tok.to_string();
        };
        let bdef = &bdefs[0];
        if bdef.kind == ItemKind::Type {
            let btoks = tokenize_type(&bdef.ty);
            if btoks.len() == 1
                && let Some(p) = canonical_primitive(&btoks[0])
            {
                return p.to_string();
            }
        }
        format!("H:{bm}::{}", bdef.name)
    }

    fn canon_cu_type(&self, spec: &CompatModuleSpec, cu_mod: &str, ty: &str) -> Vec<String> {
        tokenize_type(ty)
            .into_iter()
            .map(|tok| self.canon_cu_tok(spec, cu_mod, &tok))
            .collect()
    }

    fn canon_cu_tok(&self, spec: &CompatModuleSpec, cu_mod: &str, tok: &str) -> String {
        if let Some(p) = canonical_primitive(tok) {
            return p.to_string();
        }
        if !is_ident(tok) || is_rust_keyword_or_prim(tok) {
            return tok.to_string();
        }
        let base_tok = self
            .cu_type_aliases
            .get(&(cu_mod.to_string(), tok.to_string()))
            .map(String::as_str)
            .unwrap_or(tok);
        if !self.cu_type_names.contains(base_tok) {
            return tok.to_string();
        }
        if let Some(fp) = self
            .flag_prims
            .get(&(cu_mod.to_string(), base_tok.to_string()))
        {
            return fp.prim.clone();
        }
        let (mapped, _) = self
            .names
            .map_ffi(spec.cudarc_mod, base_tok, spec.hipify_domains);
        if let Some(p) = canonical_primitive(&mapped) {
            return p.to_string();
        }
        if let Some((hm, _)) = self.hiprc.lookup(&mapped, spec.hip_sys_search) {
            return self.canon_hip_tok(spec, &hm, &mapped);
        }
        tok.to_string()
    }

    fn extract_cu_type_refs_from_fn(&self, cu_mod: &str, sig: &FnSig) -> Vec<String> {
        let mut refs = BTreeSet::new();
        for (_, ty) in &sig.params {
            for tok in tokenize_type(ty) {
                if self.cu_type_names.contains(&tok) {
                    refs.insert(tok);
                }
            }
        }
        if let Some(ret) = &sig.ret {
            for tok in tokenize_type(ret) {
                if self.cu_type_names.contains(&tok) {
                    refs.insert(tok);
                }
            }
        }
        // Also normalize alias names in this module.
        let mut out: Vec<String> = refs.into_iter().collect();
        let extra: Vec<String> = out
            .iter()
            .filter_map(|t| {
                self.cu_type_aliases
                    .get(&(cu_mod.to_string(), t.clone()))
                    .cloned()
            })
            .collect();
        out.extend(extra);
        out
    }

    fn extract_cu_type_refs_from_fields(
        &self,
        cu_mod: &str,
        fields: &[(String, String, NodeMask)],
    ) -> Vec<String> {
        let mut refs = BTreeSet::new();
        for (_, ty, _) in fields {
            for tok in tokenize_type(ty) {
                if self.cu_type_names.contains(&tok) {
                    refs.insert(tok.clone());
                    if let Some(b) = self.cu_type_aliases.get(&(cu_mod.to_string(), tok)) {
                        refs.insert(b.clone());
                    }
                }
            }
        }
        refs.into_iter().collect()
    }

    fn collect_cudarc_impl_consts(
        &self,
        spec: &CompatModuleSpec,
        cu_mod: &str,
        variant_impls: &mut BTreeMap<(String, String), VariantImplBlock>,
    ) {
        let Some(impls) = self.cudarc.impls.get(cu_mod) else {
            return;
        };
        for imp in impls {
            if imp.trait_ty.is_some() {
                continue;
            }
            let ctype = bare_type_ident(&imp.self_ty);
            let Some((_, cdefs)) = self.cudarc.base(cu_mod, ctype) else {
                continue;
            };
            if cdefs[0].kind != ItemKind::Enum {
                continue;
            }
            let (hn, _) = self
                .names
                .map_ffi(spec.cudarc_mod, ctype, spec.hipify_domains);
            let Some((hm, hdefs)) = self.hiprc.lookup(&hn, spec.hip_sys_search) else {
                continue;
            };
            let Some((hbm, hbdefs)) = self.hiprc.base(&hm, &hdefs[0].name) else {
                continue;
            };
            if hbdefs[0].kind != ItemKind::Enum {
                continue;
            }
            let mut hvmap: BTreeMap<String, NodeMask> = BTreeMap::new();
            for hd in &hbdefs {
                for (vn, _, vnodes) in &hd.fields {
                    let e = hvmap.entry(vn.clone()).or_insert(NodeMask::EMPTY);
                    *e = e.union(*vnodes);
                }
            }
            let hvset: BTreeSet<String> = hvmap.keys().cloned().collect();
            let existing = self
                .hip_existing_assoc
                .get(&(hbm.clone(), hbdefs[0].name.clone()));

            for c in &imp.assoc_consts {
                // Only handle `Self::VARIANT` or `Enum::VARIANT` aliases.
                let Some((_, cu_target_var)) = c.value.rsplit_once("::") else {
                    continue;
                };
                let cu_value = cdefs
                    .iter()
                    .find_map(|d| {
                        d.fields
                            .iter()
                            .find(|(vn, _, _)| vn == cu_target_var.trim())
                    })
                    .and_then(|(_, disc, _)| parse_int(disc));
                let hvar = self.names.map_variant(
                    spec.cudarc_mod,
                    cu_target_var.trim(),
                    spec.hipify_domains,
                    &hvset,
                );
                let Some(hvar) = hvar.filter(|hvar| hvar != &c.name) else {
                    continue;
                };
                let Some(&vnodes) = hvmap.get(&hvar) else {
                    continue;
                };
                if hvset.contains(&c.name) || existing.is_some_and(|s| s.contains(&c.name)) {
                    continue;
                }
                let hip_base_mask =
                    NodeMask::for_hip_module(hbm.split("::").next().unwrap_or(spec.hip_mod));
                let entry = variant_impls
                    .entry((hbm.clone(), hbdefs[0].name.clone()))
                    .or_insert_with(|| VariantImplBlock {
                        hip_module: hbm.clone(),
                        hip_type: hbdefs[0].name.clone(),
                        type_nodes: union_nodes(&hbdefs),
                        module_mask: hip_base_mask,
                        consts: BTreeMap::new(),
                    });
                entry
                    .consts
                    .entry((c.name.clone(), hvar.clone()))
                    .or_insert_with(|| VariantConst {
                        cu_name: c.name.clone(),
                        hip_variant: hvar,
                        nodes: vnodes,
                        cu_value,
                    });
            }
        }
    }
}

enum FnCmp {
    Identical,
    NearIdentical(BTreeSet<&'static str>),
    Translated {
        entry: Translation,
        convs: Vec<ParamConv>,
    },
    Differs(String),
}

enum Emission {
    None,
    PrimitiveAlias {
        prim: String,
    },
    TranslatedType {
        entry: Translation,
        hip_sys_mod: String,
    },
    TranslatedFns {
        wrappers: Vec<String>,
    },
    Alias {
        hip_mod: String,
        hip_name: String,
        nodes: NodeMask,
        extra: ExtraGates,
        variants: Vec<VariantConst>,
        base_hip_mod: String,
        base_hip_name: String,
        base_nodes: NodeMask,
    },
    ConstAsVariant {
        hip_mod: String,
        hip_enum: String,
        hip_variant: String,
        nodes: NodeMask,
    },
    RebuiltFlagEnum {
        prim: String,
        variants: BTreeMap<String, (String, String, NodeMask)>,
    },
    RebuiltBitfield {
        inner_ty: String,
        consts: Vec<(String, String, NodeMask)>,
        type_nodes: NodeMask,
    },
}

struct ItemPlan {
    kind: ItemKind,
    status: ParityStatus,
    reason: String,
    nodes_summary: String,
    emit_alias: bool,
    emission: Emission,
    referenced_cu_types: Vec<String>,
    hip_sig_raw: Option<String>,
}

impl ItemPlan {
    fn missing(kind: ItemKind, reason: impl Into<String>) -> Self {
        Self {
            kind,
            status: ParityStatus::Missing,
            reason: reason.into(),
            nodes_summary: "—".to_string(),
            emit_alias: false,
            emission: Emission::None,
            referenced_cu_types: vec![],
            hip_sig_raw: None,
        }
    }

    fn shape_differs(kind: ItemKind, reason: impl Into<String>, nodes: Option<String>) -> Self {
        Self {
            kind,
            status: ParityStatus::ShapeDiffers,
            reason: reason.into(),
            nodes_summary: nodes.unwrap_or_else(|| "—".to_string()),
            emit_alias: false,
            emission: Emission::None,
            referenced_cu_types: vec![],
            hip_sig_raw: None,
        }
    }

    fn should_emit(&self) -> bool {
        match &self.emission {
            Emission::None => false,
            Emission::Alias { .. } => self.emit_alias,
            _ => true,
        }
    }

    fn can_alias_on_shape_differs(&self) -> bool {
        matches!(self.emission, Emission::Alias { .. })
            && matches!(
                self.kind,
                ItemKind::Struct | ItemKind::Union | ItemKind::Type | ItemKind::Enum
            )
    }

    fn hip_sig_mentions_hip_type(&self, hip_type: &str) -> bool {
        self.hip_sig_raw
            .as_deref()
            .is_some_and(|s| tokenize_type(s).iter().any(|t| t == hip_type))
    }
}

/// Checks if a `(cudarc_param_ty, hip_param_ty)` pair corresponds to a
/// translation table entry (`CUdeviceptr` <-> `hipDeviceptr_t` or its expansion
/// `*mut c_void` / `*const c_void`).
fn match_translated_param(
    cu_ty: &str,
    hip_ty: &str,
    translations: &[&Translation],
) -> Option<(Translation, ParamConv)> {
    let ct = tokenize_type(cu_ty);
    let ht = tokenize_type(hip_ty);
    for &&tr in translations {
        let cu = tr.cudarc;
        let hip = tr.hip;
        // By value: `CUdeviceptr` <-> `hipDeviceptr_t` | `*mut c_void` | `*const c_void`.
        if ct.as_slice() == [cu] {
            if ht.as_slice() == [hip] || ht.as_slice() == ["*", "mut", "c_void"] {
                return Some((tr, ParamConv::IntToMutPtr));
            }
            if ht.as_slice() == ["*", "const", "c_void"] {
                return Some((tr, ParamConv::IntToConstPtr));
            }
        }
        // Out / array pointer: `*mut CUdeviceptr` <-> `*mut hipDeviceptr_t` | `*mut *mut c_void`.
        if ct.as_slice() == ["*", "mut", cu]
            && (ht.as_slice() == ["*", "mut", hip]
                || ht.as_slice() == ["*", "mut", "*", "mut", "c_void"])
        {
            return Some((tr, ParamConv::MutPtrCast));
        }
        // hiprc spells some out-params `void*` (e.g. `hipGraphMemFreeNodeGetParams`).
        if ct.as_slice() == ["*", "mut", cu] && ht.as_slice() == ["*", "mut", "c_void"] {
            return Some((tr, ParamConv::MutPtrCast));
        }
        // Const pointer: `*const CUdeviceptr` <-> `*const hipDeviceptr_t` | `*const *mut c_void`.
        if ct.as_slice() == ["*", "const", cu]
            && (ht.as_slice() == ["*", "const", hip]
                || ht.as_slice() == ["*", "const", "*", "mut", "c_void"]
                || ht.as_slice() == ["*", "const", "*", "const", "c_void"]
                || ht.as_slice() == ["*", "const", "c_void"])
        {
            return Some((tr, ParamConv::ConstPtrCast));
        }
    }
    None
}

fn newest_def(defs: &[ScannedItem]) -> Option<&ScannedItem> {
    defs.last()
}

fn union_nodes(defs: &[ScannedItem]) -> NodeMask {
    defs.iter()
        .fold(NodeMask::EMPTY, |acc, d| acc.union(d.nodes))
}

fn intersect_extra(defs: &[ScannedItem]) -> ExtraGates {
    let Some(first) = defs.first() else {
        return ExtraGates::default();
    };
    defs.iter()
        .skip(1)
        .fold(first.extra, |acc, d| acc.intersect(d.extra))
}

fn is_opaque_handle(surface: &CrateSurface, modpath: &str, ty: &str) -> bool {
    is_opaque_handle_inner(surface, modpath, ty, 0)
}

fn is_opaque_handle_inner(surface: &CrateSurface, modpath: &str, ty: &str, depth: usize) -> bool {
    let toks = tokenize_type(ty);
    if toks.len() == 1 && is_ident(&toks[0]) && depth < 8 {
        if let Some((dm, defs)) = surface.base(modpath, &toks[0]) {
            return defs.iter().any(|d| {
                d.kind == ItemKind::Type && is_opaque_handle_inner(surface, &dm, &d.ty, depth + 1)
            });
        }
        return false;
    }
    if toks.len() == 3 && toks[0] == "*" && matches!(toks[1].as_str(), "mut" | "const") {
        if toks[2] == "c_void" {
            return true;
        }
        if let Some((_, defs)) = surface.base(modpath, &toks[2])
            && defs
                .first()
                .is_some_and(|d| d.kind == ItemKind::Struct && d.is_opaque)
        {
            return true;
        }
    }
    false
}

/// Checks if two canonical token sequences are ABI-compatible in C (`const`
/// pointer difference or `T*` vs `void*`).
fn near_equiv(a: &[String], b: &[String]) -> Option<&'static str> {
    let sa = a.join(" ");
    let sb = b.join(" ");
    if sa == sb {
        return None;
    }
    if sa.replace("* const", "* mut") == sb.replace("* const", "* mut") {
        return Some("const");
    }
    if (sa.contains("c_void") || sb.contains("c_void")) && void_ptr_equiv(a, b) {
        return Some("void*");
    }
    None
}

/// Positional comparison where `* (const|mut) c_void` may stand for one
/// single-level pointer to a named type; every other token must match.
fn void_ptr_equiv(a: &[String], b: &[String]) -> bool {
    // Single-level pointer starting at `k`: `* (const|mut) <pointee>`.
    fn ptr_at(t: &[String], k: usize) -> Option<(&str, &str)> {
        (k + 2 < t.len()
            && t[k] == "*"
            && matches!(t[k + 1].as_str(), "const" | "mut")
            && t[k + 2] != "*")
            .then(|| (t[k + 1].as_str(), t[k + 2].as_str()))
    }
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] && a[i] != "*" {
            i += 1;
            j += 1;
            continue;
        }
        if let (Some((_, pa)), Some((_, pb))) = (ptr_at(a, i), ptr_at(b, j)) {
            if (pa == "c_void") != (pb == "c_void") || pa == pb {
                i += 3;
                j += 3;
                continue;
            }
            return false;
        }
        if a[i] == b[j] {
            i += 1;
            j += 1;
            continue;
        }
        return false;
    }
    i == a.len() && j == b.len()
}

/// Compares `Option<unsafe extern "C" fn(...)>` typedefs ignoring parameter names.
fn fn_ptr_types_equal(a: &[String], b: &[String]) -> bool {
    let strip = |toks: &[String]| -> Vec<String> {
        let mut out = Vec::new();
        let mut i = 0;
        let mut in_fn_args = false;
        let mut depth = 0usize;
        while i < toks.len() {
            if toks[i] == "fn" {
                out.push(toks[i].clone());
                i += 1;
                if i < toks.len() && toks[i] == "(" {
                    in_fn_args = true;
                    depth = 1;
                    out.push("(".to_string());
                    i += 1;
                }
                continue;
            }
            if in_fn_args {
                if toks[i] == "(" {
                    depth += 1;
                } else if toks[i] == ")" {
                    depth -= 1;
                    if depth == 0 {
                        in_fn_args = false;
                    }
                }
                // Drop `param_name :` inside `fn(...)` parameter list.
                if depth == 1 && i + 1 < toks.len() && toks[i + 1] == ":" && is_ident(&toks[i]) {
                    i += 2;
                    continue;
                }
                // Drop trailing comma before `)`.
                if depth == 1 && toks[i] == "," && i + 1 < toks.len() && toks[i + 1] == ")" {
                    i += 1;
                    continue;
                }
            }
            out.push(toks[i].clone());
            i += 1;
        }
        out
    };
    a.iter().any(|t| t == "fn") && b.iter().any(|t| t == "fn") && strip(a) == strip(b)
}

/// Tokenizes a Rust type string after stripping standard FFI/Option path prefixes.
pub fn tokenize_type(s: &str) -> Vec<String> {
    let cleaned = s
        .replace("::core::ffi::", "")
        .replace("::std::os::raw::", "")
        .replace("core::ffi::", "")
        .replace("std::os::raw::", "")
        .replace("::core::option::Option", "Option")
        .replace("::std::option::Option", "Option")
        .replace("core::option::Option", "Option")
        .replace("std::option::Option", "Option");
    let mut out = Vec::new();
    let chars: Vec<char> = cleaned.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch == '\'' {
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push("'_".to_string());
            continue;
        }
        if ch == '"' {
            let start = i;
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                i += 1;
            }
            if i < chars.len() {
                i += 1;
            }
            out.push(chars[start..i].iter().collect());
            continue;
        }
        if ch == ':' && i + 1 < chars.len() && chars[i + 1] == ':' {
            out.push("::".to_string());
            i += 2;
            continue;
        }
        if ch == '-' && i + 1 < chars.len() && chars[i + 1] == '>' {
            out.push("->".to_string());
            i += 2;
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push(chars[start..i].iter().collect());
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let raw: String = chars[start..i].iter().collect();
            out.push(raw.trim_end_matches("usize").to_string());
            continue;
        }
        out.push(ch.to_string());
        i += 1;
    }
    out
}

pub fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn parse_int(s: &str) -> Option<i128> {
    let mut s = s.trim();
    for suffix in [
        "i128", "u128", "i64", "u64", "i32", "u32", "i16", "u16", "i8", "u8", "usize", "isize",
    ] {
        if let Some(rest) = s.strip_suffix(suffix) {
            s = rest.trim();
            break;
        }
    }
    let s = s.replace('_', "");
    let s = s.trim();
    if let Some(neg) = s.strip_prefix('-') {
        return parse_uint(neg.trim()).map(|v| -(v as i128));
    }
    parse_uint(s).map(|v| v as i128)
}

/// Integer value of a cudarc const body: a literal or a newtype wrapper `T(<literal>)`.
fn const_int(value: &str) -> Option<i128> {
    let v = value.trim();
    let inner = match (v.find('('), v.ends_with(')')) {
        (Some(open), true) => v[open + 1..v.len() - 1].trim(),
        _ => v,
    };
    parse_int(inner)
}

fn parse_uint(s: &str) -> Option<u128> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u128::from_str_radix(hex, 16).ok()
    } else if let Some(bin) = s.strip_prefix("0b").or_else(|| s.strip_prefix("0B")) {
        u128::from_str_radix(bin, 2).ok()
    } else {
        s.parse::<u128>().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_handle_follows_type_alias_chains() {
        let dir =
            std::env::temp_dir().join(format!("hiprc-opaque-handle-alias-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub mod hip {
    pub mod sys {
        pub struct hipDevResourceDesc_st { _unused: [u8; 0] }
        pub type hipDevResourceDesc = *mut hipDevResourceDesc_st;
        pub type hipDevResourceDesc_t = hipDevResourceDesc;
    }
}
"#,
        )
        .unwrap();
        let surface = CrateSurface::scan_hiprc(&dir.join("src")).unwrap();
        assert!(is_opaque_handle(
            &surface,
            "hip::sys",
            "hipDevResourceDesc_t"
        ));
        assert!(is_opaque_handle(&surface, "hip::sys", "hipDevResourceDesc"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn toks(s: &[&str]) -> Vec<String> {
        s.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn void_pointer_equivalence_is_positional() {
        assert_eq!(
            near_equiv(&toks(&["*", "mut", "c_void"]), &toks(&["*", "mut", "Foo"])),
            Some("void*")
        );
        assert_eq!(
            near_equiv(
                &toks(&["*", "const", "Foo"]),
                &toks(&["*", "mut", "c_void"])
            ),
            Some("void*")
        );
        // A `void*` elsewhere no longer hides a differing pointee.
        let a = toks(&["fn", "(", "*", "mut", "A", ",", "*", "mut", "c_void", ")"]);
        let b = toks(&["fn", "(", "*", "mut", "B", ",", "*", "mut", "c_void", ")"]);
        let c = toks(&[
            "fn", "(", "*", "mut", "c_void", ",", "*", "mut", "c_void", ")",
        ]);
        assert_eq!(near_equiv(&a, &b), None);
        assert_eq!(near_equiv(&a, &c), Some("void*"));
        // Integers are never pointers.
        assert_eq!(
            near_equiv(&toks(&["usize"]), &toks(&["*", "mut", "c_void"])),
            None
        );
    }
}
