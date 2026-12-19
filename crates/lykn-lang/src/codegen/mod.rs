//! Pure-Rust JavaScript code generation from kernel `SExpr` forms.
//!
//! This module replaces the previous JSON-serialise-then-Deno pipeline with a
//! direct `SExpr` → JavaScript-text emitter. Zero external dependencies.
//!
//! # Usage
//!
//! ```rust
//! use lykn_lang::codegen::emit_module_js;
//! use lykn_lang::ast::sexpr::SExpr;
//! use lykn_lang::reader::source_loc::Span;
//!
//! let forms = vec![
//!     SExpr::List {
//!         values: vec![
//!             SExpr::atom("const", Span::default()),
//!             SExpr::atom("x", Span::default()),
//!             SExpr::Number { value: 1.0, span: Span::default() },
//!         ],
//!         span: Span::default(),
//!     },
//! ];
//! let js = emit_module_js(&forms).unwrap();
//! assert_eq!(js, "const x = 1;\n");
//! ```

pub mod emit;
pub mod format;
pub(crate) mod host_invocation;
pub(crate) mod host_references;
pub mod icu;
pub mod names;
pub mod precedence;

use crate::ast::sexpr::{NativeInitializerRole, SExpr};
use crate::error::LyknError;
use std::collections::{HashMap, HashSet};

use emit::emit_statement;
use format::{JsWriter, ModuleSpecifierResolver};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NativeCaseProjectionExpectation {
    pub(crate) source_ordinal: usize,
    pub(crate) case_occurrence: usize,
    pub(crate) case_key: String,
    pub(crate) exported_name: String,
}

/// Emit a module (list of kernel forms) as JavaScript source text.
///
/// Each top-level form is emitted as a statement. The resulting string is
/// ready to be written to a `.js` file. This low-level API writes the supplied
/// kernel IR literally: Source-level discard preparation belongs to the native
/// emitter, so a caller supplying an arrow parameter named `_` gets that
/// identifier unchanged. Generated schema fields and other IR consumers rely
/// on this boundary.
pub fn emit_module_js(forms: &[SExpr]) -> Result<String, LyknError> {
    emit_module_js_inner(forms, &[], None, false)
}

/// Emit a module while resolving literal runtime module specifiers at their
/// actual import, re-export, and dynamic-import operands.
pub fn emit_module_js_with_resolver(
    forms: &[SExpr],
    resolver: ModuleSpecifierResolver,
) -> Result<String, LyknError> {
    emit_module_js_inner(forms, &[], Some(resolver), false)
}

pub(crate) fn emit_module_js_with_native_initializer_hints(
    forms: &[SExpr],
    resolver: ModuleSpecifierResolver,
    expected_initializers: &[usize],
    expected_case_projections: &[NativeCaseProjectionExpectation],
    expected_host_captures: &[host_references::NativeHostCaptureExpectation],
) -> Result<String, LyknError> {
    validate_native_initializer_provenance_with_host_captures(
        forms,
        expected_initializers,
        expected_case_projections,
        expected_host_captures,
    )?;
    emit_module_js_inner(forms, &[], Some(resolver), true)
}

#[cfg(test)]
pub(crate) fn emit_module_with_invocations(
    forms: &[SExpr],
    requests: &[host_invocation::InvocationRequest<'_>],
) -> Result<String, LyknError> {
    emit_module_js_inner(forms, requests, None, false)
}

fn emit_module_js_inner(
    forms: &[SExpr],
    requests: &[host_invocation::InvocationRequest<'_>],
    module_specifier_resolver: Option<ModuleSpecifierResolver>,
    native_initializer_hints: bool,
) -> Result<String, LyknError> {
    if let Some(diagnostic) =
        crate::protected_host::validate_program(forms, crate::protected_host::InputDialect::Kernel)
            .into_iter()
            .next()
    {
        return Err(LyknError::Codegen(diagnostic));
    }
    let invocation = host_invocation::prepare(forms, requests)?;
    let references = host_references::prepare(forms)?;
    let slot = invocation.slot;
    let support = invocation.support;
    let mut w = JsWriter::with_invocations(
        invocation.request_names,
        support
            .as_ref()
            .map_or("", |item| item.name.as_str())
            .to_string(),
        references.names,
    );
    if let Some(resolver) = module_specifier_resolver {
        w = w.with_module_specifier_resolver(resolver);
    }
    if native_initializer_hints {
        w = w.with_native_initializer_hints();
    }
    let directives = forms
        .iter()
        .take_while(|form| matches!(form, SExpr::String { .. }))
        .count();
    for form in &forms[..directives] {
        emit_statement(&mut w, form)?;
    }
    for statement in references.statements {
        w.write(&statement);
        w.newline();
    }
    if let Some(item) = support {
        let name = item.name;
        match item.strategy {
            host_invocation::SupportStrategy::LocalFunction => w.write(&format!(
                "function {name}(fn, receiver, argv) {{ return {slot}(fn, receiver, argv); }}"
            )),
            host_invocation::SupportStrategy::InlineModuleImport => w.write(&format!(
                "import {{apply as {name}}} from \"{}\";",
                host_invocation::INLINE_APPLY_MODULE
            )),
        }
        w.newline();
    }
    for form in &forms[directives..] {
        emit_statement(&mut w, form)?;
    }
    if !w.all_invocations_consumed() {
        return Err(host_invocation::invalid_request(
            "unconsumed invocation request",
        ));
    }
    Ok(w.finish())
}

#[cfg(test)]
fn validate_native_initializer_provenance(
    forms: &[SExpr],
    expected: &[usize],
    expected_case_projections: &[NativeCaseProjectionExpectation],
) -> Result<(), LyknError> {
    validate_native_initializer_provenance_with_host_captures(
        forms,
        expected,
        expected_case_projections,
        &[],
    )
}

fn validate_native_initializer_provenance_with_host_captures(
    forms: &[SExpr],
    expected: &[usize],
    expected_case_projections: &[NativeCaseProjectionExpectation],
    expected_host_captures: &[host_references::NativeHostCaptureExpectation],
) -> Result<(), LyknError> {
    fn invalid() -> LyknError {
        LyknError::Codegen(crate::diagnostics::Diagnostic {
            severity: crate::diagnostics::Severity::Error,
            message: "native initializer provenance was lost, duplicated, or has an invalid shape"
                .to_owned(),
            span: crate::reader::source_loc::Span::default(),
            suggestion: None,
        })
    }

    fn count_marks(node: &SExpr) -> usize {
        let own = usize::from(node.native_initializer_mark().is_some());
        own + match node {
            SExpr::List { values, .. } => values.iter().map(count_marks).sum(),
            SExpr::Cons { car, cdr, .. } => count_marks(car) + count_marks(cdr),
            _ => 0,
        }
    }

    if !expected
        .windows(2)
        .all(|ordinals| ordinals[0] < ordinals[1])
    {
        return Err(invalid());
    }
    let expected_ordinals = expected.iter().copied().collect::<HashSet<_>>();
    let mut cases_by_owner = HashMap::<usize, Vec<&NativeCaseProjectionExpectation>>::new();
    for projection in expected_case_projections {
        if !expected_ordinals.contains(&projection.source_ordinal) {
            return Err(invalid());
        }
        cases_by_owner
            .entry(projection.source_ordinal)
            .or_default()
            .push(projection);
    }
    for projections in cases_by_owner.values() {
        if !projections
            .windows(2)
            .all(|cases| cases[0].case_occurrence < cases[1].case_occurrence)
            || projections
                .iter()
                .enumerate()
                .any(|(index, case)| case.case_occurrence != index)
        {
            return Err(invalid());
        }
    }

    let mut namespace_positions = HashMap::new();
    let mut namespace_bindings = HashMap::new();
    let mut projection_bindings = HashMap::new();
    let mut actual_roles = Vec::new();
    let mut actual_host_captures = Vec::new();
    for (form_index, form) in forms.iter().enumerate() {
        let Some(values) = form.as_list() else {
            if count_marks(form) != 0 {
                return Err(invalid());
            }
            continue;
        };
        let marker = values.first().and_then(SExpr::native_initializer_mark);
        let marks = count_marks(form);
        let Some(marker) = marker else {
            if marks != 0 {
                return Err(invalid());
            }
            continue;
        };
        if marks != 1 || values.len() != 3 || values[0].as_form_head() != Some("const") {
            return Err(invalid());
        }
        let Some(binding) = values[1].as_atom() else {
            return Err(invalid());
        };
        if let NativeInitializerRole::HostReferenceCapture { reference } = marker.role {
            let expected_capture = host_references::NativeHostCaptureExpectation {
                binding: binding.to_owned(),
                reference,
            };
            let kernel_read = reference.member().map_or_else(
                || reference.root().to_owned(),
                |member| format!("{}:{member}", reference.root()),
            );
            let directives = forms
                .iter()
                .take_while(|form| matches!(form, SExpr::String { .. }))
                .count();
            if marker.source_ordinal != host_references::NATIVE_HOST_CAPTURE_ORDINAL
                || values[2].as_atom() != Some(kernel_read.as_str())
                || form_index != directives + actual_host_captures.len()
                || expected_host_captures.get(actual_host_captures.len()) != Some(&expected_capture)
            {
                return Err(invalid());
            }
            actual_host_captures.push(expected_capture);
            continue;
        }
        let Some(initializer) = values[2].as_list() else {
            return Err(invalid());
        };
        actual_roles.push((marker.source_ordinal, marker.role));
        match marker.role {
            NativeInitializerRole::OwnerTokenAllocation => {
                if initializer.len() != 1 || initializer[0].as_atom().is_none() {
                    return Err(invalid());
                }
                if !expected_ordinals.contains(&marker.source_ordinal) {
                    return Err(invalid());
                }
            }
            NativeInitializerRole::NamespaceIife => {
                if initializer.len() != 1 {
                    return Err(invalid());
                }
                let Some(arrow) = initializer[0].as_list() else {
                    return Err(invalid());
                };
                if arrow.first().and_then(SExpr::as_form_head) != Some("=>")
                    || !arrow
                        .get(1)
                        .and_then(SExpr::as_list)
                        .is_some_and(|params| params.is_empty())
                    || arrow
                        .last()
                        .and_then(SExpr::as_list)
                        .and_then(|tail| tail.first())
                        .and_then(SExpr::as_form_head)
                        != Some("return")
                {
                    return Err(invalid());
                }
                if !expected_ordinals.contains(&marker.source_ordinal)
                    || namespace_positions
                        .insert(marker.source_ordinal, form_index)
                        .is_some()
                {
                    return Err(invalid());
                }
                namespace_bindings.insert(marker.source_ordinal, binding.to_owned());
            }
            NativeInitializerRole::PublicCaseProjection { case_occurrence } => {
                let Some(expected_case) = cases_by_owner
                    .get(&marker.source_ordinal)
                    .and_then(|cases| cases.get(case_occurrence))
                    .filter(|case| case.case_occurrence == case_occurrence)
                else {
                    return Err(invalid());
                };
                if initializer.len() != 3
                    || initializer[0].as_form_head() != Some("get")
                    || initializer[1].as_atom().is_none()
                    || !matches!(
                        &initializer[2],
                        SExpr::String { value, .. } if value == &expected_case.case_key
                    )
                {
                    return Err(invalid());
                }
                let Some(namespace_position) =
                    namespace_positions.get(&marker.source_ordinal).copied()
                else {
                    return Err(invalid());
                };
                let Some(namespace_binding) = namespace_bindings.get(&marker.source_ordinal) else {
                    return Err(invalid());
                };
                if form_index != namespace_position + case_occurrence + 1
                    || initializer[1].as_atom() != Some(namespace_binding)
                {
                    return Err(invalid());
                }
                if projection_bindings
                    .insert(expected_case.exported_name.as_str(), binding.to_owned())
                    .is_some()
                {
                    return Err(invalid());
                }
            }
            NativeInitializerRole::HostReferenceCapture { .. } => return Err(invalid()),
        }
    }
    let mut expected_roles = Vec::new();
    for source_ordinal in expected {
        expected_roles.push((*source_ordinal, NativeInitializerRole::OwnerTokenAllocation));
        expected_roles.push((*source_ordinal, NativeInitializerRole::NamespaceIife));
        if let Some(projections) = cases_by_owner.get(source_ordinal) {
            expected_roles.extend(projections.iter().map(|projection| {
                (
                    *source_ordinal,
                    NativeInitializerRole::PublicCaseProjection {
                        case_occurrence: projection.case_occurrence,
                    },
                )
            }));
        }
    }
    if actual_roles != expected_roles || actual_host_captures != expected_host_captures {
        return Err(invalid());
    }

    let mut exported_locals = HashMap::<&str, Vec<&str>>::new();
    for names in forms
        .iter()
        .filter_map(SExpr::as_list)
        .filter(|values| values.first().and_then(SExpr::as_form_head) == Some("export"))
        .filter_map(|values| values.get(1).and_then(SExpr::as_list))
        .filter(|names| names.first().and_then(SExpr::as_form_head) == Some("names"))
    {
        for spec in names.iter().skip(1) {
            let mapping = match spec.as_list() {
                Some(alias) if alias.first().and_then(SExpr::as_form_head) == Some("alias") => {
                    Some((
                        alias.get(1).and_then(SExpr::as_atom),
                        alias.get(2).and_then(SExpr::as_atom),
                    ))
                }
                _ => spec.as_atom().map(|name| (Some(name), Some(name))),
            };
            if let Some((Some(local), Some(exported))) = mapping {
                exported_locals.entry(exported).or_default().push(local);
            }
        }
    }
    for expected_case in expected_case_projections {
        let Some(local_binding) = projection_bindings.get(expected_case.exported_name.as_str())
        else {
            return Err(invalid());
        };
        if !exported_locals
            .get(expected_case.exported_name.as_str())
            .is_some_and(|locals| locals.as_slice() == [local_binding.as_str()])
        {
            return Err(invalid());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::source_loc::Span;
    use std::fs;

    #[test]
    fn js_writer_remains_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<JsWriter>();
    }
    use std::path::PathBuf;

    fn s() -> Span {
        Span::default()
    }

    fn atom(v: &str) -> SExpr {
        SExpr::atom(v.to_string(), s())
    }

    fn num(v: f64) -> SExpr {
        SExpr::Number {
            value: v,
            span: s(),
        }
    }

    fn str_lit(v: &str) -> SExpr {
        SExpr::String {
            value: v.to_string(),
            span: s(),
        }
    }

    fn host_ref(reference: crate::ast::sexpr::HostReference) -> SExpr {
        SExpr::host_reference_atom(reference, s())
    }

    fn list(items: Vec<SExpr>) -> SExpr {
        SExpr::List {
            values: items,
            span: s(),
        }
    }

    fn marked_initializer(
        source_ordinal: usize,
        role: NativeInitializerRole,
        binding: &str,
        initializer: SExpr,
    ) -> SExpr {
        let mut declaration = atom("const");
        declaration.mark_native_initializer(crate::ast::sexpr::NativeInitializerMark {
            source_ordinal,
            role,
        });
        list(vec![declaration, atom(binding), initializer])
    }

    #[test]
    fn native_initializer_writer_validates_exact_public_case_projection_authority() {
        use NativeInitializerRole::{NamespaceIife, OwnerTokenAllocation};

        let owner = marked_initializer(
            4,
            OwnerTokenAllocation,
            "__lykn_adt_v1_owner_Owner",
            list(vec![atom("lyknIntrinsicSymbol0")]),
        );
        let namespace = marked_initializer(
            4,
            NamespaceIife,
            "Owner",
            list(vec![list(vec![
                atom("=>"),
                list(vec![]),
                list(vec![atom("return"), list(vec![atom("object")])]),
            ])]),
        );
        let projection = marked_initializer(
            4,
            NativeInitializerRole::PublicCaseProjection { case_occurrence: 0 },
            "localCase",
            list(vec![atom("get"), atom("Owner"), str_lit("One")]),
        );
        let exports = list(vec![
            atom("export"),
            list(vec![
                atom("names"),
                list(vec![
                    atom("alias"),
                    atom("localCase"),
                    atom("__lykn_adt_v1_case_Owner_One"),
                ]),
            ]),
        ]);
        let expected_case = NativeCaseProjectionExpectation {
            source_ordinal: 4,
            case_occurrence: 0,
            case_key: "One".to_owned(),
            exported_name: "__lykn_adt_v1_case_Owner_One".to_owned(),
        };
        let valid = vec![
            owner.clone(),
            namespace.clone(),
            projection.clone(),
            exports.clone(),
        ];
        assert!(
            validate_native_initializer_provenance(
                &valid,
                &[4],
                std::slice::from_ref(&expected_case),
            )
            .is_ok()
        );

        assert!(
            validate_native_initializer_provenance(
                &valid[..2],
                &[4],
                std::slice::from_ref(&expected_case)
            )
            .is_err()
        );

        let duplicate = vec![
            owner.clone(),
            namespace.clone(),
            projection.clone(),
            projection.clone(),
            exports.clone(),
        ];
        assert!(
            validate_native_initializer_provenance(
                &duplicate,
                &[4],
                std::slice::from_ref(&expected_case)
            )
            .is_err()
        );

        let wrong_receiver = marked_initializer(
            4,
            NativeInitializerRole::PublicCaseProjection { case_occurrence: 0 },
            "localCase",
            list(vec![atom("get"), atom("OtherOwner"), str_lit("One")]),
        );
        assert!(
            validate_native_initializer_provenance(
                &[
                    owner.clone(),
                    namespace.clone(),
                    wrong_receiver,
                    exports.clone()
                ],
                &[4],
                std::slice::from_ref(&expected_case),
            )
            .is_err()
        );

        let wrong_key = marked_initializer(
            4,
            NativeInitializerRole::PublicCaseProjection { case_occurrence: 0 },
            "localCase",
            list(vec![atom("get"), atom("Owner"), str_lit("Two")]),
        );
        assert!(
            validate_native_initializer_provenance(
                &[owner.clone(), namespace.clone(), wrong_key, exports.clone()],
                &[4],
                std::slice::from_ref(&expected_case),
            )
            .is_err()
        );

        let wrong_occurrence = marked_initializer(
            4,
            NativeInitializerRole::PublicCaseProjection { case_occurrence: 1 },
            "localCase",
            list(vec![atom("get"), atom("Owner"), str_lit("One")]),
        );
        assert!(
            validate_native_initializer_provenance(
                &[
                    owner.clone(),
                    namespace.clone(),
                    wrong_occurrence,
                    exports.clone(),
                ],
                &[4],
                std::slice::from_ref(&expected_case),
            )
            .is_err()
        );

        let wrong_destination = list(vec![
            atom("export"),
            list(vec![
                atom("names"),
                list(vec![
                    atom("alias"),
                    atom("otherLocal"),
                    atom("__lykn_adt_v1_case_Owner_One"),
                ]),
            ]),
        ]);
        assert!(
            validate_native_initializer_provenance(
                &[
                    owner.clone(),
                    namespace.clone(),
                    projection.clone(),
                    wrong_destination
                ],
                &[4],
                std::slice::from_ref(&expected_case),
            )
            .is_err()
        );

        let duplicate_export = list(vec![
            atom("export"),
            list(vec![
                atom("names"),
                list(vec![
                    atom("alias"),
                    atom("localCase"),
                    atom("__lykn_adt_v1_case_Owner_One"),
                ]),
                list(vec![
                    atom("alias"),
                    atom("otherLocal"),
                    atom("__lykn_adt_v1_case_Owner_One"),
                ]),
            ]),
        ]);
        assert!(
            validate_native_initializer_provenance(
                &[
                    owner.clone(),
                    namespace.clone(),
                    projection.clone(),
                    duplicate_export,
                ],
                &[4],
                std::slice::from_ref(&expected_case),
            )
            .is_err()
        );

        let swapped_first = marked_initializer(
            4,
            NativeInitializerRole::PublicCaseProjection { case_occurrence: 1 },
            "caseOne",
            list(vec![atom("get"), atom("Owner"), str_lit("One")]),
        );
        let swapped_second = marked_initializer(
            4,
            NativeInitializerRole::PublicCaseProjection { case_occurrence: 0 },
            "caseTwo",
            list(vec![atom("get"), atom("Owner"), str_lit("Two")]),
        );
        let two_cases = [
            NativeCaseProjectionExpectation {
                source_ordinal: 4,
                case_occurrence: 0,
                case_key: "One".to_owned(),
                exported_name: "__lykn_adt_v1_case_Owner_One".to_owned(),
            },
            NativeCaseProjectionExpectation {
                source_ordinal: 4,
                case_occurrence: 1,
                case_key: "Two".to_owned(),
                exported_name: "__lykn_adt_v1_case_Owner_Two".to_owned(),
            },
        ];
        let two_case_exports = list(vec![
            atom("export"),
            list(vec![
                atom("names"),
                atom("__lykn_adt_v1_case_Owner_One"),
                atom("__lykn_adt_v1_case_Owner_Two"),
            ]),
        ]);
        assert!(
            validate_native_initializer_provenance(
                &[
                    owner.clone(),
                    namespace.clone(),
                    swapped_first,
                    swapped_second,
                    two_case_exports,
                ],
                &[4],
                &two_cases,
            )
            .is_err()
        );

        let nested_mark = list(vec![atom("console:log"), projection.clone()]);
        assert!(
            validate_native_initializer_provenance(
                &[owner, namespace, nested_mark, exports],
                &[4],
                std::slice::from_ref(&expected_case),
            )
            .is_err()
        );
    }

    #[test]
    fn native_host_capture_writer_requires_exact_lowering_census_and_position() {
        use crate::ast::sexpr::HostReference;
        use NativeInitializerRole::HostReferenceCapture;

        let expected = host_references::NativeHostCaptureExpectation {
            binding: "lyknIntrinsicSymbolFor0".to_owned(),
            reference: HostReference::SymbolFor,
        };
        let capture = marked_initializer(
            usize::MAX,
            HostReferenceCapture {
                reference: HostReference::SymbolFor,
            },
            &expected.binding,
            atom("Symbol:for"),
        );
        assert!(
            validate_native_initializer_provenance_with_host_captures(
                std::slice::from_ref(&capture),
                &[],
                &[],
                std::slice::from_ref(&expected),
            )
            .is_ok()
        );

        assert!(
            validate_native_initializer_provenance_with_host_captures(
                &[],
                &[],
                &[],
                std::slice::from_ref(&expected),
            )
            .is_err()
        );
        assert!(
            validate_native_initializer_provenance_with_host_captures(
                std::slice::from_ref(&capture),
                &[],
                &[],
                &[],
            )
            .is_err()
        );

        let wrong_binding = marked_initializer(
            usize::MAX,
            HostReferenceCapture {
                reference: HostReference::SymbolFor,
            },
            "forgedAlias",
            atom("Symbol:for"),
        );
        assert!(
            validate_native_initializer_provenance_with_host_captures(
                std::slice::from_ref(&wrong_binding),
                &[],
                &[],
                std::slice::from_ref(&expected),
            )
            .is_err()
        );

        let wrong_read = marked_initializer(
            usize::MAX,
            HostReferenceCapture {
                reference: HostReference::SymbolFor,
            },
            &expected.binding,
            atom("Symbol:other"),
        );
        assert!(
            validate_native_initializer_provenance_with_host_captures(
                std::slice::from_ref(&wrong_read),
                &[],
                &[],
                std::slice::from_ref(&expected),
            )
            .is_err()
        );

        let moved = vec![
            list(vec![atom("const"), atom("prior"), atom("1")]),
            capture.clone(),
        ];
        assert!(
            validate_native_initializer_provenance_with_host_captures(
                &moved,
                &[],
                &[],
                std::slice::from_ref(&expected),
            )
            .is_err()
        );

        let extra = vec![capture.clone(), capture];
        assert!(
            validate_native_initializer_provenance_with_host_captures(
                &extra,
                &[],
                &[],
                std::slice::from_ref(&expected),
            )
            .is_err()
        );
    }

    #[test]
    fn owned_host_references_lower_through_kernel_and_raw_writers() {
        use crate::ast::sexpr::HostReference;

        let forms = vec![list(vec![
            host_ref(HostReference::SymbolFor),
            str_lit("key"),
        ])];
        let lowered = host_references::lower_forms(&forms).unwrap();
        let kernel_js = emit_module_js(&lowered).unwrap();
        assert_eq!(
            kernel_js,
            "const lyknIntrinsicSymbolFor0 = Symbol.for;\nlyknIntrinsicSymbolFor0(\"key\");\n"
        );

        let raw_js = emit_module_js(&forms).unwrap();
        assert_eq!(raw_js, kernel_js);
    }

    #[test]
    fn owned_host_reference_fallback_follows_directives_and_preserves_user_root() {
        use crate::ast::sexpr::HostReference;

        let forms = vec![
            str_lit("use strict"),
            list(vec![atom("const"), atom("Symbol"), num(1.0)]),
            list(vec![host_ref(HostReference::Symbol), str_lit("key")]),
        ];
        let js = emit_module_js(&forms).unwrap();
        assert!(js.starts_with(
            "\"use strict\";\nimport {symbol as lyknIntrinsicSymbol0} from \"data:text/javascript,"
        ));
        assert!(js.contains("const Symbol = 1;"));
        assert!(js.contains("lyknIntrinsicSymbol0(\"key\");"));
    }

    #[test]
    fn owned_references_compose_with_pointer_anchored_reflect_invocations() {
        use crate::ast::sexpr::HostReference;
        use crate::codegen::host_invocation::InvocationRequest;
        use crate::protected_host::IntrinsicId;

        let mut saved = list(vec![atom("saved"), atom("receiver"), atom("argv")]);
        if let SExpr::List { values, .. } = &mut saved {
            values[0].mark_host_invocation();
        }
        let forms = vec![
            list(vec![host_ref(HostReference::SymbolFor), str_lit("key")]),
            saved,
        ];
        let request = InvocationRequest {
            id: IntrinsicId::ReflectApply,
            anchor: &forms[1],
        };
        let js = emit_module_with_invocations(&forms, &[request]).unwrap();
        assert!(js.contains("const lyknIntrinsicSymbolFor0 = Symbol.for;"));
        assert!(js.contains("lyknIntrinsicSymbolFor0(\"key\");"));
        assert!(js.contains("function lyknHostReflectApply0(fn, receiver, argv) { return Reflect.apply(fn, receiver, argv); }"));
        assert!(js.contains("lyknHostReflectApply0(saved, receiver, argv);"));
    }

    #[test]
    fn finite_host_reference_set_has_only_owned_aliases_and_fallback_exports() {
        use crate::ast::sexpr::HostReference;

        let mut forms = Vec::new();
        for root in [
            "Symbol",
            "Object",
            "Number",
            "Array",
            "Promise",
            "TypeError",
            "Error",
        ] {
            forms.push(list(vec![atom("const"), atom(root), num(0.0)]));
        }
        for reference in [
            HostReference::Symbol,
            HostReference::SymbolFor,
            HostReference::ObjectFreeze,
            HostReference::ObjectDefineProperties,
            HostReference::NumberIsNaN,
            HostReference::ArrayIsArray,
        ] {
            forms.push(list(vec![host_ref(reference), num(1.0)]));
        }
        for reference in [
            HostReference::Promise,
            HostReference::TypeError,
            HostReference::Error,
        ] {
            forms.push(list(vec![
                atom("new"),
                host_ref(reference),
                str_lit("failure"),
            ]));
        }
        let js = emit_module_js(&forms).unwrap();
        for (export, alias) in [
            ("symbol", "lyknIntrinsicSymbol0"),
            ("symbolFor", "lyknIntrinsicSymbolFor0"),
            ("objectFreeze", "lyknIntrinsicObjectFreeze0"),
            (
                "objectDefineProperties",
                "lyknIntrinsicObjectDefineProperties0",
            ),
            ("numberIsNaN", "lyknIntrinsicNumberIsNaN0"),
            ("arrayIsArray", "lyknIntrinsicArrayIsArray0"),
            ("promise", "lyknIntrinsicPromise0"),
            ("typeError", "lyknIntrinsicTypeError0"),
            ("error", "lyknIntrinsicError0"),
        ] {
            assert!(
                js.contains(&format!("{export} as {alias}")),
                "missing {export}: {js}"
            );
            assert!(js.contains(alias), "missing alias {alias}");
        }
    }

    #[test]
    fn test_emit_module_js_empty() {
        assert_eq!(emit_module_js(&[]).unwrap(), "");
    }

    #[test]
    fn test_emit_module_js_single_declaration() {
        let forms = vec![list(vec![atom("const"), atom("x"), num(1.0)])];
        assert_eq!(emit_module_js(&forms).unwrap(), "const x = 1;\n");
    }

    #[test]
    fn test_emit_module_js_multi_form_program() {
        let import = list(vec![
            atom("import"),
            str_lit("./utils.js"),
            list(vec![atom("add"), atom("sub")]),
        ]);
        let constant = list(vec![
            atom("const"),
            atom("result"),
            list(vec![atom("add"), num(1.0), num(2.0)]),
        ]);
        let export = list(vec![atom("export"), atom("default"), atom("result")]);

        let forms = vec![import, constant, export];
        let js = emit_module_js(&forms).unwrap();

        assert!(js.contains("import {add, sub} from \"./utils.js\";"));
        assert!(js.contains("const result = add(1, 2);"));
        assert!(js.contains("export default result;"));
    }

    #[test]
    fn test_emit_module_js_function_and_call() {
        let func = list(vec![
            atom("function"),
            atom("greet"),
            list(vec![atom("name")]),
            list(vec![
                atom("return"),
                list(vec![
                    atom("template"),
                    str_lit("Hello, "),
                    atom("name"),
                    str_lit("!"),
                ]),
            ]),
        ]);
        let call = list(vec![atom("greet"), str_lit("world")]);

        let forms = vec![func, call];
        let js = emit_module_js(&forms).unwrap();

        assert!(js.contains("function greet(name)"));
        assert!(js.contains("return `Hello, ${name}!`"));
        assert!(js.contains("greet(\"world\");"));
    }

    #[test]
    fn raw_codegen_keeps_supplied_underscore_parameter_literal() {
        let arrow = list(vec![atom("=>"), list(vec![atom("_")]), atom("_")]);
        let forms = vec![list(vec![atom("const"), atom("pick"), arrow])];
        assert_eq!(emit_module_js(&forms).unwrap(), "const pick = _ => _;\n");
    }

    #[test]
    fn test_emit_module_js_class() {
        let ctor = list(vec![
            atom("constructor"),
            list(vec![atom("x")]),
            list(vec![atom("="), atom("this:x"), atom("x")]),
        ]);
        let method = list(vec![
            atom("get-x"),
            list(vec![]),
            list(vec![atom("return"), atom("this:x")]),
        ]);
        let cls = list(vec![
            atom("class"),
            atom("Point"),
            list(vec![]),
            ctor,
            method,
        ]);

        let forms = vec![cls];
        let js = emit_module_js(&forms).unwrap();

        assert!(js.contains("class Point {"));
        assert!(js.contains("constructor(x)"));
        assert!(js.contains("this.x = x"));
        assert!(js.contains("getX()"));
        assert!(js.contains("return this.x"));
    }

    #[test]
    fn private_host_invocation_is_lazy_backend_and_uses_exact_node() {
        let call = list(vec![atom("saved"), atom("receiver"), atom("argv")]);
        let forms = vec![str_lit("use strict"), call];
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &forms[1],
        };
        let js = emit_module_with_invocations(&forms, &[request]).unwrap();
        assert_eq!(
            js,
            "\"use strict\";\nfunction lyknHostReflectApply0(fn, receiver, argv) { return Reflect.apply(fn, receiver, argv); }\nlyknHostReflectApply0(saved, receiver, argv);\n"
        );
    }

    #[test]
    fn private_host_invocation_uses_inline_module_for_module_reflect_binding() {
        let call = list(vec![atom("saved"), atom("receiver"), atom("argv")]);
        let forms = vec![
            list(vec![atom("const"), atom("Reflect"), atom("local")]),
            call,
        ];
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &forms[1],
        };
        let js = emit_module_with_invocations(&forms, &[request]).unwrap();
        let import = format!(
            "import {{apply as lyknHostReflectApply0}} from \"{}\";",
            host_invocation::INLINE_APPLY_MODULE
        );
        assert_eq!(js.matches(host_invocation::INLINE_APPLY_MODULE).count(), 1);
        assert!(js.contains(&import));
        assert!(js.contains("lyknHostReflectApply0(saved, receiver, argv);"));
        assert!(!js.contains("function lyknHostReflectApply0"));
    }

    #[test]
    fn private_host_invocation_requires_stable_atoms_and_owned_anchor() {
        let nested = list(vec![
            atom("saved"),
            list(vec![atom("receiver")]),
            atom("argv"),
        ]);
        let nested_forms = vec![nested];
        let nested_request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &nested_forms[0],
        };
        assert!(emit_module_with_invocations(&nested_forms, &[nested_request]).is_err());

        let member = list(vec![atom("saved"), atom("receiver:method"), atom("argv")]);
        let member_forms = vec![member];
        let member_request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &member_forms[0],
        };
        assert!(emit_module_with_invocations(&member_forms, &[member_request]).is_err());

        for invalid in ["", "this", "true", "null", "super"] {
            let call = list(vec![atom("saved"), atom(invalid), atom("argv")]);
            let forms = vec![call];
            let request = host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor: &forms[0],
            };
            assert!(emit_module_with_invocations(&forms, &[request]).is_err());
        }

        let call = list(vec![atom("saved"), atom("undefined"), atom("argv")]);
        let forms = vec![call.clone()];
        let orphan = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &call,
        };
        assert!(emit_module_with_invocations(&forms, &[orphan]).is_err());

        let call = list(vec![atom("saved"), atom("undefined"), atom("argv")]);
        let forms = vec![call];
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &forms[0],
        };
        assert!(emit_module_with_invocations(&forms, &[request]).is_ok());
    }

    #[test]
    fn private_host_invocation_uses_module_binding_roles() {
        let module_bindings = [
            "(const Reflect! local) (saved receiver argv)",
            "(import \"./remote.js\" ((alias apply Reflect!))) (saved receiver argv)",
            "(export (function Reflect! () (return 1))) (saved receiver argv)",
            "(export default (function Reflect! () (return 1))) (saved receiver argv)",
            "(export (async (function Reflect! () (return 1)))) (saved receiver argv)",
            "(block (var Reflect! 1)) (saved receiver argv)",
        ];
        for source in module_bindings {
            let forms = fixture_forms(source);
            assert!(
                crate::protected_host::module_binds_reflect(&forms),
                "expected module Reflect binding in {source}"
            );
            let ordinary = emit_module_js(&forms).unwrap();
            assert!(!ordinary.contains(host_invocation::INLINE_APPLY_MODULE));
            assert_eq!(ordinary, emit_module_with_invocations(&forms, &[]).unwrap());
            let anchor = forms.iter().find_map(find_saved_call).unwrap();
            let request = host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor,
            };
            let requested = emit_module_with_invocations(&forms, &[request]).unwrap();
            assert_eq!(
                requested
                    .matches(host_invocation::INLINE_APPLY_MODULE)
                    .count(),
                1,
                "expected one inline module import for {source}"
            );
            assert!(requested.contains("import {apply as lyknHostReflectApply0}"));
            assert!(requested.contains("lyknHostReflectApply0(saved, receiver, argv);"));
            assert!(!requested.contains("function lyknHostReflectApply0"));
            if source.starts_with("(import") {
                assert!(
                    requested
                        .find(host_invocation::INLINE_APPLY_MODULE)
                        .unwrap()
                        < requested.find("./remote.js").unwrap()
                );
            }
        }

        let eligible = [
            "(export \"./remote.js\" (names Reflect)) (saved receiver argv)",
            "(function local (Reflect) (saved receiver argv))",
            "(const globalThis local) (saved receiver argv)",
        ];
        for source in eligible {
            let forms = fixture_forms(source);
            assert!(
                !crate::protected_host::module_binds_reflect(&forms),
                "external, nested or globalThis-only name must not bind module Reflect: {source}"
            );
            let anchor = forms.iter().find_map(find_saved_call).unwrap();
            let request = host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor,
            };
            let requested = emit_module_with_invocations(&forms, &[request]).unwrap();
            assert!(requested.contains("function lyknHostReflectApply0"));
            assert!(!requested.contains(host_invocation::INLINE_APPLY_MODULE));
        }

        let ordinary_call = fixture_forms("(bind Reflect! local) (saved receiver argv)");
        assert!(!crate::protected_host::module_binds_reflect(&ordinary_call));
        let ordinary_anchor = ordinary_call.iter().find_map(find_saved_call).unwrap();
        let ordinary_request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: ordinary_anchor,
        };
        let ordinary_output =
            emit_module_with_invocations(&ordinary_call, &[ordinary_request]).unwrap();
        assert!(ordinary_output.contains("bind(Reflect, local);"));
        assert!(ordinary_output.contains("function lyknHostReflectApply0"));
        assert!(!ordinary_output.contains(host_invocation::INLINE_APPLY_MODULE));

        let ordinary_write =
            fixture_forms("(bind Reflect! local) (saved receiver argv) (= Reflect:apply 0)");
        let expected = "host-contract v2: write to protected slot Reflect.apply";
        assert!(matches!(
            emit_module_js(&ordinary_write),
            Err(crate::error::LyknError::Codegen(diagnostic)) if diagnostic.message == expected
        ));
        let write_anchor = ordinary_write.iter().find_map(find_saved_call).unwrap();
        let write_request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: write_anchor,
        };
        assert!(matches!(
            emit_module_with_invocations(&ordinary_write, &[write_request]),
            Err(crate::error::LyknError::Codegen(diagnostic)) if diagnostic.message == expected
        ));

        for source in [
            "(export (function Reflect! () (return 1))) (= Reflect:apply 0) (saved receiver argv)",
            "(export (async (function Reflect! () (return 1)))) (= Reflect:apply 0) (saved receiver argv)",
        ] {
            let forms = fixture_forms(source);
            assert!(crate::protected_host::module_binds_reflect(&forms));
            let ordinary = emit_module_js(&forms).unwrap();
            assert!(ordinary.contains("Reflect.apply = 0;"));
            assert!(!ordinary.contains(host_invocation::INLINE_APPLY_MODULE));
            let anchor = forms.iter().find_map(find_saved_call).unwrap();
            let request = host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor,
            };
            let requested = emit_module_with_invocations(&forms, &[request]).unwrap();
            assert_eq!(
                requested
                    .matches(host_invocation::INLINE_APPLY_MODULE)
                    .count(),
                1
            );
        }

        let multiple =
            fixture_forms("(const Reflect local) (saved receiver argv) (other target args)");
        let requests = multiple
            .iter()
            .skip(1)
            .map(|anchor| host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor,
            })
            .collect::<Vec<_>>();
        let requested = emit_module_with_invocations(&multiple, &requests).unwrap();
        assert_eq!(
            requested
                .matches(host_invocation::INLINE_APPLY_MODULE)
                .count(),
            1
        );
        assert!(requested.contains("lyknHostReflectApply0(saved, receiver, argv);"));
        assert!(requested.contains("lyknHostReflectApply0(other, target, args);"));
    }

    fn fixture_forms(source: &str) -> Vec<SExpr> {
        crate::reader::read(source).unwrap()
    }

    fn find_saved_call(node: &SExpr) -> Option<&SExpr> {
        if let Some(values) = node.as_list() {
            if values.len() == 3
                && values[0].as_atom() == Some("saved")
                && values[1].as_atom() == Some("receiver")
                && values[2].as_atom() == Some("argv")
            {
                return Some(node);
            }
            for child in values {
                if let Some(found) = find_saved_call(child) {
                    return Some(found);
                }
            }
        } else if let SExpr::Cons { car, cdr, .. } = node {
            return find_saved_call(car).or_else(|| find_saved_call(cdr));
        }
        None
    }

    fn native_fixture_source(name: &str) -> &'static str {
        match name {
            "absent" => {
                include_str!("../../../../test/fixtures/lazy-protected-invocation/absent.lisp")
            }
            "provider" => {
                include_str!("../../../../test/fixtures/lazy-protected-invocation/provider.lisp")
            }
            "shaken-entry" => include_str!(
                "../../../../test/fixtures/lazy-protected-invocation/shaken-entry.lisp"
            ),
            "live-entry" => {
                include_str!("../../../../test/fixtures/lazy-protected-invocation/live-entry.lisp")
            }
            "retained-observer" => include_str!(
                "../../../../test/fixtures/lazy-protected-invocation/retained-observer.lisp"
            ),
            _ => unreachable!(),
        }
    }

    fn compile_provider_fixture() -> String {
        let forms = fixture_forms(native_fixture_source("provider"));
        let anchor = forms.iter().find_map(find_saved_call).unwrap();
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor,
        };
        emit_module_with_invocations(&forms, &[request]).unwrap()
    }

    fn compile_collision_fixture() -> String {
        let forms = fixture_forms(include_str!(
            "../../../../test/fixtures/lazy-protected-invocation/collision.lisp"
        ));
        let anchor = forms.iter().find_map(find_saved_call).unwrap();
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor,
        };
        emit_module_with_invocations(&forms, &[request]).unwrap()
    }

    fn compile_fallback_provider_fixture() -> String {
        let forms = fixture_forms(include_str!(
            "../../../../test/fixtures/lazy-protected-invocation/fallback-provider.lisp"
        ));
        let anchor = forms.iter().find_map(find_saved_call).unwrap();
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor,
        };
        emit_module_with_invocations(&forms, &[request]).unwrap()
    }

    fn compile_fallback_eval_fixture() -> String {
        let forms = fixture_forms(include_str!(
            "../../../../test/fixtures/lazy-protected-invocation/fallback-eval.lisp"
        ));
        let anchor = forms.iter().find_map(find_saved_call).unwrap();
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor,
        };
        emit_module_with_invocations(&forms, &[request]).unwrap()
    }

    fn write_fixture(root: &std::path::Path, filename: &str, contents: &str) {
        fs::create_dir_all(root).unwrap();
        fs::write(root.join(filename), contents).unwrap();
    }

    #[test]
    fn private_host_invocation_materializes_four_native_proof_inputs() {
        let (evidence_root, _temporary) = match std::env::var_os("LYKN_INTRINSIC_EVIDENCE_DIR") {
            Some(path) => (PathBuf::from(path), None),
            None => {
                let temporary = tempfile::tempdir().unwrap();
                (temporary.path().to_path_buf(), Some(temporary))
            }
        };
        let root = evidence_root.join("native");

        let absent = emit_module_js(&fixture_forms(native_fixture_source("absent"))).unwrap();
        assert!(!absent.contains("function lyknHostReflectApply"));
        assert!(!absent.contains("Reflect.apply"));
        write_fixture(&root.join("absent"), "absent.js", &absent);

        let provider = compile_provider_fixture();
        assert!(provider.contains("function lyknHostReflectApply2"));
        assert!(provider.contains("lyknHostReflectApply2(saved, receiver, argv)"));
        let shaken_entry =
            emit_module_js(&fixture_forms(native_fixture_source("shaken-entry"))).unwrap();
        write_fixture(&root.join("shaken"), "provider.js", &provider);
        write_fixture(&root.join("shaken"), "entry.js", &shaken_entry);

        write_fixture(&root.join("retained"), "provider.js", &provider);
        let observer =
            emit_module_js(&fixture_forms(native_fixture_source("retained-observer"))).unwrap();
        write_fixture(&root.join("retained"), "observer.js", &observer);

        let live_entry =
            emit_module_js(&fixture_forms(native_fixture_source("live-entry"))).unwrap();
        write_fixture(&root.join("live"), "provider.js", &provider);
        write_fixture(&root.join("live"), "entry.js", &live_entry);
        assert!(live_entry.contains("invoke("));
        assert!(live_entry.contains("function*"));

        let collision = compile_collision_fixture();
        assert!(collision.contains("function lyknHostReflectApply2(fn, receiver, argv)"));
        assert!(collision.contains("lyknHostReflectApply1"));

        let fallback_provider = compile_fallback_provider_fixture();
        assert_eq!(
            fallback_provider
                .matches(host_invocation::INLINE_APPLY_MODULE)
                .count(),
            1
        );
        assert!(fallback_provider.contains("const Reflect = \"provider\";"));
        assert!(fallback_provider.contains("const marker = Reflect;"));
        assert!(fallback_provider.contains("import {apply as lyknHostReflectApply2}"));
        assert!(fallback_provider.contains("lyknHostReflectApply2(saved, receiver, argv)"));
        assert!(!fallback_provider.contains("function lyknHostReflectApply2"));
        assert!(
            fallback_provider.find("\"use strict\";").unwrap()
                < fallback_provider.find("import {apply as").unwrap()
        );

        let fallback_eval = compile_fallback_eval_fixture();
        assert_eq!(
            fallback_eval
                .matches(host_invocation::INLINE_APPLY_MODULE)
                .count(),
            1
        );
        assert!(
            fallback_eval.contains("import {current as Reflect, advance} from \"./state.js\";")
        );
        assert!(fallback_eval.contains("import {apply as lyknHostReflectApply0}"));
        assert!(fallback_eval.contains("lyknHostReflectApply0(saved, receiver, argv)"));

        write_fixture(
            &root.join("fallback-shaken"),
            "provider.js",
            &fallback_provider,
        );
        write_fixture(&root.join("fallback-shaken"), "entry.js", &shaken_entry);
        write_fixture(
            &root.join("fallback-retained"),
            "provider.js",
            &fallback_provider,
        );
        write_fixture(&root.join("fallback-retained"), "observer.js", &observer);
        write_fixture(
            &root.join("fallback-live"),
            "provider.js",
            &fallback_provider,
        );
        write_fixture(&root.join("fallback-live"), "entry.js", &live_entry);
        let state = fixture_forms(include_str!(
            "../../../../test/fixtures/lazy-protected-invocation/fallback-state.lisp"
        ));
        write_fixture(&root.join("fallback-eval"), "eval.js", &fallback_eval);
        write_fixture(
            &root.join("fallback-eval"),
            "state.js",
            &emit_module_js(&state).unwrap(),
        );
    }
}
