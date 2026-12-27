//! TypeScript .d.ts declaration emitter.
//!
//! M10: emits .d.ts files alongside compiled .js for lykn packages with
//! :type annotations. The .d.ts is auxiliary type information for TypeScript
//! consumers; the .js remains the canonical compiled output.

use std::collections::HashSet;

use crate::analysis::{AnalyzedUnit, BuiltinDtsType, type_registry::TypeRegistry};
use crate::ast::sexpr::SExpr;
use crate::ast::surface::{
    ArrayParamElement, Constructor, DestructuredField, FuncClause, ParamShape, SurfaceForm,
    TypeAnnotation, TypeReference,
};
use crate::binding::{BindingKind, binding_names_in_pattern};
use crate::codegen::names::to_js_identifier;
use crate::diagnostics::{Diagnostic, Severity};

mod producer;

pub fn lykn_type_to_ts(ann: &TypeAnnotation, _registry: &TypeRegistry) -> String {
    field_type_to_ts(ann, None)
}

fn public_capture_name<'a>(unit: &'a AnalyzedUnit, captured: Option<&'a str>) -> Option<&'a str> {
    captured.map(|name| unit.public_type_name(name).unwrap_or(name))
}

fn binding_capture_name<'a>(
    unit: &'a AnalyzedUnit,
    ordinal: usize,
    pair: usize,
    annotation: Option<&TypeAnnotation>,
    name: &str,
) -> Option<&'a str> {
    let captured = unit
        .captured_module_binding_type_argument_name(ordinal, pair, name)
        .or_else(|| {
            (annotation.is_some_and(|ann| ann.name == name))
                .then(|| unit.captured_module_binding_type_name(ordinal, pair))
                .flatten()
        });
    public_capture_name(unit, captured)
}

fn field_type_to_ts(ann: &TypeAnnotation, captured_owner: Option<&str>) -> String {
    field_type_to_ts_with(ann, &mut |name| {
        (name == ann.name).then_some(captured_owner).flatten()
    })
}

fn field_type_to_ts_with<'a>(
    ann: &TypeAnnotation,
    captured_owner: &mut impl FnMut(&str) -> Option<&'a str>,
) -> String {
    if let Some(application) = &ann.application {
        return type_reference_to_ts(application, captured_owner);
    }
    BuiltinDtsType::parse(&ann.name).map_or_else(
        || captured_owner(&ann.name).map_or_else(|| ann.name.clone(), to_js_identifier),
        |builtin| builtin.as_typescript().to_string(),
    )
}

fn type_reference_to_ts<'a>(
    reference: &TypeReference,
    captured_owner: &mut impl FnMut(&str) -> Option<&'a str>,
) -> String {
    if reference.is_application
        && reference.name == "function"
        && let [inputs, result] = reference.arguments.as_slice()
    {
        let args = inputs
            .arguments
            .iter()
            .enumerate()
            .map(|(index, arg)| {
                format!("arg{index}: {}", type_reference_to_ts(arg, captured_owner))
            })
            .collect::<Vec<_>>()
            .join(", ");
        return format!(
            "({args}) => {}",
            type_reference_to_ts(result, captured_owner)
        );
    }
    let name = BuiltinDtsType::parse(&reference.name).map_or_else(
        || to_js_identifier(captured_owner(&reference.name).unwrap_or(&reference.name)),
        |builtin| builtin.as_typescript().to_string(),
    );
    if reference.is_application {
        let arguments = reference
            .arguments
            .iter()
            .map(|arg| type_reference_to_ts(arg, captured_owner))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{name}<{arguments}>")
    } else {
        name
    }
}

pub fn param_shape_to_ts(shape: &ParamShape, _registry: &TypeRegistry) -> String {
    param_shape_to_ts_with(shape, &mut |_| None)
}

fn param_shape_to_ts_with<'a>(
    shape: &ParamShape,
    captured_owner: &mut impl FnMut(&str) -> Option<&'a str>,
) -> String {
    match shape {
        ParamShape::Simple(tp) => field_type_to_ts_with(&tp.type_ann, captured_owner),
        ParamShape::DestructuredObject { fields, .. } => {
            let parts: Vec<String> = fields
                .iter()
                .map(|f| match f {
                    DestructuredField::Simple(tp) => {
                        let name = to_js_identifier(&tp.name);
                        let ts_type = field_type_to_ts_with(&tp.type_ann, captured_owner);
                        if tp.default_value.is_some() {
                            format!("{name}?: {ts_type} | undefined")
                        } else {
                            format!("{name}: {ts_type}")
                        }
                    }
                    DestructuredField::Nested {
                        alias_name,
                        pattern,
                        ..
                    } => {
                        let name = to_js_identifier(alias_name);
                        let inner = param_shape_to_ts_with(pattern, captured_owner);
                        format!("{name}: {inner}")
                    }
                })
                .collect();
            format!("{{ {} }}", parts.join("; "))
        }
        ParamShape::DestructuredArray { elements, .. } => {
            let last_required = elements.iter().rposition(|element| match element {
                ArrayParamElement::Typed(tp) => tp.default_value.is_none(),
                ArrayParamElement::Nested { .. } | ArrayParamElement::NestedWithAlias { .. } => {
                    true
                }
                ArrayParamElement::Rest(_) | ArrayParamElement::Skip(_) => false,
            });
            let mut parts: Vec<String> = Vec::new();
            for (index, elem) in elements.iter().enumerate() {
                match elem {
                    ArrayParamElement::Typed(tp) => {
                        let ty = field_type_to_ts_with(&tp.type_ann, captured_owner);
                        if tp.default_value.is_some() {
                            if last_required.is_none_or(|required| index > required) {
                                parts.push(format!("({ty} | undefined)?"));
                            } else {
                                parts.push(format!("{ty} | undefined"));
                            }
                        } else {
                            parts.push(ty);
                        }
                    }
                    ArrayParamElement::Rest(tp) => {
                        let inner = field_type_to_ts_with(&tp.type_ann, captured_owner);
                        parts.push(format!("...{inner}[]"));
                    }
                    ArrayParamElement::Skip(_) => {
                        if last_required.is_none_or(|required| index > required) {
                            parts.push("(unknown | undefined)?".to_string());
                        } else {
                            parts.push("unknown".to_string());
                        }
                    }
                    ArrayParamElement::Nested { pattern, .. }
                    | ArrayParamElement::NestedWithAlias { pattern, .. } => {
                        parts.push(param_shape_to_ts_with(pattern, captured_owner));
                    }
                }
            }
            format!("[{}]", parts.join(", "))
        }
    }
}

fn emit_func_args_with<'a>(
    clauses_args: &[ParamShape],
    captured_owner: &mut impl FnMut(&str) -> Option<&'a str>,
) -> String {
    let last_required = clauses_args.iter().rposition(|shape| match shape {
        ParamShape::Simple(tp) => tp.default_value.is_none() && !tp.is_rest,
        ParamShape::DestructuredObject { .. } | ParamShape::DestructuredArray { .. } => true,
    });
    let mut used_names: HashSet<String> = clauses_args
        .iter()
        .filter_map(|shape| match shape {
            ParamShape::Simple(tp) if tp.name != "_" => Some(to_js_identifier(&tp.name)),
            _ => None,
        })
        .collect();

    clauses_args
        .iter()
        .enumerate()
        .map(|(index, shape)| {
            let arg_name = match shape {
                ParamShape::Simple(tp) if tp.name != "_" => to_js_identifier(&tp.name),
                _ => allocate_arg_name(index, &mut used_names),
            };
            match shape {
                ParamShape::Simple(tp) if tp.is_rest => {
                    let ty = field_type_to_ts_with(&tp.type_ann, captured_owner);
                    format!("...{arg_name}: {ty}[]")
                }
                ParamShape::Simple(tp) if tp.default_value.is_some() => {
                    let ty = field_type_to_ts_with(&tp.type_ann, captured_owner);
                    if last_required.is_none_or(|required| index > required) {
                        format!("{arg_name}?: {ty}")
                    } else {
                        format!("{arg_name}: {ty} | undefined")
                    }
                }
                _ => {
                    let arg_type = param_shape_to_ts_with(shape, captured_owner);
                    format!("{arg_name}: {arg_type}")
                }
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn allocate_arg_name(index: usize, used_names: &mut HashSet<String>) -> String {
    let base = format!("arg{index}");
    if used_names.insert(base.clone()) {
        return base;
    }
    let mut suffix = 1;
    loop {
        let candidate = format!("{base}_{suffix}");
        if used_names.insert(candidate.clone()) {
            return candidate;
        }
        suffix += 1;
    }
}

pub fn emit_func_dts(
    name: &str,
    clauses: &[FuncClause],
    exported: bool,
    _registry: &TypeRegistry,
    _file_path: &str,
    warnings: &mut Vec<Diagnostic>,
) -> String {
    emit_func_dts_with(name, clauses, exported, _file_path, warnings, |_| None)
}

fn emit_func_dts_with<'a>(
    name: &str,
    clauses: &[FuncClause],
    exported: bool,
    _file_path: &str,
    warnings: &mut Vec<Diagnostic>,
    mut captured_owner: impl FnMut(&str) -> Option<&'a str>,
) -> String {
    let modifier = if exported { "export " } else { "declare " };
    let js_name = to_js_identifier(name);
    let mut out = String::new();

    for clause in clauses {
        if let Some(ref pre) = clause.pre {
            out.push_str(&format!(
                "/** @requires {{{}}} */\n",
                format_sexpr_brief(pre)
            ));
        }
        if let Some(ref post) = clause.post {
            out.push_str(&format!(
                "/** @ensures {{{}}} */\n",
                format_sexpr_brief(post)
            ));
        }

        let args = emit_func_args_with(&clause.args, &mut captured_owner);

        let return_type = match &clause.returns {
            Some(ann) => field_type_to_ts_with(ann, &mut captured_owner),
            None => {
                if exported {
                    warnings.push(Diagnostic {
                        severity: Severity::Warning,
                        message: format!(
                            "exported function `{name}` has no `:returns` annotation; \
                             .d.ts will use `unknown`"
                        ),
                        span: clause.span,
                        suggestion: Some(format!("add `:returns :type` to `{name}`")),
                    });
                }
                "unknown".to_string()
            }
        };

        out.push_str(&format!(
            "{modifier}function {js_name}({args}): {return_type};\n"
        ));
    }
    out
}

pub fn emit_type_dts(
    name: &str,
    constructors: &[Constructor],
    exported: bool,
    _registry: &TypeRegistry,
) -> String {
    emit_type_dts_with(name, constructors, exported, |_, _| None)
}

fn emit_type_dts_with<'a>(
    name: &str,
    constructors: &[Constructor],
    exported: bool,
    mut captured_field: impl FnMut(usize, usize) -> Option<&'a str>,
) -> String {
    let modifier = if exported { "export " } else { "" };
    let variants: Vec<String> = constructors
        .iter()
        .enumerate()
        .map(|(constructor_index, c)| {
            let mut parts = vec![format!("readonly tag: \"{}\"", c.name)];
            for (field_index, field) in c.fields.iter().enumerate() {
                let ts_type = field_type_to_ts(
                    &field.type_ann,
                    captured_field(constructor_index, field_index),
                );
                let field_name = to_js_identifier(&field.name);
                parts.push(format!("readonly {field_name}: {ts_type}"));
            }
            format!("{{ {} }}", parts.join("; "))
        })
        .collect();

    if variants.len() == 1 {
        format!("{modifier}type {name} = {};\n", variants[0])
    } else {
        let joined = variants
            .iter()
            .map(|v| format!("  | {v}"))
            .collect::<Vec<_>>()
            .join("\n");
        format!("{modifier}type {name} =\n{joined};\n")
    }
}

pub fn emit_bind_dts(
    name: &str,
    type_ann: &TypeAnnotation,
    exported: bool,
    _registry: &TypeRegistry,
) -> String {
    emit_bind_dts_with(name, type_ann, exported, None)
}

fn emit_bind_dts_with(
    name: &str,
    type_ann: &TypeAnnotation,
    exported: bool,
    captured_owner: Option<&str>,
) -> String {
    let modifier = if exported { "export " } else { "declare " };
    let js_name = to_js_identifier(name);
    let ts_type = field_type_to_ts(type_ann, captured_owner);
    format!("{modifier}const {js_name}: {ts_type};\n")
}

pub(crate) fn deno_types_for_interface(specifier: &str) -> String {
    if !(specifier.starts_with("./")
        || specifier.starts_with("../")
        || specifier.starts_with('/')
        || specifier.starts_with("file:"))
    {
        return String::new();
    }
    let split = specifier.find(['?', '#']).unwrap_or(specifier.len());
    let (path, suffix) = specifier.split_at(split);
    let stem = path
        .strip_suffix(".mjs")
        .or_else(|| path.strip_suffix(".js"));
    let Some(stem) = stem else {
        return String::new();
    };
    let path = format!("{stem}.d.ts{suffix}");
    let quoted = serde_json::to_string(&path).unwrap_or_default();
    format!("// @deno-types={quoted}\n")
}

// Applications retain source syntax, but each owner must be resolved in the
// annotation's lexical scope before it can be named in a declaration file.
fn check_application_names<'a>(
    annotation: &TypeAnnotation,
    captured: &mut impl FnMut(&str) -> Option<&'a str>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    fn visit<'a>(
        reference: &TypeReference,
        captured: &mut impl FnMut(&str) -> Option<&'a str>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if !reference.name.is_empty()
            && BuiltinDtsType::parse(&reference.name).is_none()
            && captured(&reference.name).is_none()
        {
            diagnostics.push(Diagnostic {
                severity: Severity::Error,
                message: format!(
                    "cannot emit applied declaration: unresolved type owner `{}`",
                    reference.name
                ),
                span: reference.name_span,
                suggestion: None,
            });
        }
        for argument in &reference.arguments {
            visit(argument, captured, diagnostics);
        }
    }
    if let Some(application) = annotation.application.as_deref() {
        visit(application, captured, diagnostics);
    }
}

fn check_exported_application_names(
    unit: &AnalyzedUnit,
    ordinal: usize,
    form: &SurfaceForm,
    exports: &HashSet<String>,
    inline: bool,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let selected = |pattern: &SExpr| {
        inline
            || binding_names_in_pattern(pattern, BindingKind::Bind)
                .iter()
                .any(|binding| exports.contains(&binding.name))
    };
    let mut check_binding = |pair, pattern: &SExpr, annotation: Option<&TypeAnnotation>| {
        if selected(pattern)
            && let Some(annotation) = annotation
        {
            check_application_names(
                annotation,
                &mut |name| binding_capture_name(unit, ordinal, pair, Some(annotation), name),
                diagnostics,
            );
        }
    };
    match form {
        SurfaceForm::Export { inner, .. } => {
            check_exported_application_names(unit, ordinal, inner, exports, true, diagnostics);
        }
        SurfaceForm::Bind { name, type_ann, .. } => check_binding(0, name, type_ann.as_ref()),
        SurfaceForm::BindGroup { bindings, .. } => {
            for (pair, binding) in bindings.iter().enumerate() {
                check_binding(pair, &binding.name, binding.type_ann.as_ref());
            }
        }
        SurfaceForm::Func { name, clauses, .. } if inline || exports.contains(name) => {
            let mut captured = |name: &str| unit.captured_function_type_name(ordinal, name);
            for clause in clauses {
                for shape in &clause.args {
                    for parameter in shape.typed_params() {
                        check_application_names(&parameter.type_ann, &mut captured, diagnostics);
                    }
                }
                if let Some(annotation) = &clause.returns {
                    check_application_names(annotation, &mut captured, diagnostics);
                }
            }
        }
        _ => {}
    }
}

/// Build module declarations from the same analyzed forms used by emission.
///
/// Returns declaration text and any warnings generated while interpreting the
/// file path and exported callable contracts.
pub fn emit_dts_module(unit: &AnalyzedUnit, file_path: &str) -> (String, Vec<Diagnostic>) {
    let forms = unit.forms();
    let mut out = String::new();
    let mut warnings = Vec::new();
    let named_exports = named_export_set(forms);
    for (ordinal, form) in forms.iter().enumerate() {
        check_exported_application_names(unit, ordinal, form, &named_exports, false, &mut warnings);
    }
    if !warnings.is_empty() {
        return (String::new(), warnings);
    }
    let public_brand = public_brand_key_name(unit, forms);
    let public_variant_aliases = public_variant_aliases(unit, forms);
    let private_owner_tokens =
        private_owner_tokens(unit, forms, &public_brand, &public_variant_aliases);
    let mut emitted_public_brand = false;

    let imported = unit.imported_adt_bindings();
    for (local, specifier, export, _) in &imported {
        out.push_str(&deno_types_for_interface(specifier));
        let path = serde_json::to_string(specifier).unwrap_or_default();
        out.push_str(&format!(
            "import {{ {} as {} }} from {path};\n",
            export.namespace_export,
            to_js_identifier(local)
        ));
    }
    for export in unit.interface_exports() {
        let Some((_, specifier, original, _)) = imported.iter().find(|(local, _, original, _)| {
            local == &export.name && original.owner_ref == export.owner_ref
        }) else {
            continue;
        };
        let path = serde_json::to_string(specifier).unwrap_or_default();
        let mut names = vec![
            format!(
                "{} as {}",
                original.namespace_export, export.namespace_export
            ),
            format!(
                "{} as {}",
                original.owner_token_export, export.owner_token_export
            ),
        ];
        for (case, physical) in &export.case_exports {
            if let Some(original) = original.case_exports.get(case) {
                names.push(format!("{original} as {physical}"));
            }
        }
        out.push_str(&deno_types_for_interface(specifier));
        out.push_str(&format!("export {{ {} }} from {path};\n", names.join(", ")));
    }

    for (source_ordinal, form) in forms.iter().enumerate() {
        if let Some(declaration) = unit.declared_type_at(source_ordinal) {
            if unit.is_producer_unit()
                && forms
                    .iter()
                    .enumerate()
                    .any(|(i, _)| unit.is_parametric_type_at(i))
            {
                let public = unit.public_local_type_at(source_ordinal);
                let version = if unit.frozen_outer_type_at(source_ordinal) {
                    2
                } else {
                    1
                };
                let token = if public {
                    format!(
                        "__lykn_adt_v{version}_owner_{}",
                        to_js_identifier(declaration.name)
                    )
                } else if let Some(token) = private_owner_tokens.get(&source_ordinal) {
                    token.clone()
                } else {
                    warnings.push(Diagnostic {
                        severity: Severity::Error,
                        message: "missing private producer token".into(),
                        span: declaration.name_span,
                        suggestion: None,
                    });
                    continue;
                };
                match producer::emit_type(
                    unit,
                    source_ordinal,
                    &public_brand,
                    &token,
                    public_variant_aliases
                        .get(&source_ordinal)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                    public,
                    !emitted_public_brand,
                ) {
                    Ok(text) => {
                        out.push_str(&text);
                        emitted_public_brand = true;
                    }
                    Err(message) => warnings.push(Diagnostic {
                        severity: Severity::Error,
                        message,
                        span: declaration.name_span,
                        suggestion: None,
                    }),
                }
                continue;
            }
            if unit.is_parametric_type_at(source_ordinal) {
                continue;
            }
            if unit.public_local_type_at(source_ordinal) {
                out.push_str(&emit_public_local_type_dts(
                    declaration.name,
                    declaration.constructors,
                    &public_brand,
                    unit.frozen_outer_type_at(source_ordinal),
                    public_variant_aliases
                        .get(&source_ordinal)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                    !emitted_public_brand,
                    |constructor_index, field_index| {
                        public_capture_name(
                            unit,
                            unit.captured_field_type_name(
                                source_ordinal,
                                constructor_index,
                                field_index,
                            ),
                        )
                    },
                ));
                emitted_public_brand = true;
                continue;
            }
            if let Some(token) = private_owner_tokens.get(&source_ordinal) {
                if !emitted_public_brand {
                    out.push_str(&format!("declare const {public_brand}: unique symbol;\n"));
                    emitted_public_brand = true;
                }
                out.push_str(&format!("declare const {token}: unique symbol;\n"));
                let mut captured_field = |constructor_index, field_index| {
                    public_capture_name(
                        unit,
                        unit.captured_field_type_name(
                            source_ordinal,
                            constructor_index,
                            field_index,
                        ),
                    )
                };
                let variants = declaration
                    .constructors
                    .iter()
                    .enumerate()
                    .map(|(index, constructor)| {
                        public_variant_type(
                            &public_brand,
                            token,
                            constructor,
                            index,
                            unit.frozen_outer_type_at(source_ordinal),
                            &mut captured_field,
                        )
                    })
                    .collect::<Vec<_>>();
                let ty = if variants.is_empty() {
                    "never".to_owned()
                } else {
                    variants.join(" | ")
                };
                out.push_str(&format!(
                    "type {} = {ty};\n",
                    to_js_identifier(declaration.name)
                ));
                continue;
            }
            out.push_str(&emit_type_dts_with(
                declaration.name,
                declaration.constructors,
                declaration.inline_export,
                |constructor_index, field_index| {
                    public_capture_name(
                        unit,
                        unit.captured_field_type_name(
                            source_ordinal,
                            constructor_index,
                            field_index,
                        ),
                    )
                },
            ));
            for (constructor_index, constructor) in declaration.constructors.iter().enumerate() {
                if declaration.inline_export
                    || (named_exports.contains(&constructor.name)
                        && unit.root_export_is_local_case(source_ordinal, &constructor.name))
                {
                    out.push_str(&emit_constructor_fn_dts_with(
                        declaration.name,
                        constructor,
                        true,
                        |field_index| {
                            public_capture_name(
                                unit,
                                unit.captured_field_type_name(
                                    source_ordinal,
                                    constructor_index,
                                    field_index,
                                ),
                            )
                        },
                    ));
                }
            }
            continue;
        }
        match form {
            SurfaceForm::Exports { .. } => {}
            SurfaceForm::Export { inner, .. } => match inner.as_ref() {
                SurfaceForm::Func { name, clauses, .. } => {
                    out.push_str(&emit_func_dts_with(
                        name,
                        clauses,
                        true,
                        file_path,
                        &mut warnings,
                        |annotation| {
                            public_capture_name(
                                unit,
                                unit.captured_function_type_name(source_ordinal, annotation),
                            )
                        },
                    ));
                }
                SurfaceForm::Bind {
                    name,
                    type_ann,
                    value,
                    ..
                } => {
                    out.push_str(&emit_bind_pattern_dts(
                        name,
                        type_ann.as_ref(),
                        value,
                        true,
                        None,
                        |name| {
                            binding_capture_name(unit, source_ordinal, 0, type_ann.as_ref(), name)
                        },
                    ));
                }
                SurfaceForm::BindGroup { bindings, .. } => {
                    for (pair, binding) in bindings.iter().enumerate() {
                        out.push_str(&emit_bind_pattern_dts(
                            &binding.name,
                            binding.type_ann.as_ref(),
                            &binding.value,
                            true,
                            None,
                            |name| {
                                binding_capture_name(
                                    unit,
                                    source_ordinal,
                                    pair,
                                    binding.type_ann.as_ref(),
                                    name,
                                )
                            },
                        ));
                    }
                }
                _ => {}
            },
            SurfaceForm::Func { name, clauses, .. } if named_exports.contains(name) => {
                out.push_str(&emit_func_dts_with(
                    name,
                    clauses,
                    true,
                    file_path,
                    &mut warnings,
                    |annotation| {
                        public_capture_name(
                            unit,
                            unit.captured_function_type_name(source_ordinal, annotation),
                        )
                    },
                ));
            }
            SurfaceForm::Bind {
                name,
                type_ann,
                value,
                ..
            } => {
                out.push_str(&emit_bind_pattern_dts(
                    name,
                    type_ann.as_ref(),
                    value,
                    true,
                    Some(&named_exports),
                    |name| binding_capture_name(unit, source_ordinal, 0, type_ann.as_ref(), name),
                ));
            }
            SurfaceForm::BindGroup { bindings, .. } => {
                for (pair, binding) in bindings.iter().enumerate() {
                    out.push_str(&emit_bind_pattern_dts(
                        &binding.name,
                        binding.type_ann.as_ref(),
                        &binding.value,
                        true,
                        Some(&named_exports),
                        |name| {
                            binding_capture_name(
                                unit,
                                source_ordinal,
                                pair,
                                binding.type_ann.as_ref(),
                                name,
                            )
                        },
                    ));
                }
            }
            _ => {}
        }
    }

    // An explicit module export list keeps ambient private types and the
    // brand key private in .d.ts files, even alongside exported declarations.
    if emitted_public_brand || !imported.is_empty() || has_only_empty_inline_bind_exports(forms) {
        out.push_str("export {};\n");
    }

    (out, warnings)
}

/// Allocate private type-only tokens without capturing source or generated
/// declaration names. These tokens have no public ABI or runtime exports.
fn private_owner_tokens(
    unit: &AnalyzedUnit,
    forms: &[SurfaceForm],
    brand: &str,
    public_aliases: &std::collections::HashMap<usize, Vec<String>>,
) -> std::collections::HashMap<usize, String> {
    let mut reserved = producer_reserved_names(unit, forms);
    reserved.insert(dts_emitted_name_key(brand));
    reserved.extend(
        unit.imported_adt_bindings()
            .iter()
            .map(|(local, _, _, _)| dts_emitted_name_key(local)),
    );
    for aliases in public_aliases.values() {
        reserved.extend(aliases.iter().map(|alias| dts_emitted_name_key(alias)));
    }
    let mut tokens = std::collections::HashMap::new();
    for ordinal in 0..forms.len() {
        if !unit.active_local_type_at(ordinal)
            || unit.public_local_type_at(ordinal)
            || (unit.is_parametric_type_at(ordinal) && !unit.is_producer_unit())
        {
            continue;
        }
        let Some(declaration) = unit.declared_type_at(ordinal) else {
            continue;
        };
        let base = format!(
            "__lykn_adt_v1_private_owner_{}",
            to_js_identifier(declaration.name)
        );
        let token = (0..)
            .map(|suffix| {
                if suffix == 0 {
                    base.clone()
                } else {
                    format!("{base}_{suffix}")
                }
            })
            .find(|candidate| !reserved.contains(&dts_emitted_name_key(candidate)))
            .unwrap_or_else(|| format!("{base}_fallback"));
        reserved.insert(dts_emitted_name_key(&token));
        tokens.insert(ordinal, token);
    }
    tokens
}

fn emit_public_local_type_dts<'a>(
    name: &str,
    constructors: &[Constructor],
    brand: &str,
    frozen_outer_v2: bool,
    variant_aliases: &[String],
    declare_brand: bool,
    mut captured_field: impl FnMut(usize, usize) -> Option<&'a str>,
) -> String {
    let owner = to_js_identifier(name);
    let version = if frozen_outer_v2 { "v2" } else { "v1" };
    let token = format!("__lykn_adt_{version}_owner_{owner}");
    let mut out = String::new();
    if declare_brand {
        out.push_str(&format!("declare const {brand}: unique symbol;\n"));
    }
    out.push_str(&format!("export declare const {token}: unique symbol;\n"));
    let variants = constructors
        .iter()
        .enumerate()
        .map(|(constructor_index, constructor)| {
            let variant = public_variant_type(
                brand,
                &token,
                constructor,
                constructor_index,
                frozen_outer_v2,
                &mut captured_field,
            );
            let alias = variant_aliases
                .get(constructor_index)
                .cloned()
                .unwrap_or_else(|| {
                    format!("__lykn_adt_{version}_variant_{owner}_{constructor_index}")
                });
            out.push_str(&format!("type {alias} = {variant};\n"));
            alias
        })
        .collect::<Vec<_>>();
    if variants.is_empty() {
        out.push_str(&format!("export type {owner} = never;\n"));
    } else {
        out.push_str(&format!(
            "export type {owner} = {};\n",
            variants.join(" | ")
        ));
    }

    let mut namespace_members = Vec::with_capacity(constructors.len());
    for (constructor_index, constructor) in constructors.iter().enumerate() {
        let case = to_js_identifier(&constructor.name);
        let abi_name = format!("__lykn_adt_{version}_case_{owner}_{case}");
        let variant = variants
            .get(constructor_index)
            .map(String::as_str)
            .unwrap_or("never");
        if constructor.fields.is_empty() {
            out.push_str(&format!("export declare const {abi_name}: {variant};\n"));
        } else {
            let args = constructor
                .fields
                .iter()
                .enumerate()
                .map(|(field_index, field)| {
                    let field_type = field_type_to_ts(
                        &field.type_ann,
                        captured_field(constructor_index, field_index),
                    );
                    format!("{}: {field_type}", to_js_identifier(&field.name))
                })
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!(
                "export declare function {abi_name}({args}): {variant};\n"
            ));
        }
        namespace_members.push(format!(
            "readonly [{}]: typeof {abi_name}",
            ts_string_literal(&case)
        ));
    }
    out.push_str(&format!(
        "export declare const {owner}: {{ {}; }};\n",
        namespace_members.join("; ")
    ));
    out
}

fn public_brand_key_name(unit: &AnalyzedUnit, forms: &[SurfaceForm]) -> String {
    let reserved = producer_reserved_names(unit, forms);
    let base = "__lykn_adt_v1_brand";
    if !reserved.contains(base) {
        return base.to_string();
    }
    (1..)
        .map(|suffix| format!("{base}_{suffix}"))
        .find(|candidate| !reserved.contains(candidate))
        .unwrap_or_else(|| format!("{base}_fallback"))
}

fn dts_module_names(forms: &[SurfaceForm]) -> HashSet<String> {
    let mut names = HashSet::new();
    for form in forms {
        collect_dts_module_names(form, &mut names);
    }
    names
}

fn public_variant_aliases(
    unit: &AnalyzedUnit,
    forms: &[SurfaceForm],
) -> std::collections::HashMap<usize, Vec<String>> {
    let mut reserved = producer_reserved_names(unit, forms);
    let mut aliases = std::collections::HashMap::new();
    for (source_ordinal, _) in forms.iter().enumerate() {
        if !unit.public_local_type_at(source_ordinal) {
            continue;
        }
        let Some(declaration) = unit.declared_type_at(source_ordinal) else {
            continue;
        };
        if unit.is_parametric_type_at(source_ordinal) && !unit.is_producer_unit() {
            continue;
        }
        let owner = to_js_identifier(declaration.name);
        let version = if unit.frozen_outer_type_at(source_ordinal) {
            "v2"
        } else {
            "v1"
        };
        let mut owner_aliases = Vec::with_capacity(declaration.constructors.len());
        for constructor in declaration.constructors {
            let case = to_js_identifier(&constructor.name);
            let base = format!("__lykn_adt_{version}_variant_{owner}_{case}");
            let alias = (0..)
                .map(|suffix| {
                    if suffix == 0 {
                        base.clone()
                    } else {
                        format!("{base}_{suffix}")
                    }
                })
                .find(|candidate| !reserved.contains(&dts_emitted_name_key(candidate)))
                .unwrap_or_else(|| format!("{base}_fallback"));
            reserved.insert(dts_emitted_name_key(&alias));
            owner_aliases.push(alias);
        }
        aliases.insert(source_ordinal, owner_aliases);
    }
    aliases
}

fn producer_reserved_names(unit: &AnalyzedUnit, forms: &[SurfaceForm]) -> HashSet<String> {
    let mut names = dts_module_names(forms);
    if unit.is_producer_unit() {
        for ordinal in 0..forms.len() {
            if let Some(declaration) = unit.declared_type_at(ordinal) {
                names.insert(dts_emitted_name_key(declaration.name));
            }
        }
    }
    names
}

fn collect_dts_module_names(form: &SurfaceForm, names: &mut HashSet<String>) {
    match form {
        SurfaceForm::Bind { name, .. } => names.extend(
            binding_names_in_pattern(name, BindingKind::Bind)
                .into_iter()
                .map(|site| dts_emitted_name_key(&site.name)),
        ),
        SurfaceForm::BindGroup { bindings, .. } => {
            for binding in bindings {
                names.extend(
                    binding_names_in_pattern(&binding.name, BindingKind::Bind)
                        .into_iter()
                        .map(|site| dts_emitted_name_key(&site.name)),
                );
            }
        }
        SurfaceForm::Func { name, .. } | SurfaceForm::Genfunc { name, .. } => {
            names.insert(dts_emitted_name_key(name));
        }
        SurfaceForm::Type {
            name,
            parameters,
            constructors,
            ..
        } if parameters.is_empty() => {
            names.insert(dts_emitted_name_key(name));
            names.extend(
                constructors
                    .iter()
                    .map(|constructor| dts_emitted_name_key(&constructor.name)),
            );
        }
        SurfaceForm::Type { .. } => {}
        SurfaceForm::Exports {
            names: exports,
            type_names,
            ..
        } => {
            names.extend(
                exports
                    .iter()
                    .filter_map(SExpr::as_atom)
                    .map(dts_emitted_name_key),
            );
            names.extend(
                type_names
                    .iter()
                    .filter_map(SExpr::as_atom)
                    .map(dts_emitted_name_key),
            );
        }
        SurfaceForm::Export { inner, .. } | SurfaceForm::Async { inner, .. } => {
            collect_dts_module_names(inner, names);
        }
        SurfaceForm::Class { name, .. } => {
            if let Some(name) = name.as_atom() {
                names.insert(dts_emitted_name_key(name));
            }
        }
        _ => {}
    }
}

fn dts_emitted_name_key(name: &str) -> String {
    crate::codegen::names::emitted_identifier_key(&to_js_identifier(name))
}

fn public_variant_type<'a>(
    brand: &str,
    token: &str,
    constructor: &Constructor,
    constructor_index: usize,
    readonly_payload: bool,
    captured_field: &mut impl FnMut(usize, usize) -> Option<&'a str>,
) -> String {
    let tag = to_js_identifier(&constructor.name);
    let mut members = vec![
        format!("readonly tag: {}", ts_string_literal(&tag)),
        format!("readonly [{brand}]: typeof {token}"),
    ];
    for (field_index, field) in constructor.fields.iter().enumerate() {
        let ty = field_type_to_ts(
            &field.type_ann,
            captured_field(constructor_index, field_index),
        );
        members.push(format!(
            "{}[{}]: {ty}",
            if readonly_payload { "readonly " } else { "" },
            ts_string_literal(&to_js_identifier(&field.name))
        ));
    }
    format!("{{ {} }}", members.join("; "))
}

fn ts_string_literal(value: &str) -> String {
    serde_json::to_string(value).expect("string literal JSON encoding is infallible")
}

fn emit_bind_pattern_dts<'a>(
    pattern: &SExpr,
    type_ann: Option<&TypeAnnotation>,
    value: &SExpr,
    exported: bool,
    selected_names: Option<&HashSet<String>>,
    mut captured_owner: impl FnMut(&str) -> Option<&'a str>,
) -> String {
    let scalar_name = pattern.as_atom();
    let mut out = String::new();
    for binding in binding_names_in_pattern(pattern, BindingKind::Bind) {
        if selected_names.is_some_and(|names| !names.contains(&binding.name)) {
            continue;
        }
        if scalar_name == Some(binding.name.as_str()) {
            if let Some(ann) = type_ann {
                let modifier = if exported { "export " } else { "declare " };
                let name = to_js_identifier(&binding.name);
                let ty = field_type_to_ts_with(ann, &mut captured_owner);
                out.push_str(&format!("{modifier}const {name}: {ty};\n"));
            } else {
                out.push_str(&emit_bind_inferred_dts(&binding.name, value, exported));
            }
        } else {
            out.push_str(&emit_bind_dts_with(
                &binding.name,
                &TypeAnnotation {
                    name: "any".to_string(),
                    span: binding.span,
                    occurrence: None,
                    application: None,
                },
                exported,
                None,
            ));
        }
    }
    out
}

fn is_empty_inline_bind_export(form: &SurfaceForm) -> bool {
    match form {
        SurfaceForm::Bind { name, .. } => {
            binding_names_in_pattern(name, BindingKind::Bind).is_empty()
        }
        SurfaceForm::BindGroup { bindings, .. } => bindings
            .iter()
            .all(|binding| binding_names_in_pattern(&binding.name, BindingKind::Bind).is_empty()),
        _ => false,
    }
}

fn has_only_empty_inline_bind_exports(forms: &[SurfaceForm]) -> bool {
    let mut saw_explicit_export = false;
    for form in forms {
        match form {
            SurfaceForm::Export {
                inner, extra_args, ..
            } => {
                saw_explicit_export = true;
                if !extra_args.is_empty() || !is_empty_inline_bind_export(inner) {
                    return false;
                }
            }
            SurfaceForm::Exports { .. } => return false,
            SurfaceForm::KernelPassthrough {
                raw: SExpr::List { values, .. },
                ..
            } if values.first().and_then(SExpr::as_form_head) == Some("export") => {
                return false;
            }
            _ => {}
        }
    }
    saw_explicit_export
}

fn named_export_set(forms: &[SurfaceForm]) -> HashSet<String> {
    let mut out = HashSet::new();
    for form in forms {
        if let SurfaceForm::Exports { names, .. } = form {
            out.extend(
                names
                    .iter()
                    .filter_map(|name| name.as_atom().map(str::to_string)),
            );
        }
    }
    out
}

fn infer_literal_ts_type(expr: &crate::ast::sexpr::SExpr) -> &'static str {
    use crate::ast::sexpr::SExpr;
    match expr {
        SExpr::String { .. } => "string",
        SExpr::Number { .. } => "number",
        SExpr::Bool { .. } => "boolean",
        _ => "unknown",
    }
}

fn emit_bind_inferred_dts(name: &str, value: &crate::ast::sexpr::SExpr, exported: bool) -> String {
    let modifier = if exported { "export " } else { "declare " };
    let js_name = to_js_identifier(name);
    let ts_type = infer_literal_ts_type(value);
    format!("{modifier}const {js_name}: {ts_type};\n")
}

fn emit_constructor_fn_dts_with<'a>(
    type_name: &str,
    constructor: &Constructor,
    exported: bool,
    mut captured_field: impl FnMut(usize) -> Option<&'a str>,
) -> String {
    let modifier = if exported { "export " } else { "declare " };
    if constructor.fields.is_empty() {
        format!("{modifier}const {}: {type_name};\n", constructor.name)
    } else {
        let args: Vec<String> = constructor
            .fields
            .iter()
            .enumerate()
            .map(|(field_index, f)| {
                let name = to_js_identifier(&f.name);
                let ts_type = field_type_to_ts(&f.type_ann, captured_field(field_index));
                format!("{name}: {ts_type}")
            })
            .collect();
        format!(
            "{modifier}function {}({}): {type_name};\n",
            constructor.name,
            args.join(", ")
        )
    }
}

fn format_sexpr_brief(expr: &crate::ast::sexpr::SExpr) -> String {
    use crate::ast::sexpr::SExpr;
    match expr {
        a @ SExpr::Atom { .. } => a.as_atom().unwrap().to_string(),
        SExpr::String { value, .. } => format!("\"{value}\""),
        SExpr::Number { value, .. } => value.to_string(),
        SExpr::Bool { value, .. } => value.to_string(),
        SExpr::Null { .. } => "null".to_string(),
        SExpr::Keyword { value, .. } => format!(":{value}"),
        SExpr::List { values, .. } => {
            let inner: Vec<String> = values.iter().map(format_sexpr_brief).collect();
            format!("({})", inner.join(" "))
        }
        SExpr::Cons { car, cdr, .. } => {
            format!(
                "({} . {})",
                format_sexpr_brief(car),
                format_sexpr_brief(cdr)
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::type_registry::TypeRegistry;
    use crate::ast::surface::TypedParam;
    use crate::reader::source_loc::Span;

    fn s() -> Span {
        Span::default()
    }

    fn ann(name: &str) -> TypeAnnotation {
        TypeAnnotation {
            name: name.to_string(),
            span: s(),
            occurrence: None,
            application: None,
        }
    }

    fn tp(type_name: &str, param_name: &str) -> TypedParam {
        TypedParam {
            type_ann: ann(type_name),
            name: param_name.to_string(),
            name_span: s(),
            default_value: None,
            is_rest: false,
        }
    }

    fn reg() -> TypeRegistry {
        TypeRegistry::default()
    }

    fn analyzed(source: &str) -> AnalyzedUnit {
        let read = crate::reader::read(source).expect("fixture reads");
        let resolved = crate::resolver::resolve(&read);
        let classified = crate::classifier::classify(&resolved).expect("fixture classifies");
        crate::analysis::analyze(classified).expect("fixture analyzes")
    }

    #[test]
    fn public_adt_declarations_keep_private_types_and_brand_private() {
        let read = crate::reader::read(
            "(type Metadata :constructors ((Code :string code)))\n\
             (type Label :constructors ((Stamped :Metadata metadata)))\n\
             (exports (type Label))",
        )
        .expect("fixture reads");
        let resolved = crate::resolver::resolve(&read);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("fixture classifies");
        let unit = crate::analysis::analyze_strict_source(forms).expect("fixture analyzes");
        let (declarations, _) = emit_dts_module(&unit, "label.lykn");
        assert!(declarations.contains("type Metadata"));
        assert!(declarations.contains("declare const __lykn_adt_v1_brand: unique symbol;"));
        assert!(declarations.contains("export type Label"));
        assert!(declarations.ends_with("export {};\n"));
        assert!(!declarations.contains("export type Metadata"));
    }

    #[test]
    fn active_private_owners_have_nominal_readonly_payloads_without_exports() {
        let source = r#"
          (type Metadata :constructors ((Code :string code)))
          (type Label :constructors ((Stamped :Metadata metadata)))
          (bind sample (Metadata:Code "x"))
          (exports (type Label))
        "#;
        let read = crate::reader::read(source).expect("fixture reads");
        let resolved = crate::resolver::resolve(&read);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("fixture classifies");
        let unit = crate::analysis::analyze_strict_source(forms).expect("fixture analyzes");
        let (declarations, _) = emit_dts_module(&unit, "label.lykn");
        assert!(
            declarations
                .contains("declare const __lykn_adt_v1_private_owner_Metadata: unique symbol;")
        );
        assert!(declarations.contains("type Metadata = { readonly tag: \"Code\"; readonly [__lykn_adt_v1_brand]: typeof __lykn_adt_v1_private_owner_Metadata; readonly [\"code\"]: string };"));
        assert!(declarations.contains("[\"metadata\"]: Metadata"));
        assert!(
            !declarations.contains("export declare const __lykn_adt_v1_private_owner_Metadata")
        );
        assert!(!declarations.contains("export type Metadata"));
        assert!(declarations.contains("readonly [\"code\"]"));
        assert_eq!(
            declarations
                .matches("declare const __lykn_adt_v1_brand:")
                .count(),
            1
        );

        let flat = analyzed("(type Metadata :constructors ((Code :string code)))");
        let flat_dts = emit_dts_module(&flat, "flat.lykn").0;
        assert_eq!(
            flat_dts,
            "type Metadata = { readonly tag: \"Code\"; readonly code: string };\n"
        );
    }

    #[test]
    fn typed_forwarding_marks_module_without_changing_unrelated_declarations() {
        let graph = crate::type_interfaces::TypeGraph::from_json(r#"{
          "schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1","currentModuleId":"barrel",
          "modules":[
            {"moduleId":"origin","imports":[],"typeDefinitions":[{
              "ownerRef":{"moduleId":"origin","declarationId":"Label"},"name":"Label","visibility":"public",
              "cases":[{"name":"Empty","fields":[]}]}],
             "exports":[{"name":"Label","ownerRef":{"moduleId":"origin","declarationId":"Label"},
               "namespaceExport":"Label","ownerTokenExport":"ownerLabel","caseExports":{"Empty":"caseEmpty"}}]},
            {"moduleId":"barrel","imports":[{"specifier":"./origin.js","targetModuleId":"origin"}],
             "typeDefinitions":[],"exports":[{"name":"Renamed","ownerRef":{"moduleId":"origin","declarationId":"Label"},
               "namespaceExport":"Renamed","ownerTokenExport":"ownerRenamed","caseExports":{"Empty":"caseRenamed"}}]}
          ]}"#).expect("valid graph");
        let read = crate::reader::read(
            "(import \"./origin.js\" ((alias Label Renamed))) (exports Renamed)",
        )
        .expect("fixture reads");
        let resolved = crate::resolver::resolve(&read);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("fixture classifies");
        let unit = crate::analysis::analyze_strict_source_with_interfaces(forms, &graph)
            .expect("fixture analyzes");
        let (declarations, _) = emit_dts_module(&unit, "barrel.lykn");
        assert!(declarations.contains("export { Label as Renamed"));
        assert!(declarations.ends_with("export {};\n"));
        assert_eq!(
            emit_dts_module(&analyzed("(export (bind answer 42))"), "plain.lykn").0,
            "export const answer: number;\n"
        );
    }

    #[test]
    fn module_bind_dts_projects_captured_owner_names_for_each_pair() {
        let unit = analyzed(
            "(type Packet :constructors ((Packed :number size)))\n\
             (bind Alias Packet)\n\
             (bind :Alias direct (Packed 41))\n\
             (bind first 1 :Alias grouped (Packed 42))\n\
             (export (bind :Alias inline (Packed 43)))\n\
             (exports direct grouped)",
        );
        let declarations = emit_dts_module(&unit, "aliases.lykn").0;
        assert!(
            declarations.contains("export const direct: Packet;"),
            "{declarations}"
        );
        assert!(
            declarations.contains("export const grouped: Packet;"),
            "{declarations}"
        );
        assert!(
            declarations.contains("export const inline: Packet;"),
            "{declarations}"
        );
        assert!(!declarations.contains("direct: Alias"), "{declarations}");
        assert!(!declarations.contains("grouped: Alias"), "{declarations}");
        assert!(!declarations.contains("inline: Alias"), "{declarations}");
    }

    #[test]
    fn resolved_consumer_declarations_preserve_nested_applied_arguments() {
        use crate::analysis::{
            Assertions, ClosureEdge, ClosureInputs, ClosureUnit, ProducerCompiler, ProducerOptions,
            Profile, analyze_resolved_consumer,
        };

        let compiler = ProducerCompiler::new();
        let options = |id: &str| ProducerOptions {
            module_id: id.into(),
            assertions: Assertions::Checked,
            profile: Profile::Mutable,
        };
        let edge = || ClosureEdge {
            specifier: "./a.js".into(),
            target_module_id: "a".into(),
        };
        let build = compiler
            .build_closure(&ClosureInputs {
                current_module_id: "barrel".into(),
                units: vec![
                    ClosureUnit {
                        source: "(type (Receipt T) :constructors ((Issued :T value) Pending)) \
                            (type (Pair L R) :constructors ((Both :L left :R right))) \
                            (exports (type Receipt) (type Pair))"
                            .into(),
                        options: options("a"),
                        imports: vec![],
                    },
                    ClosureUnit {
                        source: r#"(import "./a.js" ((alias Receipt Bill) (alias Pair Couple)))
                            (exports Bill Couple)"#
                            .into(),
                        options: options("barrel"),
                        imports: vec![edge()],
                    },
                ],
            })
            .expect("producer closure builds");
        let other = compiler
            .build_closure(&ClosureInputs {
                current_module_id: "other".into(),
                units: vec![ClosureUnit {
                    source: "(type (Receipt T) :constructors ((Issued :T value) Pending)) (exports (type Receipt))"
                        .into(),
                    options: options("other"),
                    imports: vec![],
                }],
            })
            .expect("second installation builds");
        let source = r#"
            (import "./barrel.js" (Bill Couple))
            (import "./other.js" ((alias Receipt other-receipt)))
            (bind (:Bill :string) invoice (Bill:Issued "paid"))
            (bind (:Couple :number (:Bill :string)) pair (Couple:Both 1 invoice))
            (bind (:other-receipt :number) second (other-receipt:Issued 2))
            (bind (:Couple (:Bill :string) (:other-receipt :number)) distinct
              (Couple:Both invoice second))
            (exports invoice pair second distinct)
        "#;
        let unit = analyze_resolved_consumer(
            &compiler,
            source,
            "consumer",
            &[
                ClosureEdge {
                    specifier: "./barrel.js".into(),
                    target_module_id: "barrel".into(),
                },
                ClosureEdge {
                    specifier: "./other.js".into(),
                    target_module_id: "other".into(),
                },
            ],
            &[build, other],
        )
        .expect("consumer analyzes");
        let (declarations, diagnostics) = emit_dts_module(&unit, "consumer.lykn");
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(
            declarations.contains("export const invoice: Bill<string>;"),
            "{declarations}"
        );
        assert!(
            declarations.contains("export const pair: Couple<number, Bill<string>>;"),
            "{declarations}"
        );
        assert!(
            declarations.contains("export const second: otherReceipt<number>;"),
            "{declarations}"
        );
        assert!(
            declarations
                .contains("export const distinct: Couple<Bill<string>, otherReceipt<number>>;"),
            "{declarations}"
        );
    }

    #[test]
    fn function_declarations_render_complete_application_annotations() {
        let source = r#"
            (func identity :args ((:Couple :number (:Bill :string)) item)
              :returns (:Couple :number (:Bill :string)) :body item)
        "#;
        let read = crate::reader::read(source).expect("fixture reads");
        let resolved = crate::resolver::resolve(&read);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("fixture classifies");
        let SurfaceForm::Func { name, clauses, .. } = &forms[0] else {
            panic!("expected a function");
        };
        let mut diagnostics = Vec::new();
        let declaration = emit_func_dts_with(
            name,
            clauses,
            true,
            "fixture.lykn",
            &mut diagnostics,
            |name| match name {
                "Couple" => Some("Pair"),
                "Bill" => Some("Receipt"),
                _ => None,
            },
        );
        assert!(diagnostics.is_empty());
        assert_eq!(
            declaration,
            "export function identity(item: Pair<number, Receipt<string>>): Pair<number, Receipt<string>>;\n"
        );
    }

    #[test]
    fn unresolved_nested_application_names_are_diagnosed() {
        let source = r#"(bind (:Pair :string (:Missing :number)) value input)"#;
        let read = crate::reader::read(source).expect("fixture reads");
        let resolved = crate::resolver::resolve(&read);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("fixture classifies");
        let SurfaceForm::Bind {
            type_ann: Some(annotation),
            ..
        } = &forms[0]
        else {
            panic!("expected a typed binding");
        };
        let mut diagnostics = Vec::new();
        check_application_names(
            annotation,
            &mut |name| (name == "Pair").then_some("Pair"),
            &mut diagnostics,
        );
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].severity, Severity::Error);
        assert!(diagnostics[0].message.contains("Missing"));
    }

    #[test]
    fn ordinary_root_function_suppresses_same_named_adt_case_overload() {
        let unit = analyzed(
            "(type Label :constructors ((Text :string value)))\n\
             (func Text :args (:string input) :returns :string :body input)\n\
             (exports Text)",
        );
        let declarations = emit_dts_module(&unit, "mixed.lykn").0;
        assert!(
            declarations.contains("export function Text(input: string): string;"),
            "{declarations}"
        );
        assert!(
            !declarations.contains("function Text(value: string): Label"),
            "{declarations}"
        );
    }

    #[test]
    fn test_type_number() {
        assert_eq!(lykn_type_to_ts(&ann("number"), &reg()), "number");
    }
    #[test]
    fn test_type_string() {
        assert_eq!(lykn_type_to_ts(&ann("string"), &reg()), "string");
    }
    #[test]
    fn test_type_boolean() {
        assert_eq!(lykn_type_to_ts(&ann("boolean"), &reg()), "boolean");
    }
    #[test]
    fn test_type_function() {
        assert_eq!(lykn_type_to_ts(&ann("function"), &reg()), "Function");
    }
    #[test]
    fn test_type_object() {
        assert_eq!(lykn_type_to_ts(&ann("object"), &reg()), "object");
    }
    #[test]
    fn test_type_array() {
        assert_eq!(lykn_type_to_ts(&ann("array"), &reg()), "unknown[]");
    }
    #[test]
    fn test_type_symbol() {
        assert_eq!(lykn_type_to_ts(&ann("symbol"), &reg()), "symbol");
    }
    #[test]
    fn test_type_bigint() {
        assert_eq!(lykn_type_to_ts(&ann("bigint"), &reg()), "bigint");
    }
    #[test]
    fn test_type_any() {
        assert_eq!(lykn_type_to_ts(&ann("any"), &reg()), "unknown");
    }
    #[test]
    fn test_type_void() {
        assert_eq!(lykn_type_to_ts(&ann("void"), &reg()), "void");
    }
    #[test]
    fn test_type_promise() {
        assert_eq!(lykn_type_to_ts(&ann("promise"), &reg()), "Promise<unknown>");
    }
    #[test]
    fn test_type_user() {
        assert_eq!(lykn_type_to_ts(&ann("MyType"), &reg()), "MyType");
    }

    #[test]
    fn test_param_simple() {
        let shape = ParamShape::Simple(tp("number", "x"));
        assert_eq!(param_shape_to_ts(&shape, &reg()), "number");
    }

    #[test]
    fn test_param_destructured_object() {
        let shape = ParamShape::DestructuredObject {
            fields: vec![
                DestructuredField::Simple(tp("string", "host")),
                DestructuredField::Simple(TypedParam {
                    type_ann: ann("boolean"),
                    name: "ssl".to_string(),
                    name_span: s(),
                    default_value: Some(crate::ast::sexpr::SExpr::Bool {
                        value: true,
                        span: s(),
                    }),
                    is_rest: false,
                }),
            ],
            span: s(),
        };
        assert_eq!(
            param_shape_to_ts(&shape, &reg()),
            "{ host: string; ssl?: boolean | undefined }"
        );
    }

    #[test]
    fn test_param_destructured_array_with_rest() {
        let shape = ParamShape::DestructuredArray {
            elements: vec![
                ArrayParamElement::Typed(tp("string", "head")),
                ArrayParamElement::Rest(tp("number", "tail")),
            ],
            span: s(),
        };
        assert_eq!(param_shape_to_ts(&shape, &reg()), "[string, ...number[]]");
    }

    #[test]
    fn test_destructured_array_default_and_skip_optional_positions() {
        let shape = ParamShape::DestructuredArray {
            elements: vec![
                ArrayParamElement::Typed(TypedParam {
                    default_value: Some(crate::ast::sexpr::SExpr::Number {
                        value: 1.0,
                        span: s(),
                    }),
                    ..tp("number", "first")
                }),
                ArrayParamElement::Skip(s()),
                ArrayParamElement::Typed(tp("string", "last")),
                ArrayParamElement::Skip(s()),
            ],
            span: s(),
        };
        assert_eq!(
            param_shape_to_ts(&shape, &reg()),
            "[number | undefined, unknown, string, (unknown | undefined)?]"
        );
    }

    #[test]
    fn test_func_args_reserve_meaningful_names_before_allocating_discards() {
        let args = vec![
            ParamShape::Simple(tp("number", "_")),
            ParamShape::DestructuredObject {
                fields: vec![DestructuredField::Simple(tp("string", "field"))],
                span: s(),
            },
            ParamShape::Simple(tp("number", "arg0")),
            ParamShape::Simple(tp("string", "_value")),
            ParamShape::Simple(tp("boolean", "arg0_1")),
        ];
        assert_eq!(
            emit_func_args_with(&args, &mut |_| None),
            "arg0_2: number, arg1: { field: string }, arg0: number, _value: string, arg0_1: boolean"
        );
    }

    #[test]
    fn test_func_args_describe_defaults_before_required_and_rest() {
        let args = vec![
            ParamShape::Simple(TypedParam {
                default_value: Some(crate::ast::sexpr::SExpr::Number {
                    value: 1.0,
                    span: s(),
                }),
                ..tp("number", "_")
            }),
            ParamShape::Simple(tp("string", "required")),
            ParamShape::Simple(TypedParam {
                name: "tail".to_string(),
                is_rest: true,
                ..tp("boolean", "tail")
            }),
        ];
        assert_eq!(
            emit_func_args_with(&args, &mut |_| None),
            "arg0: number | undefined, required: string, ...tail: boolean[]"
        );
    }

    #[test]
    fn test_module_exports_from_successful_analyzed_unit_project_source_bindings() {
        let unit = analyzed(
            "(export (bind (object (alias _ count) _ (spread rest)) (obj :_ 7 :extra \"field\")))\n",
        );
        let (dts, warnings) = emit_dts_module(&unit, "fixture.lykn");
        assert_eq!(
            dts,
            "export const count: unknown;\nexport const rest: unknown;\n"
        );
        assert!(warnings.is_empty());
    }

    #[test]
    fn test_successful_fresh_analyzed_units_have_local_labels_and_keep_warnings() {
        let source = "(export (func first :args (:number _ :number arg0) :body 1))\n(export (func second :args (:number _ :number arg0) :body 2))\n";
        let first_unit = analyzed(source);
        let second_unit = analyzed(source);
        let (first, warnings) = emit_dts_module(&first_unit, "first.lykn");
        let (second, second_warnings) = emit_dts_module(&second_unit, "second.lykn");
        assert_eq!(first, second);
        assert!(first.contains("first(arg0_1: number, arg0: number): unknown;"));
        assert!(first.contains("second(arg0_1: number, arg0: number): unknown;"));
        assert_eq!(warnings.len(), 2);
        assert_eq!(second_warnings.len(), 2);
        assert!(
            warnings
                .iter()
                .all(|warning| warning.severity == Severity::Warning)
        );
        assert!(
            second_warnings
                .iter()
                .all(|warning| warning.severity == Severity::Warning)
        );
    }

    #[test]
    fn test_empty_module_marker_requires_only_handled_empty_inline_exports() {
        let empty = analyzed("(export (bind _ 99))\n");
        assert_eq!(emit_dts_module(&empty, "empty.lykn").0, "export {};\n");

        let mixed = analyzed("(export (bind _ 99))\n(export default-value)\n");
        assert!(emit_dts_module(&mixed, "mixed.lykn").0.is_empty());

        let escaped = analyzed("(export (bind _ 99))\n(kernel:export default-value)\n");
        assert!(emit_dts_module(&escaped, "escaped.lykn").0.is_empty());

        let local = analyzed("(bind _ 99)\n");
        assert!(emit_dts_module(&local, "local.lykn").0.is_empty());
    }

    #[test]
    fn test_emit_func_single_clause() {
        let clause = FuncClause {
            args: vec![ParamShape::Simple(tp("string", "name"))],
            returns: Some(ann("string")),
            pre: None,
            post: None,
            body: vec![],
            span: s(),
        };
        let mut warnings = vec![];
        let result = emit_func_dts("greet", &[clause], true, &reg(), "<test>", &mut warnings);
        assert_eq!(result, "export function greet(name: string): string;\n");
        assert!(warnings.is_empty());
    }

    #[test]
    fn test_emit_func_multi_clause_overloads() {
        let c1 = FuncClause {
            args: vec![ParamShape::Simple(tp("string", "name"))],
            returns: Some(ann("string")),
            pre: None,
            post: None,
            body: vec![],
            span: s(),
        };
        let c2 = FuncClause {
            args: vec![
                ParamShape::Simple(tp("string", "greeting")),
                ParamShape::Simple(tp("string", "name")),
            ],
            returns: Some(ann("string")),
            pre: None,
            post: None,
            body: vec![],
            span: s(),
        };
        let mut warnings = vec![];
        let result = emit_func_dts("greet", &[c1, c2], true, &reg(), "<test>", &mut warnings);
        assert!(result.contains("export function greet(name: string): string;"));
        assert!(result.contains("export function greet(greeting: string, name: string): string;"));
    }

    #[test]
    fn test_emit_func_no_returns_warning() {
        let clause = FuncClause {
            args: vec![ParamShape::Simple(tp("any", "x"))],
            returns: None,
            pre: None,
            post: None,
            body: vec![],
            span: s(),
        };
        let mut warnings = vec![];
        let result = emit_func_dts("untyped", &[clause], true, &reg(), "<test>", &mut warnings);
        assert!(result.contains(": unknown;"));
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].severity, Severity::Warning);
    }

    #[test]
    fn test_emit_type_adt() {
        let constructors = vec![
            Constructor {
                name: "Some".to_string(),
                name_span: s(),
                fields: vec![tp("any", "value")],
                field_types: vec![],
                span: s(),
            },
            Constructor {
                name: "None".to_string(),
                name_span: s(),
                fields: vec![],
                field_types: vec![],
                span: s(),
            },
        ];
        let result = emit_type_dts("Option", &constructors, true, &reg());
        assert!(result.contains("readonly tag: \"Some\"; readonly value: unknown"));
        assert!(result.contains("tag: \"None\""));
        assert!(result.starts_with("export type Option ="));
    }

    #[test]
    fn test_emit_bind() {
        let result = emit_bind_dts("VERSION", &ann("string"), true, &reg());
        assert_eq!(result, "export const VERSION: string;\n");
    }

    #[test]
    fn test_emit_bind_lisp_case() {
        let result = emit_bind_dts("max-retries", &ann("number"), true, &reg());
        assert_eq!(result, "export const maxRetries: number;\n");
    }

    #[test]
    fn test_emit_bind_inferred_string() {
        let val = crate::ast::sexpr::SExpr::String {
            value: "hello".to_string(),
            span: s(),
        };
        assert_eq!(
            emit_bind_inferred_dts("NAME", &val, true),
            "export const NAME: string;\n"
        );
    }

    #[test]
    fn test_emit_bind_inferred_number() {
        let val = crate::ast::sexpr::SExpr::Number {
            value: 42.0,
            span: s(),
        };
        assert_eq!(
            emit_bind_inferred_dts("COUNT", &val, true),
            "export const COUNT: number;\n"
        );
    }

    #[test]
    fn test_emit_bind_inferred_boolean() {
        let val = crate::ast::sexpr::SExpr::Bool {
            value: true,
            span: s(),
        };
        assert_eq!(
            emit_bind_inferred_dts("ENABLED", &val, true),
            "export const ENABLED: boolean;\n"
        );
    }

    #[test]
    fn test_emit_bind_inferred_null_to_unknown() {
        let val = crate::ast::sexpr::SExpr::Null { span: s() };
        assert_eq!(
            emit_bind_inferred_dts("NOTHING", &val, true),
            "export const NOTHING: unknown;\n"
        );
    }

    #[test]
    fn test_emit_bind_inferred_computed_to_unknown() {
        let val = crate::ast::sexpr::SExpr::List {
            origin: None,
            values: vec![],
            span: s(),
        };
        assert_eq!(
            emit_bind_inferred_dts("COMPUTED", &val, true),
            "export const COMPUTED: unknown;\n"
        );
    }
}
