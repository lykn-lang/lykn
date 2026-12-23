//! TypeScript declarations for the verified producer route.
use std::collections::{BTreeSet, HashSet};

use crate::analysis::{AnalyzedUnit, ResolvedType};
use crate::codegen::names::to_js_identifier;

use super::ts_string_literal;

fn collect_slots(ty: &ResolvedType, slots: &mut BTreeSet<usize>) {
    match ty {
        ResolvedType::Parameter { slot, .. } => {
            slots.insert(*slot);
        }
        ResolvedType::Application { arguments, .. } => {
            for argument in arguments {
                collect_slots(argument, slots);
            }
        }
        ResolvedType::Builtin(_) | ResolvedType::MonomorphicOwner(_) => {}
    }
}

fn render_type(
    unit: &AnalyzedUnit,
    ty: &ResolvedType,
    binders: &[String],
) -> Result<String, String> {
    Ok(match ty {
        ResolvedType::Builtin(builtin) => builtin.as_typescript().into(),
        ResolvedType::Parameter { slot, .. } => {
            binders.get(*slot).ok_or("invalid parameter slot")?.clone()
        }
        ResolvedType::MonomorphicOwner(id) => {
            to_js_identifier(unit.resolved_owner_name(id).ok_or("unknown owner")?)
        }
        ResolvedType::Application { owner, arguments } => {
            let name = to_js_identifier(
                unit.resolved_owner_name(owner)
                    .ok_or("unknown applied owner")?,
            );
            let args = arguments
                .iter()
                .map(|arg| render_type(unit, arg, binders))
                .collect::<Result<Vec<_>, _>>()?;
            format!("{name}<{}>", args.join(", "))
        }
    })
}

fn generic(names: &[String]) -> String {
    if names.is_empty() {
        String::new()
    } else {
        format!("<{}>", names.join(", "))
    }
}

/// Render every owner from resolved field identities. The singleton has no
/// free type variables, and constructor generics include only used slots.
pub(super) fn emit_type(
    unit: &AnalyzedUnit,
    ordinal: usize,
    brand: &str,
    token: &str,
    aliases: &[String],
    public: bool,
    declare_brand: bool,
) -> Result<String, String> {
    let decl = unit
        .declared_type_at(ordinal)
        .ok_or("missing declaration")?;
    let owner = to_js_identifier(decl.name);
    let frozen = unit.frozen_outer_type_at(ordinal);
    let mut occupied = HashSet::new();
    for i in 0..unit.forms().len() {
        if let Some(other) = unit.declared_type_at(i) {
            occupied.insert(to_js_identifier(other.name));
        }
    }
    occupied.insert(brand.to_owned());
    occupied.insert(token.to_owned());
    occupied.extend(aliases.iter().cloned());
    let binders = decl
        .parameters
        .iter()
        .enumerate()
        .map(|(slot, _)| {
            let mut name = format!("__lykn_T{slot}");
            while !occupied.insert(name.clone()) {
                name.push('_');
            }
            name
        })
        .collect::<Vec<_>>();
    let mut out = String::new();
    if declare_brand {
        out.push_str(&format!("declare const {brand}: unique symbol;\n"));
    }
    out.push_str(&format!(
        "{}declare const {token}: unique symbol;\n",
        if public { "export " } else { "" }
    ));
    let mut variants = Vec::new();
    let mut members = Vec::new();
    for (case_index, case) in decl.constructors.iter().enumerate() {
        let tag = to_js_identifier(&case.name);
        let mut slots = BTreeSet::new();
        let mut fields = Vec::new();
        let mut args = Vec::new();
        for field in &case.fields {
            let ty = unit
                .resolved_field_type(ordinal, &case.name, &field.name)
                .ok_or("missing resolved field")?;
            collect_slots(ty, &mut slots);
            let ty = render_type(unit, ty, &binders)?;
            let name = to_js_identifier(&field.name);
            fields.push(format!(
                "{}[{}]: {ty}",
                if frozen { "readonly " } else { "" },
                ts_string_literal(&name)
            ));
            args.push(format!("{name}: {ty}"));
        }
        let mut properties = vec![
            format!("readonly tag: {}", ts_string_literal(&tag)),
            format!("readonly [{brand}]: typeof {token}"),
        ];
        properties.extend(fields);
        let shape = format!("{{ {} }}", properties.join("; "));
        if public {
            let alias = aliases.get(case_index).ok_or("missing variant alias")?;
            let used = slots
                .iter()
                .map(|slot| binders.get(*slot).cloned().ok_or("invalid parameter slot"))
                .collect::<Result<Vec<_>, _>>()?;
            let params = generic(&used);
            out.push_str(&format!("type {alias}{params} = {shape};\n"));
            variants.push(format!("{alias}{params}"));
            let abi = format!(
                "__lykn_adt_{}_case_{owner}_{tag}",
                if frozen { "v2" } else { "v1" }
            );
            if case.fields.is_empty() {
                out.push_str(&format!("export declare const {abi}: {alias};\n"));
            } else {
                out.push_str(&format!(
                    "export declare function {abi}{params}({}): {alias}{params};\n",
                    args.join(", ")
                ));
            }
            members.push(format!(
                "readonly [{}]: typeof {abi}",
                ts_string_literal(&tag)
            ));
        } else {
            variants.push(shape);
        }
    }
    out.push_str(&format!(
        "{}type {owner}{} = {};\n",
        if public { "export " } else { "" },
        generic(&binders),
        variants.join(" | ")
    ));
    if public {
        out.push_str(&format!(
            "export declare const {owner}: {{ {}; }};\n",
            members.join("; ")
        ));
    }
    Ok(out)
}
