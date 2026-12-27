//! Exhaustiveness and reachability checking for `match` expressions.
//!
//! Wires the Maranget algorithm to the surface `Match` form. Includes
//! type inference from patterns and enhanced diagnostics for blessed types.

use crate::ast::surface::{MatchClause, Pattern, SurfaceForm};
use crate::diagnostics::{Diagnostic, Severity};

use super::lexical_owners::LexicalOwners;
use super::local_types::{LocalTypes, OwnerRef};
use super::maranget;
use super::match_subject::{MatchObservation, SubjectProof};
use super::pattern::{DeconPattern, deconstruct_pattern};
use super::type_registry::TypeRegistry;

/// Check a `Match` form for exhaustiveness and unreachable clauses.
pub fn check_match(form: &SurfaceForm, registry: &TypeRegistry) -> Vec<Diagnostic> {
    check_match_with_owner_lookup(form, registry, |_| None, false)
}

/// Check only the source fallback contract for a directly eligible `:any`
/// subject. This deliberately does not infer or validate a constructor domain.
pub(super) fn check_explicit_any_fallback(form: &SurfaceForm) -> Option<Diagnostic> {
    let SurfaceForm::Match { clauses, span, .. } = form else {
        return None;
    };
    let has_unguarded_fallback = clauses.iter().any(|clause| {
        clause.guard.is_none()
            && matches!(
                clause.pattern,
                Pattern::Wildcard(_) | Pattern::Binding { .. }
            )
    });
    (!has_unguarded_fallback).then(|| Diagnostic {
        severity: Severity::Error,
        message: "non-exhaustive match: an explicit :any subject requires an unguarded fallback"
            .into(),
        span: *span,
        suggestion: Some("add an unguarded wildcard `_` or binding clause".into()),
    })
}

pub(super) fn check_match_with_local_types(
    form: &SurfaceForm,
    registry: &TypeRegistry,
    local_types: &LocalTypes,
    owners: &LexicalOwners,
    forms: &[SurfaceForm],
) -> Vec<Diagnostic> {
    let open_generic = match form {
        SurfaceForm::Match { clauses, .. } => {
            has_open_generic_pattern(clauses, local_types, owners)
        }
        _ => false,
    };
    check_match_with_owner_lookup(
        form,
        registry,
        |name| {
            let case = registry.local_case(name)?;
            local_types
                .case_owner_name(case, forms)
                .map(|_| &case.owner)
        },
        open_generic,
    )
}

fn has_open_generic_pattern(
    clauses: &[MatchClause],
    local_types: &LocalTypes,
    owners: &LexicalOwners,
) -> bool {
    clauses.iter().any(|clause| {
        let Pattern::QualifiedConstructor {
            occurrence: Some(id),
            ..
        } = &clause.pattern
        else {
            return false;
        };
        owners
            .qualified_pattern_case(*id)
            .and_then(|case| local_types.owner_source_ordinal(&case.owner))
            .is_some_and(|ordinal| local_types.is_generic_at(ordinal))
    })
}

fn check_match_with_owner_lookup<'a>(
    form: &SurfaceForm,
    registry: &TypeRegistry,
    local_owner: impl Fn(&str) -> Option<&'a OwnerRef>,
    open_generic: bool,
) -> Vec<Diagnostic> {
    let (_target, clauses, span) = match form {
        SurfaceForm::Match {
            target,
            clauses,
            span,
        } => (target, clauses, *span),
        _ => return Vec::new(),
    };

    let mut diagnostics = Vec::new();

    // Infer the matched type from patterns
    let _inferred_type = infer_match_type(clauses, registry, &local_owner, &mut diagnostics);
    if !diagnostics.is_empty() {
        return diagnostics;
    }

    // Deconstruct patterns
    let mut decon_patterns: Vec<(DeconPattern, bool)> = Vec::new();
    for clause in clauses {
        match deconstruct_pattern(&clause.pattern, registry) {
            Ok(dp) => decon_patterns.push((dp, clause.guard.is_some())),
            Err(diag) => diagnostics.push(diag),
        }
    }
    if !diagnostics.is_empty() {
        return diagnostics;
    }

    // Build matrix for exhaustiveness (exclude guarded clauses since
    // guards can fail at runtime)
    let exhaust_matrix: Vec<Vec<DeconPattern>> = if open_generic {
        Vec::new()
    } else {
        decon_patterns
            .iter()
            .filter(|(_, guarded)| !guarded)
            .map(|(p, _)| vec![p.clone()])
            .collect()
    };

    // Check exhaustiveness
    if !open_generic && !maranget::is_exhaustive(&exhaust_matrix, 1, registry) {
        let uncovered = maranget::find_uncovered(&exhaust_matrix, 1, registry);
        if uncovered.is_empty() {
            // Generic non-exhaustive message when we cannot determine
            // specific witnesses (e.g., literals only)
            diagnostics.push(Diagnostic {
                severity: Severity::Error,
                message: "non-exhaustive match: not all cases are covered".into(),
                span,
                suggestion: Some("add a wildcard `_` clause or cover all variants".into()),
            });
        } else {
            for witness in &uncovered {
                let msg = format_uncovered_message(witness, registry);
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: msg,
                    span,
                    suggestion: Some("add a wildcard `_` clause or cover all variants".into()),
                });
            }
        }
    }

    diagnostics.extend(check_reachability(
        clauses,
        &decon_patterns,
        registry,
        open_generic,
    ));

    diagnostics
}

/// Prepare diagnostics from a provisional match proof and full-owner facts.
///
/// Unlike [`check_match_with_local_types`], this path takes its subject domain
/// from the native producer proof, not from constructor spellings in the arms.
/// The caller publishes these diagnostics only after whole-unit invalidation
/// has left the occurrence proved. Pattern validation, reachability policy and
/// diagnostic formatting remain shared with the legacy checker.
pub(super) fn check_proved_match(
    form: &SurfaceForm,
    registry: &TypeRegistry,
    local_types: &LocalTypes,
    owner_facts: &LexicalOwners,
    forms: &[SurfaceForm],
    observation: &MatchObservation,
) -> Vec<Diagnostic> {
    let augmented;
    let registry = if local_types.has_graph() {
        augmented = local_types.match_registry(registry, forms);
        &augmented
    } else {
        registry
    };
    let SurfaceForm::Match { clauses, span, .. } = form else {
        return Vec::new();
    };
    let SubjectProof::Proven { owner, .. } = &observation.proof else {
        return Vec::new();
    };
    let Some(owner_name) = local_types.owner_name(owner, forms) else {
        return Vec::new();
    };

    let mut decon_patterns = Vec::with_capacity(clauses.len());
    let mut diagnostics = Vec::new();
    for clause in clauses {
        match deconstruct_authenticated_pattern(
            &clause.pattern,
            registry,
            local_types,
            owner_facts,
            forms,
        ) {
            Ok(pattern) => decon_patterns.push((pattern, clause.guard.is_some())),
            Err(diagnostic) => diagnostics.push(diagnostic),
        }
    }
    if !diagnostics.is_empty() {
        return diagnostics;
    }

    if let Some(wrong_owner) = &observation.wrong_owner {
        let clause = &clauses[wrong_owner.index];
        return vec![Diagnostic {
            severity: Severity::Error,
            message: format!(
                "constructor '{}' belongs to a different type; expected a constructor from '{owner_name}'",
                wrong_owner.name
            ),
            span: clause.span,
            suggestion: Some(format!("use a constructor declared by '{owner_name}'")),
        }];
    }

    for missing in &observation.missing {
        let Some(field_count) = local_types.case_field_count(&missing.case, forms) else {
            continue;
        };
        let witness = DeconPattern::Constructor {
            type_name: owner_name.to_owned(),
            ctor_name: missing.name.clone(),
            fields: vec![DeconPattern::Wildcard; field_count],
        };
        diagnostics.push(Diagnostic {
            severity: Severity::Error,
            message: format_uncovered_message(&[witness], registry),
            span: *span,
            suggestion: Some("add a wildcard `_` clause or cover all variants".into()),
        });
    }

    diagnostics.extend(check_reachability(
        clauses,
        &decon_patterns,
        registry,
        false,
    ));

    diagnostics
}

/// Check a match with authenticated qualified patterns and an unknown subject.
pub(super) fn check_interface_match(
    form: &SurfaceForm,
    registry: &TypeRegistry,
    local_types: &LocalTypes,
    owners: &LexicalOwners,
    forms: &[SurfaceForm],
) -> Vec<Diagnostic> {
    let SurfaceForm::Match { clauses, span, .. } = form else {
        return Vec::new();
    };
    let registry = local_types.match_registry(registry, forms);
    let mut patterns = Vec::new();
    for clause in clauses {
        match deconstruct_authenticated_pattern(
            &clause.pattern,
            &registry,
            local_types,
            owners,
            forms,
        ) {
            Ok(pattern) => patterns.push((pattern, clause.guard.is_some())),
            Err(error) => return vec![error],
        }
    }
    let open_generic = has_open_generic_pattern(clauses, local_types, owners);
    let matrix = if open_generic {
        Vec::new()
    } else {
        patterns
            .iter()
            .filter(|(_, guarded)| !guarded)
            .map(|(pattern, _)| vec![pattern.clone()])
            .collect::<Vec<_>>()
    };
    let mut diagnostics = Vec::new();
    if !open_generic && !maranget::is_exhaustive(&matrix, 1, &registry) {
        diagnostics.push(Diagnostic {
            severity: Severity::Error,
            message: "non-exhaustive match: not all cases are covered".into(),
            span: *span,
            suggestion: Some("add a wildcard `_` clause or cover all variants".into()),
        });
    }
    diagnostics.extend(check_reachability(
        clauses,
        &patterns,
        &registry,
        open_generic,
    ));
    diagnostics
}

pub(super) fn deconstruct_authenticated_pattern(
    pattern: &Pattern,
    registry: &TypeRegistry,
    local_types: &LocalTypes,
    owner_facts: &LexicalOwners,
    forms: &[SurfaceForm],
) -> Result<DeconPattern, Diagnostic> {
    match pattern {
        Pattern::Wildcard(_)
        | Pattern::Binding { .. }
        | Pattern::Literal(_)
        | Pattern::Constructor { .. }
        | Pattern::Obj { .. } => deconstruct_pattern(pattern, registry),
        Pattern::QualifiedConstructor {
            occurrence: Some(id),
            bindings,
            ..
        } => {
            let case = owner_facts
                .qualified_pattern_case(*id)
                .ok_or_else(|| Diagnostic {
                    severity: Severity::Error,
                    message: "qualified pattern lost its resolved case".into(),
                    span: pattern_span(pattern),
                    suggestion: None,
                })?;
            let owner_name =
                local_types
                    .owner_name(&case.owner, forms)
                    .ok_or_else(|| Diagnostic {
                        severity: Severity::Error,
                        message: "qualified pattern lost its resolved owner".into(),
                        span: pattern_span(pattern),
                        suggestion: None,
                    })?;
            let case_name = local_types
                .case_name(case, forms)
                .ok_or_else(|| Diagnostic {
                    severity: Severity::Error,
                    message: "qualified pattern lost its resolved case name".into(),
                    span: pattern_span(pattern),
                    suggestion: None,
                })?;
            Ok(DeconPattern::Constructor {
                type_name: if local_types.has_graph() {
                    local_types
                        .match_owner_key(&case.owner)
                        .unwrap_or_else(|| owner_name.to_owned())
                } else {
                    owner_name.to_owned()
                },
                ctor_name: crate::codegen::names::to_js_identifier(case_name),
                fields: bindings
                    .iter()
                    .map(|child| {
                        deconstruct_authenticated_pattern(
                            child,
                            registry,
                            local_types,
                            owner_facts,
                            forms,
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            })
        }
        Pattern::QualifiedConstructor { .. } => Err(Diagnostic {
            severity: Severity::Error,
            message: "qualified pattern has no resolved occurrence".into(),
            span: pattern_span(pattern),
            suggestion: None,
        }),
    }
}

fn pattern_span(pattern: &Pattern) -> crate::reader::source_loc::Span {
    match pattern {
        Pattern::Wildcard(span) => *span,
        Pattern::Literal(value) => value.span(),
        Pattern::Binding { span, .. }
        | Pattern::Constructor { span, .. }
        | Pattern::QualifiedConstructor { span, .. }
        | Pattern::Obj { span, .. } => *span,
    }
}

/// Reuse the single established S23/S24 reachability policy for both match
/// domains. Only prior unguarded rows without structural constraints count.
fn check_reachability(
    clauses: &[MatchClause],
    decon_patterns: &[(DeconPattern, bool)],
    registry: &TypeRegistry,
    open_generic: bool,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut prior_matrix: Vec<Vec<DeconPattern>> = Vec::new();
    for (index, (pattern, guarded)) in decon_patterns.iter().enumerate() {
        let row = vec![pattern.clone()];
        let catchall = matches!(pattern, DeconPattern::Wildcard);
        let prior_catchall = prior_matrix
            .iter()
            .any(|row| matches!(row.as_slice(), [DeconPattern::Wildcard]));
        if !maranget::is_useful(&prior_matrix, &row, registry)
            && !(open_generic && catchall && !prior_catchall)
        {
            diagnostics.push(Diagnostic {
                severity: Severity::Warning,
                message: "unreachable match clause".into(),
                span: clauses[index].span,
                suggestion: Some("remove this clause or reorder patterns".into()),
            });
        }
        if !guarded && !contains_structural(pattern) {
            prior_matrix.push(row);
        }
    }
    diagnostics
}

/// Return whether a pattern contains a structural constraint at any depth.
fn contains_structural(pattern: &DeconPattern) -> bool {
    match pattern {
        DeconPattern::Structural { .. } => true,
        DeconPattern::Constructor { fields, .. } => fields.iter().any(contains_structural),
        DeconPattern::Literal(_) | DeconPattern::Wildcard | DeconPattern::TypeKeyword(_) => false,
    }
}

/// Infer which type the match is dispatching on by inspecting patterns.
///
/// Five inference rules:
/// 1. Constructor pattern → owning type
/// 2. All clauses are wildcards/bindings → no type constraint (return None)
/// 3. Mixed constructors from different types → error
/// 4. Literal-only → no type constraint
/// 5. Combination of constructors and wildcards → use constructor type
fn infer_match_type<'a>(
    clauses: &[MatchClause],
    registry: &TypeRegistry,
    local_owner: &impl Fn(&str) -> Option<&'a OwnerRef>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let mut inferred: Option<(String, Option<&'a OwnerRef>)> = None;

    for clause in clauses {
        if let Some((type_name, owner)) =
            extract_type_from_pattern(&clause.pattern, registry, local_owner)
        {
            match &inferred {
                None => inferred = Some((type_name, owner)),
                Some((existing_name, existing_owner))
                    if !same_owner(existing_name, existing_owner, &type_name, &owner) =>
                {
                    diagnostics.push(Diagnostic {
                        severity: Severity::Error,
                        message: format!(
                            "mixed constructor types in match: expected '{existing_name}', found '{type_name}'"
                        ),
                        span: clause.span,
                        suggestion: Some(
                            "all constructor patterns in a match must belong to the same type"
                                .into(),
                        ),
                    });
                    return None;
                }
                _ => {}
            }
        }
    }

    inferred.map(|(name, _)| name)
}

/// Extract the owning type name from a pattern, if it contains a constructor.
fn extract_type_from_pattern<'a>(
    pat: &Pattern,
    registry: &TypeRegistry,
    local_owner: &impl Fn(&str) -> Option<&'a OwnerRef>,
) -> Option<(String, Option<&'a OwnerRef>)> {
    match pat {
        Pattern::Constructor { name, .. } => registry
            .owning_type_of(name)
            .map(|td| (td.name.clone(), local_owner(name))),
        _ => None,
    }
}

fn same_owner(
    existing_name: &str,
    existing_owner: &Option<&OwnerRef>,
    current_name: &str,
    current_owner: &Option<&OwnerRef>,
) -> bool {
    match (existing_owner, current_owner) {
        (Some(existing), Some(current)) => existing == current,
        _ => existing_name == current_name,
    }
}

/// Format a human-readable message for uncovered patterns, with enhanced
/// messages for blessed types like `Option` and `Result`.
fn format_uncovered_message(witness: &[DeconPattern], registry: &TypeRegistry) -> String {
    let parts: Vec<String> = witness
        .iter()
        .map(|p| format_pattern(p, registry))
        .collect();
    let pattern_str = parts.join(", ");

    // Check if any uncovered constructor belongs to a blessed type
    for p in witness {
        if let DeconPattern::Constructor { type_name, .. } = p
            && let Some(td) = registry.lookup_type(type_name)
            && td.is_blessed
        {
            return format!(
                "non-exhaustive match: missing '{pattern_str}' \
                         (the {type_name} type must be fully destructured)"
            );
        }
    }

    format!("non-exhaustive match: missing '{pattern_str}'")
}

/// Format a single deconstructed pattern for display.
#[expect(
    clippy::only_used_in_recursion,
    reason = "registry needed for recursive field formatting"
)]
fn format_pattern(pat: &DeconPattern, registry: &TypeRegistry) -> String {
    match pat {
        DeconPattern::Constructor {
            ctor_name, fields, ..
        } => {
            if fields.is_empty() {
                ctor_name.clone()
            } else {
                let inner: Vec<String> =
                    fields.iter().map(|f| format_pattern(f, registry)).collect();
                format!("({} {})", ctor_name, inner.join(" "))
            }
        }
        DeconPattern::Literal(lit) => format!("{lit:?}"),
        DeconPattern::Wildcard => "_".into(),
        DeconPattern::Structural { keys } => {
            let pairs: Vec<String> = keys
                .iter()
                .map(|(k, v)| format!("{k}: {}", format_pattern(v, registry)))
                .collect();
            format!("{{{}}}", pairs.join(", "))
        }
        DeconPattern::TypeKeyword(kw) => format!(":{kw}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::prelude::register_prelude_types;
    use crate::analysis::type_registry::{ConstructorDef, TypeDef, TypeRegistry};
    use crate::ast::sexpr::SExpr;
    use crate::ast::surface::{MatchClause, Pattern, SurfaceForm};
    use crate::reader::source_loc::Span;

    fn span() -> Span {
        Span::default()
    }

    fn analyze_source(
        source: &str,
    ) -> Result<crate::analysis::AnalyzedUnit, crate::analysis::AnalysisFailure> {
        let parsed = crate::reader::read(source).expect("fixture parses");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("fixture classifies");
        crate::analysis::analyze(forms)
    }

    fn analyze_strict_source(
        source: &str,
    ) -> Result<crate::analysis::AnalyzedUnit, crate::analysis::AnalysisFailure> {
        let parsed = crate::reader::read(source).expect("fixture parses");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("fixture classifies");
        crate::analysis::analyze_strict_source(forms)
    }

    #[test]
    fn native_flat_case_matches_use_admitted_unit_cases_and_prelude_cases() {
        let local = analyze_source(
            "(type Packet :constructors ((Box :number value) Empty))\n\
             (match packet ((Box value) value) (Empty 0))",
        )
        .expect("local fielded flat match analyzes");
        assert!(local.type_registry().local_case("Box").is_some());
        assert!(local.type_registry().local_case("Empty").is_some());

        let prelude = analyze_source("(match option ((Some value) value) (None 0))")
            .expect("prelude cases remain name-based");
        assert!(prelude.type_registry().local_case("Some").is_none());

        let shadowed_prelude = analyze_source(
            "(type Option :constructors ((Some :number value) (None)))\n\
             (match option ((Some value) value) (None 0))",
        )
        .expect("local prelude shadow uses its unit-owned cases");
        assert!(
            shadowed_prelude
                .type_registry()
                .local_case("Some")
                .is_some()
        );
        assert!(
            shadowed_prelude
                .type_registry()
                .local_case("None")
                .is_some()
        );
    }

    #[test]
    fn native_mixed_root_patterns_keep_the_existing_diagnostic() {
        let failure = analyze_source(
            "(type First :constructors ((One)))\n\
             (type Second :constructors ((Two)))\n\
             (match value ((One) 1) ((Two) 2))",
        )
        .expect_err("different local owners in one root match are rejected");
        assert!(
            failure
                .to_string()
                .contains("mixed constructor types in match: expected 'First', found 'Second'")
        );
    }

    #[test]
    fn open_generic_fallback_reachability_does_not_assume_owner_membership() {
        let open = analyze_strict_source(
            "(import \"./foreign.js\" (receive))\n\
             (type (Receipt T) :constructors ((Issued :T value) Pending))\n\
             (match (receive)\n\
               ((Receipt:Issued value) \"issued\")\n\
               (Receipt:Pending \"pending\")\n\
               (_ \"foreign\"))",
        )
        .expect("the unguarded fallback is required for an open subject");
        assert!(
            !open.diagnostics().iter().any(|diagnostic| {
                diagnostic.severity == Severity::Warning
                    && diagnostic.message == "unreachable match clause"
            }),
            "{:#?}",
            open.diagnostics()
        );

        let redundant = analyze_strict_source(
            "(import \"./foreign.js\" (receive))\n\
             (type (Receipt T) :constructors ((Issued :T value) Pending))\n\
             (match (receive)\n\
               ((Receipt:Issued value) \"issued\")\n\
               ((Receipt:Issued value) \"duplicate\")\n\
               (Receipt:Pending \"pending\")\n\
               (_ \"foreign\")\n\
               (Receipt:Pending \"after fallback\"))",
        )
        .expect("the open subject retains its fallback");
        assert_eq!(
            redundant
                .diagnostics()
                .iter()
                .filter(|diagnostic| {
                    diagnostic.severity == Severity::Warning
                        && diagnostic.message == "unreachable match clause"
                })
                .count(),
            2,
            "duplicate constructor before and constructor after fallback remain diagnosable"
        );

        let closed = analyze_strict_source(
            "(type (Receipt T) :constructors ((Issued :T value) Pending))\n\
             (bind held (Receipt:Issued 7))\n\
             (match held\n\
               ((Receipt:Issued value) \"issued\")\n\
               (Receipt:Pending \"pending\")\n\
               (_ \"redundant\"))",
        )
        .expect("a proved closed subject keeps ordinary coverage diagnostics");
        assert_eq!(
            closed
                .diagnostics()
                .iter()
                .filter(|diagnostic| {
                    diagnostic.severity == Severity::Warning
                        && diagnostic.message == "unreachable match clause"
                })
                .count(),
            1
        );
    }

    fn registry_with_option() -> TypeRegistry {
        let mut r = TypeRegistry::default();
        register_prelude_types(&mut r);
        r
    }

    fn registry_with_color() -> TypeRegistry {
        let mut r = registry_with_option();
        r.register_type(TypeDef {
            name: "Color".into(),
            module_path: None,
            constructors: vec![
                ConstructorDef {
                    name: "Red".into(),
                    fields: vec![],
                    owning_type: "Color".into(),
                    span: span(),
                },
                ConstructorDef {
                    name: "Green".into(),
                    fields: vec![],
                    owning_type: "Color".into(),
                    span: span(),
                },
                ConstructorDef {
                    name: "Blue".into(),
                    fields: vec![],
                    owning_type: "Color".into(),
                    span: span(),
                },
            ],
            is_blessed: false,
            span: span(),
        })
        .unwrap();
        r
    }

    fn match_form(clauses: Vec<MatchClause>) -> SurfaceForm {
        SurfaceForm::Match {
            target: SExpr::atom("x", span()),
            clauses,
            span: span(),
        }
    }

    fn clause(pattern: Pattern, guard: Option<SExpr>) -> MatchClause {
        MatchClause {
            pattern,
            guard,
            body: vec![SExpr::atom("body", span())],
            span: span(),
        }
    }

    #[test]
    fn test_exhaustive_option_match() {
        let reg = registry_with_option();
        let form = match_form(vec![
            clause(
                Pattern::Constructor {
                    name: "Some".into(),
                    name_span: span(),
                    bindings: vec![Pattern::Wildcard(span())],
                    span: span(),
                },
                None,
            ),
            clause(
                Pattern::Constructor {
                    name: "None".into(),
                    name_span: span(),
                    bindings: vec![],
                    span: span(),
                },
                None,
            ),
        ]);
        let diags = check_match(&form, &reg);
        assert!(diags.is_empty(), "expected no diagnostics, got: {diags:?}");
    }

    #[test]
    fn test_non_exhaustive_option_missing_none() {
        let reg = registry_with_option();
        let form = match_form(vec![clause(
            Pattern::Constructor {
                name: "Some".into(),
                name_span: span(),
                bindings: vec![Pattern::Wildcard(span())],
                span: span(),
            },
            None,
        )]);
        let diags = check_match(&form, &reg);
        assert!(!diags.is_empty());
        assert!(diags.iter().any(|d| d.severity == Severity::Error));
        assert!(diags.iter().any(|d| d.message.contains("None")));
    }

    #[test]
    fn test_non_exhaustive_option_missing_some() {
        let reg = registry_with_option();
        let form = match_form(vec![clause(
            Pattern::Constructor {
                name: "None".into(),
                name_span: span(),
                bindings: vec![],
                span: span(),
            },
            None,
        )]);
        let diags = check_match(&form, &reg);
        assert!(diags.iter().any(|d| d.message.contains("Some")));
    }

    #[test]
    fn test_wildcard_makes_exhaustive() {
        let reg = registry_with_option();
        let form = match_form(vec![
            clause(
                Pattern::Constructor {
                    name: "Some".into(),
                    name_span: span(),
                    bindings: vec![Pattern::Wildcard(span())],
                    span: span(),
                },
                None,
            ),
            clause(Pattern::Wildcard(span()), None),
        ]);
        let diags = check_match(&form, &reg);
        let errors: Vec<_> = diags
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "expected no errors, got: {errors:?}");
    }

    #[test]
    fn test_unreachable_clause_after_wildcard() {
        let reg = registry_with_option();
        let form = match_form(vec![
            clause(Pattern::Wildcard(span()), None),
            clause(
                Pattern::Constructor {
                    name: "Some".into(),
                    name_span: span(),
                    bindings: vec![Pattern::Wildcard(span())],
                    span: span(),
                },
                None,
            ),
        ]);
        let diags = check_match(&form, &reg);
        assert!(diags.iter().any(|d| d.message.contains("unreachable")));
    }

    #[test]
    fn test_duplicate_clause_unreachable() {
        let reg = registry_with_option();
        let form = match_form(vec![
            clause(
                Pattern::Constructor {
                    name: "None".into(),
                    name_span: span(),
                    bindings: vec![],
                    span: span(),
                },
                None,
            ),
            clause(
                Pattern::Constructor {
                    name: "None".into(),
                    name_span: span(),
                    bindings: vec![],
                    span: span(),
                },
                None,
            ),
            clause(
                Pattern::Constructor {
                    name: "Some".into(),
                    name_span: span(),
                    bindings: vec![Pattern::Wildcard(span())],
                    span: span(),
                },
                None,
            ),
        ]);
        let diags = check_match(&form, &reg);
        let warnings: Vec<_> = diags
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .collect();
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].message.contains("unreachable"));
    }

    #[test]
    fn test_guarded_clause_excluded_from_exhaustiveness() {
        let reg = registry_with_option();
        // Some with guard, None without guard -- not exhaustive because
        // the guarded Some could fail
        let form = match_form(vec![
            clause(
                Pattern::Constructor {
                    name: "Some".into(),
                    name_span: span(),
                    bindings: vec![Pattern::Wildcard(span())],
                    span: span(),
                },
                Some(SExpr::atom("guard", span())),
            ),
            clause(
                Pattern::Constructor {
                    name: "None".into(),
                    name_span: span(),
                    bindings: vec![],
                    span: span(),
                },
                None,
            ),
        ]);
        let diags = check_match(&form, &reg);
        assert!(
            diags
                .iter()
                .any(|d| d.severity == Severity::Error && d.message.contains("non-exhaustive"))
        );
    }

    #[test]
    fn test_guarded_constructor_does_not_hide_later_unguarded_constructor() {
        let reg = registry_with_option();
        let some = || Pattern::Constructor {
            name: "Some".into(),
            name_span: span(),
            bindings: vec![Pattern::Wildcard(span())],
            span: span(),
        };
        let none = || Pattern::Constructor {
            name: "None".into(),
            name_span: span(),
            bindings: vec![],
            span: span(),
        };
        let form = match_form(vec![
            clause(some(), Some(SExpr::atom("guard", span()))),
            clause(some(), None),
            clause(none(), None),
        ]);

        let diags = check_match(&form, &reg);
        assert!(diags.is_empty(), "expected no diagnostics, got: {diags:?}");
    }

    #[test]
    fn test_guarded_rows_do_not_hide_later_guarded_or_fallback_rows() {
        let reg = registry_with_option();
        let some = || Pattern::Constructor {
            name: "Some".into(),
            name_span: span(),
            bindings: vec![Pattern::Wildcard(span())],
            span: span(),
        };
        let none = || Pattern::Constructor {
            name: "None".into(),
            name_span: span(),
            bindings: vec![],
            span: span(),
        };
        let guarded = Some(SExpr::atom("guard", span()));
        let form = match_form(vec![
            clause(some(), guarded.clone()),
            clause(some(), guarded),
            clause(some(), None),
            clause(none(), None),
        ]);

        let diags = check_match(&form, &reg);
        assert!(diags.is_empty(), "expected no diagnostics, got: {diags:?}");
    }

    #[test]
    fn test_unguarded_constructor_still_makes_later_guarded_constructor_unreachable() {
        let reg = registry_with_option();
        let some = || Pattern::Constructor {
            name: "Some".into(),
            name_span: span(),
            bindings: vec![Pattern::Wildcard(span())],
            span: span(),
        };
        let guarded_span = Span::new(
            crate::reader::source_loc::SourceLoc { line: 7, column: 4 },
            crate::reader::source_loc::SourceLoc {
                line: 7,
                column: 23,
            },
        );
        let mut guarded_clause = clause(some(), Some(SExpr::atom("guard", span())));
        guarded_clause.span = guarded_span;
        let form = match_form(vec![
            clause(some(), None),
            guarded_clause,
            clause(
                Pattern::Constructor {
                    name: "None".into(),
                    name_span: span(),
                    bindings: vec![],
                    span: span(),
                },
                None,
            ),
        ]);

        let diags = check_match(&form, &reg);
        let warnings: Vec<_> = diags
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .collect();
        assert_eq!(warnings.len(), 1, "expected one warning, got: {diags:?}");
        assert_eq!(
            warnings[0],
            &Diagnostic {
                severity: Severity::Warning,
                message: "unreachable match clause".into(),
                span: guarded_span,
                suggestion: Some("remove this clause or reorder patterns".into()),
            }
        );
    }

    #[test]
    fn test_color_exhaustive() {
        let reg = registry_with_color();
        let form = match_form(vec![
            clause(
                Pattern::Constructor {
                    name: "Red".into(),
                    name_span: span(),
                    bindings: vec![],
                    span: span(),
                },
                None,
            ),
            clause(
                Pattern::Constructor {
                    name: "Green".into(),
                    name_span: span(),
                    bindings: vec![],
                    span: span(),
                },
                None,
            ),
            clause(
                Pattern::Constructor {
                    name: "Blue".into(),
                    name_span: span(),
                    bindings: vec![],
                    span: span(),
                },
                None,
            ),
        ]);
        let diags = check_match(&form, &reg);
        assert!(diags.is_empty(), "expected no diagnostics, got: {diags:?}");
    }

    #[test]
    fn test_mixed_type_constructors_error() {
        let reg = registry_with_color();
        let form = match_form(vec![
            clause(
                Pattern::Constructor {
                    name: "Some".into(),
                    name_span: span(),
                    bindings: vec![Pattern::Wildcard(span())],
                    span: span(),
                },
                None,
            ),
            clause(
                Pattern::Constructor {
                    name: "Red".into(),
                    name_span: span(),
                    bindings: vec![],
                    span: span(),
                },
                None,
            ),
        ]);
        let diags = check_match(&form, &reg);
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("mixed constructor types"))
        );
    }

    #[test]
    fn test_blessed_type_enhanced_message() {
        let reg = registry_with_option();
        let form = match_form(vec![clause(
            Pattern::Constructor {
                name: "Some".into(),
                name_span: span(),
                bindings: vec![Pattern::Wildcard(span())],
                span: span(),
            },
            None,
        )]);
        let diags = check_match(&form, &reg);
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("must be fully destructured"))
        );
    }

    #[test]
    fn test_non_match_form_returns_empty() {
        let reg = registry_with_option();
        let form = SurfaceForm::KernelPassthrough {
            raw: SExpr::atom("x", span()),
            span: span(),
        };
        assert!(check_match(&form, &reg).is_empty());
    }

    #[test]
    fn test_literal_only_match_not_exhaustive() {
        let reg = registry_with_option();
        let form = match_form(vec![
            clause(
                Pattern::Literal(SExpr::Number {
                    value: 1.0,
                    span: span(),
                }),
                None,
            ),
            clause(
                Pattern::Literal(SExpr::Number {
                    value: 2.0,
                    span: span(),
                }),
                None,
            ),
        ]);
        let diags = check_match(&form, &reg);
        assert!(
            diags
                .iter()
                .any(|d| d.severity == Severity::Error && d.message.contains("non-exhaustive"))
        );
    }

    #[test]
    fn test_literal_with_wildcard_exhaustive() {
        let reg = registry_with_option();
        let form = match_form(vec![
            clause(
                Pattern::Literal(SExpr::Number {
                    value: 1.0,
                    span: span(),
                }),
                None,
            ),
            clause(Pattern::Wildcard(span()), None),
        ]);
        let diags = check_match(&form, &reg);
        let errors: Vec<_> = diags
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "expected no errors, got: {errors:?}");
    }

    #[test]
    fn test_unknown_constructor_error() {
        let reg = registry_with_option();
        let form = match_form(vec![clause(
            Pattern::Constructor {
                name: "Bogus".into(),
                name_span: span(),
                bindings: vec![],
                span: span(),
            },
            None,
        )]);
        let diags = check_match(&form, &reg);
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("unknown constructor"))
        );
    }

    #[test]
    fn structural_prior_row_does_not_make_wildcard_unreachable() {
        let unit = analyze_source(
            "(match response\n\
               ((obj :ok true) :success)\n\
               (_ :fallback))",
        )
        .expect("structural match remains accepted");

        let unreachable: Vec<_> = unit
            .diagnostics()
            .iter()
            .filter(|diagnostic| {
                diagnostic.severity == Severity::Warning
                    && diagnostic.message == "unreachable match clause"
            })
            .collect();
        assert!(
            unreachable.is_empty(),
            "an opaque structural predecessor cannot prove the fallback unreachable: {unreachable:?}"
        );
    }

    #[test]
    fn nested_structural_prior_rows_do_not_hide_constructor_fallback() {
        let unit = analyze_source(
            "(type Envelope :constructors ((Entry :object headers :object payload) End))\n\
             (match envelope\n\
               ((Entry _ (obj :kind kind)) kind)\n\
               ((Entry _ _) :fallback)\n\
               (End :end))",
        )
        .expect("nested structural match remains accepted");

        let unreachable: Vec<_> = unit
            .diagnostics()
            .iter()
            .filter(|diagnostic| {
                diagnostic.severity == Severity::Warning
                    && diagnostic.message == "unreachable match clause"
            })
            .collect();
        assert!(
            unreachable.is_empty(),
            "a structural constraint in the later constructor field is opaque for predecessor coverage: {unreachable:?}"
        );
    }

    #[test]
    fn wildcard_prior_row_still_makes_current_structural_row_unreachable() {
        let unit = analyze_source(
            "(match response\n\
               (_ :fallback)\n\
               ((obj :ok true) :success))",
        )
        .expect("wildcard before structural match remains accepted");

        let warnings: Vec<_> = unit
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Warning)
            .collect();
        assert_eq!(
            warnings,
            [&Diagnostic {
                severity: Severity::Warning,
                message: "unreachable match clause".into(),
                span: Span::new(
                    crate::reader::source_loc::SourceLoc { line: 3, column: 1 },
                    crate::reader::source_loc::SourceLoc {
                        line: 3,
                        column: 26
                    },
                ),
                suggestion: Some("remove this clause or reorder patterns".into()),
            }]
        );
    }

    #[test]
    fn unrestricted_constructor_fields_still_hide_current_structural_row() {
        let unit = analyze_source(
            "(type Envelope :constructors ((Entry :object headers :object payload) End))\n\
             (match envelope\n\
               ((Entry _ _) :fallback)\n\
               ((Entry _ (obj :kind value)) value)\n\
               (End :end))",
        )
        .expect("unrestricted constructor fields before structural match remain accepted");

        let warnings: Vec<_> = unit
            .diagnostics()
            .iter()
            .filter(|diagnostic| {
                diagnostic.severity == Severity::Warning
                    && diagnostic.message == "unreachable match clause"
            })
            .collect();
        assert_eq!(
            warnings,
            [&Diagnostic {
                severity: Severity::Warning,
                message: "unreachable match clause".into(),
                span: Span::new(
                    crate::reader::source_loc::SourceLoc { line: 4, column: 1 },
                    crate::reader::source_loc::SourceLoc {
                        line: 4,
                        column: 36
                    },
                ),
                suggestion: Some("remove this clause or reorder patterns".into()),
            }]
        );
    }

    #[test]
    fn structural_only_match_remains_accepted_by_analysis() {
        let unit = analyze_source(
            "(match response\n\
               ((obj :ok true) :success))",
        )
        .expect("structural-only match remains accepted");
        assert!(
            unit.diagnostics().is_empty(),
            "the held open-fallback check must not change in this slice"
        );
    }
}
