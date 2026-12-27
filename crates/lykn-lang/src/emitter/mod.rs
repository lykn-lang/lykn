//! Kernel emitter — transforms typed surface AST to kernel S-expression forms.
//!
//! The emitter is the final compilation stage in the Rust pipeline. It takes
//! classified `SurfaceForm` nodes and produces kernel `SExpr` nodes that the
//! JS kernel compiler can then lower to JavaScript.

pub mod context;
pub mod contracts;
pub mod dts;
pub mod forms;
pub mod gensym;
pub mod json;
mod runtime_names;
mod source_names;
pub mod type_checks;

use crate::analysis::AnalyzedUnit;
use crate::ast::sexpr::SExpr;

use context::EmitterContext;
use forms::{emit_form_raw_checked, finalize_completion_value_markers};
use json::emit_module_json;

fn rewrite_interface_import(
    form: &crate::ast::surface::SurfaceForm,
    imported: &[(String, String, crate::type_interfaces::Export, usize)],
) -> Option<SExpr> {
    use crate::ast::surface::SurfaceForm;
    let SurfaceForm::KernelPassthrough {
        raw: SExpr::List { values, span, .. },
        ..
    } = form
    else {
        return None;
    };
    if values.first().and_then(SExpr::as_form_head) != Some("import") {
        return None;
    }
    let mut rewritten = values.clone();
    let mut changed = false;
    for part in rewritten.iter_mut().skip(2) {
        let SExpr::List { values: specs, .. } = part else {
            continue;
        };
        for spec in specs {
            let local = spec
                .as_list()
                .and_then(|alias| alias.get(2))
                .unwrap_or(spec);
            let Some(name) = local.as_atom() else {
                continue;
            };
            let Some((_, _, export, _)) = imported.iter().find(|(local, _, _, _)| local == name)
            else {
                continue;
            };
            *spec = forms::list(vec![
                forms::atom("alias"),
                forms::atom(&export.namespace_export),
                local.clone(),
            ]);
            changed = true;
        }
    }
    changed.then_some(SExpr::List {
        origin: None,
        values: rewritten,
        span: *span,
    })
}

/// Emit a successfully analyzed unit to kernel `SExpr` nodes.
///
/// Each surface form may produce one or more kernel forms. `emit` preserves
/// their order after one borrowed reservation pass over every source
/// form in this owned unit, so generated names are protected from typed and
/// reconstructed names in later siblings as well as names in the current form.
/// The helper namespace belongs to this invocation and is not shared globally.
///
/// When `strip_assertions` is `true`, type-check
/// assertions and contract checks are omitted from the output.
///
/// # Errors
///
/// Returns a classification, code-generation, or host-reference error when a
/// whole-module stage fails.
pub fn emit(
    unit: &AnalyzedUnit,
    strip_assertions: bool,
) -> Result<Vec<SExpr>, crate::error::LyknError> {
    let forms = unit.forms();
    let registry = unit.type_registry();
    let mut ctx = EmitterContext::new(strip_assertions);
    ctx.fp_calls = unit.fp_calls().clone();
    for form in forms {
        source_names::reserve_form_names(form, &mut ctx.gensym);
    }
    let mut fp_names = ctx.fp_calls.values().flatten().cloned().collect::<Vec<_>>();
    fp_names.sort();
    fp_names.dedup();
    let mut fp_bindings = Vec::new();
    for name in fp_names {
        let capture = ctx.gensym.next("fp_implementation");
        fp_bindings.push(forms::list(vec![
            forms::atom("const"),
            forms::atom(&capture),
            forms::atom(&name),
        ]));
        ctx.fp_captures.insert(name, capture);
    }
    let mut owner_tokens = std::collections::HashMap::<usize, String>::new();
    let mut interface_imports = Vec::new();
    let imported_interfaces = unit.imported_adt_bindings();
    let mut interface_exports = Vec::new();
    let mut imported_bindings = Vec::new();
    let mut imported_cases =
        std::collections::HashMap::<(usize, String), Vec<(String, String)>>::new();
    for (local, specifier, export, ordinal) in imported_interfaces.iter().cloned() {
        let token = ctx.gensym.next("adt_import_owner");
        owner_tokens.entry(ordinal).or_insert_with(|| token.clone());
        let mut specs = vec![forms::list(vec![
            forms::atom("alias"),
            forms::atom(&export.owner_token_export),
            forms::atom(&token),
        ])];
        let mut cases = std::collections::BTreeMap::new();
        for (case, physical) in &export.case_exports {
            let binding = ctx.gensym.next("adt_import_case");
            specs.push(forms::list(vec![
                forms::atom("alias"),
                forms::atom(physical),
                forms::atom(&binding),
            ]));
            cases.insert(case.clone(), binding);
        }
        for (case, binding) in &cases {
            imported_cases
                .entry((ordinal, case.clone()))
                .or_default()
                .push((local.clone(), binding.clone()));
        }
        interface_imports.push(forms::list(vec![
            forms::atom("import"),
            forms::str_lit(&specifier),
            forms::list(specs),
        ]));
        imported_bindings.push((local, export, token, cases));
    }
    for (id, ordinal, case) in unit.imported_case_uses() {
        if let Some(bindings) = imported_cases.get(&(ordinal, case)) {
            ctx.imported_cases.insert(id, bindings.clone());
        }
    }
    for export in unit.interface_exports() {
        let binding = imported_bindings.iter().find(|(local, original, _, _)| {
            local == &export.name && original.owner_ref == export.owner_ref
        });
        let Some((_, _, token, cases)) = binding else {
            continue;
        };
        let mut names = vec![forms::list(vec![
            forms::atom("alias"),
            forms::atom(token),
            forms::atom(&export.owner_token_export),
        ])];
        for (case, physical) in &export.case_exports {
            if let Some(binding) = cases.get(case) {
                names.push(forms::list(vec![
                    forms::atom("alias"),
                    forms::atom(binding),
                    forms::atom(physical),
                ]));
            }
        }
        let mut export_names = vec![forms::atom("names")];
        export_names.extend(names);
        interface_exports.push(forms::list(vec![
            forms::atom("export"),
            forms::list(export_names),
        ]));
    }
    for source_ordinal in unit.active_local_type_ordinals() {
        let token = if unit.public_local_type_at(source_ordinal) {
            unit.declared_type_at(source_ordinal)
                .map(|declaration| {
                    let version = if unit.frozen_outer_type_at(source_ordinal) {
                        "v2"
                    } else {
                        "v1"
                    };
                    format!(
                        "__lykn_adt_{version}_owner_{}",
                        crate::codegen::names::to_js_identifier(declaration.name)
                    )
                })
                .unwrap_or_else(|| ctx.gensym.next("adt_owner_token"))
        } else {
            ctx.gensym.next("adt_owner_token")
        };
        owner_tokens.insert(source_ordinal, token);
    }
    for (occurrence, source_ordinal) in unit.active_annotation_owners() {
        if owner_tokens.contains_key(&source_ordinal) {
            ctx.annotation_owner_ordinals
                .insert(occurrence, source_ordinal);
        }
    }
    for source_ordinal in unit
        .active_local_type_ordinals()
        .chain(unit.external_type_ordinals())
    {
        let Some(declaration) = unit.declared_type_at(source_ordinal) else {
            continue;
        };
        let Some(owner_token) = owner_tokens.get(&source_ordinal).cloned() else {
            continue;
        };
        let cases = declaration
            .constructors
            .iter()
            .enumerate()
            .map(|(case_index, constructor)| {
                let fields = constructor
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(field_index, field)| context::NamedFieldGuard {
                        name: crate::codegen::names::to_js_identifier(&field.name),
                        type_name: field.type_ann.name.clone(),
                        active_owner_ordinal: field
                            .type_ann
                            .occurrence
                            .and_then(|occurrence| unit.active_annotation_owner_ordinal(occurrence))
                            .or_else(|| {
                                unit.external_field_owner_ordinal(
                                    source_ordinal,
                                    case_index,
                                    field_index,
                                )
                            }),
                    })
                    .collect();
                context::NamedCaseGuard {
                    tag: crate::codegen::names::to_js_identifier(&constructor.name),
                    fields,
                }
            })
            .collect();
        ctx.named_type_guards.insert(
            source_ordinal,
            context::NamedTypeGuard {
                owner_token,
                cases,
                type_parameters: declaration
                    .parameters
                    .iter()
                    .map(|parameter| parameter.name.clone())
                    .collect(),
            },
        );
    }
    let mut pattern_specs = unit.qualified_pattern_specs();
    pattern_specs.sort_by_key(|(id, source_ordinal, _, _)| (*source_ordinal, *id));
    for (id, source_ordinal, case_name, fields) in pattern_specs {
        let owner_token = owner_tokens
            .get(&source_ordinal)
            .cloned()
            .unwrap_or_else(|| ctx.gensym.next("adt_owner_token"));
        ctx.qualified_patterns.insert(
            id,
            context::QualifiedPatternEmission {
                owner_token,
                tag: crate::codegen::names::to_js_identifier(&case_name),
                fields: fields
                    .iter()
                    .map(|field| crate::codegen::names::to_js_identifier(field))
                    .collect(),
            },
        );
    }
    let mut result = Vec::new();
    for (source_ordinal, form) in forms.iter().enumerate() {
        ctx.active_local_type = unit.active_local_type_at(source_ordinal);
        ctx.frozen_outer_type = unit.frozen_outer_type_at(source_ordinal);
        ctx.public_local_type = unit.public_local_type_at(source_ordinal);
        ctx.active_local_owner_token = owner_tokens.get(&source_ordinal).cloned();
        ctx.producer_field_guards = if unit.is_producer_unit() {
            unit.declared_type_at(source_ordinal).map(|declaration| {
                declaration
                    .constructors
                    .iter()
                    .map(|case| {
                        case.fields
                            .iter()
                            .map(|field| {
                                use crate::analysis::ResolvedType;
                                use context::ProducerFieldGuard as Guard;
                                match unit.resolved_field_type(
                                    source_ordinal,
                                    &case.name,
                                    &field.name,
                                ) {
                                    Some(ResolvedType::Parameter { .. }) => Guard::Parameter,
                                    Some(ResolvedType::Builtin(_))
                                        if !declaration.parameters.is_empty() =>
                                    {
                                        Guard::Builtin(field.type_ann.name.clone())
                                    }
                                    Some(ResolvedType::MonomorphicOwner(id))
                                        if !declaration.parameters.is_empty() =>
                                    {
                                        unit.resolved_owner_ordinal(id)
                                            .map_or(Guard::Missing, Guard::Owner)
                                    }
                                    Some(ResolvedType::Application { owner, .. }) => unit
                                        .resolved_owner_ordinal(owner)
                                        .map_or(Guard::Missing, Guard::Owner),
                                    _ => Guard::Legacy,
                                }
                            })
                            .collect()
                    })
                    .collect()
            })
        } else {
            None
        };
        if let Some(import) = rewrite_interface_import(form, &imported_interfaces) {
            result.push(import);
        } else if let crate::ast::surface::SurfaceForm::Exports { names, .. } = form
            && !imported_interfaces.is_empty()
        {
            let mut specs = vec![forms::atom("names")];
            for name in names {
                let replacement = name.as_atom().and_then(|name| {
                    unit.interface_exports().iter().find(|export| {
                        export.name == name
                            && imported_interfaces.iter().any(|(local, _, original, _)| {
                                local == name && original.owner_ref == export.owner_ref
                            })
                    })
                });
                if let Some(export) = replacement
                    && name.as_atom().is_some_and(|local| {
                        crate::codegen::names::to_js_identifier(local) != export.namespace_export
                    })
                {
                    specs.push(forms::list(vec![
                        forms::atom("alias"),
                        name.clone(),
                        forms::atom(&export.namespace_export),
                    ]));
                } else {
                    specs.push(name.clone());
                }
            }
            if specs.len() > 1 {
                result.push(forms::list(vec![forms::atom("export"), forms::list(specs)]));
            }
        } else {
            result.extend(emit_form_raw_checked(form, &mut ctx, registry)?);
        }
    }
    // Preserve the source order of module requests. Extra ABI imports follow
    // all authored imports, so they cannot reorder dependency evaluation.
    result.extend(interface_imports);
    result.extend(interface_exports);
    result.splice(0..0, fp_bindings);
    finalize_completion_value_markers(&mut result, &mut ctx);
    let name_plan = runtime_names::NamePlan::build(&result).map_err(|message| {
        crate::error::LyknError::Codegen(crate::diagnostics::Diagnostic {
            severity: crate::diagnostics::Severity::Error,
            message: format!("native binding plan: {message}"),
            span: crate::reader::source_loc::Span::default(),
            suggestion: None,
        })
    })?;
    if let Some(diagnostic) = name_plan.diagnostic() {
        return Err(crate::error::LyknError::Codegen(diagnostic.clone()));
    }
    name_plan.rewrite(&mut result);
    if let Some(diagnostic) = crate::protected_host::validate_program_with_root_mode(
        &result,
        crate::protected_host::InputDialect::Kernel,
        crate::protected_host::RootNameMode::PhysicalKernel,
    )
    .into_iter()
    .next()
    {
        return Err(crate::error::LyknError::Codegen(diagnostic));
    }
    materialize_host_invocations(&mut result)?;
    crate::codegen::host_references::lower_forms(&result)
}

fn materialize_host_invocations(forms: &mut Vec<SExpr>) -> Result<(), crate::error::LyknError> {
    use crate::codegen::host_invocation::{InvocationRequest, SupportStrategy, prepare};
    use crate::protected_host::IntrinsicId;
    use crate::reader::source_loc::Span;

    fn collect<'a>(
        node: &'a SExpr,
        requests: &mut Vec<InvocationRequest<'a>>,
    ) -> Result<(), crate::error::LyknError> {
        match node {
            SExpr::List { values, .. } => {
                let marked_head = values.first().is_some_and(SExpr::is_host_invocation);
                if marked_head {
                    crate::codegen::host_invocation::validate_anchor(node)?;
                    requests.push(InvocationRequest {
                        id: IntrinsicId::ReflectApply,
                        anchor: node,
                    });
                }
                for (index, child) in values.iter().enumerate() {
                    if child.is_host_invocation() {
                        if marked_head && index == 0 {
                            continue;
                        }
                        return Err(crate::codegen::host_invocation::invalid_request(
                            "invocation marker is outside a request callee",
                        ));
                    }
                    collect(child, requests)?;
                }
            }
            SExpr::Cons { car, cdr, .. } => {
                collect(car, requests)?;
                collect(cdr, requests)?;
            }
            _ if node.is_host_invocation() => {
                return Err(crate::codegen::host_invocation::invalid_request(
                    "orphaned invocation marker",
                ));
            }
            _ => {}
        }
        Ok(())
    }

    let mut requests = Vec::new();
    for form in forms.iter() {
        collect(form, &mut requests)?;
    }
    if requests.is_empty() {
        return Ok(());
    }
    let expected = requests.len();
    let prepared = prepare(forms, &requests)?;
    let support = prepared.support.ok_or_else(|| {
        crate::codegen::host_invocation::invalid_request(
            "requests completed without invocation support",
        )
    })?;
    let helper_name = support.name;
    let protected_slot = prepared.slot.replace('.', ":");
    drop(requests);

    fn replace(node: &mut SExpr, helper_name: &str, count: &mut usize) {
        let SExpr::List { values, span, .. } = node else {
            if let SExpr::Cons { car, cdr, .. } = node {
                replace(car, helper_name, count);
                replace(cdr, helper_name, count);
            }
            return;
        };
        for child in values.iter_mut() {
            replace(child, helper_name, count);
        }
        if values.first().is_some_and(SExpr::is_host_invocation) {
            let mut values = std::mem::take(values);
            values[0].clear_host_invocation();
            let mut call = Vec::with_capacity(values.len() + 1);
            call.push(SExpr::atom(helper_name, *span));
            call.extend(values);
            *node = SExpr::List {
                origin: None,
                values: call,
                span: *span,
            };
            *count += 1;
        }
    }

    let mut consumed = 0;
    for form in forms.iter_mut() {
        replace(form, &helper_name, &mut consumed);
    }
    if consumed != expected {
        return Err(crate::codegen::host_invocation::invalid_request(
            "orphaned or unconsumed invocation marker",
        ));
    }

    let span = Span::default();
    let support_form = match support.strategy {
        SupportStrategy::LocalFunction => SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("function", span),
                SExpr::atom(helper_name, span),
                SExpr::List {
                    origin: None,
                    values: ["fn", "receiver", "argv"]
                        .into_iter()
                        .map(|name| SExpr::atom(name, span))
                        .collect(),
                    span,
                },
                SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("return", span),
                        SExpr::List {
                            origin: None,
                            values: [protected_slot.as_str(), "fn", "receiver", "argv"]
                                .into_iter()
                                .map(|name| SExpr::atom(name, span))
                                .collect(),
                            span,
                        },
                    ],
                    span,
                },
            ],
            span,
        },
        SupportStrategy::InlineModuleImport => SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("import", span),
                SExpr::String {
                    value: crate::codegen::host_invocation::INLINE_APPLY_MODULE.to_string(),
                    span,
                },
                SExpr::List {
                    origin: None,
                    values: vec![SExpr::List {
                        origin: None,
                        values: vec![
                            SExpr::atom("alias", span),
                            SExpr::atom("apply", span),
                            SExpr::atom(helper_name, span),
                        ],
                        span,
                    }],
                    span,
                },
            ],
            span,
        },
    };
    let directives = forms
        .iter()
        .take_while(|form| matches!(form, SExpr::String { .. }))
        .count();
    forms.insert(directives, support_form);
    Ok(())
}

/// Emit a successfully analyzed unit to a pretty-printed JSON string.
///
/// This is a convenience function that calls [`emit`] followed by JSON
/// serialization.
///
/// # Errors
///
/// Returns any error produced by [`emit`] or JSON serialization.
pub fn emit_json(
    unit: &AnalyzedUnit,
    strip_assertions: bool,
) -> Result<String, crate::error::LyknError> {
    let kernel = emit(unit, strip_assertions)?;
    emit_module_json(&kernel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::analyze;
    use crate::analysis::type_registry::TypeRegistry;
    use crate::ast::surface::SurfaceForm;
    use crate::reader::source_loc::Span;

    use forms::{atom, list, num, str_lit};

    fn s() -> Span {
        Span::default()
    }

    fn analyzed(forms: Vec<SurfaceForm>) -> AnalyzedUnit {
        analyze(forms).expect("emitter test forms analyze")
    }

    fn strict_unit(source: &str) -> AnalyzedUnit {
        let parsed = crate::reader::read(source).expect("source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("strict source classifies");
        crate::analysis::analyze_strict_source(forms).expect("strict source analyzes")
    }

    #[test]
    fn explicit_type_export_selects_exact_owner_and_emits_v2_aliases() {
        let unit = strict_unit(
            "(exports (type Box))\n(type Box :constructors ((Box :number value) Empty))",
        );
        let checked = emit(&unit, false).expect("checked kernel emits");
        let stripped = emit(&unit, true).expect("stripped kernel emits");
        let checked_js = crate::codegen::emit_module_js(&checked).expect("checked JS emits");
        let stripped_js = crate::codegen::emit_module_js(&stripped).expect("stripped JS emits");
        for output in [&checked_js, &stripped_js] {
            assert!(output.contains("export {Box"), "{output}");
            assert!(output.contains("__lykn_adt_v2_owner_Box"), "{output}");
            assert!(output.contains("__lykn_adt_v2_case_Box_Box"), "{output}");
            assert!(output.contains("__lykn_adt_v2_case_Box_Empty"), "{output}");
        }
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "box.lykn").0;
        assert!(declarations.contains("export type Box ="), "{declarations}");
        assert!(
            declarations.contains("readonly tag: \"Box\""),
            "{declarations}"
        );
        assert!(
            declarations.contains("readonly [__lykn_adt_v1_brand]: typeof __lykn_adt_v2_owner_Box"),
            "{declarations}"
        );
        assert!(
            declarations.contains("[\"value\"]: number"),
            "{declarations}"
        );
        assert!(
            declarations.contains("export declare const __lykn_adt_v2_case_Box_Empty:"),
            "{declarations}"
        );
        assert!(
            declarations.contains("export declare const Box: { readonly [\"Box\"]:"),
            "{declarations}"
        );
    }

    #[test]
    fn public_dts_uses_one_hygienic_shared_brand_for_multiple_owners() {
        let unit = strict_unit(
            "(exports (type Readonly) (type Partner))\n\
             (bind \\u005f_lykn_adt_v1_brand 0)\n\
             (type Readonly :constructors ((Read :string value)))\n\
             (type Partner :constructors ((PartnerCase :number value)))",
        );
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "owners.lykn").0;
        assert_eq!(
            declarations.matches("unique symbol").count(),
            3,
            "one brand key plus the two owner tokens: {declarations}"
        );
        assert!(
            declarations.contains("declare const __lykn_adt_v1_brand_1: unique symbol;"),
            "{declarations}"
        );
        assert!(
            declarations
                .contains("readonly [__lykn_adt_v1_brand_1]: typeof __lykn_adt_v2_owner_Readonly"),
            "{declarations}"
        );
        assert!(
            declarations
                .contains("readonly [__lykn_adt_v1_brand_1]: typeof __lykn_adt_v2_owner_Partner"),
            "{declarations}"
        );
        assert!(
            !declarations.contains("Readonly<"),
            "global utility helper must not be captured: {declarations}"
        );
    }

    #[test]
    fn public_dts_quotes_unicode_escaped_runtime_case_and_field_keys() {
        let unit = strict_unit(
            r"(type Outcome :constructors ((\u0041 :number \u0076alue))) (exports (type Outcome))",
        );
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "escaped.lykn").0;
        assert!(
            declarations.contains(r#"readonly tag: "\\u0041""#),
            "{declarations}"
        );
        assert!(
            declarations.contains(r#"["\\u0076alue"]: number"#),
            "{declarations}"
        );
        assert!(
            declarations
                .contains(r#"readonly ["\\u0041"]: typeof __lykn_adt_v2_case_Outcome_\u0041"#),
            "{declarations}"
        );
        assert!(
            declarations.contains("__lykn_adt_v2_owner_Outcome"),
            "{declarations}"
        );
    }

    #[test]
    fn public_case_type_aliases_are_outside_constructor_parameter_scopes() {
        let unit = strict_unit(
            "(type Capture :constructors ((Made :number __lykn_adt_v1_brand :number __lykn_adt_v1_owner_Capture)))\n\
             (exports (type Capture))",
        );
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "capture.lykn").0;
        assert!(
            declarations.contains("type __lykn_adt_v2_variant_Capture_Made = {"),
            "{declarations}"
        );
        assert!(
            declarations
                .contains("readonly [__lykn_adt_v1_brand]: typeof __lykn_adt_v2_owner_Capture"),
            "{declarations}"
        );
        assert!(declarations.contains("__lykn_adt_v1_brand: number, __lykn_adt_v1_owner_Capture: number): __lykn_adt_v2_variant_Capture_Made"), "{declarations}");
    }

    #[test]
    fn public_owner_captures_use_emitted_names_at_type_boundaries() {
        let unit = strict_unit(
            "(type item-type :constructors ((Item :number value)))\n\
             (type Envelope :constructors ((Wrap :item-type item)))\n\
             (func bounce :args (:item-type value) :returns :item-type :body value)\n\
             (bind :item-type saved (Item 3))\n\
             (exports (type item-type) (type Envelope) bounce saved)",
        );
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "owners.lykn").0;
        assert!(
            declarations.contains("[\"item\"]: itemType"),
            "{declarations}"
        );
        assert!(
            declarations.contains("export function bounce(value: itemType): itemType;"),
            "{declarations}"
        );
        assert!(
            declarations.contains("export const saved: itemType;"),
            "{declarations}"
        );
        assert!(!declarations.contains(": item-type"), "{declarations}");
    }

    #[test]
    fn test_emit_empty_input() {
        let result = emit(&analyzed(Vec::new()), false).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn qualified_owner_tokens_are_stable_across_fresh_analyses() {
        let source = "(type Label :constructors ((Text :string value)))\n\
                     (type Author :constructors ((Text :string value)))\n\
                     (bind sample (obj :label (Label:Text \"l\") :author (Author:Text \"a\")))\n\
                     (match sample\n\
                       ((obj :label (Label:Text label) :author (Author:Text author))\n\
                        (console:log label author))\n\
                       (_ null))";
        let compile = || {
            let parsed = crate::reader::read(source).expect("source parses");
            let resolved = crate::resolver::resolve(&parsed);
            let forms = crate::classifier::classify_with_options(
                &resolved,
                crate::classifier::ClassifierOptions {
                    strict: true,
                    kernel_only: false,
                },
            )
            .expect("strict source classifies");
            let unit =
                crate::analysis::analyze_strict_source(forms).expect("qualified source analyzes");
            emit_json(&unit, false)
                .expect("qualified source emits")
                .to_string()
        };

        let expected = compile();
        for _ in 0..15 {
            assert_eq!(compile(), expected);
        }
    }

    #[test]
    fn test_emit_multiple_forms() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("x"),
                type_ann: None,
                value: num(1.0),
                span: s(),
            },
            SurfaceForm::Bind {
                name: atom("y"),
                type_ann: None,
                value: num(2.0),
                span: s(),
            },
        ];
        let result = emit(&analyzed(forms), false).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_emit_json_produces_valid_json() {
        let forms = vec![SurfaceForm::Bind {
            name: atom("x"),
            type_ann: None,
            value: num(42.0),
            span: s(),
        }];
        let json_str = emit_json(&analyzed(forms), false).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert!(parsed.is_array());
        let arr = parsed.as_array().unwrap();
        assert_eq!(arr.len(), 1);
        // {"type": "list", "values": [{"type": "atom", "value": "const"}, ...]}
        let form = &arr[0];
        assert_eq!(form["type"], "list");
        let values = form["values"].as_array().unwrap();
        assert_eq!(values[0]["type"], "atom");
        assert_eq!(values[0]["value"], "const");
        assert_eq!(values[1]["type"], "atom");
        assert_eq!(values[1]["value"], "x");
        assert_eq!(values[2]["type"], "number");
        assert_eq!(values[2]["value"], 42.0);
    }

    #[test]
    fn test_emit_json_strip_assertions() {
        let forms = vec![SurfaceForm::KernelPassthrough {
            raw: list(vec![atom("console:log"), str_lit("hello")]),
            span: s(),
        }];

        let unit = analyzed(forms);
        let json_normal = emit_json(&unit, false).unwrap();
        let json_stripped = emit_json(&unit, true).unwrap();
        // For passthrough, stripping assertions makes no difference
        assert_eq!(json_normal, json_stripped);
    }

    #[test]
    fn test_emit_preserves_form_order() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("a"),
                type_ann: None,
                value: num(1.0),
                span: s(),
            },
            SurfaceForm::Bind {
                name: atom("b"),
                type_ann: None,
                value: num(2.0),
                span: s(),
            },
            SurfaceForm::Bind {
                name: atom("c"),
                type_ann: None,
                value: num(3.0),
                span: s(),
            },
        ];
        let result = emit(&analyzed(forms), false).unwrap();
        assert_eq!(result.len(), 3);

        // Check ordering
        if let SExpr::List { values, .. } = &result[0] {
            assert_eq!(values[1].as_atom(), Some("a"));
        }
        if let SExpr::List { values, .. } = &result[1] {
            assert_eq!(values[1].as_atom(), Some("b"));
        }
        if let SExpr::List { values, .. } = &result[2] {
            assert_eq!(values[1].as_atom(), Some("c"));
        }
    }

    #[test]
    fn checked_single_form_rejects_ordered_member_invocation_request() {
        let source = "(func probe :args (:any stop) :returns :any :body (bind result (receiver:read-entry (if stop (return 92) 1) 8)) result)";
        let parsed = crate::reader::read(source).expect("parse member call source");
        let mut forms = crate::classifier::classify(&parsed).expect("classify member call source");
        let form = forms.remove(0);
        let error = forms::emit_form(
            &form,
            &mut EmitterContext::new(false),
            &TypeRegistry::default(),
        )
        .expect_err("standalone checked form cannot materialize a whole-unit request");
        assert!(
            error
                .to_string()
                .contains("ordered member call requires whole-module emission; use emitter::emit")
        );
    }

    #[test]
    fn test_emit_mixed_forms() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("x"),
                type_ann: None,
                value: num(1.0),
                span: s(),
            },
            SurfaceForm::FunctionCall {
                head: atom("console:log"),
                args: vec![atom("x")],
                span: s(),
            },
        ];
        let result = emit(&analyzed(forms), false).unwrap();
        assert_eq!(result.len(), 2);

        // First is a const binding
        if let SExpr::List { values, .. } = &result[0] {
            assert_eq!(values[0].as_atom(), Some("const"));
        }
        // Second is a function call
        if let SExpr::List { values, .. } = &result[1] {
            assert_eq!(values[0].as_atom(), Some("console:log"));
        }
    }
}
