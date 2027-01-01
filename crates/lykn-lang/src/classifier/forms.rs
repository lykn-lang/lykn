use std::collections::{HashMap, HashSet};

use crate::ast::sexpr::{AnnotationOccurrenceId, QualifiedCallId, QualifiedPatternId, SExpr};
use crate::ast::surface::*;
use crate::binding::{
    BindingKind, BindingOccurrence, binding_names_in_pattern, bindings_introduced,
};
use crate::codegen::names::direct_member_call_parts;
use crate::diagnostics::{Diagnostic, Severity};
use crate::reader::source_loc::Span;
use crate::semantic_roles::{
    BodyPolicy, ExprUse, ObjectPropertyRole, child_use, function_body_use, normalized_child_role,
    object_property_role, sequence_use,
};

use super::dispatch;

fn levenshtein(a: &str, b: &str) -> usize {
    let n = b.len();
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0; n + 1];
    for (i, ca) in a.chars().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in b.chars().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            curr[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(curr[j] + 1);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[n]
}

fn closest_kernel_form(name: &str) -> Option<&'static str> {
    let (mut best, mut best_dist) = (None, usize::MAX);
    for &form in dispatch::KERNEL_FORMS {
        let d = levenshtein(name, form);
        if d < best_dist {
            best_dist = d;
            best = Some(form);
        }
    }
    if best_dist <= 2 { best } else { None }
}

/// Assign stable per-unit identities to qualified call heads after expansion.
/// The marker follows cloned source through classification into owner analysis.
pub(crate) fn mark_qualified_call_occurrences(forms: &mut [SExpr]) {
    fn existing_max(expression: &SExpr) -> Option<u64> {
        match expression {
            SExpr::Atom(_) => expression.qualified_call_id().map(QualifiedCallId::value),
            SExpr::List { values, .. } => values.iter().filter_map(existing_max).max(),
            SExpr::Cons { car, cdr, .. } => {
                existing_max(car).into_iter().chain(existing_max(cdr)).max()
            }
            _ => None,
        }
    }

    fn walk(expression: &mut SExpr, next: &mut u64) {
        match expression {
            SExpr::Atom(_) => {
                if direct_member_call_parts(expression).is_some()
                    && expression.qualified_call_id().is_none()
                {
                    expression.mark_qualified_call(QualifiedCallId::new(*next));
                    *next = next.checked_add(1).expect("qualified call ID overflow");
                }
            }
            SExpr::List { values, .. } => {
                let head_name = values
                    .first()
                    .and_then(SExpr::as_form_head)
                    .unwrap_or_default();
                if matches!(head_name, "quote" | "quasiquote" | "syntax-quote")
                    || head_name.starts_with("kernel:")
                {
                    return;
                }
                for child in values {
                    walk(child, next);
                }
            }
            SExpr::Cons { car, cdr, .. } => {
                walk(car, next);
                walk(cdr, next);
            }
            _ => {}
        }
    }

    let mut next = forms
        .iter()
        .filter_map(existing_max)
        .max()
        .map_or(0, |max| {
            max.checked_add(1).expect("qualified call ID overflow")
        });
    for form in forms {
        walk(form, &mut next);
    }
}

/// Assign stable per-unit identities to qualified pattern heads after macro
/// expansion. Later lexical analysis and emission reclassify nested source
/// forms, so the identity must travel with the cloned source atom rather than
/// with a transient `Pattern` allocation or source span.
pub(crate) fn mark_qualified_pattern_occurrences(forms: &mut [SExpr]) {
    fn mark_pattern(pattern: &mut SExpr, next: &mut u64) {
        match pattern {
            SExpr::Atom(_) => {
                if direct_member_call_parts(pattern).is_some() {
                    if let Some(existing) = pattern.qualified_pattern_id() {
                        *next = (*next).max(existing.value().saturating_add(1));
                    } else {
                        pattern.mark_qualified_pattern(QualifiedPatternId::new(*next));
                        *next = (*next).saturating_add(1);
                    }
                }
            }
            SExpr::List { values, .. } if !values.is_empty() => {
                if values.first().and_then(SExpr::as_atom) == Some("obj") {
                    for index in (2..values.len()).step_by(2) {
                        mark_pattern(&mut values[index], next);
                    }
                    return;
                }
                if values
                    .first()
                    .is_some_and(|head| direct_member_call_parts(head).is_some())
                {
                    let head = &mut values[0];
                    if let Some(existing) = head.qualified_pattern_id() {
                        *next = (*next).max(existing.value().saturating_add(1));
                    } else {
                        head.mark_qualified_pattern(QualifiedPatternId::new(*next));
                        *next = (*next).saturating_add(1);
                    }
                    for child in &mut values[1..] {
                        mark_pattern(child, next);
                    }
                } else {
                    // Legacy constructor patterns can contain a qualified
                    // nested case in a source field position.
                    for child in &mut values[1..] {
                        mark_pattern(child, next);
                    }
                }
            }
            _ => {}
        }
    }

    fn walk_expr(expr: &mut SExpr, next: &mut u64) {
        let SExpr::List { values, .. } = expr else {
            if let SExpr::Cons { car, cdr, .. } = expr {
                walk_expr(car, next);
                walk_expr(cdr, next);
            }
            return;
        };
        let Some(head) = values.first().and_then(SExpr::as_form_head) else {
            for child in values {
                walk_expr(child, next);
            }
            return;
        };
        if matches!(head, "quote" | "quasiquote" | "syntax-quote") || head.starts_with("kernel:") {
            return;
        }
        match head {
            "match" => {
                if let Some(subject) = values.get_mut(1) {
                    walk_expr(subject, next);
                }
                for clause in values.iter_mut().skip(2) {
                    let SExpr::List { values: clause, .. } = clause else {
                        continue;
                    };
                    if clause.len() < 2 {
                        continue;
                    }
                    mark_pattern(&mut clause[0], next);
                    let body_start = if clause.get(1).and_then(SExpr::as_keyword) == Some("when") {
                        if let Some(guard) = clause.get_mut(2) {
                            walk_expr(guard, next);
                        }
                        3
                    } else {
                        1
                    };
                    for body in clause.iter_mut().skip(body_start) {
                        walk_expr(body, next);
                    }
                }
            }
            "if-let" | "when-let" => {
                if let Some(SExpr::List { values: pair, .. }) = values.get_mut(1)
                    && pair.len() == 2
                {
                    mark_pattern(&mut pair[0], next);
                    walk_expr(&mut pair[1], next);
                }
                for body in values.iter_mut().skip(2) {
                    walk_expr(body, next);
                }
            }
            _ => {
                for child in values.iter_mut().skip(1) {
                    walk_expr(child, next);
                }
            }
        }
    }

    let mut next = 0;
    for form in forms {
        walk_expr(form, &mut next);
    }
}

/// Assign identities to every keyword occurrence in expanded Source. Type
/// annotations retain the identity when classification clones them, so two
/// macro substitutions of one keyword token can resolve independently.
pub(crate) fn mark_annotation_occurrences(forms: &mut [SExpr]) {
    fn walk(expr: &mut SExpr, next: &mut u64) {
        match expr {
            SExpr::Keyword {
                annotation_occurrence,
                ..
            } => {
                if let Some(existing) = annotation_occurrence {
                    *next = (*next).max(existing.value().saturating_add(1));
                } else {
                    expr.mark_annotation_occurrence(AnnotationOccurrenceId::new(*next));
                    *next = (*next).saturating_add(1);
                }
            }
            SExpr::List { values, .. } => {
                for child in values {
                    walk(child, next);
                }
            }
            SExpr::Cons { car, cdr, .. } => {
                walk(car, next);
                walk(cdr, next);
            }
            _ => {}
        }
    }

    let mut next = 0;
    for form in forms {
        walk(form, &mut next);
    }
}

/// Classify one explicit `kernel:` escape while preserving the original
/// expression children, source root span, and existing unknown-form diagnostic.
pub(crate) fn classify_kernel_escape(
    kernel_form: &str,
    original_values: &[SExpr],
    span: Span,
) -> Result<SExpr, Diagnostic> {
    if dispatch::is_kernel_form(kernel_form) {
        let root_span = original_values.first().map(SExpr::span).unwrap_or(span);
        let mut stripped_values = Vec::with_capacity(original_values.len());
        stripped_values.push(SExpr::atom(kernel_form, root_span).mark_kernel_escape());
        stripped_values.extend(original_values.iter().skip(1).cloned());
        return Ok(SExpr::List {
            origin: None,
            values: stripped_values,
            span,
        });
    }

    let hint = closest_kernel_form(kernel_form);
    let suffix = hint
        .map(|name| format!("; did you mean '{name}'?"))
        .unwrap_or_default();
    Err(Diagnostic {
        message: format!(
            "unknown kernel form '{kernel_form}' in (kernel:{kernel_form} ...){suffix}"
        ),
        severity: Severity::Error,
        span,
        suggestion: hint.map(|name| format!("kernel:{name}")),
    })
}

/// DD-64 (arc15): reject method-call sugar on a **parenthesized expression** —
/// `(<list-head> :keyword …)`, e.g. `((express parts):join "")`.
///
/// The `x:method` sugar is *atom-only* (member access is lexed at the atom
/// level). When the receiver is a parenthesized expression the reader cannot
/// attach `:method`, so `:method` detaches into a keyword *argument* that
/// silently emits as a string — `((express parts):join "")` compiles to the
/// call `parts.value("join","")`, a clean-but-wrong result. The blessed form is
/// threading: `(-> (express parts) (:join ""))`.
///
/// Fires only when the head is a `List`/`Cons` (a parenthesized expression)
/// **and** the first argument is a `Keyword`. This leaves untouched: atom method
/// calls (`(x:m a)` — atom head), threading steps (`(:m a)` — keyword head), and
/// compound-head calls with a non-keyword first arg (IIFE `((fn (x) …) 5)`,
/// curried `((make-adder 3) 4)`).
///
/// This is pure shape. The context-aware check distinguishes type syntax and
/// guarded match clauses by position without exempting keyword names.
fn method_on_expression_parts(values: &[SExpr]) -> Option<(&SExpr, &str)> {
    match (values.first(), values.get(1)) {
        (
            Some(head @ (SExpr::List { .. } | SExpr::Cons { .. })),
            Some(SExpr::Keyword { value: method, .. }),
        ) => Some((head, method)),
        _ => None,
    }
}

fn check_method_on_expression(values: &[SExpr]) -> Result<(), Diagnostic> {
    if let Some((head, method)) = method_on_expression_parts(values) {
        return Err(Diagnostic {
            message: "method call on a parenthesized expression is not supported \
                      (the receiver is an expression, not a name)"
                .to_string(),
            severity: Severity::Error,
            span: head.span(),
            suggestion: Some(format!(
                "thread the method call: (-> <expr> (:{method} …)); \
                 or bind first: (bind v <expr>) (v:{method} …). \
                 To pass a keyword as a string argument to a computed function, \
                 use a string literal: (<expr> \"{method}\" …)"
            )),
        });
    }
    Ok(())
}

/// DD-64 (arc15): the per-node view of the method-on-expression detector.
/// Returns the diagnostic if `node` is a `(<paren-expr> :method …)` call, else
/// `None`. This is the **single shared predicate** (arc15 slice02): the compile
/// pass ([`validate_method_calls`]) and the `no-method-on-expression` lint rule
/// both go through [`check_method_on_expression`] — no forked detection.
///
/// Callers walking source syntax should use
/// [`method_on_expression_diagnostic_in_context`] to account for grammar slots.
pub fn method_on_expression_diagnostic(node: &SExpr) -> Option<Diagnostic> {
    match node {
        SExpr::List { values, .. } => check_method_on_expression(values).err(),
        _ => None,
    }
}

/// Check the same shape in its source position. Annotation subtrees and
/// parameter/binding containers are grammar syntax; defaults, initializers,
/// contracts and bodies remain executable and are checked independently.
pub fn method_on_expression_diagnostic_in_context(
    node: &SExpr,
    ancestors: &[&SExpr],
) -> Option<Diagnostic> {
    method_on_expression_parts(node.as_list()?)?;
    if ancestors
        .last()
        .is_some_and(|parent| is_match_clause(node, parent))
    {
        return None;
    }
    let within = |root: &SExpr| {
        std::ptr::eq(root, node)
            || ancestors
                .iter()
                .any(|ancestor| std::ptr::eq(root, *ancestor))
    };
    let type_headed = |expr: &SExpr| {
        expr.as_list()
            .and_then(|items| items.first())
            .is_some_and(SExpr::is_keyword)
    };
    for &form in ancestors {
        let Some(values) = form.as_list() else {
            continue;
        };
        let Some(head) = values.first().and_then(SExpr::as_form_head) else {
            continue;
        };
        if head == "bind" || head == "let" {
            let items = if head == "bind" {
                Some(&values[1..])
            } else {
                if values.get(1).is_some_and(|items| std::ptr::eq(items, node)) {
                    return None;
                }
                values.get(1).and_then(SExpr::as_list)
            };
            if let Some(items) = items {
                let mut start = 0;
                for (name, value) in crate::binding::source_binding_slots(items) {
                    if start < name && within(&items[start]) {
                        return None;
                    }
                    start = value + 1;
                }
            }
        }
        if head == "type"
            && values.get(2).and_then(SExpr::as_keyword) == Some("constructors")
            && let Some(cases) = values.get(3).and_then(SExpr::as_list)
        {
            for case in cases.iter().filter_map(SExpr::as_list) {
                if case.iter().skip(1).step_by(2).any(within) {
                    return None;
                }
            }
        }
        if matches!(head, "func" | "genfunc" | "fn" | "genfn" | "lambda") {
            if let Some(regions) = crate::lexical_regions::function_regions(form) {
                for clause in &regions.clauses {
                    if let Some(params) = clause
                        .params_path
                        .as_ref()
                        .and_then(|path| crate::lexical_regions::at_path(form, path))
                        && (std::ptr::eq(params, node)
                            || params.as_list().is_some_and(|items| {
                                items.iter().any(|item| type_headed(item) && within(item))
                            }))
                    {
                        return None;
                    }
                }
            }
            if matches!(head, "func" | "genfunc") {
                let rest = &values[2..];
                let is_group = rest
                    .first()
                    .and_then(SExpr::as_list)
                    .and_then(|items| items.first())
                    .and_then(SExpr::as_keyword)
                    .is_some();
                let groups: Vec<&[SExpr]> = if is_group {
                    rest.iter().filter_map(SExpr::as_list).collect()
                } else {
                    vec![rest]
                };
                for group in groups {
                    for range in crate::lexical_regions::keyword_group_ranges(group) {
                        if matches!(range.key, "returns" | "yields")
                            && let Some(root) = group.get(range.value_start)
                            && within(root)
                        {
                            return None;
                        }
                    }
                }
            } else if head == "genfn"
                && let Some(layout) = crate::lexical_regions::genfn_body_layout(&values[1..])
                && let Some(root) = layout
                    .yields_payload_index
                    .and_then(|index| values.get(index + 1))
                && within(root)
            {
                return None;
            }
        }
    }
    method_on_expression_diagnostic(node)
}

/// DD-64 (arc15 slice02 follow-up B): is `node` a **guarded `match` clause** —
/// a clause sharing the method-on-expression shape (`(<list> :kw …)`)?
///
/// True iff `parent` is a `match` form (its head resolves via [`as_form_head`]
/// to `"match"`, so a **shadowed** `match` — a bound name — is *not* special,
/// DD-61) and `node` is one of its **clauses** (`parent.values[2..]`), i.e. not
/// the subject at index 1. Identity is by pointer, so only the exact child node
/// being visited is exempt — the subject and each clause's body/guard are still
/// checked normally (recursed into). `match` is the only clause-bearing form
/// with a keyword-arg0 clause today; a future one would extend this helper.
pub fn is_match_clause(node: &SExpr, parent: &SExpr) -> bool {
    if let SExpr::List { values, .. } = parent
        && values.first().and_then(|h| h.as_form_head()) == Some("match")
        && values.len() >= 3
    {
        values[2..].iter().any(|clause| std::ptr::eq(clause, node))
    } else {
        false
    }
}

/// DD-64 (arc15): flag every method-on-expression trap in `forms`, at **any
/// nesting depth**. `classify_form` only sees top-level forms — the common trap
/// sites are nested (a `bind` value, a call argument), and nested expressions
/// are classified lazily by the emitter, which would emit the wrong call. This
/// recursive pass is the actual guarantee ("a user cannot compile the wrong
/// way"); it mirrors D2's `binding::validate_reserved_names` walk and runs at
/// the same pipeline point. Returns one diagnostic per offending form.
pub fn validate_method_calls(forms: &[SExpr]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut ancestors = Vec::new();
    for form in forms {
        walk_method_calls(form, &mut ancestors, &mut out);
    }
    out
}

/// arc15 slice05: flag nested `fn`-family parameter-shape errors before the
/// recursive emitter can swallow classification failures and emit raw calls.
///
/// Top-level classification already rejects these forms. The gap was nested
/// forms such as `(bind f (fn (x) x))`: `emit_expr` classifies the nested
/// surface form, sees the parameter-list error, and falls back to the raw
/// S-expression, which codegen then emits as a bad call to `fn(...)`.
///
/// This validator is intentionally about *parameter lists*. Other malformed
/// `fn`-family arities, such as `(label fn (block (fn 987)))`, remain under the
/// older documented JS/Rust shape-mismatch residual until that cell is
/// re-dispositioned directly.
pub fn validate_nested_fn_params(forms: &[SExpr]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for form in forms {
        walk_nested_fn_params(form, &mut out);
    }
    out
}

/// Validate nested value-position `:void` annotations after source expansion
/// and lexical name resolution, including binders, function parameters, and
/// generator yields.
/// Retain errors for value-only annotations and malformed exact function
/// types when nested forms would otherwise fall back to raw emission.
pub fn validate_nested_void_annotations(forms: &[SExpr]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for form in forms {
        walk_nested_void_annotations(form, &mut out);
    }
    out
}

fn walk_nested_void_annotations(expr: &SExpr, out: &mut Vec<Diagnostic>) {
    match expr {
        SExpr::List { values, .. } => {
            let head = values.first().and_then(SExpr::as_form_head);
            if head == Some("quote") {
                return;
            }
            if head.is_some_and(|name| {
                matches!(
                    name,
                    "bind" | "let" | "type" | "func" | "genfunc" | "fn" | "lambda" | "genfn"
                )
            }) {
                match classify_form(expr) {
                    Err(diagnostic)
                        if diagnostic.message == ":void is only supported in :returns"
                            || is_type_reference_diagnostic(&diagnostic)
                            || diagnostic.message == RETURNS_REQUIRES_KEYWORD =>
                    {
                        out.push(diagnostic);
                        return;
                    }
                    Err(_) => return,
                    Ok(_) => {}
                }
            }
            for value in values {
                walk_nested_void_annotations(value, out);
            }
        }
        SExpr::Cons { car, cdr, .. } => {
            walk_nested_void_annotations(car, out);
            walk_nested_void_annotations(cdr, out);
        }
        _ => {}
    }
}

/// DD-50 Rule 2 (arc10 slice04): reject no-else `if` forms that appear where
/// a value is required, before the Rust emitter can turn them into invalid
/// JavaScript like `const x = throw ...`.
pub fn validate_no_else_if_expressions(forms: &[SExpr]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for form in forms {
        walk_no_else_if_expression(form, ExprUse::Statement, &mut out);
    }
    out
}

/// Validate the top-level `(exports name ...)` surface declaration before
/// emission lowers it to the existing kernel `(export (names ...))` shape.
///
/// `exports` is intentionally a module-level declaration: it names runtime
/// bindings already declared somewhere in the module, without changing where
/// those bindings are defined. Inline `(export (bind ...))` remains accepted as
/// compatibility syntax and is validated by its existing classifier path.
pub fn validate_exports_declarations(forms: &[SExpr]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let declared = top_level_exportable_names(forms);
    let declared_types = top_level_type_names(forms);
    let mut exported = HashMap::new();
    let mut exported_types = HashMap::new();

    for form in forms {
        validate_exports_form(
            form,
            true,
            &declared,
            &declared_types,
            &mut exported,
            &mut exported_types,
            &mut out,
        );
    }
    out
}

fn top_level_type_names(forms: &[SExpr]) -> HashSet<String> {
    forms
        .iter()
        .filter_map(|form| {
            let values = form.as_list()?;
            (values.first().and_then(SExpr::as_form_head) == Some("type"))
                .then(|| values.get(1).and_then(SExpr::as_atom).map(str::to_string))
                .flatten()
        })
        .collect()
}

pub(crate) fn nested_declared_type_export_diagnostics(forms: &[SExpr]) -> Vec<Diagnostic> {
    fn visit(expr: &SExpr, top_level: bool, out: &mut Vec<Diagnostic>) {
        let SExpr::List { values, .. } = expr else {
            if let SExpr::Cons { car, cdr, .. } = expr {
                visit(car, false, out);
                visit(cdr, false, out);
            }
            return;
        };
        if !top_level
            && values.first().and_then(SExpr::as_form_head) == Some("exports")
            && values.iter().skip(1).any(|item| {
                item.as_list().is_some_and(|parts| {
                    parts.first().and_then(SExpr::as_form_head) == Some("type")
                })
            })
        {
            out.push(err(
                "declared-type exports are supported only at top level in strict Source",
                expr.span(),
            ));
        }
        for child in values {
            visit(child, false, out);
        }
    }

    let mut diagnostics = Vec::new();
    for form in forms {
        visit(form, true, &mut diagnostics);
    }
    diagnostics
}

/// Prevent generic owner values from escaping through paths whose static
/// constructor relationship is not checked. Direct top-level binds are
/// checked by native analysis; other forms cannot use a generic owner value.
pub(crate) fn parametric_declaration_diagnostics(forms: &[SExpr]) -> Vec<Diagnostic> {
    parametric_declaration_diagnostics_for_mode(forms, false)
}

pub(crate) fn parametric_declaration_diagnostics_for_mode(
    forms: &[SExpr],
    producer: bool,
) -> Vec<Diagnostic> {
    let generic_owners: HashSet<&str> = forms
        .iter()
        .filter_map(|form| {
            let values = form.as_list()?;
            (values.first().and_then(SExpr::as_form_head) == Some("type")
                && values.get(1).is_some_and(|head| head.as_list().is_some()))
            .then(|| values.get(1)?.as_list()?.first()?.as_atom())
            .flatten()
        })
        .collect();
    let has_generic_declaration = forms.iter().any(|form| {
        let Some(values) = form.as_list() else {
            return false;
        };
        let direct_type = values.first().and_then(SExpr::as_form_head) == Some("type");
        let inline_type = values.first().and_then(SExpr::as_form_head) == Some("export")
            && values.get(1).is_some_and(|inner| {
                inner.as_list().is_some_and(|inner_values| {
                    inner_values.first().and_then(SExpr::as_form_head) == Some("type")
                        && inner_values
                            .get(1)
                            .is_some_and(|head| head.as_list().is_some())
                })
            });
        (direct_type && values.get(1).is_some_and(|head| head.as_list().is_some())) || inline_type
    });

    if has_generic_declaration {
        let applied_local_functions = forms
            .iter()
            .filter_map(|form| {
                let values = form.as_list()?;
                if values.first().and_then(SExpr::as_form_head) != Some("func") {
                    return None;
                }
                let head = values.get(1)?;
                let name = head
                    .as_atom()
                    .or_else(|| head.as_list()?.first()?.as_atom())?;
                let has_applied_boundary = values.windows(2).any(|pair| {
                    let relevant_key = matches!(
                        &pair[0],
                        SExpr::Keyword { value, .. } if value == "args" || value == "returns"
                    );
                    relevant_key
                        && pair[1].as_list().is_some_and(|types| {
                            matches!(types.first(), Some(SExpr::Keyword { .. }))
                                || types.iter().any(|value| {
                                    value.as_list().is_some_and(|application| {
                                        application.first().is_some_and(|head| {
                                            matches!(head, SExpr::Keyword { .. })
                                        })
                                    })
                                })
                        })
                });
                (has_applied_boundary || head.as_list().is_some()).then_some(name)
            })
            .collect::<HashSet<_>>();
        for form in forms {
            let Some(values) = form.as_list() else {
                continue;
            };
            if values.first().and_then(SExpr::as_form_head) == Some("export")
                && values.get(1).and_then(SExpr::as_list).is_some_and(|inner| {
                    inner.first().and_then(SExpr::as_form_head) == Some("type")
                        && inner.get(1).is_some_and(|head| head.as_list().is_some())
                })
            {
                return vec![err(
                    "parametric type module: generic owner exports are deferred to a later module-delivery stage",
                    form.span(),
                )];
            }
            if values.first().and_then(SExpr::as_form_head) == Some("type") {
                continue;
            }
            if producer
                && values.first().and_then(SExpr::as_form_head) == Some("exports")
                && values.len() > 1
                && values[1..].iter().all(|entry| {
                    entry.as_atom().is_some() || {
                        entry.as_list().is_some_and(|parts| {
                            parts.len() == 2
                                && parts[0].as_form_head() == Some("type")
                                && parts[1].as_atom().is_some()
                        })
                    }
                })
            {
                continue;
            }
            if values.first().and_then(SExpr::as_form_head) == Some("bind") {
                continue;
            }
            if values.first().and_then(SExpr::as_form_head) == Some("func")
                && values
                    .get(1)
                    .and_then(|head| {
                        head.as_atom()
                            .or_else(|| head.as_list()?.first()?.as_atom())
                    })
                    .is_some_and(|name| applied_local_functions.contains(name))
            {
                continue;
            }
            if values
                .first()
                .and_then(SExpr::as_atom)
                .is_some_and(|name| applied_local_functions.contains(name))
            {
                continue;
            }
            if let Some(span) =
                generic_owner_access_span(form, &generic_owners, &applied_local_functions)
            {
                return vec![err(
                    "generic owner values and constructor aliases are not supported outside a directly checked bind",
                    span,
                )];
            }
        }
    }

    Vec::new()
}

fn generic_owner_access_span(
    expr: &SExpr,
    owners: &HashSet<&str>,
    applied_local_functions: &HashSet<&str>,
) -> Option<Span> {
    match expr {
        SExpr::Atom(_) => {
            let name = expr.as_atom()?;
            if owners.contains(name) {
                return Some(expr.span());
            }
            let owner = name.split_once(':').map(|(owner, _)| owner)?;
            owners.contains(owner).then_some(expr.span())
        }
        SExpr::List { values, .. } => {
            if values.first().and_then(SExpr::as_form_head) == Some("match") {
                let target = values.get(1)?;
                if let Some(span) =
                    generic_owner_access_span(target, owners, applied_local_functions)
                {
                    return Some(span);
                }
                let clauses = match_clause_scopes(expr);
                if clauses.len() != values.len().saturating_sub(2)
                    || clauses.iter().any(Option::is_none)
                {
                    return None;
                }
                for clause in clauses.into_iter().flatten() {
                    if let Some((_, guard)) = clause.guard
                        && let Some(span) =
                            generic_owner_access_span(guard, owners, applied_local_functions)
                    {
                        return Some(span);
                    }
                    if let Some(span) = clause.body.iter().find_map(|expression| {
                        generic_owner_access_span(expression, owners, applied_local_functions)
                    }) {
                        return Some(span);
                    }
                }
                return None;
            }
            if values
                .first()
                .and_then(SExpr::as_atom)
                .is_some_and(|name| applied_local_functions.contains(name))
            {
                return None;
            }
            values
                .iter()
                .find_map(|child| generic_owner_access_span(child, owners, applied_local_functions))
        }
        SExpr::Cons { car, cdr, .. } => {
            generic_owner_access_span(car, owners, applied_local_functions)
                .or_else(|| generic_owner_access_span(cdr, owners, applied_local_functions))
        }
        SExpr::Keyword { .. }
        | SExpr::String { .. }
        | SExpr::Number { .. }
        | SExpr::Bool { .. }
        | SExpr::Null { .. } => None,
    }
}

pub(crate) fn legacy_generic_head_diagnostic(form: &SExpr) -> Diagnostic {
    err("type: first argument must be a type name", form.span())
}

pub(crate) fn has_parametric_declaration_candidate(forms: &[SExpr]) -> bool {
    forms.iter().any(|form| {
        let Some(values) = form.as_list() else {
            return false;
        };
        let direct = values.first().and_then(SExpr::as_atom) == Some("type")
            && values.get(1).is_some_and(|head| head.as_list().is_some());
        let inline = values.first().and_then(SExpr::as_atom) == Some("export")
            && values.get(1).is_some_and(|inner| {
                inner.as_list().is_some_and(|inner_values| {
                    inner_values.first().and_then(SExpr::as_atom) == Some("type")
                        && inner_values
                            .get(1)
                            .is_some_and(|head| head.as_list().is_some())
                })
            });
        direct || inline
    })
}

fn top_level_exportable_names(forms: &[SExpr]) -> HashSet<String> {
    let mut names = HashSet::new();
    for form in forms {
        for site in top_level_binding_sites(form) {
            if site.kind.shadows_values()
                && matches!(site.kind, BindingKind::Bind | BindingKind::ImportLocal)
                && site.name != "_"
            {
                names.insert(site.name);
            }
        }
    }
    names
}

fn top_level_binding_sites(form: &SExpr) -> Vec<crate::binding::BindingSite> {
    let mut sites = bindings_introduced(form);
    if let SExpr::List { values, .. } = form
        && values.first().and_then(|e| e.as_form_head()) == Some("export")
        && let Some(inner) = values.get(1)
    {
        sites.extend(bindings_introduced(inner));
    }
    if let SExpr::List { values, .. } = form
        && values.first().and_then(|e| e.as_form_head()) == Some("async")
        && values.len() == 2
        && let Some(
            inner @ SExpr::List {
                values: function, ..
            },
        ) = values.get(1)
        && matches!(
            function.first().and_then(|e| e.as_form_head()),
            Some("func" | "genfunc")
        )
    {
        sites.extend(bindings_introduced(inner));
    }
    sites
}

fn validate_exports_form(
    expr: &SExpr,
    at_top_level: bool,
    declared: &HashSet<String>,
    declared_types: &HashSet<String>,
    exported: &mut HashMap<String, Span>,
    exported_types: &mut HashMap<String, Span>,
    out: &mut Vec<Diagnostic>,
) {
    match expr {
        SExpr::List { values, span, .. } if !values.is_empty() => {
            if values.first().and_then(|e| e.as_form_head()) == Some("exports") {
                if !at_top_level {
                    out.push(Diagnostic {
                        severity: Severity::Error,
                        message: "exports declarations are only allowed at module top level"
                            .to_string(),
                        span: *span,
                        suggestion: Some(
                            "move the exports declaration to the top level".to_string(),
                        ),
                    });
                }
                validate_exports_args(
                    &values[1..],
                    declared,
                    declared_types,
                    exported,
                    exported_types,
                    *span,
                    out,
                );
                return;
            }

            for child in values {
                validate_exports_form(
                    child,
                    false,
                    declared,
                    declared_types,
                    exported,
                    exported_types,
                    out,
                );
            }
        }
        SExpr::Cons { car, cdr, .. } => {
            validate_exports_form(
                car,
                false,
                declared,
                declared_types,
                exported,
                exported_types,
                out,
            );
            validate_exports_form(
                cdr,
                false,
                declared,
                declared_types,
                exported,
                exported_types,
                out,
            );
        }
        _ => {}
    }
}

fn validate_exports_args(
    args: &[SExpr],
    declared: &HashSet<String>,
    declared_types: &HashSet<String>,
    exported: &mut HashMap<String, Span>,
    exported_types: &mut HashMap<String, Span>,
    span: Span,
    out: &mut Vec<Diagnostic>,
) {
    if args.is_empty() {
        out.push(Diagnostic {
            severity: Severity::Error,
            message: "exports requires at least one name".to_string(),
            span,
            suggestion: Some("write (exports name ...)".to_string()),
        });
        return;
    }

    let mut local_seen = HashSet::new();
    for arg in args {
        if let SExpr::List { values, .. } = arg
            && values.first().and_then(SExpr::as_form_head) == Some("type")
        {
            let Some((name, name_span)) = values.get(1).and_then(SExpr::atom_parts) else {
                out.push(Diagnostic {
                    severity: Severity::Error,
                    message: "type export expects exactly one owner name: (type Owner)".to_string(),
                    span: arg.span(),
                    suggestion: None,
                });
                continue;
            };
            if values.len() != 2 || name == "_" {
                out.push(Diagnostic {
                    severity: Severity::Error,
                    message:
                        "type export expects exactly one non-wildcard owner name: (type Owner)"
                            .to_string(),
                    span: arg.span(),
                    suggestion: None,
                });
                continue;
            }
            let key = format!("type:{name}");
            if !local_seen.insert(key) || exported_types.contains_key(name) {
                out.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!("type owner '{name}' is requested for export more than once"),
                    span: name_span,
                    suggestion: None,
                });
                continue;
            }
            if !declared_types.contains(name) {
                out.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!(
                        "type export '{name}' must name an exact top-level local type declaration"
                    ),
                    span: name_span,
                    suggestion: None,
                });
                continue;
            }
            exported_types.insert(name.to_string(), name_span);
            continue;
        }
        let Some((name, name_span)) = arg.atom_parts() else {
            out.push(Diagnostic {
                severity: Severity::Error,
                message: "exports expects atom names".to_string(),
                span: arg.span(),
                suggestion: Some("write (exports name ...) with bare names only".to_string()),
            });
            continue;
        };
        if name == "_" {
            out.push(Diagnostic {
                severity: Severity::Error,
                message: "exports cannot export the wildcard name '_'".to_string(),
                span: name_span,
                suggestion: None,
            });
            continue;
        }
        if !local_seen.insert(format!("value:{name}")) {
            out.push(Diagnostic {
                severity: Severity::Error,
                message: format!("exports lists '{name}' more than once"),
                span: name_span,
                suggestion: Some("remove the duplicate name".to_string()),
            });
            continue;
        }
        if let Some(first_span) = exported.get(name) {
            out.push(Diagnostic {
                severity: Severity::Error,
                message: format!("module exports '{name}' more than once"),
                span: name_span,
                suggestion: Some(format!(
                    "remove one export declaration; first export was at {:?}",
                    first_span.start
                )),
            });
            continue;
        }
        if !declared.contains(name) {
            out.push(Diagnostic {
                severity: Severity::Error,
                message: format!("exports references unknown top-level binding '{name}'"),
                span: name_span,
                suggestion: Some("export a name declared by a top-level bind, func, class, import, or type constructor".to_string()),
            });
            continue;
        }
        exported.insert(name.to_string(), name_span);
    }
}

/// The ancestor stack lets the shared context check distinguish annotation
/// syntax and guarded clauses from executable expressions. Descend through
/// those containers as well, so defaults, guards and bodies remain checked.
fn walk_method_calls<'a>(
    expr: &'a SExpr,
    ancestors: &mut Vec<&'a SExpr>,
    out: &mut Vec<Diagnostic>,
) {
    if let Some(diag) = method_on_expression_diagnostic_in_context(expr, ancestors) {
        out.push(diag);
    }
    ancestors.push(expr);
    match expr {
        SExpr::List { values, .. } => {
            for v in values {
                walk_method_calls(v, ancestors, out);
            }
        }
        SExpr::Cons { car, cdr, .. } => {
            walk_method_calls(car, ancestors, out);
            walk_method_calls(cdr, ancestors, out);
        }
        _ => {}
    }
    ancestors.pop();
}

fn walk_no_else_if_expression(expr: &SExpr, position: ExprUse, out: &mut Vec<Diagnostic>) {
    match expr {
        SExpr::List { values, span, .. } if !values.is_empty() => {
            let Some(head) = values.first().and_then(|e| e.as_form_head()) else {
                for value in values {
                    walk_no_else_if_expression(value, ExprUse::Value, out);
                }
                return;
            };

            if head == "if" {
                if position.is_consumed() && values.len() < 4 {
                    out.push(no_else_if_expression_diagnostic(*span));
                }
                if let Some(condition) = values.get(1) {
                    walk_no_else_if_expression(condition, ExprUse::Value, out);
                }
                for branch in values.get(2..).unwrap_or_default() {
                    walk_no_else_if_expression(branch, position, out);
                }
                return;
            }

            match head {
                "bind" => walk_bind_value(values, out),
                "cond" => walk_cond_clauses(values, position, out),
                "func" => walk_func_like_args(&values[1..], BodyPolicy::FunctionValueTail, out),
                "fn" | "lambda" => {
                    walk_fn_like_args(&values[1..], BodyPolicy::FunctionValueTail, out)
                }
                "match" => walk_match_args(&values[1..], position, out),
                "kernel:object" => walk_kernel_object(&values[1..], out),
                "obj" => walk_keyword_value_pairs(&values[1..], out),
                "cell" | "express" | "conj" | "dissoc" | "=" | "!=" | "and" | "or" | "not" => {
                    walk_args(&values[1..], ExprUse::Value, out);
                }
                "assoc" => {
                    if let Some(obj) = values.get(1) {
                        walk_no_else_if_expression(obj, ExprUse::Value, out);
                    }
                    walk_keyword_value_pairs(values.get(2..).unwrap_or_default(), out);
                }
                "swap!" => {
                    walk_args(&values[1..], ExprUse::Value, out);
                }
                "multi-set!" => {
                    if position.is_consumed() {
                        out.push(err(
                            "multi-set! is a statement form and has no value",
                            *span,
                        ));
                    }
                    if let Some(SExpr::List {
                        values: clauses, ..
                    }) = values.get(1)
                    {
                        for clause in clauses {
                            if let SExpr::List { values, .. } = clause
                                && let Some(value) = values.get(1)
                            {
                                walk_no_else_if_expression(value, ExprUse::Value, out);
                            }
                        }
                    }
                }
                "multi-swap!" => {
                    if position.is_consumed() {
                        out.push(err(
                            "multi-swap! is a statement form and has no value",
                            *span,
                        ));
                    }
                    if let Some(SExpr::List {
                        values: clauses, ..
                    }) = values.get(1)
                    {
                        for clause in clauses {
                            if let SExpr::List { values, .. } = clause {
                                for value in values {
                                    walk_no_else_if_expression(value, ExprUse::Value, out);
                                }
                            }
                        }
                    }
                }
                "reset!" | "set!" => {
                    if let Some(value) = values.get(2) {
                        walk_no_else_if_expression(value, ExprUse::Value, out);
                    }
                }
                "set-symbol!" => {
                    walk_args(&values[1..], ExprUse::Value, out);
                }
                "do" => {
                    walk_do_args(&values[1..], position, out);
                }
                "genfunc" => walk_func_like_args(&values[1..], BodyPolicy::Statements, out),
                "genfn" => walk_fn_like_args(&values[1..], BodyPolicy::Statements, out),
                "class" => walk_class_args(values, true, out),
                "class-expr" => walk_class_args(values, false, out),
                "block" | "label" => walk_kernel_children(values, position, out),
                "try" | "kernel:try" => walk_try_args(&values[1..], position, out),
                "function" | "kernel:function" | "function*" | "=>" | "break" | "continue"
                | "debugger" | "import" | "export" => {
                    walk_args(&values[1..], position, out);
                }
                "catch" => {
                    walk_args(values.get(2..).unwrap_or_default(), ExprUse::Statement, out);
                }
                "finally" => {
                    walk_args(&values[1..], ExprUse::Statement, out);
                }
                "while" | "do-while" | "for" | "for-of" | "for-in" | "for-await-of" => {
                    walk_kernel_children(values, position, out);
                }
                "switch" => {
                    walk_switch_args(&values[1..], out);
                }
                "let" => {
                    if let Ok(SurfaceForm::Let { bindings, body, .. }) = classify_form(expr) {
                        for binding in &bindings {
                            for value in
                                crate::lexical_regions::pattern_expression_values(&binding.name)
                            {
                                walk_no_else_if_expression(value, ExprUse::Value, out);
                            }
                            walk_no_else_if_expression(&binding.value, ExprUse::Value, out);
                        }
                        walk_do_args(&body, position, out);
                    } else {
                        walk_kernel_children(values, position, out);
                    }
                }
                "const" | "var" => {
                    walk_kernel_children(values, position, out);
                }
                "throw" | "return" => walk_args(&values[1..], ExprUse::Value, out),
                _ => walk_args(&values[1..], ExprUse::Value, out),
            }
        }
        SExpr::List { .. } => {}
        SExpr::Cons { car, cdr, .. } => {
            walk_no_else_if_expression(car, position, out);
            walk_no_else_if_expression(cdr, position, out);
        }
        _ => {}
    }
}

fn walk_kernel_object(properties: &[SExpr], out: &mut Vec<Diagnostic>) {
    for property in properties {
        let role = object_property_role(property);
        let Some(values) = property.as_list() else {
            if role == ObjectPropertyRole::Value {
                walk_no_else_if_expression(property, ExprUse::Value, out);
            }
            continue;
        };
        match role {
            ObjectPropertyRole::Shorthand => {}
            ObjectPropertyRole::Value => {
                walk_no_else_if_expression(property, ExprUse::Value, out);
            }
            ObjectPropertyRole::Pair => {
                if let Some(value) = values.get(1) {
                    walk_no_else_if_expression(value, ExprUse::Value, out);
                }
            }
            ObjectPropertyRole::Dynamic => {
                if let Some(key) = values.first() {
                    walk_no_else_if_expression(key, ExprUse::Value, out);
                }
                if let Some(value) = values.get(1) {
                    walk_no_else_if_expression(value, ExprUse::Value, out);
                }
            }
            ObjectPropertyRole::Computed => {
                if let Some(marker) = values.first()
                    && let Some(key) = marker.as_list().and_then(|items| items.get(1))
                {
                    walk_no_else_if_expression(key, ExprUse::Value, out);
                }
                if let Some(value) = values.get(1) {
                    walk_no_else_if_expression(value, ExprUse::Value, out);
                }
            }
        }
    }
}

fn walk_kernel_children(values: &[SExpr], parent: ExprUse, out: &mut Vec<Diagnostic>) {
    let Some(head) = values.first() else {
        return;
    };
    for (index, child) in values[1..].iter().enumerate() {
        let role = normalized_child_role(head, index);
        walk_no_else_if_expression(child, child_use(role, parent), out);
    }
}

fn walk_bind_value(values: &[SExpr], out: &mut Vec<Diagnostic>) {
    let args = values.get(1..).unwrap_or_default();
    for (_, value_index, _) in bind_binding_arg_slots(args) {
        if let Some(value) = args.get(value_index) {
            walk_no_else_if_expression(value, ExprUse::Value, out);
        }
    }
}

fn walk_cond_clauses(values: &[SExpr], position: ExprUse, out: &mut Vec<Diagnostic>) {
    let clauses = values.get(1..).unwrap_or_default();
    if position.is_consumed() && !cond_has_else_clause(clauses) {
        out.push(no_else_cond_expression_diagnostic(values[0].span()));
    }

    for clause in clauses {
        let SExpr::List { values: items, .. } = clause else {
            continue;
        };
        if items.len() != 2 {
            continue;
        }
        if !matches!(items[0], SExpr::Keyword { ref value, .. } if value == "else") {
            walk_no_else_if_expression(&items[0], ExprUse::Value, out);
        }
        walk_no_else_if_expression(&items[1], ExprUse::Value, out);
    }
}

fn walk_func_like_args(args: &[SExpr], body_policy: BodyPolicy, out: &mut Vec<Diagnostic>) {
    if args.len() < 2 {
        return;
    }

    match &args[1] {
        SExpr::Keyword { value, .. } if is_func_clause_key(value) => {
            walk_func_clause_items(&args[1..], body_policy, out);
        }
        SExpr::List { values, .. }
            if values.first().is_some_and(
                |v| matches!(v, SExpr::Keyword { value, .. } if is_func_clause_key(value)),
            ) =>
        {
            for arg in &args[1..] {
                if let SExpr::List { values, .. } = arg {
                    walk_func_clause_items(values, body_policy, out);
                }
            }
        }
        _ => walk_function_body(
            &args[1..].iter().collect::<Vec<_>>(),
            false,
            body_policy,
            out,
        ),
    }
}

fn walk_func_clause_items(items: &[SExpr], body_policy: BodyPolicy, out: &mut Vec<Diagnostic>) {
    let mut current_key: Option<&str> = None;
    let mut returns_void = false;
    let mut body = Vec::new();
    for item in items {
        if let SExpr::Keyword { value, .. } = item
            && is_func_clause_key(value)
        {
            current_key = Some(value);
            continue;
        }
        if current_key == Some("returns") {
            if let SExpr::Keyword { value, .. } = item {
                returns_void = value == "void";
            }
            continue;
        }
        if matches!(item, SExpr::Keyword { .. }) && current_key != Some("body") {
            continue;
        }
        match current_key {
            Some("pre" | "post") => walk_no_else_if_expression(item, ExprUse::Value, out),
            Some("body") => body.push(item),
            _ => {}
        }
    }
    walk_function_body(&body, returns_void, body_policy, out);
}

fn walk_fn_like_args(args: &[SExpr], body_policy: BodyPolicy, out: &mut Vec<Diagnostic>) {
    if args.len() < 2 {
        return;
    }
    let body_start = if matches!(body_policy, BodyPolicy::Statements)
        && args.len() >= 3
        && matches!(args.get(1), Some(SExpr::Keyword { value, .. }) if value == "yields")
    {
        3
    } else {
        1
    };
    walk_function_body(
        &args[body_start..].iter().collect::<Vec<_>>(),
        false,
        body_policy,
        out,
    );
}

fn walk_function_body(
    body: &[&SExpr],
    returns_void: bool,
    body_policy: BodyPolicy,
    out: &mut Vec<Diagnostic>,
) {
    for (index, expr) in body.iter().enumerate() {
        let policy = if returns_void {
            BodyPolicy::Statements
        } else {
            body_policy
        };
        let position = function_body_use(expr, index, body.len(), policy);
        walk_no_else_if_expression(expr, position, out);
    }
}

fn walk_do_args(args: &[SExpr], position: ExprUse, out: &mut Vec<Diagnostic>) {
    for (index, expr) in args.iter().enumerate() {
        let child_position = sequence_use(index, args.len(), position);
        walk_no_else_if_expression(expr, child_position, out);
    }
}

// A try's clauses are grammar slots. Only the last protected or catch
// expression can supply a result, and finally always performs cleanup.
fn walk_try_args(args: &[SExpr], position: ExprUse, out: &mut Vec<Diagnostic>) {
    let split = args
        .iter()
        .position(|arg| {
            arg.as_list()
                .and_then(|items| items.first())
                .and_then(SExpr::as_atom)
                .is_some_and(|head| matches!(head, "catch" | "finally"))
        })
        .unwrap_or(args.len());
    walk_do_args(&args[..split], position, out);
    for clause in &args[split..] {
        let Some(items) = clause.as_list() else {
            walk_no_else_if_expression(clause, ExprUse::Statement, out);
            continue;
        };
        match items.first().and_then(SExpr::as_atom) {
            Some("catch") => {
                if let Some(binding) = items.get(1) {
                    for value in crate::lexical_regions::pattern_expression_values(binding) {
                        walk_no_else_if_expression(value, ExprUse::Value, out);
                    }
                }
                walk_do_args(items.get(2..).unwrap_or_default(), position, out);
            }
            Some("finally") => walk_args(&items[1..], ExprUse::Statement, out),
            _ => walk_no_else_if_expression(clause, ExprUse::Statement, out),
        }
    }
}

fn walk_match_args(args: &[SExpr], position: ExprUse, out: &mut Vec<Diagnostic>) {
    if let Some(subject) = args.first() {
        walk_no_else_if_expression(subject, ExprUse::Value, out);
    }

    for clause in args.get(1..).unwrap_or_default() {
        let Some(items) = clause.as_list() else {
            continue;
        };
        if items.len() < 2 {
            continue;
        }

        // Match patterns are classifier-owned syntax, not executable values.
        // This mirrors classify_match's optional :when positions without
        // duplicating its malformed-clause diagnostics or indexing unchecked.
        let body_start = if items.len() >= 3
            && matches!(items.get(1), Some(SExpr::Keyword { value, .. }) if value == "when")
        {
            if let Some(guard) = items.get(2) {
                walk_no_else_if_expression(guard, ExprUse::Value, out);
            }
            3
        } else {
            1
        };

        let body = items.get(body_start..).unwrap_or_default();
        for (index, expr) in body.iter().enumerate() {
            let child_position = sequence_use(index, body.len(), position);
            walk_no_else_if_expression(expr, child_position, out);
        }
    }
}

fn walk_class_args(values: &[SExpr], has_name: bool, out: &mut Vec<Diagnostic>) {
    let superclass_index = if has_name { 2 } else { 1 };
    if let Some(superclass) = values.get(superclass_index) {
        walk_no_else_if_expression(superclass, ExprUse::Value, out);
    }
    for member in values.get(superclass_index + 1..).unwrap_or_default() {
        walk_class_member(member, out);
    }
}

fn walk_class_member(member: &SExpr, out: &mut Vec<Diagnostic>) {
    let values = match member {
        SExpr::List { values, .. } if !values.is_empty() => values,
        _ => {
            walk_no_else_if_expression(member, ExprUse::Statement, out);
            return;
        }
    };

    // A6-exempt: a class-member name is a property grammar marker, not a
    // value-call head.
    let Some(head) = values.first().and_then(|e| e.as_atom()) else {
        walk_args(values, ExprUse::Statement, out);
        return;
    };

    match head {
        "static" | "async" => {
            if let Some(inner) = values.get(1) {
                walk_class_member(inner, out);
            }
        }
        "field" => {
            if let Some(init) = values.get(2) {
                walk_no_else_if_expression(init, ExprUse::Value, out);
            }
        }
        "constructor" => {
            walk_args(values.get(2..).unwrap_or_default(), ExprUse::Statement, out);
        }
        "get" | "set" => {
            walk_args(values.get(3..).unwrap_or_default(), ExprUse::Statement, out);
        }
        _ => {
            walk_args(values.get(2..).unwrap_or_default(), ExprUse::Statement, out);
        }
    }
}

fn walk_keyword_value_pairs(args: &[SExpr], out: &mut Vec<Diagnostic>) {
    for pair in args.chunks(2) {
        if let Some(value) = pair.get(1) {
            walk_no_else_if_expression(value, ExprUse::Value, out);
        }
    }
}

fn walk_args(args: &[SExpr], position: ExprUse, out: &mut Vec<Diagnostic>) {
    for arg in args {
        walk_no_else_if_expression(arg, position, out);
    }
}

fn walk_switch_args(args: &[SExpr], out: &mut Vec<Diagnostic>) {
    if let Some(discriminant) = args.first() {
        walk_no_else_if_expression(discriminant, ExprUse::Value, out);
    }
    for clause in args.get(1..).unwrap_or_default() {
        walk_switch_clause(clause, out);
    }
}

fn walk_switch_clause(clause: &SExpr, out: &mut Vec<Diagnostic>) {
    let SExpr::List { values, .. } = clause else {
        walk_no_else_if_expression(clause, ExprUse::Statement, out);
        return;
    };
    if values.is_empty() {
        return;
    }

    // A6-exempt: `default` is a switch-clause label, not a value-call head.
    if values.first().and_then(|e| e.as_atom()) == Some("default") {
        walk_args(&values[1..], ExprUse::Statement, out);
    } else {
        walk_no_else_if_expression(&values[0], ExprUse::Value, out);
        walk_args(&values[1..], ExprUse::Statement, out);
    }
}

fn no_else_if_expression_diagnostic(span: Span) -> Diagnostic {
    Diagnostic {
        message: "if in expression position requires an else branch".to_string(),
        severity: Severity::Error,
        span,
        suggestion: Some("add an else branch, or restructure as a statement".to_string()),
    }
}

fn no_else_cond_expression_diagnostic(span: Span) -> Diagnostic {
    Diagnostic {
        message: "cond in expression position requires an :else clause".to_string(),
        severity: Severity::Error,
        span,
        suggestion: Some("add an (:else value) clause, or restructure as a statement".to_string()),
    }
}

fn walk_nested_fn_params(expr: &SExpr, out: &mut Vec<Diagnostic>) {
    match expr {
        SExpr::List { values, .. } => {
            if let Some("fn" | "lambda" | "genfn") = values.first().and_then(|e| e.as_form_head())
                && matches!(values.get(1), Some(SExpr::List { .. } | SExpr::Cons { .. }))
                && let Err(diag) = classify_form(expr)
                && diag.message != ":void is only supported in :returns"
            {
                out.push(diag);
            }
            for v in values {
                walk_nested_fn_params(v, out);
            }
        }
        SExpr::Cons { car, cdr, .. } => {
            walk_nested_fn_params(car, out);
            walk_nested_fn_params(cdr, out);
        }
        _ => {}
    }
}

pub fn classify_form(expr: &SExpr) -> Result<SurfaceForm, Diagnostic> {
    classify_form_inner(expr, &mut None)
}

/// Return the new value-position `:void` diagnostic for a valid source form,
/// without changing the phase of any pre-existing classifier error.
pub(crate) fn nested_void_annotation_diagnostic(expr: &SExpr) -> Option<Diagnostic> {
    let values = expr.as_list()?;
    let head = values.first()?.as_form_head()?;
    if !matches!(
        head,
        "bind" | "let" | "type" | "func" | "genfunc" | "fn" | "lambda" | "genfn"
    ) {
        return None;
    }
    match classify_form(expr) {
        Err(diagnostic) if diagnostic.message == ":void is only supported in :returns" => {
            Some(diagnostic)
        }
        _ => None,
    }
}

/// Validate the selected typed-source function header without classifying or
/// evaluating any executable defaults, contracts, or body expressions.
pub(crate) fn validate_typed_source_function_header(expr: &SExpr) -> Result<(), Diagnostic> {
    let SExpr::List { values, .. } = expr else {
        return Ok(());
    };
    let Some(head) = values.first().and_then(SExpr::as_form_head) else {
        return Ok(());
    };
    if matches!(head, "func" | "genfunc" | "fn" | "genfn" | "lambda") {
        classify_form_inner(expr, &mut None).map(|_| ())
    } else {
        Ok(())
    }
}

pub(crate) fn classify_form_with_bindings<'tree>(
    expr: &'tree SExpr,
) -> Result<Vec<BindingOccurrence<'tree>>, Diagnostic> {
    let mut occurrences = Vec::new();
    {
        let mut capture = Some(&mut occurrences);
        classify_form_inner(expr, &mut capture)?;
    }
    Ok(occurrences)
}

fn record_binding<'tree>(
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
    atom: &'tree SExpr,
    kind: BindingKind,
) {
    if let Some(out) = capture.as_deref_mut() {
        out.push(BindingOccurrence { atom, kind });
    }
}

fn classify_form_inner<'tree>(
    expr: &'tree SExpr,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    match expr {
        SExpr::List { values, span, .. } if !values.is_empty() => {
            // DD-61 §A6: dispatch on the *form head* — a lexically bound head
            // (`as_form_head` → `None`) falls through to the plain-call path.
            if let Some(head_name) = values[0].as_form_head() {
                let args = &values[1..];
                if crate::fp::reserved_import(expr) && crate::fp::import_bindings(expr).is_none() {
                    return Err(err(
                        "@lykn/fp requires a nonempty named import of unique supported operators",
                        *span,
                    ));
                }
                if matches!(head_name, "import" | "kernel:import")
                    && let Some((message, span)) = crate::semantic_roles::import_group_error(expr)
                {
                    return Err(err(message, span));
                }
                if head_name == "let" && is_legacy_kernel_let(args) {
                    return classify_kernel_escape("let", values, *span)
                        .map(|raw| SurfaceForm::KernelPassthrough { raw, span: *span });
                }
                // DD-58: kernel: prefix escape — strip prefix, validate
                // against kernel whitelist, emit KernelPassthrough with
                // the stripped form. Takes precedence over all other dispatch.
                if let Some(kernel_form) = head_name.strip_prefix("kernel:") {
                    return classify_kernel_escape(kernel_form, values, *span)
                        .map(|raw| SurfaceForm::KernelPassthrough { raw, span: *span });
                }
                if dispatch::is_surface_form(head_name) {
                    classify_surface_form_with_capture(head_name, args, *span, capture)
                } else if head_name == "export" {
                    classify_export(args, *span, expr)
                } else if head_name == "async" {
                    classify_async(args, *span, expr)
                } else if head_name == "class" {
                    classify_class(args, *span)
                } else if head_name == "class-expr" {
                    classify_class_expr(args, *span)
                } else if dispatch::is_kernel_form(head_name) {
                    Ok(SurfaceForm::KernelPassthrough {
                        raw: expr.clone(),
                        span: *span,
                    })
                } else {
                    // Function call
                    Ok(SurfaceForm::FunctionCall {
                        head: values[0].clone(),
                        args: args.to_vec(),
                        span: *span,
                    })
                }
            } else {
                // Head is not an atom — function call with computed head.
                // DD-64: reject `(<paren-expr> :method …)` method-on-expression.
                check_method_on_expression(values)?;
                Ok(SurfaceForm::FunctionCall {
                    head: values[0].clone(),
                    args: values[1..].to_vec(),
                    span: *span,
                })
            }
        }
        // Non-list top-level forms are kernel passthroughs
        _ => Ok(SurfaceForm::KernelPassthrough {
            raw: expr.clone(),
            span: expr.span(),
        }),
    }
}

/// DD-58 strict-mode classification. Uses the closed-namespace dispatch
/// tables (is_surface_form_strict, is_kernel_only_form) instead of the
/// lax tables. Kernel-only forms without the kernel: prefix produce a
/// structured diagnostic.
pub fn classify_form_strict(expr: &SExpr) -> Result<SurfaceForm, Diagnostic> {
    if expr
        .as_syntax_list()
        .and_then(|parts| parts.first())
        .and_then(SExpr::as_form_head)
        .is_some_and(|head| matches!(head, "import" | "kernel:import"))
        && crate::fp::reserved_import(expr)
        && crate::fp::import_bindings(expr).is_none()
    {
        return Err(err(
            "@lykn/fp requires unique valid local names for named supported operators",
            expr.span(),
        ));
    }
    match expr {
        SExpr::List { values, span, .. } if !values.is_empty() => {
            // DD-61 §A6: dispatch on the *form head* — a lexically bound head
            // (`as_form_head` → `None`) falls through to the plain-call path.
            if let Some(head_name) = values[0].as_form_head() {
                let args = &values[1..];
                if head_name == "let" && is_legacy_kernel_let(args) {
                    return Err(Diagnostic {
                        message: "legacy kernel declaration shape for 'let'; use '(kernel:let name value)' or the surface '(let (name value) body)' form".to_string(),
                        severity: Severity::Error,
                        span: *span,
                        suggestion: Some("(kernel:let name value)".to_string()),
                    });
                }
                // DD-58 §"The kernel: escape syntax" — same logic as lax mode (M17)
                if let Some(kernel_form) = head_name.strip_prefix("kernel:") {
                    return classify_kernel_escape(kernel_form, values, *span)
                        .map(|raw| SurfaceForm::KernelPassthrough { raw, span: *span });
                }
                // DD-58 §"Per-layer form enumeration" — kernel-only namespace.
                // Strict-mode rejection: kernel-only forms without prefix.
                // Diagnostic is specialized per form-class.
                if dispatch::is_kernel_only_form(head_name) {
                    // Per DD-58 refinement log 2026-05-17 (quote/quasiquote
                    // correction), the kernel-only set is exhaustively
                    // {const, let, var, function, function*}. The two
                    // arms below cover the set; the fallback `_` arm is
                    // retained for forward-compatibility but is currently
                    // unreachable given the matches!() in is_kernel_only_form.
                    let msg = match head_name {
                        "const" | "let" | "var" => format!(
                            "'{head_name}' is a kernel-only form; use 'bind' for surface binding, \
                             or '(kernel:{head_name} ...)' to access the kernel form explicitly"
                        ),
                        "function" | "function*" => format!(
                            "'{head_name}' is a kernel-only form; use 'func', 'fn', or 'lambda' \
                             for surface functions, or '(kernel:{head_name} ...)' to access the \
                             kernel form explicitly"
                        ),
                        _ => format!(
                            "'{head_name}' is a kernel-only form; \
                             use '(kernel:{head_name} ...)' to access it explicitly"
                        ),
                    };
                    return Err(Diagnostic {
                        message: msg,
                        severity: Severity::Error,
                        span: *span,
                        suggestion: Some(format!("(kernel:{head_name} ...)")),
                    });
                }
                // DD-58 §"Per-layer form enumeration" — closed surface namespace.
                // Strict surface dispatch: route to typed classifier or kernel passthrough.
                if dispatch::is_surface_form_strict(head_name) {
                    if dispatch::is_surface_form(head_name) {
                        classify_surface_form(head_name, args, *span)
                    } else if head_name == "export" {
                        classify_export(args, *span, expr)
                    } else if head_name == "async" {
                        classify_async(args, *span, expr)
                    } else if head_name == "class" {
                        classify_class(args, *span)
                    } else if head_name == "class-expr" {
                        classify_class_expr(args, *span)
                    } else {
                        // Passthrough surface form — route to kernel
                        Ok(SurfaceForm::KernelPassthrough {
                            raw: expr.clone(),
                            span: *span,
                        })
                    }
                } else {
                    // Unknown in strict mode — function call / macro invocation
                    Ok(SurfaceForm::FunctionCall {
                        head: values[0].clone(),
                        args: args.to_vec(),
                        span: *span,
                    })
                }
            } else {
                // Head is not an atom — computed-head function call.
                // DD-64: reject `(<paren-expr> :method …)` method-on-expression.
                check_method_on_expression(values)?;
                Ok(SurfaceForm::FunctionCall {
                    head: values[0].clone(),
                    args: values[1..].to_vec(),
                    span: *span,
                })
            }
        }
        _ => Ok(SurfaceForm::KernelPassthrough {
            raw: expr.clone(),
            span: expr.span(),
        }),
    }
}

fn is_legacy_kernel_let(args: &[SExpr]) -> bool {
    if args.len() != 2 {
        return false;
    }
    args[0].is_atom()
}

/// DD-58 kernel-only classification for `.lyk` files. Post-expansion,
/// only `is_kernel_form()` atoms are accepted as form heads. Surface forms
/// produce a diagnostic suggesting the `.lykn` extension or kernel equivalent.
pub fn classify_form_kernel_only(expr: &SExpr) -> Result<SurfaceForm, Diagnostic> {
    match expr {
        SExpr::List { values, span, .. } if !values.is_empty() => {
            // DD-61 §A6: dispatch on the *form head* — a lexically bound head
            // (`as_form_head` → `None`) falls through to the plain-call path.
            if let Some(head_name) = values[0].as_form_head() {
                if dispatch::is_kernel_form(head_name) {
                    Ok(SurfaceForm::KernelPassthrough {
                        raw: expr.clone(),
                        span: *span,
                    })
                } else if dispatch::is_surface_form(head_name)
                    || dispatch::is_surface_form_strict(head_name)
                {
                    Err(Diagnostic {
                        message: format!(
                            "'{head_name}' is a surface form; use .lykn for surface code, \
                             or use the equivalent kernel form in .lyk files"
                        ),
                        severity: Severity::Error,
                        span: *span,
                        suggestion: None,
                    })
                } else {
                    // Function call (user-defined or runtime)
                    Ok(SurfaceForm::FunctionCall {
                        head: values[0].clone(),
                        args: values[1..].to_vec(),
                        span: *span,
                    })
                }
            } else {
                // Head is not an atom — computed-head function call.
                // DD-64: reject `(<paren-expr> :method …)` method-on-expression.
                check_method_on_expression(values)?;
                Ok(SurfaceForm::FunctionCall {
                    head: values[0].clone(),
                    args: values[1..].to_vec(),
                    span: *span,
                })
            }
        }
        _ => Ok(SurfaceForm::KernelPassthrough {
            raw: expr.clone(),
            span: expr.span(),
        }),
    }
}

/// Classify `(export ...)`. If the inner form is a surface form, classify it
/// recursively and wrap it in `SurfaceForm::Export`. Otherwise treat the whole
/// thing as a `KernelPassthrough`.
fn classify_export(
    args: &[SExpr],
    span: Span,
    raw_expr: &SExpr,
) -> Result<SurfaceForm, Diagnostic> {
    if args.is_empty() {
        return Err(err("export requires at least one argument", span));
    }

    // Check if the first arg is a list with a head that needs recursive
    // classification. DD-61 §A6: a lexically bound inner head is a call, so
    // `as_form_head` (bound → `None`) keeps the export a plain passthrough.
    if let SExpr::List { values, .. } = &args[0]
        && let Some(head) = values.first().and_then(|e| e.as_form_head())
        && (dispatch::is_surface_form(head)
            || head == "async"
            || head == "class"
            || head == "class-expr")
    {
        let inner = classify_form(&args[0])?;
        return Ok(SurfaceForm::Export {
            inner: Box::new(inner),
            extra_args: args[1..].to_vec(),
            span,
        });
    }

    // Not a surface form inside — treat entire export as kernel passthrough
    Ok(SurfaceForm::KernelPassthrough {
        raw: raw_expr.clone(),
        span,
    })
}

/// Classify `(async ...)`. If the inner form is a surface form, classify it
/// recursively and wrap it in `SurfaceForm::Async`. Otherwise treat the whole
/// thing as a `KernelPassthrough`.
fn classify_async(args: &[SExpr], span: Span, raw_expr: &SExpr) -> Result<SurfaceForm, Diagnostic> {
    if args.is_empty() {
        return Err(err("async requires at least one argument", span));
    }

    // Check if the first arg is a list with a surface-form head. DD-61 §A6: a
    // lexically bound inner head is a call → `as_form_head` keeps it passthrough.
    if let SExpr::List { values, .. } = &args[0]
        && let Some(head) = values.first().and_then(|e| e.as_form_head())
        && dispatch::is_surface_form(head)
    {
        let inner = classify_form(&args[0])?;
        return Ok(SurfaceForm::Async {
            inner: Box::new(inner),
            span,
        });
    }

    // Not a surface form inside — treat as kernel passthrough
    Ok(SurfaceForm::KernelPassthrough {
        raw: raw_expr.clone(),
        span,
    })
}

fn classify_surface_form(
    name: &str,
    args: &[SExpr],
    span: Span,
) -> Result<SurfaceForm, Diagnostic> {
    classify_surface_form_with_capture(name, args, span, &mut None)
}

fn classify_surface_form_with_capture<'tree>(
    name: &str,
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    let classified = match name {
        "bind" => classify_bind(args, span),
        "let" => classify_let(args, span),
        "exports" => classify_exports(args, span),
        "cond" => classify_cond(args, span),
        "obj" => classify_obj(args, span),
        "cell" => classify_cell(args, span),
        "express" => classify_express(args, span),
        "swap!" => classify_swap(args, span),
        "multi-set!" => classify_multi_set(args, span),
        "multi-swap!" => classify_multi_swap(args, span),
        "reset!" => classify_reset(args, span),
        "set!" => classify_set(args, span),
        "set-symbol!" => classify_set_symbol(args, span),
        "->" => classify_threading(args, span, false, false),
        "->>" => classify_threading(args, span, true, false),
        "some->" => classify_threading(args, span, false, true),
        "some->>" => classify_threading(args, span, true, true),
        "type" => classify_type(args, span, capture),
        "func" => classify_func(args, span, capture),
        "genfunc" => classify_genfunc(args, span, capture),
        "genfn" => classify_genfn(args, span, capture),
        "match" => classify_match(args, span, capture),
        "if-let" => classify_if_let(args, span, capture),
        "when-let" => classify_when_let(args, span, capture),
        "fn" => classify_fn(args, span, capture),
        "lambda" => classify_lambda(args, span, capture),
        "conj" => classify_conj(args, span),
        "assoc" => classify_assoc(args, span),
        "dissoc" => classify_dissoc(args, span),
        "macro" => classify_macro_def(args, span),
        "import-macros" => classify_import_macros(args, span),
        "=" => classify_eq(args, span),
        "!=" => classify_not_eq(args, span),
        "and" => classify_and(args, span),
        "or" => classify_or(args, span),
        "not" => classify_not(args, span),
        "do" => Ok(SurfaceForm::Do {
            body: args.to_vec(),
            span,
        }),
        _ => Err(Diagnostic {
            severity: Severity::Error,
            message: format!("unknown surface form: {name}"),
            span,
            suggestion: None,
        }),
    }?;
    if let Some(span) = void_value_annotation_span(&classified) {
        if matches!(
            &classified,
            SurfaceForm::Type { parameters, .. } if !parameters.is_empty()
        ) {
            Err(err(
                "parametric type field: `:void` is not a supported ADT field type",
                span,
            ))
        } else {
            Err(err(":void is only supported in :returns", span))
        }
    } else {
        Ok(classified)
    }
}

fn void_value_annotation_span(form: &SurfaceForm) -> Option<Span> {
    let void_span =
        |annotation: &TypeAnnotation| (annotation.name == "void").then_some(annotation.span);
    let params_span =
        |params: &[ParamShape]| params.iter().find_map(param_shape_void_annotation_span);
    match form {
        SurfaceForm::Bind { type_ann, .. } => type_ann.as_ref().and_then(void_span),
        SurfaceForm::BindGroup { bindings, .. } | SurfaceForm::Let { bindings, .. } => bindings
            .iter()
            .find_map(|binding| binding.type_ann.as_ref().and_then(void_span)),
        SurfaceForm::Type { constructors, .. } => constructors
            .iter()
            .flat_map(|constructor| &constructor.fields)
            .find_map(|field| void_span(&field.type_ann)),
        SurfaceForm::Func { clauses, .. } => {
            clauses.iter().find_map(|clause| params_span(&clause.args))
        }
        SurfaceForm::Genfunc { clauses, .. } => clauses.iter().find_map(|clause| {
            params_span(&clause.args).or_else(|| clause.yields.as_ref().and_then(void_span))
        }),
        SurfaceForm::Genfn { params, yields, .. } => {
            params_span(params).or_else(|| yields.as_ref().and_then(void_span))
        }
        SurfaceForm::Fn { params, .. } | SurfaceForm::Lambda { params, .. } => params_span(params),
        _ => None,
    }
}

fn param_shape_void_annotation_span(param: &ParamShape) -> Option<Span> {
    match param {
        ParamShape::Simple(param) => (param.type_ann.name == "void").then_some(param.type_ann.span),
        ParamShape::DestructuredObject { fields, .. } => {
            fields.iter().find_map(|field| match field {
                DestructuredField::Simple(param) => {
                    (param.type_ann.name == "void").then_some(param.type_ann.span)
                }
                DestructuredField::Nested {
                    type_ann, pattern, ..
                } => (type_ann.name == "void")
                    .then_some(type_ann.span)
                    .or_else(|| param_shape_void_annotation_span(pattern)),
            })
        }
        ParamShape::DestructuredArray { elements, .. } => {
            elements.iter().find_map(|element| match element {
                ArrayParamElement::Typed(param) | ArrayParamElement::Rest(param) => {
                    (param.type_ann.name == "void").then_some(param.type_ann.span)
                }
                ArrayParamElement::Skip(_) => None,
                ArrayParamElement::Nested { pattern, .. } => {
                    param_shape_void_annotation_span(pattern)
                }
                ArrayParamElement::NestedWithAlias {
                    type_ann, pattern, ..
                } => (type_ann.name == "void")
                    .then_some(type_ann.span)
                    .or_else(|| param_shape_void_annotation_span(pattern)),
            })
        }
    }
}

fn err(msg: impl Into<String>, span: Span) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        message: msg.into(),
        span,
        suggestion: None,
    }
}

fn classify_bind(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    match args.len() {
        2 => Ok(SurfaceForm::Bind {
            name: args[0].clone(),
            type_ann: None,
            value: args[1].clone(),
            span,
        }),
        3 => {
            if !matches!(args[0], SExpr::Keyword { .. } | SExpr::List { .. }) {
                return Err(err(
                    "bind with 3 arguments requires a type keyword as first argument (or a type application)",
                    span,
                ));
            }
            let type_ref = parse_type_reference(&args[0])?;
            let occurrence = match &args[0] {
                SExpr::Keyword {
                    annotation_occurrence,
                    ..
                } => *annotation_occurrence,
                _ => None,
            };
            let type_ann = Some(TypeAnnotation {
                name: type_ref.name.clone(),
                span: type_ref.name_span,
                occurrence,
                application: type_ref.is_application.then(|| Box::new(type_ref)),
            });
            Ok(SurfaceForm::Bind {
                name: args[1].clone(),
                type_ann,
                value: args[2].clone(),
                span,
            })
        }
        len if len >= 4 => {
            let bindings = parse_bind_group(args, span)?;
            if bindings.len() < 2 {
                return Err(err(
                    "grouped bind requires at least two name/value pairs",
                    span,
                ));
            }
            validate_bind_group_duplicates(&bindings)?;
            Ok(SurfaceForm::BindGroup { bindings, span })
        }
        _ => Err(err(
            "bind requires at least 2 arguments: (bind name value), \
             (bind :type name value), or grouped name/value pairs",
            span,
        )),
    }
}

fn classify_let(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err(
            "let requires a binding list and at least one body form",
            span,
        ));
    }
    let Some(binding_values) = args[0].as_syntax_list() else {
        return Err(err(
            "let requires a parenthesized binding list",
            args[0].span(),
        ));
    };
    let slots = checked_bind_binding_arg_slots(binding_values)?;
    if slots
        .last()
        .map_or(0, |(_, value_index, _)| value_index + 1)
        != binding_values.len()
    {
        return Err(err(
            "let binding list has an incomplete name/value pair",
            args[0].span(),
        ));
    }
    let bindings = parse_bind_group(binding_values, args[0].span())?;
    validate_bind_group_duplicates(&bindings)?;
    Ok(SurfaceForm::Let {
        bindings,
        body: args[1..].to_vec(),
        span,
    })
}

fn classify_exports(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.is_empty() {
        return Err(err("exports requires at least one name", span));
    }

    let mut seen = HashSet::new();
    let mut names = Vec::with_capacity(args.len());
    let mut type_names = Vec::new();
    for arg in args {
        let (name, name_span, is_type) = if let Some((name, name_span)) = arg.atom_parts() {
            (name, name_span, false)
        } else if let SExpr::List { values, .. } = arg
            && values.len() == 2
            && values.first().and_then(SExpr::as_form_head) == Some("type")
            && let Some((name, name_span)) = values[1].atom_parts()
        {
            (name, name_span, true)
        } else {
            return Err(err(
                "exports expects names or a declared type request: (exports name ... (type Owner))",
                arg.span(),
            ));
        };
        if name == "_" {
            return Err(err(
                "exports cannot export the wildcard name '_'",
                name_span,
            ));
        }
        let key = (is_type, name.to_string());
        if !seen.insert(key) {
            return Err(err(
                format!(
                    "exports lists '{}' more than once",
                    if is_type {
                        format!("(type {name})")
                    } else {
                        name.to_string()
                    }
                ),
                name_span,
            ));
        }
        if is_type {
            type_names.push(SExpr::atom(name, name_span));
        } else {
            names.push(arg.clone());
        }
    }

    Ok(SurfaceForm::Exports {
        names,
        type_names,
        span,
    })
}

fn is_reader_list(expr: &SExpr) -> bool {
    matches!(
        expr,
        SExpr::List {
            origin: Some(_),
            ..
        }
    )
}

fn classify_cond(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.is_empty() {
        return Err(err("cond requires at least one clause", span));
    }

    let mut clauses = Vec::with_capacity(args.len());
    let mut seen_else = false;
    for (index, clause) in args.iter().enumerate() {
        if is_reader_list(clause) {
            return Err(err("cond clause must be a syntax list", clause.span()));
        }
        let SExpr::List {
            values,
            span: clause_span,
            ..
        } = clause
        else {
            return Err(err(
                "cond clause must be a list: (predicate result) or (:else result)",
                clause.span(),
            ));
        };
        if values.len() != 2 {
            return Err(err(
                "cond clause must contain exactly a predicate and result",
                *clause_span,
            ));
        }

        match &values[0] {
            SExpr::Keyword {
                value, span: kspan, ..
            } if value == "else" => {
                if seen_else {
                    return Err(err("cond may contain only one :else clause", *kspan));
                }
                if index + 1 != args.len() {
                    return Err(err("cond :else clause must be last", *kspan));
                }
                seen_else = true;
                clauses.push(CondClause {
                    test: None,
                    result: values[1].clone(),
                    span: *clause_span,
                });
            }
            SExpr::Keyword {
                value, span: kspan, ..
            } => {
                return Err(err(
                    format!("cond keyword clause must be :else, got :{value}"),
                    *kspan,
                ));
            }
            _ => clauses.push(CondClause {
                test: Some(values[0].clone()),
                result: values[1].clone(),
                span: *clause_span,
            }),
        }
    }

    Ok(SurfaceForm::Cond { clauses, span })
}

fn parse_bind_group(args: &[SExpr], span: Span) -> Result<Vec<BindBinding>, Diagnostic> {
    let mut bindings = Vec::new();
    for (name_index, value_index, type_ann) in checked_bind_binding_arg_slots(args)? {
        let name = args
            .get(name_index)
            .ok_or_else(|| err("bind group is missing a binding name", span))?;
        let value = args
            .get(value_index)
            .ok_or_else(|| err("bind group binding is missing an initializer", span))?;
        if type_ann.is_some() && !name.is_atom() {
            return Err(err(
                "grouped typed bind requires an atom name; use an untyped pair for destructuring",
                name.span(),
            ));
        }
        let introduces_no_names = binding_names_in_pattern(name, BindingKind::Bind).is_empty();
        let newly_admitted_discard_pattern = introduces_no_names && name.as_atom() != Some("_");
        if newly_admitted_discard_pattern && !is_structurally_valid_discard_pattern(name) {
            return Err(err(
                "bind group name must be an atom or destructuring pattern",
                name.span(),
            ));
        }
        let name = if newly_admitted_discard_pattern {
            literalize_discard_alias_keys(name)
        } else {
            name.clone()
        };
        bindings.push(BindBinding {
            name,
            type_ann,
            value: value.clone(),
            span,
        });
    }
    Ok(bindings)
}

fn is_structurally_valid_discard_pattern(pattern: &SExpr) -> bool {
    let Some(values) = pattern.as_list() else {
        return false;
    };
    match values.first().and_then(SExpr::as_atom) {
        Some("array") => valid_discard_array_members(&values[1..]),
        Some("object") => valid_discard_object_members(&values[1..]),
        _ => false,
    }
}

fn is_discard_binding_target(pattern: &SExpr) -> bool {
    if pattern.as_atom() == Some("_") {
        return true;
    }
    let Some(values) = pattern.as_list() else {
        return false;
    };
    match values.first().and_then(SExpr::as_atom) {
        Some("array") => valid_discard_array_members(&values[1..]),
        Some("object") => valid_discard_object_members(&values[1..]),
        _ => false,
    }
}

fn is_discard_binding_element(pattern: &SExpr) -> bool {
    if is_discard_binding_target(pattern) {
        return true;
    }
    let Some(values) = pattern.as_list() else {
        return false;
    };
    values.first().and_then(SExpr::as_atom) == Some("default")
        && values.len() == 3
        && is_discard_binding_target(&values[1])
}

fn is_static_discard_alias_key(key: &SExpr) -> bool {
    match key {
        SExpr::Atom(_) => key
            .as_atom()
            .is_some_and(|value| !value.contains(':') && !value.contains('.')),
        SExpr::Keyword { .. }
        | SExpr::String { .. }
        | SExpr::Number { .. }
        | SExpr::Bool { .. }
        | SExpr::Null { .. } => true,
        _ => false,
    }
}

fn literalize_discard_alias_keys(pattern: &SExpr) -> SExpr {
    let SExpr::List { values, span, .. } = pattern else {
        return pattern.clone();
    };
    let mut values = values.clone();
    match values.first().and_then(SExpr::as_atom) {
        Some("array") => {
            for member in values.iter_mut().skip(1) {
                *member = literalize_discard_array_member(member);
            }
        }
        Some("object") => {
            for member in values.iter_mut().skip(1) {
                *member = literalize_discard_object_member(member);
            }
        }
        _ => return pattern.clone(),
    }
    SExpr::List {
        origin: None,
        values,
        span: *span,
    }
}

fn literalize_discard_binding_target(target: &SExpr) -> SExpr {
    if target.as_list().is_some() {
        literalize_discard_alias_keys(target)
    } else {
        target.clone()
    }
}

fn literalize_discard_binding_element(element: &SExpr) -> SExpr {
    let Some(values) = element.as_list() else {
        return literalize_discard_binding_target(element);
    };
    if values.first().and_then(SExpr::as_atom) != Some("default") || values.len() != 3 {
        return literalize_discard_binding_target(element);
    }
    let mut values = values.to_vec();
    values[1] = literalize_discard_binding_target(&values[1]);
    SExpr::List {
        origin: None,
        values,
        span: element.span(),
    }
}

fn literalize_discard_array_member(member: &SExpr) -> SExpr {
    let Some(values) = member.as_list() else {
        return member.clone();
    };
    match values.first().and_then(SExpr::as_atom) {
        Some("array" | "object") => literalize_discard_alias_keys(member),
        Some("default") if values.len() == 3 => {
            let mut values = values.to_vec();
            values[1] = literalize_discard_binding_target(&values[1]);
            SExpr::List {
                origin: None,
                values,
                span: member.span(),
            }
        }
        Some("rest" | "spread") if values.len() == 2 => {
            let mut values = values.to_vec();
            values[1] = literalize_discard_binding_target(&values[1]);
            SExpr::List {
                origin: None,
                values,
                span: member.span(),
            }
        }
        _ => member.clone(),
    }
}

fn literalize_discard_object_member(member: &SExpr) -> SExpr {
    let Some(values) = member.as_list() else {
        return member.clone();
    };
    match values.first().and_then(SExpr::as_atom) {
        Some("default") if values.len() == 3 => {
            let mut values = values.to_vec();
            values[1] = literalize_discard_binding_target(&values[1]);
            SExpr::List {
                origin: None,
                values,
                span: member.span(),
            }
        }
        Some("alias") if values.len() == 3 || values.len() == 4 => {
            let mut values = values.to_vec();
            values[1] = literalize_static_discard_alias_key(&values[1]);
            values[2] = literalize_discard_binding_element(&values[2]);
            SExpr::List {
                origin: None,
                values,
                span: member.span(),
            }
        }
        Some("rest" | "spread") if values.len() == 2 => {
            let mut values = values.to_vec();
            values[1] = literalize_discard_binding_target(&values[1]);
            SExpr::List {
                origin: None,
                values,
                span: member.span(),
            }
        }
        _ => member.clone(),
    }
}

fn literalize_static_discard_alias_key(key: &SExpr) -> SExpr {
    let normalized = match key {
        SExpr::Atom(_) => key.as_atom().map(crate::codegen::names::to_js_identifier),
        SExpr::Keyword { .. } => key
            .as_keyword()
            .map(crate::codegen::names::to_js_identifier),
        _ => None,
    };
    match normalized {
        Some(value) => SExpr::String {
            value,
            span: key.span(),
        },
        None => key.clone(),
    }
}

fn valid_discard_array_members(members: &[SExpr]) -> bool {
    for (index, member) in members.iter().enumerate() {
        if member.as_atom() == Some("_") {
            continue;
        }
        let Some(parts) = member.as_list() else {
            return false;
        };
        match parts.first().and_then(SExpr::as_atom) {
            Some("array" | "object") if is_structurally_valid_discard_pattern(member) => {}
            Some("default") if parts.len() == 3 && is_discard_binding_target(&parts[1]) => {}
            Some("rest" | "spread")
                if parts.len() == 2
                    && index + 1 == members.len()
                    && is_discard_binding_target(&parts[1]) => {}
            _ => return false,
        }
    }
    true
}

fn valid_discard_object_members(members: &[SExpr]) -> bool {
    for (index, member) in members.iter().enumerate() {
        if member.as_atom() == Some("_") {
            continue;
        }
        let Some(parts) = member.as_list() else {
            return false;
        };
        match parts.first().and_then(SExpr::as_atom) {
            Some("default") if parts.len() == 3 && parts[1].as_atom() == Some("_") => {}
            Some("alias")
                if (parts.len() == 3 || parts.len() == 4)
                    && is_static_discard_alias_key(&parts[1])
                    && if parts.len() == 3 {
                        is_discard_binding_element(&parts[2])
                    } else {
                        is_discard_binding_target(&parts[2])
                    } => {}
            Some("rest" | "spread")
                if parts.len() == 2
                    && index + 1 == members.len()
                    && parts[1].as_atom() == Some("_") => {}
            _ => return false,
        }
    }
    true
}

pub(super) fn bind_binding_arg_slots(
    args: &[SExpr],
) -> Vec<(usize, usize, Option<TypeAnnotation>)> {
    checked_bind_binding_arg_slots(args).unwrap_or_default()
}

fn checked_bind_binding_arg_slots(
    args: &[SExpr],
) -> Result<Vec<(usize, usize, Option<TypeAnnotation>)>, Diagnostic> {
    let mut slots = Vec::new();
    match args.len() {
        2 => {
            slots.push((0, 1, None));
            return Ok(slots);
        }
        3 => {
            if matches!(args[0], SExpr::Keyword { .. } | SExpr::List { .. }) {
                let type_ref = parse_type_reference(&args[0])?;
                let occurrence = match &args[0] {
                    SExpr::Keyword {
                        annotation_occurrence,
                        ..
                    } => *annotation_occurrence,
                    _ => None,
                };
                slots.push((
                    1,
                    2,
                    Some(TypeAnnotation {
                        name: type_ref.name.clone(),
                        span: type_ref.name_span,
                        occurrence,
                        application: type_ref.is_application.then(|| Box::new(type_ref)),
                    }),
                ));
            }
            return Ok(slots);
        }
        _ => {}
    }

    let mut i = 0;
    while i < args.len() {
        let expr = &args[i];
        let reference = parse_type_reference(expr);
        if let Err(diagnostic) = &reference
            && (matches!(expr, SExpr::Keyword { .. })
                || matches!(expr, SExpr::List { values, .. }
                    if matches!(values.first(), Some(SExpr::Keyword { .. }))))
        {
            return Err(diagnostic.clone());
        }
        if let Ok(type_ref) = reference {
            if i + 2 >= args.len() {
                break;
            }
            let occurrence = match expr {
                SExpr::Keyword {
                    annotation_occurrence,
                    ..
                } => *annotation_occurrence,
                _ => None,
            };
            slots.push((
                i + 1,
                i + 2,
                Some(TypeAnnotation {
                    name: type_ref.name.clone(),
                    span: type_ref.name_span,
                    occurrence,
                    application: type_ref.is_application.then(|| Box::new(type_ref)),
                }),
            ));
            i += 3;
        } else {
            if i + 1 >= args.len() {
                break;
            }
            slots.push((i, i + 1, None));
            i += 2;
        }
    }
    Ok(slots)
}

fn validate_bind_group_duplicates(bindings: &[BindBinding]) -> Result<(), Diagnostic> {
    let mut seen: HashMap<String, Span> = HashMap::new();
    for binding in bindings {
        for site in binding_names_in_pattern(&binding.name, BindingKind::Bind) {
            if site.name == "_" {
                continue;
            }
            if let Some(first_span) = seen.get(&site.name) {
                return Err(Diagnostic {
                    severity: Severity::Error,
                    message: format!("bind group declares '{}' more than once", site.name),
                    span: site.span,
                    suggestion: Some(format!(
                        "remove the duplicate binding; first declaration is at {:?}",
                        first_span.start
                    )),
                });
            }
            seen.insert(site.name, site.span);
        }
    }
    Ok(())
}

fn cond_has_else_clause(clauses: &[SExpr]) -> bool {
    clauses.iter().any(|clause| {
        matches!(
            clause,
            SExpr::List { values, .. }
                if matches!(values.first(), Some(SExpr::Keyword { value, .. }) if value == "else")
        )
    })
}

fn classify_obj(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if !args.len().is_multiple_of(2) {
        return Err(err(
            "obj requires an even number of arguments (keyword-value pairs)",
            span,
        ));
    }
    let mut pairs = Vec::new();
    for i in (0..args.len()).step_by(2) {
        match &args[i] {
            SExpr::Keyword { value, .. } => {
                pairs.push((value.clone(), args[i + 1].clone()));
            }
            _ => return Err(err(format!("obj: expected keyword at position {i}"), span)),
        }
    }
    Ok(SurfaceForm::Obj { pairs, span })
}

fn classify_cell(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 1 {
        return Err(err("cell requires exactly 1 argument", span));
    }
    Ok(SurfaceForm::Cell {
        value: args[0].clone(),
        span,
    })
}

fn classify_express(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 1 {
        return Err(err("express requires exactly 1 argument", span));
    }
    Ok(SurfaceForm::Express {
        target: args[0].clone(),
        span,
    })
}

fn classify_swap(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("swap! requires at least 2 arguments", span));
    }
    Ok(SurfaceForm::Swap {
        target: args[0].clone(),
        func: args[1].clone(),
        extra_args: args[2..].to_vec(),
        span,
    })
}

fn classify_multi_set(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 1 {
        return Err(err("multi-set! requires exactly one clause list", span));
    }
    let SExpr::List { values, .. } = &args[0] else {
        return Err(err(
            "multi-set! requires a parenthesized clause list",
            args[0].span(),
        ));
    };
    if values.is_empty() {
        return Err(err(
            "multi-set! requires at least one clause",
            args[0].span(),
        ));
    }
    let mut clauses = Vec::with_capacity(values.len());
    for clause in values {
        let SExpr::List {
            values,
            span: clause_span,
            ..
        } = clause
        else {
            return Err(err(
                "multi-set! clause must be (target value)",
                clause.span(),
            ));
        };
        if values.len() != 2 {
            return Err(err(
                "multi-set! clause must be (target value)",
                *clause_span,
            ));
        }
        let classified = classify_set(&values[..], *clause_span)?;
        if let SurfaceForm::Set { target, value, .. } = classified {
            clauses.push((target, value));
        }
    }
    Ok(SurfaceForm::MultiSet { clauses, span })
}

fn classify_multi_swap(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 1 {
        return Err(err("multi-swap! requires exactly one clause list", span));
    }
    let SExpr::List { values, .. } = &args[0] else {
        return Err(err(
            "multi-swap! requires a parenthesized clause list",
            args[0].span(),
        ));
    };
    if values.is_empty() {
        return Err(err(
            "multi-swap! requires at least one clause",
            args[0].span(),
        ));
    }
    let mut clauses = Vec::with_capacity(values.len());
    for clause in values {
        let SExpr::List {
            values,
            span: clause_span,
            ..
        } = clause
        else {
            return Err(err(
                "multi-swap! clause must be (target updater ...)",
                clause.span(),
            ));
        };
        if values.len() < 2 {
            return Err(err(
                "multi-swap! clause requires a target and updater",
                *clause_span,
            ));
        }
        let classified = classify_swap(values, *clause_span)?;
        if let SurfaceForm::Swap {
            target,
            func,
            extra_args,
            ..
        } = classified
        {
            clauses.push((target, func, extra_args));
        }
    }
    Ok(SurfaceForm::MultiSwap { clauses, span })
}

fn classify_reset(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 2 {
        return Err(err("reset! requires exactly 2 arguments", span));
    }
    Ok(SurfaceForm::Reset {
        target: args[0].clone(),
        value: args[1].clone(),
        span,
    })
}

fn classify_set(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 2 {
        return Err(err(
            "set! requires exactly 2 arguments: (set! target:prop value)",
            span,
        ));
    }
    // Target must be colon-syntax (member expression)
    match &args[0] {
        a @ SExpr::Atom { .. } if a.as_atom().unwrap().contains(':') => {}
        _ => {
            return Err(err(
                "set! requires a property path (e.g., obj:prop), not a bare binding. \
                 Use (bind x val) for new bindings, (reset! cell val) for cells.",
                span,
            ));
        }
    }
    Ok(SurfaceForm::Set {
        target: args[0].clone(),
        value: args[1].clone(),
        span,
    })
}

fn classify_set_symbol(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 3 {
        return Err(err(
            "set-symbol! requires exactly 3 arguments: (set-symbol! obj key value)",
            span,
        ));
    }
    Ok(SurfaceForm::SetSymbol {
        obj: args[0].clone(),
        key: args[1].clone(),
        value: args[2].clone(),
        span,
    })
}

fn classify_threading(
    args: &[SExpr],
    span: Span,
    is_last: bool,
    is_some: bool,
) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("threading macro requires at least 2 arguments", span));
    }
    let initial = args[0].clone();
    let steps = args[1..]
        .iter()
        .map(|s| match s {
            SExpr::List { values, .. } => ThreadingStep::Call(values.clone()),
            _ => ThreadingStep::Bare(s.clone()),
        })
        .collect();

    match (is_last, is_some) {
        (false, false) => Ok(SurfaceForm::ThreadFirst {
            initial,
            steps,
            span,
        }),
        (true, false) => Ok(SurfaceForm::ThreadLast {
            initial,
            steps,
            span,
        }),
        (false, true) => Ok(SurfaceForm::SomeThreadFirst {
            initial,
            steps,
            span,
        }),
        (true, true) => Ok(SurfaceForm::SomeThreadLast {
            initial,
            steps,
            span,
        }),
    }
}

fn classify_type<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    let Some(head) = args.first() else {
        return Err(err("type requires a name and :constructors", span));
    };
    if matches!(
        head,
        SExpr::List {
            origin: Some(_),
            ..
        }
    ) {
        return Err(err(
            "parametric type head must be a syntax list",
            head.span(),
        ));
    }
    let (name, name_span, parameters) = match head {
        SExpr::Atom { .. } => {
            let (name, name_span) = args[0].atom_parts().expect("atom has parts");
            (name.to_string(), name_span, Vec::new())
        }
        SExpr::List {
            values,
            span: head_span,
            ..
        } => {
            if values.len() < 2 {
                return Err(err(
                    "parametric type head: expected at least one parameter",
                    *head_span,
                ));
            }
            let Some(owner) = values.first().and_then(SExpr::atom_parts) else {
                return Err(err(
                    "parametric type head: first item must be an owner atom",
                    *head_span,
                ));
            };
            let mut parameters = Vec::new();
            for parameter in &values[1..] {
                let Some((parameter_name, parameter_span)) = parameter.atom_parts() else {
                    return Err(err(
                        "parametric type head: parameters must be unqualified atoms",
                        parameter.span(),
                    ));
                };
                parameters.push(TypeParameter {
                    name: parameter_name.to_string(),
                    span: parameter_span,
                });
            }
            (owner.0.to_string(), owner.1, parameters)
        }
        _ => return Err(err("type: first argument must be a type name", head.span())),
    };
    let Some(clause) = args.get(1) else {
        return Err(err("type requires :constructors (First Second)", span));
    };
    if !matches!(clause, SExpr::Keyword { value, .. } if value == "constructors") {
        return Err(err(
            "type requires :constructors (First Second)",
            clause.span(),
        ));
    }
    let Some(cases) = args.get(2) else {
        return Err(err(":constructors requires a nonempty list", clause.span()));
    };
    if matches!(
        cases,
        SExpr::List {
            origin: Some(_),
            ..
        }
    ) {
        return Err(err(":constructors requires a syntax list", cases.span()));
    }
    let Some(constructors_list) = cases.as_syntax_list().filter(|cases| !cases.is_empty()) else {
        return Err(err(":constructors requires a nonempty list", cases.span()));
    };
    let mut implements = Vec::new();
    if let Some(clause) = args.get(3) {
        if !matches!(clause, SExpr::Keyword { value, .. } if value == "implements") {
            return Err(err(
                "type accepts only one :constructors clause",
                clause.span(),
            ));
        }
        let Some(entries) = args
            .get(4)
            .and_then(SExpr::as_syntax_list)
            .filter(|v| !v.is_empty())
        else {
            return Err(err(
                ":implements requires a nonempty syntax list",
                clause.span(),
            ));
        };
        for entry in entries {
            let Some(pair) = entry.as_syntax_list().filter(|v| v.len() == 2) else {
                return Err(err(
                    ":implements requires operation/name pairs",
                    entry.span(),
                ));
            };
            if pair[0].as_atom() != Some(">>=") || !implements.is_empty() {
                return Err(err(
                    ":implements requires one unique >>= operation",
                    pair[0].span(),
                ));
            }
            let Some(name) = pair[1].as_atom().filter(|name| {
                !name.is_empty() && !name.contains([':', '/', '.']) && !name.starts_with('\'')
            }) else {
                return Err(err(
                    ":implements requires a local function name",
                    pair[1].span(),
                ));
            };
            implements.push((name.to_string(), pair[1].clone()));
        }
        if let Some(extra) = args.get(5) {
            return Err(err(
                "type accepts only one :implements clause",
                extra.span(),
            ));
        }
    }
    let mut constructors = Vec::new();
    for ctor in constructors_list {
        if matches!(
            ctor,
            SExpr::List {
                origin: Some(_),
                ..
            }
        ) {
            return Err(err(
                "type: constructor must be an atom or syntax list",
                ctor.span(),
            ));
        }
        match ctor {
            a @ SExpr::Atom { .. } => {
                let (value, cspan) = a.atom_parts().unwrap();
                record_binding(capture, a, BindingKind::Bind);
                constructors.push(Constructor {
                    name: value.to_string(),
                    name_span: cspan,
                    fields: Vec::new(),
                    field_types: Vec::new(),
                    span: cspan,
                });
            }
            SExpr::List {
                values,
                span: cspan,
                ..
            } if !values.is_empty() => {
                let ctor_name = match values[0].atom_parts() {
                    Some((value, nspan)) => (value.to_string(), nspan),
                    None => return Err(err("constructor name must be an atom", values[0].span())),
                };
                record_binding(capture, &values[0], BindingKind::Bind);
                let fields = parse_simple_typed_params_with_capture(&values[1..], *cspan, capture)?;
                let field_types = values[1..]
                    .chunks_exact(2)
                    .map(|pair| parse_type_reference(&pair[0]))
                    .collect::<Result<Vec<_>, _>>()?;
                constructors.push(Constructor {
                    name: ctor_name.0,
                    name_span: ctor_name.1,
                    fields,
                    field_types,
                    span: *cspan,
                });
            }
            _ => {
                return Err(err(
                    "type: constructor must be an atom or nonempty list",
                    ctor.span(),
                ));
            }
        }
    }

    Ok(SurfaceForm::Type {
        name,
        name_span,
        parameters,
        constructors,
        implements,
        span,
    })
}

const BARE_ARROW_TYPE: &str = ":-> requires an input list and result";
const INVALID_FUNCTION_TYPE: &str = "function type requires an input list and result";
const TYPE_SYNTAX_LIST: &str = "type application requires a syntax list";
const TYPE_KEYWORD_HEAD: &str = "parametric type application: expected a keyword owner head";
const TYPE_EXPRESSION: &str = "parametric type field: expected a keyword type or type application";

fn is_type_reference_diagnostic(diagnostic: &Diagnostic) -> bool {
    matches!(
        diagnostic.message.as_str(),
        BARE_ARROW_TYPE
            | INVALID_FUNCTION_TYPE
            | TYPE_SYNTAX_LIST
            | TYPE_KEYWORD_HEAD
            | TYPE_EXPRESSION
    )
}

fn parse_type_reference(expr: &SExpr) -> Result<TypeReference, Diagnostic> {
    if matches!(
        expr,
        SExpr::List {
            origin: Some(_),
            ..
        }
    ) {
        return Err(err(TYPE_SYNTAX_LIST, expr.span()));
    }
    match expr {
        SExpr::Keyword { value, span, .. } if value == "->" => Err(err(BARE_ARROW_TYPE, *span)),
        SExpr::Keyword { value, span, .. } => Ok(TypeReference {
            name: value.clone(),
            name_span: *span,
            span: *span,
            is_application: false,
            arguments: Vec::new(),
        }),
        SExpr::List { values, span, .. } => {
            let Some(head) = values.first() else {
                return Err(err(TYPE_KEYWORD_HEAD, *span));
            };
            let SExpr::Keyword {
                value,
                span: name_span,
                ..
            } = head
            else {
                return Err(err(TYPE_KEYWORD_HEAD, head.span()));
            };
            if matches!(value.as_str(), "function" | "->") {
                let Some(arguments) = values
                    .get(1)
                    .and_then(SExpr::as_syntax_list)
                    .filter(|_| values.len() == 3)
                else {
                    return Err(err(INVALID_FUNCTION_TYPE, *span));
                };
                let inputs = arguments
                    .iter()
                    .map(parse_type_reference)
                    .collect::<Result<Vec<_>, _>>()?;
                let output = parse_type_reference(&values[2])?;
                return Ok(TypeReference {
                    name: "function".into(),
                    name_span: *name_span,
                    span: *span,
                    is_application: true,
                    arguments: vec![
                        TypeReference {
                            name: String::new(),
                            name_span: values[1].span(),
                            span: values[1].span(),
                            is_application: true,
                            arguments: inputs,
                        },
                        output,
                    ],
                });
            }
            let arguments = values[1..]
                .iter()
                .map(parse_type_reference)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(TypeReference {
                name: value.clone(),
                name_span: *name_span,
                span: *span,
                is_application: true,
                arguments,
            })
        }
        _ => Err(err(TYPE_EXPRESSION, expr.span())),
    }
}

const FUNC_REQUIRES_NAME: &str = "func requires at least a name";
const FUNC_NAME_MUST_BE_ATOM: &str = "func: first argument must be a function name";
const GENFUNC_REQUIRES_NAME: &str = "genfunc requires at least a name";
const GENFUNC_NAME_MUST_BE_ATOM: &str = "genfunc: first argument must be a function name";
const RETURNS_REQUIRES_KEYWORD: &str = ":returns expects a type keyword, got a list";

/// Whether a classifier diagnostic is one of the narrowly routed named
/// function head/return-shape failures that nested expression validation owns.
pub(crate) fn is_nested_function_diagnostic(diagnostic: &Diagnostic) -> bool {
    matches!(
        diagnostic.message.as_str(),
        FUNC_REQUIRES_NAME
            | FUNC_NAME_MUST_BE_ATOM
            | GENFUNC_REQUIRES_NAME
            | GENFUNC_NAME_MUST_BE_ATOM
            | RETURNS_REQUIRES_KEYWORD
    )
}

fn classify_func<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    if args.is_empty() {
        return Err(err(FUNC_REQUIRES_NAME, span));
    }
    if matches!(
        args[0],
        SExpr::List {
            origin: Some(_),
            ..
        }
    ) {
        return Err(err(
            "parametric function head must be a syntax list",
            args[0].span(),
        ));
    }
    let mut parameters = Vec::new();
    let name = match args[0].atom_parts() {
        Some((value, nspan)) => (value.to_string(), nspan),
        None if args[0].as_list().is_some() => {
            let head = args[0].as_list().expect("checked list");
            let Some((name, name_span)) = head.first().and_then(SExpr::atom_parts) else {
                return Err(err(
                    "parametric function head: expected a function name",
                    args[0].span(),
                ));
            };
            if head.len() < 2 {
                return Err(err(
                    "parametric function head: expected at least one parameter",
                    args[0].span(),
                ));
            }
            for parameter in &head[1..] {
                let Some((name, span)) = parameter.atom_parts() else {
                    return Err(err(
                        "parametric function head: parameters must be unqualified atoms",
                        parameter.span(),
                    ));
                };
                parameters.push(TypeParameter {
                    name: name.to_owned(),
                    span,
                });
            }
            (name.to_owned(), name_span)
        }
        None => {
            return Err(err(FUNC_NAME_MUST_BE_ATOM, args[0].span()));
        }
    };
    if let Some(head) = args[0].as_list() {
        record_binding(capture, &head[0], BindingKind::Bind);
    } else {
        record_binding(capture, &args[0], BindingKind::Bind);
    }

    let rest = &args[1..];
    if rest.is_empty() {
        return Err(err("func requires a body", span));
    }

    // Detect mode: multi-clause, single-clause keyword, or zero-arg
    let first = &rest[0];

    // Multi-clause: first arg is a list starting with a keyword
    if let SExpr::List { values, .. } = first
        && !values.is_empty()
        && let SExpr::Keyword { value, .. } = &values[0]
        && is_func_clause_key(value)
    {
        // Multi-clause
        let mut clauses = Vec::new();
        for clause_expr in rest {
            clauses.push(parse_func_clause(clause_expr, span, capture, false)?);
        }
        if let Some(parameter_span) = multi_clause_simple_default_rest(&clauses) {
            return Err(err(
                "multi-clause func does not support top-level default or rest parameters",
                parameter_span,
            ));
        }
        if !parameters.is_empty() {
            return Ok(SurfaceForm::GenericFunc {
                name: name.0,
                name_span: name.1,
                parameters,
                clauses,
                span,
            });
        }
        return Ok(SurfaceForm::Func {
            name: name.0,
            name_span: name.1,
            clauses,
            span,
        });
    }

    // Single-clause keyword mode
    if let SExpr::Keyword { value, .. } = first
        && is_func_clause_key(value)
    {
        let clause = parse_func_clause_from_args(rest, span, capture, true)?;
        if !parameters.is_empty() {
            return Ok(SurfaceForm::GenericFunc {
                name: name.0,
                name_span: name.1,
                parameters,
                clauses: vec![clause],
                span,
            });
        }
        return Ok(SurfaceForm::Func {
            name: name.0,
            name_span: name.1,
            clauses: vec![clause],
            span,
        });
    }

    // Zero-arg shorthand: (func name body...)
    let clause = FuncClause {
        args: Vec::new(),
        returns: None,
        pre: None,
        post: None,
        body: rest.to_vec(),
        span,
    };
    if !parameters.is_empty() {
        return Ok(SurfaceForm::GenericFunc {
            name: name.0,
            name_span: name.1,
            parameters,
            clauses: vec![clause],
            span,
        });
    }
    Ok(SurfaceForm::Func {
        name: name.0,
        name_span: name.1,
        clauses: vec![clause],
        span,
    })
}

pub(crate) fn multi_clause_simple_default_rest(clauses: &[FuncClause]) -> Option<Span> {
    (clauses.len() > 1).then_some(())?;
    clauses.iter().find_map(|clause| {
        clause.args.iter().find_map(|parameter| match parameter {
            ParamShape::Simple(parameter)
                if parameter.default_value.is_some() || parameter.is_rest =>
            {
                Some(parameter.name_span)
            }
            _ => None,
        })
    })
}

pub(crate) fn is_func_clause_key(name: &str) -> bool {
    crate::lexical_regions::is_func_clause_key(name)
}

fn parse_func_clause<'tree>(
    expr: &'tree SExpr,
    outer_span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
    allow_applied_return: bool,
) -> Result<FuncClause, Diagnostic> {
    if is_reader_list(expr) {
        return Err(err("func clause must be a syntax list", expr.span()));
    }
    match expr {
        SExpr::List { values, span, .. } => {
            parse_func_clause_from_args(values, *span, capture, allow_applied_return)
        }
        _ => Err(err("func clause must be a list", outer_span)),
    }
}

fn parse_func_clause_from_args<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
    allow_applied_return: bool,
) -> Result<FuncClause, Diagnostic> {
    let kw_map = parse_keyword_clauses(args);
    if let Some(arg) = kw_map.get("args").and_then(|args| args.first())
        && matches!(
            arg,
            SExpr::List {
                origin: Some(_),
                ..
            }
        )
    {
        return Err(err(":args requires a syntax list", arg.span()));
    }
    let typed_args = if let Some(args_val) = kw_map.get("args") {
        if let Some(SExpr::List {
            values,
            span: pspan,
            ..
        }) = args_val.first()
        {
            parse_typed_params_with_capture(values, *pspan, capture)?
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    validate_return_annotation_shape(&kw_map, allow_applied_return)?;

    let returns = kw_map
        .get("returns")
        .and_then(|v| v.first())
        .and_then(|expr| {
            if !matches!(expr, SExpr::Keyword { .. } | SExpr::List { .. }) {
                return None;
            }
            let reference = parse_type_reference(expr).ok()?;
            let occurrence = match expr {
                SExpr::Keyword {
                    annotation_occurrence,
                    ..
                } => *annotation_occurrence,
                _ => None,
            };
            Some(TypeAnnotation {
                name: reference.name.clone(),
                span: reference.name_span,
                occurrence,
                application: reference.is_application.then(|| Box::new(reference)),
            })
        });

    let pre = kw_map
        .get("pre")
        .and_then(|v| v.first())
        .map(|e| (*e).clone());
    let post = kw_map
        .get("post")
        .and_then(|v| v.first())
        .map(|e| (*e).clone());
    let body: Vec<SExpr> = kw_map
        .get("body")
        .into_iter()
        .flatten()
        .map(|e| (*e).clone())
        .collect();

    if body.is_empty() {
        return Err(err("func clause requires :body", span));
    }

    Ok(FuncClause {
        args: typed_args,
        returns,
        pre,
        post,
        body,
        span,
    })
}

pub(crate) fn parse_keyword_clauses(args: &[SExpr]) -> HashMap<&str, Vec<&SExpr>> {
    let mut map = HashMap::new();
    for range in crate::lexical_regions::keyword_group_ranges(args) {
        map.insert(
            range.key,
            args[range.value_start..range.value_end].iter().collect(),
        );
    }
    map
}

fn validate_return_annotation_shape(
    clauses: &HashMap<&str, Vec<&SExpr>>,
    allow_application: bool,
) -> Result<(), Diagnostic> {
    if let Some(value) = clauses.get("returns").and_then(|values| values.first())
        && value.as_keyword() == Some("->")
    {
        return Err(err(BARE_ARROW_TYPE, value.span()));
    }
    if let Some(SExpr::List { values, span, .. }) =
        clauses.get("returns").and_then(|values| values.first())
    {
        if !allow_application || values.len() < 2 {
            return Err(err(RETURNS_REQUIRES_KEYWORD, *span));
        }
        let value = clauses
            .get("returns")
            .and_then(|values| values.first())
            .unwrap();
        if let Err(mut diagnostic) = parse_type_reference(value) {
            diagnostic.message = RETURNS_REQUIRES_KEYWORD.into();
            return Err(diagnostic);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Genfunc / Genfn classification
// ---------------------------------------------------------------------------

fn classify_genfunc<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    if args.is_empty() {
        return Err(err(GENFUNC_REQUIRES_NAME, span));
    }
    let name = match args[0].atom_parts() {
        Some((value, nspan)) => (value.to_string(), nspan),
        None => {
            return Err(err(GENFUNC_NAME_MUST_BE_ATOM, args[0].span()));
        }
    };
    record_binding(capture, &args[0], BindingKind::Bind);

    let rest = &args[1..];
    if rest.is_empty() {
        return Err(err("genfunc requires a body", span));
    }

    // Detect mode: multi-clause, single-clause keyword, or zero-arg
    let first = &rest[0];

    // Multi-clause: first arg is a list starting with a keyword
    if let SExpr::List { values, .. } = first
        && !values.is_empty()
        && let SExpr::Keyword { value, .. } = &values[0]
        && is_func_clause_key(value)
    {
        if rest.len() > 1 {
            return Err(err("genfunc: multiple clauses are not supported", span));
        }
        let mut clauses = Vec::new();
        for clause_expr in rest {
            clauses.push(parse_genfunc_clause(clause_expr, span, capture)?);
        }
        return Ok(SurfaceForm::Genfunc {
            name: name.0,
            name_span: name.1,
            clauses,
            span,
        });
    }

    // Single-clause keyword mode
    if let SExpr::Keyword { value, .. } = first
        && is_func_clause_key(value)
    {
        let clause = parse_genfunc_clause_from_args(rest, span, capture)?;
        return Ok(SurfaceForm::Genfunc {
            name: name.0,
            name_span: name.1,
            clauses: vec![clause],
            span,
        });
    }

    // Zero-arg shorthand: (genfunc name body...)
    let clause = GenfuncClause {
        args: Vec::new(),
        yields: None,
        returns: None,
        pre: None,
        post: None,
        body: rest.to_vec(),
        span,
    };
    Ok(SurfaceForm::Genfunc {
        name: name.0,
        name_span: name.1,
        clauses: vec![clause],
        span,
    })
}

fn parse_genfunc_clause<'tree>(
    expr: &'tree SExpr,
    outer_span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<GenfuncClause, Diagnostic> {
    if is_reader_list(expr) {
        return Err(err("genfunc clause must be a syntax list", expr.span()));
    }
    match expr {
        SExpr::List { values, span, .. } => parse_genfunc_clause_from_args(values, *span, capture),
        _ => Err(err("genfunc clause must be a list", outer_span)),
    }
}

fn parse_genfunc_clause_from_args<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<GenfuncClause, Diagnostic> {
    let kw_map = parse_keyword_clauses(args);
    if let Some(arg) = kw_map.get("args").and_then(|args| args.first())
        && matches!(
            arg,
            SExpr::List {
                origin: Some(_),
                ..
            }
        )
    {
        return Err(err(":args requires a syntax list", arg.span()));
    }
    validate_return_annotation_shape(&kw_map, false)?;
    let typed_args = if let Some(args_val) = kw_map.get("args") {
        if let Some(SExpr::List {
            values,
            span: pspan,
            ..
        }) = args_val.first()
        {
            parse_typed_params_with_capture(values, *pspan, capture)?
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    let yields = kw_map.get("yields").and_then(|v| v.first()).and_then(|e| {
        if let SExpr::Keyword {
            value,
            span,
            annotation_occurrence,
        } = e
        {
            Some(TypeAnnotation {
                name: value.clone(),
                span: *span,
                occurrence: *annotation_occurrence,
                application: None,
            })
        } else {
            None
        }
    });

    let returns = kw_map.get("returns").and_then(|v| v.first()).and_then(|e| {
        if let SExpr::Keyword {
            value,
            span,
            annotation_occurrence,
        } = e
        {
            Some(TypeAnnotation {
                name: value.clone(),
                span: *span,
                occurrence: *annotation_occurrence,
                application: None,
            })
        } else {
            None
        }
    });

    let pre = kw_map
        .get("pre")
        .and_then(|v| v.first())
        .map(|e| (*e).clone());
    let post = kw_map
        .get("post")
        .and_then(|v| v.first())
        .map(|e| (*e).clone());
    let body: Vec<SExpr> = kw_map
        .get("body")
        .into_iter()
        .flatten()
        .map(|e| (*e).clone())
        .collect();

    if body.is_empty() {
        return Err(err("genfunc clause requires :body", span));
    }

    Ok(GenfuncClause {
        args: typed_args,
        yields,
        returns,
        pre,
        post,
        body,
        span,
    })
}

fn classify_genfn<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("genfn requires params and body", span));
    }
    if is_reader_list(&args[0]) {
        return Err(err(
            "genfn: first argument must be a parameter syntax list",
            args[0].span(),
        ));
    }
    let params = match &args[0] {
        SExpr::List {
            values,
            span: pspan,
            ..
        } => parse_typed_params_with_capture(values, *pspan, capture)?,
        _ => {
            return Err(err("genfn: first argument must be a parameter list", span));
        }
    };

    let layout = crate::lexical_regions::genfn_body_layout(args)
        .ok_or_else(|| err("genfn: :yields requires a type keyword and body", span))?;
    let yields = layout
        .yields_payload_index
        .and_then(|index| match args.get(index) {
            Some(SExpr::Keyword {
                value,
                span: yspan,
                annotation_occurrence,
            }) => Some(TypeAnnotation {
                name: value.clone(),
                span: *yspan,
                occurrence: *annotation_occurrence,
                application: None,
            }),
            _ => None,
        });

    Ok(SurfaceForm::Genfn {
        params,
        yields,
        body: args[layout.body_start..].to_vec(),
        span,
    })
}

pub(crate) struct MatchClauseScope<'tree> {
    pub(crate) pattern_input: &'tree SExpr,
    pub(crate) guard: Option<(&'tree SExpr, &'tree SExpr)>,
    pub(crate) body: &'tree [SExpr],
    pub(crate) span: Span,
    pub(crate) occurrences: Vec<BindingOccurrence<'tree>>,
}

struct ParsedMatchClause<'tree> {
    pattern_input: &'tree SExpr,
    pattern: Pattern,
    guard: Option<(&'tree SExpr, &'tree SExpr)>,
    body: &'tree [SExpr],
    span: Span,
}

fn parse_match_clause<'tree>(
    clause: &'tree SExpr,
    match_span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<ParsedMatchClause<'tree>, Diagnostic> {
    if is_reader_list(clause) {
        return Err(err("match clause must be a syntax list", clause.span()));
    }
    let SExpr::List { values, span, .. } = clause else {
        return Err(err(
            "match clause must be a list with at least a pattern and body",
            match_span,
        ));
    };
    if values.len() < 2 {
        return Err(err(
            "match clause must be a list with at least a pattern and body",
            match_span,
        ));
    }

    let pattern_input = &values[0];
    let pattern = classify_pattern_captured(pattern_input, capture)?;
    let mut guard = None;
    let mut body_start = 1;

    if values.len() >= 3
        && let SExpr::Keyword { value, .. } = &values[1]
        && value == "when"
    {
        guard = Some((&values[1], &values[2]));
        body_start = 3;
    }

    let body = &values[body_start..];
    if body.is_empty() {
        return Err(err("match clause must have a body", *span));
    }

    Ok(ParsedMatchClause {
        pattern_input,
        pattern,
        guard,
        body,
        span: *span,
    })
}

/// Parse only complete native match clauses for the scope-sensitive compiler
/// walks. Invalid clauses stay opaque here so the regular classifier can keep
/// issuing its existing diagnostic.
pub(crate) fn match_clause_scopes<'tree>(
    form: &'tree SExpr,
) -> Vec<Option<MatchClauseScope<'tree>>> {
    let SExpr::List { values, span, .. } = form else {
        return Vec::new();
    };
    let mut clauses = Vec::with_capacity(values.len().saturating_sub(2));
    for clause in values.iter().skip(2) {
        let mut occurrences = Vec::new();
        let mut capture = Some(&mut occurrences);
        match parse_match_clause(clause, *span, &mut capture) {
            Ok(parsed) => {
                clauses.push(Some(MatchClauseScope {
                    pattern_input: parsed.pattern_input,
                    guard: parsed.guard,
                    body: parsed.body,
                    span: parsed.span,
                    occurrences,
                }));
            }
            Err(_) => clauses.push(None),
        }
    }
    clauses
}

fn classify_match<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("match requires a target and at least one clause", span));
    }
    let target = args[0].clone();
    let mut clauses = Vec::new();

    for clause_expr in &args[1..] {
        let parsed = parse_match_clause(clause_expr, span, capture)?;
        clauses.push(MatchClause {
            pattern: parsed.pattern,
            guard: parsed.guard.map(|(_, guard)| guard.clone()),
            body: parsed.body.to_vec(),
            span: parsed.span,
        });
    }

    Ok(SurfaceForm::Match {
        target,
        clauses,
        span,
    })
}

#[cfg(test)]
fn classify_pattern(expr: &SExpr) -> Result<Pattern, Diagnostic> {
    classify_pattern_captured(expr, &mut None)
}

fn classify_pattern_captured<'tree>(
    expr: &'tree SExpr,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<Pattern, Diagnostic> {
    match expr {
        a @ SExpr::Atom { .. } if a.as_atom() == Some("_") => Ok(Pattern::Wildcard(a.span())),
        SExpr::Atom { .. } => {
            if let Some((owner, case_name)) = direct_member_call_parts(expr)
                && let Some(occurrence) = expr.qualified_pattern_id()
            {
                return Ok(Pattern::QualifiedConstructor {
                    qualifier: SExpr::atom(owner, expr.span()),
                    case_name: case_name.to_string(),
                    occurrence: Some(occurrence.value()),
                    bindings: Vec::new(),
                    span: expr.span(),
                });
            }
            if matches!(
                expr.as_atom(),
                Some("true" | "false" | "null" | "undefined")
            ) {
                return Ok(Pattern::Literal(expr.clone()));
            }
            let (value, span) = expr.atom_parts().unwrap();
            if value.starts_with(|c: char| c.is_uppercase()) {
                // PascalCase — zero-field constructor
                Ok(Pattern::Constructor {
                    name: value.to_string(),
                    name_span: span,
                    bindings: Vec::new(),
                    span,
                })
            } else {
                // lowercase — binding
                record_binding(capture, expr, BindingKind::Pattern);
                Ok(Pattern::Binding {
                    name: value.to_string(),
                    span,
                })
            }
        }
        SExpr::Number { .. }
        | SExpr::String { .. }
        | SExpr::Null { .. }
        | SExpr::Keyword { .. }
        | SExpr::Bool { .. } => Ok(Pattern::Literal(expr.clone())),
        SExpr::List { values, span, .. } if !values.is_empty() => {
            let head = &values[0];
            // Structural obj pattern
            if let Some(value) = head.as_atom() {
                if value == "obj" {
                    return classify_obj_pattern(&values[1..], *span, capture);
                }
                if let Some((owner, case_name)) = direct_member_call_parts(head)
                    && let Some(occurrence) = head.qualified_pattern_id()
                {
                    let bindings = values[1..]
                        .iter()
                        .map(|pattern| classify_pattern_captured(pattern, capture))
                        .collect::<Result<Vec<_>, _>>()?;
                    return Ok(Pattern::QualifiedConstructor {
                        qualifier: SExpr::atom(owner, head.span()),
                        case_name: case_name.to_string(),
                        occurrence: Some(occurrence.value()),
                        bindings,
                        span: *span,
                    });
                }
                if value.starts_with(|c: char| c.is_uppercase()) {
                    // ADT constructor pattern
                    let bindings = values[1..]
                        .iter()
                        .map(|pattern| classify_pattern_captured(pattern, capture))
                        .collect::<Result<Vec<_>, _>>()?;
                    return Ok(Pattern::Constructor {
                        name: value.to_string(),
                        name_span: head.span(),
                        bindings,
                        span: *span,
                    });
                }
            }
            Err(err("unrecognized pattern", *span))
        }
        _ => Err(err("invalid pattern", expr.span())),
    }
}

fn classify_obj_pattern<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<Pattern, Diagnostic> {
    if !args.len().is_multiple_of(2) {
        return Err(err("obj pattern requires keyword-binding pairs", span));
    }
    let mut pairs = Vec::new();
    for i in (0..args.len()).step_by(2) {
        match &args[i] {
            SExpr::Keyword { value, .. } => {
                let binding = classify_pattern_captured(&args[i + 1], capture)?;
                pairs.push((value.clone(), binding));
            }
            _ => return Err(err("obj pattern: expected keyword", span)),
        }
    }
    Ok(Pattern::Obj { pairs, span })
}

fn classify_if_let<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 || args.len() > 3 {
        return Err(err("if-let requires 2-3 arguments", span));
    }
    if is_reader_list(&args[0]) {
        return Err(err(
            "if-let: first argument must be (pattern expr)",
            args[0].span(),
        ));
    }
    let binding = match &args[0] {
        SExpr::List { values, .. } if values.len() == 2 => {
            let pattern = classify_pattern_captured(&values[0], capture)?;
            let expr = values[1].clone();
            (pattern, expr)
        }
        _ => {
            return Err(err("if-let: first argument must be (pattern expr)", span));
        }
    };
    let then_body = args[1].clone();
    let else_body = args.get(2).cloned();

    Ok(SurfaceForm::IfLet {
        pattern: binding.0,
        expr: binding.1,
        then_body,
        else_body,
        span,
    })
}

fn classify_when_let<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("when-let requires at least 2 arguments", span));
    }
    if is_reader_list(&args[0]) {
        return Err(err(
            "when-let: first argument must be (pattern expr)",
            args[0].span(),
        ));
    }
    let binding = match &args[0] {
        SExpr::List { values, .. } if values.len() == 2 => {
            let pattern = classify_pattern_captured(&values[0], capture)?;
            let expr = values[1].clone();
            (pattern, expr)
        }
        _ => {
            return Err(err("when-let: first argument must be (pattern expr)", span));
        }
    };

    Ok(SurfaceForm::WhenLet {
        pattern: binding.0,
        expr: binding.1,
        body: args[1..].to_vec(),
        span,
    })
}

fn classify_fn<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("fn requires params and body", span));
    }
    if is_reader_list(&args[0]) {
        return Err(err(
            "fn: first argument must be a parameter syntax list",
            args[0].span(),
        ));
    }
    let params = match &args[0] {
        SExpr::List {
            values,
            span: pspan,
            ..
        } => parse_typed_params_with_capture(values, *pspan, capture)?,
        _ => {
            return Err(err("fn: first argument must be a parameter list", span));
        }
    };
    Ok(SurfaceForm::Fn {
        params,
        body: args[1..].to_vec(),
        span,
    })
}

fn classify_lambda<'tree>(
    args: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("lambda requires params and body", span));
    }
    if is_reader_list(&args[0]) {
        return Err(err(
            "lambda: first argument must be a parameter syntax list",
            args[0].span(),
        ));
    }
    let params = match &args[0] {
        SExpr::List {
            values,
            span: pspan,
            ..
        } => parse_typed_params_with_capture(values, *pspan, capture)?,
        _ => {
            return Err(err("lambda: first argument must be a parameter list", span));
        }
    };
    Ok(SurfaceForm::Lambda {
        params,
        body: args[1..].to_vec(),
        span,
    })
}

fn classify_conj(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 2 {
        return Err(err(
            "conj requires exactly 2 arguments: (conj array value)",
            span,
        ));
    }
    Ok(SurfaceForm::Conj {
        arr: args[0].clone(),
        value: args[1].clone(),
        span,
    })
}

fn classify_assoc(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 3 {
        return Err(err(
            "assoc requires at least 3 arguments: (assoc obj :key value)",
            span,
        ));
    }
    let obj = args[0].clone();
    let rest = &args[1..];
    if !rest.len().is_multiple_of(2) {
        return Err(err(
            "assoc requires keyword-value pairs after the object",
            span,
        ));
    }
    let mut pairs = Vec::new();
    for i in (0..rest.len()).step_by(2) {
        match &rest[i] {
            SExpr::Keyword { value, .. } => {
                pairs.push((value.clone(), rest[i + 1].clone()));
            }
            _ => {
                return Err(err(
                    format!("assoc: expected keyword at position {}", i + 1),
                    span,
                ));
            }
        }
    }
    Ok(SurfaceForm::Assoc { obj, pairs, span })
}

fn classify_dissoc(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err(
            "dissoc requires at least 2 arguments: (dissoc obj :key)",
            span,
        ));
    }
    let obj = args[0].clone();
    let mut keys = Vec::new();
    for (i, arg) in args[1..].iter().enumerate() {
        match arg {
            SExpr::Keyword { value, .. } => {
                keys.push(value.clone());
            }
            _ => {
                return Err(err(
                    format!("dissoc: expected keyword at position {}", i + 1),
                    span,
                ));
            }
        }
    }
    Ok(SurfaceForm::Dissoc { obj, keys, span })
}

fn classify_macro_def(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.is_empty() {
        return Err(err("macro requires a name", span));
    }
    let name = match &args[0] {
        a @ SExpr::Atom { .. } => a.as_atom().unwrap().to_string(),
        _ => return Err(err("macro: name must be an atom", span)),
    };
    // Store the entire original expression as raw
    let raw = SExpr::List {
        origin: None,
        values: std::iter::once(SExpr::atom("macro", span))
            .chain(args.iter().cloned())
            .collect(),
        span,
    };
    Ok(SurfaceForm::MacroDef { name, raw, span })
}

fn classify_import_macros(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    let raw = SExpr::List {
        origin: None,
        values: std::iter::once(SExpr::atom("import-macros", span))
            .chain(args.iter().cloned())
            .collect(),
        span,
    };
    Ok(SurfaceForm::ImportMacros { raw, span })
}

// ---------------------------------------------------------------------------
// Equality and logical operators (DD-22)
// ---------------------------------------------------------------------------

fn classify_eq(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("= requires at least 2 arguments: (= a b)", span));
    }
    Ok(SurfaceForm::Eq {
        args: args.to_vec(),
        span,
    })
}

fn classify_not_eq(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 2 {
        return Err(err("!= requires exactly 2 arguments: (!= a b)", span));
    }
    Ok(SurfaceForm::NotEq {
        left: args[0].clone(),
        right: args[1].clone(),
        span,
    })
}

fn classify_and(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("and requires at least 2 arguments: (and a b)", span));
    }
    Ok(SurfaceForm::And {
        args: args.to_vec(),
        span,
    })
}

fn classify_or(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err("or requires at least 2 arguments: (or a b)", span));
    }
    Ok(SurfaceForm::Or {
        args: args.to_vec(),
        span,
    })
}

fn classify_not(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() != 1 {
        return Err(err("not requires exactly 1 argument: (not x)", span));
    }
    Ok(SurfaceForm::Not {
        operand: args[0].clone(),
        span,
    })
}

/// Parse simple typed params (keyword-name pairs only). Used for type constructors.
fn parse_simple_typed_params_with_capture<'tree>(
    values: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<Vec<TypedParam>, Diagnostic> {
    if !values.len().is_multiple_of(2) {
        return Err(err("typed parameters must be keyword-name pairs", span));
    }
    let mut params = Vec::new();
    for i in (0..values.len()).step_by(2) {
        let type_ref = parse_type_reference(&values[i])?;
        match values[i + 1].atom_parts() {
            Some((name, nspan)) => {
                record_binding(capture, &values[i + 1], BindingKind::Param);
                let occurrence = match &values[i] {
                    SExpr::Keyword {
                        annotation_occurrence,
                        ..
                    } => *annotation_occurrence,
                    _ => None,
                };
                params.push(TypedParam {
                    type_ann: TypeAnnotation {
                        name: type_ref.name,
                        span: type_ref.name_span,
                        occurrence,
                        application: None,
                    },
                    name: name.to_string(),
                    name_span: nspan,
                    default_value: None,
                    is_rest: false,
                });
            }
            None => return Err(err("parameter name must be an atom", values[i + 1].span())),
        }
    }
    Ok(params)
}

/// Parse typed params with support for destructuring patterns.
/// Returns Vec<ParamShape> — each element is either Simple or Destructured.
fn parse_typed_params_with_capture<'tree>(
    values: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<Vec<ParamShape>, Diagnostic> {
    let mut params = Vec::new();
    let mut i = 0;
    while i < values.len() {
        match &values[i] {
            // Sub-form: destructuring, default, or rest
            SExpr::List {
                values: inner,
                span: lspan,
                ..
            } => {
                if matches!(inner.first(), Some(SExpr::Keyword { .. })) {
                    if i + 1 >= values.len() {
                        return Err(err("type application has no parameter name", *lspan));
                    }
                    let type_ref = parse_type_reference(&values[i])?;
                    let Some((name, nspan)) = values[i + 1].atom_parts() else {
                        return Err(err("parameter name must be an atom", values[i + 1].span()));
                    };
                    let occurrence = match inner.first() {
                        Some(SExpr::Keyword {
                            annotation_occurrence,
                            ..
                        }) => *annotation_occurrence,
                        _ => None,
                    };
                    record_binding(capture, &values[i + 1], BindingKind::Param);
                    params.push(ParamShape::Simple(TypedParam {
                        type_ann: TypeAnnotation {
                            name: type_ref.name.clone(),
                            span: type_ref.name_span,
                            occurrence,
                            application: Some(Box::new(type_ref)),
                        },
                        name: name.to_string(),
                        name_span: nspan,
                        default_value: None,
                        is_rest: false,
                    }));
                    i += 2;
                    continue;
                }
                let head = inner.first().and_then(|e| e.as_atom()).unwrap_or("");
                match head {
                    "object" | "array" => {
                        params.push(parse_destructured_param(inner, *lspan, capture)?);
                    }
                    "default" => {
                        // (default :type name value) — 4 elements
                        if inner.len() != 4 {
                            return Err(err(
                                "(default) in :args requires exactly 3 elements: :type name value",
                                *lspan,
                            ));
                        }
                        match (&inner[1], &inner[2]) {
                            (
                                SExpr::Keyword {
                                    value: type_name,
                                    span: kspan,
                                    annotation_occurrence,
                                },
                                atom @ SExpr::Atom { .. },
                            ) => {
                                let (name, nspan) = atom.atom_parts().unwrap();
                                record_binding(capture, atom, BindingKind::Param);
                                params.push(ParamShape::Simple(TypedParam {
                                    type_ann: TypeAnnotation {
                                        name: type_name.clone(),
                                        span: *kspan,
                                        occurrence: *annotation_occurrence,
                                        application: None,
                                    },
                                    name: name.to_string(),
                                    name_span: nspan,
                                    default_value: Some(inner[3].clone()),
                                    is_rest: false,
                                }));
                            }
                            _ => return Err(err("(default) expected :type name value", *lspan)),
                        }
                    }
                    "rest" => {
                        // (rest :type name) — 3 elements
                        if inner.len() != 3 {
                            return Err(err(
                                "(rest) in :args requires exactly 2 elements: :type name",
                                *lspan,
                            ));
                        }
                        match (&inner[1], &inner[2]) {
                            (
                                SExpr::Keyword {
                                    value: type_name,
                                    span: kspan,
                                    annotation_occurrence,
                                },
                                atom @ SExpr::Atom { .. },
                            ) => {
                                let (name, nspan) = atom.atom_parts().unwrap();
                                record_binding(capture, atom, BindingKind::Param);
                                params.push(ParamShape::Simple(TypedParam {
                                    type_ann: TypeAnnotation {
                                        name: type_name.clone(),
                                        span: *kspan,
                                        occurrence: *annotation_occurrence,
                                        application: None,
                                    },
                                    name: name.to_string(),
                                    name_span: nspan,
                                    default_value: None,
                                    is_rest: true,
                                }));
                            }
                            _ => return Err(err("(rest) expected :type name", *lspan)),
                        }
                    }
                    _ => {
                        return Err(err(
                            format!(
                                "expected 'object', 'array', 'default', or 'rest' at head of \
                                 sub-form in :args, got '{head}'"
                            ),
                            *lspan,
                        ));
                    }
                }
                i += 1;
            }
            // Simple param: keyword at i, atom at i+1
            SExpr::Keyword {
                value: type_name,
                span: kspan,
                annotation_occurrence,
            } => {
                if type_name == "->" {
                    return Err(err(BARE_ARROW_TYPE, *kspan));
                }
                if i + 1 >= values.len() {
                    return Err(err(
                        format!("type keyword :{type_name} has no parameter name"),
                        span,
                    ));
                }
                match values[i + 1].atom_parts() {
                    Some((name, nspan)) => {
                        record_binding(capture, &values[i + 1], BindingKind::Param);
                        params.push(ParamShape::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: type_name.clone(),
                                span: *kspan,
                                occurrence: *annotation_occurrence,
                                application: None,
                            },
                            name: name.to_string(),
                            name_span: nspan,
                            default_value: None,
                            is_rest: false,
                        }));
                    }
                    None => return Err(err("parameter name must be an atom", span)),
                }
                i += 2;
            }
            _ => {
                return Err(err(
                    format!("expected type keyword or destructuring pattern at position {i}"),
                    span,
                ));
            }
        }
    }

    // Validate rest parameter constraints
    let rest_count = params
        .iter()
        .filter(|p| matches!(p, ParamShape::Simple(tp) if tp.is_rest))
        .count();
    if rest_count > 1 {
        return Err(err("only one rest parameter allowed", span));
    }
    if rest_count == 1
        && !params
            .last()
            .is_some_and(|p| matches!(p, ParamShape::Simple(tp) if tp.is_rest))
    {
        return Err(err("rest parameter must be the last parameter", span));
    }

    Ok(params)
}

fn parse_destructured_param<'tree>(
    values: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<ParamShape, Diagnostic> {
    if values.is_empty() {
        return Err(err(
            "empty destructuring pattern — at least one field required",
            span,
        ));
    }
    let head = match &values[0] {
        a @ SExpr::Atom { .. } => a.as_atom().unwrap(),
        _ => {
            return Err(err(
                "destructuring pattern must start with 'object' or 'array'",
                span,
            ));
        }
    };
    match head {
        "object" => parse_object_destructure(&values[1..], span, capture),
        "array" => parse_array_destructure(&values[1..], span, capture),
        _ => Err(err(
            format!("destructuring pattern must start with 'object' or 'array', got '{head}'"),
            span,
        )),
    }
}

fn parse_object_destructure<'tree>(
    values: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<ParamShape, Diagnostic> {
    if values.is_empty() {
        return Err(err(
            "empty destructuring pattern — at least one field required",
            span,
        ));
    }
    let mut fields = Vec::new();
    let mut i = 0;
    while i < values.len() {
        match &values[i] {
            // List in type position: (default ...), (alias ...), or error
            SExpr::List {
                values: inner,
                span: lspan,
                ..
            } => {
                let head_name = inner.first().and_then(|e| e.as_atom()).unwrap_or("");
                match head_name {
                    "default" => {
                        // (default :type name value)
                        if inner.len() != 4 {
                            return Err(err("default must be (default :type name value)", *lspan));
                        }
                        let (type_ann, name, name_span) =
                            parse_type_and_name(&inner[1], &inner[2], *lspan)?;
                        record_binding(capture, &inner[2], BindingKind::Param);
                        fields.push(DestructuredField::Simple(TypedParam {
                            type_ann,
                            name,
                            name_span,
                            default_value: Some(inner[3].clone()),
                            is_rest: false,
                        }));
                    }
                    "alias" => {
                        // (alias :type name (object/array ...))
                        if inner.len() != 4 {
                            return Err(err(
                                "alias must be (alias :type name (object/array ...))",
                                *lspan,
                            ));
                        }
                        let (type_ann, alias_name, alias_name_span) =
                            parse_type_and_name(&inner[1], &inner[2], *lspan)?;
                        match &inner[3] {
                            SExpr::List {
                                values: pat_inner,
                                span: pat_span,
                                ..
                            } => {
                                let pattern =
                                    parse_destructured_param(pat_inner, *pat_span, capture)?;
                                fields.push(DestructuredField::Nested {
                                    alias_name,
                                    alias_name_span,
                                    type_ann,
                                    pattern: Box::new(pattern),
                                    span: *lspan,
                                });
                            }
                            _ => {
                                return Err(err(
                                    "alias fourth element must be a destructuring pattern \
                                     (object ...) or (array ...)",
                                    *lspan,
                                ));
                            }
                        }
                    }
                    "object" | "array" => {
                        return Err(err(
                            "nested destructuring in object fields must use alias \
                             to specify the property name",
                            *lspan,
                        ));
                    }
                    _ => {
                        return Err(err(
                            format!(
                                "expected type keyword at position {i} in destructuring pattern"
                            ),
                            span,
                        ));
                    }
                }
                i += 1;
            }
            SExpr::Keyword {
                value: type_name,
                span: kspan,
                annotation_occurrence,
            } => {
                if i + 1 >= values.len() {
                    return Err(err(
                        format!(
                            "type keyword :{type_name} has no field name in destructuring pattern"
                        ),
                        span,
                    ));
                }
                match values[i + 1].atom_parts() {
                    Some((name, nspan)) => {
                        record_binding(capture, &values[i + 1], BindingKind::Param);
                        fields.push(DestructuredField::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: type_name.clone(),
                                span: *kspan,
                                occurrence: *annotation_occurrence,
                                application: None,
                            },
                            name: name.to_string(),
                            name_span: nspan,
                            default_value: None,
                            is_rest: false,
                        }));
                    }
                    None => return Err(err("field name must be an atom", span)),
                }
                i += 2;
            }
            a @ SExpr::Atom { .. } => {
                let name = a.as_atom().unwrap();
                return Err(err(
                    format!("field '{name}' missing type annotation (use :any to opt out)"),
                    span,
                ));
            }
            _ => {
                return Err(err(
                    format!("expected type keyword at position {i} in destructuring pattern"),
                    span,
                ));
            }
        }
    }
    Ok(ParamShape::DestructuredObject { fields, span })
}

/// Helper: parse a keyword + atom pair into (TypeAnnotation, name, name_span).
fn parse_type_and_name(
    type_expr: &SExpr,
    name_expr: &SExpr,
    span: Span,
) -> Result<(TypeAnnotation, String, Span), Diagnostic> {
    match (type_expr, name_expr) {
        (
            SExpr::Keyword {
                value: type_name,
                span: kspan,
                annotation_occurrence,
            },
            atom @ SExpr::Atom { .. },
        ) => {
            let (name, nspan) = atom.atom_parts().unwrap();
            Ok((
                TypeAnnotation {
                    name: type_name.clone(),
                    span: *kspan,
                    occurrence: *annotation_occurrence,
                    application: None,
                },
                name.to_string(),
                nspan,
            ))
        }
        _ => Err(err("expected :type name pair", span)),
    }
}

fn parse_array_destructure<'tree>(
    values: &'tree [SExpr],
    span: Span,
    capture: &mut Option<&mut Vec<BindingOccurrence<'tree>>>,
) -> Result<ParamShape, Diagnostic> {
    if values.is_empty() {
        return Err(err(
            "empty destructuring pattern — at least one field required",
            span,
        ));
    }
    let mut elements = Vec::new();
    let mut i = 0;
    while i < values.len() {
        match &values[i] {
            // Skip element: _
            a @ SExpr::Atom { .. } if a.as_atom() == Some("_") => {
                elements.push(ArrayParamElement::Skip(a.span()));
                i += 1;
            }
            // Rest or deferred feature list
            SExpr::List {
                values: inner,
                span: lspan,
                ..
            } => {
                let head_name = inner.first().and_then(|e| e.as_atom()).unwrap_or("");
                match head_name {
                    "rest" => {
                        if inner.len() != 3 {
                            return Err(err("rest element must be (rest :type name)", *lspan));
                        }
                        if i + 1 != values.len() {
                            return Err(err(
                                "rest element must be last in array destructuring",
                                span,
                            ));
                        }
                        let tp = parse_rest_element(&inner[1..], *lspan)?;
                        record_binding(capture, &inner[2], BindingKind::Param);
                        elements.push(ArrayParamElement::Rest(tp));
                        i += 1;
                    }
                    "default" => {
                        // (default :type name value)
                        if inner.len() != 4 {
                            return Err(err("default must be (default :type name value)", *lspan));
                        }
                        let (type_ann, name, name_span) =
                            parse_type_and_name(&inner[1], &inner[2], *lspan)?;
                        record_binding(capture, &inner[2], BindingKind::Param);
                        elements.push(ArrayParamElement::Typed(TypedParam {
                            type_ann,
                            name,
                            name_span,
                            default_value: Some(inner[3].clone()),
                            is_rest: false,
                        }));
                        i += 1;
                    }
                    "object" | "array" => {
                        // Bare nested: (object ...) or (array ...) in array position
                        let pattern = parse_destructured_param(inner, *lspan, capture)?;
                        elements.push(ArrayParamElement::Nested {
                            pattern: Box::new(pattern),
                            span: *lspan,
                        });
                        i += 1;
                    }
                    "alias" => {
                        // (alias :type name (object/array ...))
                        if inner.len() != 4 {
                            return Err(err(
                                "alias must be (alias :type name (object/array ...))",
                                *lspan,
                            ));
                        }
                        let (type_ann, alias_name, alias_name_span) =
                            parse_type_and_name(&inner[1], &inner[2], *lspan)?;
                        match &inner[3] {
                            SExpr::List {
                                values: pat_inner,
                                span: pat_span,
                                ..
                            } => {
                                let pattern =
                                    parse_destructured_param(pat_inner, *pat_span, capture)?;
                                elements.push(ArrayParamElement::NestedWithAlias {
                                    alias_name,
                                    alias_name_span,
                                    type_ann,
                                    pattern: Box::new(pattern),
                                    span: *lspan,
                                });
                            }
                            _ => {
                                return Err(err(
                                    "alias fourth element must be a destructuring pattern \
                                     (object ...) or (array ...)",
                                    *lspan,
                                ));
                            }
                        }
                        i += 1;
                    }
                    _ => {
                        return Err(err(
                            format!("unexpected list in array destructuring at position {i}"),
                            span,
                        ));
                    }
                }
            }
            // Typed element: :type name
            SExpr::Keyword {
                value: type_name,
                span: kspan,
                annotation_occurrence,
            } => {
                if i + 1 >= values.len() {
                    return Err(err(
                        format!("type keyword :{type_name} has no element name"),
                        span,
                    ));
                }
                match values[i + 1].atom_parts() {
                    Some((name, nspan)) => {
                        record_binding(capture, &values[i + 1], BindingKind::Param);
                        elements.push(ArrayParamElement::Typed(TypedParam {
                            type_ann: TypeAnnotation {
                                name: type_name.clone(),
                                span: *kspan,
                                occurrence: *annotation_occurrence,
                                application: None,
                            },
                            name: name.to_string(),
                            name_span: nspan,
                            default_value: None,
                            is_rest: false,
                        }));
                    }
                    None => return Err(err("element name must be an atom", span)),
                }
                i += 2;
            }
            // Bare name without type keyword
            a @ SExpr::Atom { .. } => {
                let name = a.as_atom().unwrap();
                return Err(err(
                    format!("field '{name}' missing type annotation (use :any to opt out)"),
                    span,
                ));
            }
            _ => {
                return Err(err(
                    format!(
                        "expected type keyword, _, or (rest ...) at position {i} in array destructuring"
                    ),
                    span,
                ));
            }
        }
    }
    Ok(ParamShape::DestructuredArray { elements, span })
}

fn parse_rest_element(values: &[SExpr], span: Span) -> Result<TypedParam, Diagnostic> {
    match (&values[0], &values[1]) {
        (
            SExpr::Keyword {
                value: type_name,
                span: kspan,
                annotation_occurrence,
            },
            atom @ SExpr::Atom { .. },
        ) => {
            let (name, nspan) = atom.atom_parts().unwrap();
            Ok(TypedParam {
                type_ann: TypeAnnotation {
                    name: type_name.clone(),
                    span: *kspan,
                    occurrence: *annotation_occurrence,
                    application: None,
                },
                name: name.to_string(),
                name_span: nspan,
                default_value: None,
                is_rest: true,
            })
        }
        _ => Err(err("rest element must be (rest :type name)", span)),
    }
}

// ---------------------------------------------------------------------------
// Class / class-expr
// ---------------------------------------------------------------------------

/// Classify `(class Name (Super) members...)`.
///
/// Each member's body expressions are recursively classified through the
/// surface pipeline so that surface forms like `bind`, `set!`, threading
/// macros, etc. are expanded inside class method and constructor bodies.
fn classify_class(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.len() < 2 {
        return Err(err(
            "class requires at least a name and superclass list: (class Name () ...)",
            span,
        ));
    }
    let name = args[0].clone();
    let superclass = args[1].clone();
    let members = classify_class_members(&args[2..], span)?;
    Ok(SurfaceForm::Class {
        name,
        superclass,
        members,
        span,
    })
}

/// Classify `(class-expr (Super) members...)`.
fn classify_class_expr(args: &[SExpr], span: Span) -> Result<SurfaceForm, Diagnostic> {
    if args.is_empty() {
        return Ok(SurfaceForm::ClassExpr {
            superclass: SExpr::List {
                origin: None,
                values: vec![],
                span,
            },
            members: vec![],
            span,
        });
    }
    let superclass = args[0].clone();
    let members = classify_class_members(&args[1..], span)?;
    Ok(SurfaceForm::ClassExpr {
        superclass,
        members,
        span,
    })
}

/// Classify a slice of class member S-expressions.
fn classify_class_members(
    members: &[SExpr],
    _span: Span,
) -> Result<Vec<ClassMemberForm>, Diagnostic> {
    let mut result = Vec::new();
    for member in members {
        result.push(classify_class_member(member)?);
    }
    Ok(result)
}

/// Classify a single class member, peeling off `static` and `async` wrappers,
/// then dispatching on the member kind (constructor, get, set, field, or
/// regular method).
fn classify_class_member(member: &SExpr) -> Result<ClassMemberForm, Diagnostic> {
    classify_class_member_inner(member, false, false)
}

fn classify_class_member_inner(
    member: &SExpr,
    is_static: bool,
    is_async: bool,
) -> Result<ClassMemberForm, Diagnostic> {
    let values = match member {
        SExpr::List { values, .. } if !values.is_empty() => values,
        _ => return Ok(ClassMemberForm::Raw(member.clone())),
    };

    // A6-exempt: a class-member name is a property (its own namespace), not a
    // value-call head — it must be read raw even if a value binding shadows it.
    let head = match values[0].as_atom() {
        Some(h) => h,
        None => return Ok(ClassMemberForm::Raw(member.clone())),
    };

    match head {
        "static" => {
            // (static (...inner...))
            if values.len() >= 2 {
                classify_class_member_inner(&values[1], true, is_async)
            } else {
                Ok(ClassMemberForm::Raw(member.clone()))
            }
        }
        "async" => {
            // (async (...inner...))
            if values.len() >= 2 {
                classify_class_member_inner(&values[1], is_static, true)
            } else {
                Ok(ClassMemberForm::Raw(member.clone()))
            }
        }
        "constructor" => {
            // (constructor (params) body...)
            if values.len() < 2 {
                return Ok(ClassMemberForm::Raw(member.clone()));
            }
            let prefix = vec![values[0].clone(), values[1].clone()];
            let body = values[2..].to_vec();
            Ok(ClassMemberForm::Method {
                prefix,
                body,
                is_static,
                is_async,
            })
        }
        "get" => {
            // (get name () body...)
            if values.len() < 3 {
                return Ok(ClassMemberForm::Raw(member.clone()));
            }
            let prefix = vec![values[0].clone(), values[1].clone(), values[2].clone()];
            let body = values[3..].to_vec();
            Ok(ClassMemberForm::Method {
                prefix,
                body,
                is_static,
                is_async,
            })
        }
        "set" => {
            // (set name (param) body...)
            if values.len() < 3 {
                return Ok(ClassMemberForm::Raw(member.clone()));
            }
            let prefix = vec![values[0].clone(), values[1].clone(), values[2].clone()];
            let body = values[3..].to_vec();
            Ok(ClassMemberForm::Method {
                prefix,
                body,
                is_static,
                is_async,
            })
        }
        "field" => {
            // (field name) or (field name init-expr)
            if values.len() < 2 {
                return Err(Diagnostic {
                    message: "field requires a property name".to_string(),
                    severity: Severity::Error,
                    span: member.span(),
                    suggestion: None,
                });
            }
            let prefix = vec![values[0].clone(), values[1].clone()];
            let init = if values.len() >= 3 {
                Some(values[2].clone())
            } else {
                None
            };
            Ok(ClassMemberForm::Field {
                prefix,
                init,
                is_static,
            })
        }
        _ => {
            // Regular method: (method-name (params) body...)
            if values.len() < 2 {
                return Ok(ClassMemberForm::Raw(member.clone()));
            }
            let prefix = vec![values[0].clone(), values[1].clone()];
            let body = values[2..].to_vec();
            Ok(ClassMemberForm::Method {
                prefix,
                body,
                is_static,
                is_async,
            })
        }
    }
}

/// Classify each body expression through the surface pipeline.
#[cfg(test)]
mod tests {
    use super::*;

    // ---------------------------------------------------------------
    // Helpers
    // ---------------------------------------------------------------

    fn s() -> Span {
        Span::default()
    }

    fn atom(name: &str) -> SExpr {
        SExpr::atom(name.to_string(), s())
    }

    fn kw(name: &str) -> SExpr {
        SExpr::Keyword {
            value: name.to_string(),
            span: s(),
            annotation_occurrence: None,
        }
    }

    fn num(n: f64) -> SExpr {
        SExpr::Number {
            value: n,
            span: s(),
        }
    }

    fn string(v: &str) -> SExpr {
        SExpr::String {
            value: v.to_string(),
            span: s(),
        }
    }

    #[test]
    fn qualified_occurrence_markers_cover_values_and_reserve_existing_ids() {
        let value = atom("Reading:Missing");
        let mut other = atom("Other:Missing");
        other.mark_qualified_call(QualifiedCallId::new(8));
        let mut forms = vec![
            SExpr::List {
                origin: None,
                values: vec![atom("match"), value.clone(), other.clone()],
                span: s(),
            },
            value.clone(),
        ];

        mark_qualified_call_occurrences(&mut forms);

        let list = forms[0].as_list().expect("list form");
        let first = list[1].qualified_call_id().expect("marked value");
        let existing = list[2]
            .qualified_call_id()
            .expect("existing qualified ID remains");
        let standalone = forms[1]
            .qualified_call_id()
            .expect("standalone value is marked");
        assert_ne!(first, existing);
        assert_ne!(first, standalone);
        assert_ne!(existing, standalone);
        assert_eq!(first, list[1].clone().qualified_call_id().unwrap());

        mark_qualified_call_occurrences(&mut forms);
        assert_eq!(
            first,
            forms[0].as_list().unwrap()[1]
                .qualified_call_id()
                .expect("reclassification preserves occurrence")
        );
    }

    fn boolean(v: bool) -> SExpr {
        SExpr::Bool {
            value: v,
            span: s(),
        }
    }

    fn list(vals: Vec<SExpr>) -> SExpr {
        SExpr::List {
            origin: None,
            values: vals,
            span: s(),
        }
    }

    /// Shorthand: builds `(head arg0 arg1 ...)` and runs `classify_form`.
    fn form(head: &str, args: Vec<SExpr>) -> Result<SurfaceForm, Diagnostic> {
        let mut vals = vec![atom(head)];
        vals.extend(args);
        classify_form(&list(vals))
    }

    #[test]
    fn ordinary_non_lists_keep_their_diagnostics_and_spans() {
        let roles = [
            (
                "(cond ",
                " (:else 0))",
                1,
                "cond clause must be a list: (predicate result) or (:else result)",
                true,
            ),
            (
                "(func f (:args () :body 1) ",
                ")",
                2,
                "func clause must be a list",
                false,
            ),
            (
                "(genfunc f (:args () :body 1) ",
                ")",
                2,
                "genfunc: multiple clauses are not supported",
                false,
            ),
            (
                "(genfn ",
                " 1)",
                1,
                "genfn: first argument must be a parameter list",
                false,
            ),
            (
                "(match 1 ",
                ")",
                2,
                "match clause must be a list with at least a pattern and body",
                false,
            ),
            (
                "(if-let ",
                " 1 2)",
                1,
                "if-let: first argument must be (pattern expr)",
                false,
            ),
            (
                "(when-let ",
                " 1)",
                1,
                "when-let: first argument must be (pattern expr)",
                false,
            ),
            (
                "(fn ",
                " 1)",
                1,
                "fn: first argument must be a parameter list",
                false,
            ),
            (
                "(lambda ",
                " 1)",
                1,
                "lambda: first argument must be a parameter list",
                false,
            ),
        ];
        for (before, after, index, message, at_argument) in roles {
            for argument in ["bad", ":bad", "\"bad\""] {
                let source = format!("{before}{argument}{after}");
                let forms = crate::reader::read(&source).unwrap();
                let diagnostic = classify_form(&forms[0]).unwrap_err();
                assert_eq!(diagnostic.message, message, "{source}");
                let expected = if at_argument {
                    forms[0].as_list().unwrap()[index].span()
                } else {
                    forms[0].span()
                };
                assert_eq!(diagnostic.span, expected, "{source}");
            }
        }
    }

    #[test]
    fn reader_lists_are_rejected_at_selected_role_spans() {
        let roles = [
            (
                "(cond ",
                " (:else 0))",
                1,
                "cond clause must be a syntax list",
            ),
            (
                "(func f (:args () :body 1) ",
                ")",
                3,
                "func clause must be a syntax list",
            ),
            (
                "(genfn ",
                " 1)",
                1,
                "genfn: first argument must be a parameter syntax list",
            ),
            ("(match 1 ", ")", 2, "match clause must be a syntax list"),
            (
                "(if-let ",
                " 1 2)",
                1,
                "if-let: first argument must be (pattern expr)",
            ),
            (
                "(when-let ",
                " 1)",
                1,
                "when-let: first argument must be (pattern expr)",
            ),
            (
                "(fn ",
                " 1)",
                1,
                "fn: first argument must be a parameter syntax list",
            ),
            (
                "(lambda ",
                " 1)",
                1,
                "lambda: first argument must be a parameter syntax list",
            ),
        ];
        for (before, after, index, message) in roles {
            for argument in ["#a(bad)", "#o(bad)", "'bad", "`bad", ",bad", ",@bad"] {
                let source = format!("{before}{argument}{after}");
                let forms = crate::reader::read(&source).unwrap();
                let diagnostic = classify_form(&forms[0]).unwrap_err();
                assert_eq!(diagnostic.message, message, "{source}");
                assert_eq!(
                    diagnostic.span,
                    forms[0].as_list().unwrap()[index].span(),
                    "{source}"
                );
            }
        }
        let forms = crate::reader::read("#a(bad)").unwrap();
        let diagnostic = parse_genfunc_clause(&forms[0], Span::default(), &mut None).unwrap_err();
        assert_eq!(diagnostic.message, "genfunc clause must be a syntax list");
        assert_eq!(diagnostic.span, forms[0].span());
    }

    // ---------------------------------------------------------------
    // classify_form -- top-level dispatch
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_form_non_list_is_kernel_passthrough() {
        let expr = atom("x");
        let result = classify_form(&expr).unwrap();
        assert!(matches!(result, SurfaceForm::KernelPassthrough { .. }));
    }

    #[test]
    fn test_classify_form_empty_list_is_kernel_passthrough() {
        let expr = list(vec![]);
        let result = classify_form(&expr).unwrap();
        assert!(matches!(result, SurfaceForm::KernelPassthrough { .. }));
    }

    #[test]
    fn test_classify_form_kernel_form_head() {
        // "const" is a kernel form
        let expr = list(vec![atom("const"), atom("x"), num(1.0)]);
        let result = classify_form(&expr).unwrap();
        assert!(matches!(result, SurfaceForm::KernelPassthrough { .. }));
    }

    #[test]
    fn test_classify_form_function_call() {
        // "my-fn" is not a surface or kernel form
        let result = form("my-fn", vec![num(1.0), num(2.0)]).unwrap();
        match result {
            SurfaceForm::FunctionCall { head, args, .. } => {
                assert_eq!(head.as_atom(), Some("my-fn"));
                assert_eq!(args.len(), 2);
            }
            other => panic!("expected FunctionCall, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_form_computed_head() {
        // Head is a list (not an atom) -- computed function call
        let expr = list(vec![list(vec![atom("get-fn")]), num(42.0)]);
        let result = classify_form(&expr).unwrap();
        match result {
            SurfaceForm::FunctionCall { head, args, .. } => {
                assert!(matches!(head, SExpr::List { .. }));
                assert_eq!(args.len(), 1);
            }
            other => panic!("expected FunctionCall, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_form_number_is_kernel_passthrough() {
        let result = classify_form(&num(42.0)).unwrap();
        assert!(matches!(result, SurfaceForm::KernelPassthrough { .. }));
    }

    #[test]
    fn test_classify_form_string_is_kernel_passthrough() {
        let result = classify_form(&string("hello")).unwrap();
        assert!(matches!(result, SurfaceForm::KernelPassthrough { .. }));
    }

    // ---------------------------------------------------------------
    // classify_bind
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_bind_two_args() {
        let result = form("bind", vec![atom("x"), num(42.0)]).unwrap();
        match result {
            SurfaceForm::Bind {
                name,
                type_ann,
                value,
                ..
            } => {
                assert_eq!(name.as_atom(), Some("x"));
                assert!(type_ann.is_none());
                assert!(matches!(value, SExpr::Number { value: v, .. } if v == 42.0));
            }
            other => panic!("expected Bind, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_bind_three_args_with_type() {
        let result = form("bind", vec![kw("string"), atom("name"), string("alice")]).unwrap();
        match result {
            SurfaceForm::Bind {
                name,
                type_ann,
                value,
                ..
            } => {
                assert_eq!(name.as_atom(), Some("name"));
                assert_eq!(type_ann.unwrap().name, "string");
                assert!(matches!(value, SExpr::String { .. }));
            }
            other => panic!("expected Bind, got {other:?}"),
        }
    }

    #[test]
    fn test_void_value_annotations_are_rejected_but_return_void_is_allowed() {
        for result in [
            form("bind", vec![kw("void"), atom("value"), atom("foreign")]),
            form(
                "func",
                vec![
                    atom("f"),
                    kw("args"),
                    list(vec![kw("void"), atom("value")]),
                    kw("returns"),
                    kw("void"),
                    kw("body"),
                    atom("value"),
                ],
            ),
            form(
                "type",
                vec![
                    atom("Result"),
                    kw("constructors"),
                    list(vec![list(vec![atom("Some"), kw("void"), atom("value")])]),
                ],
            ),
        ] {
            let diagnostic = result.unwrap_err();
            assert_eq!(diagnostic.message, ":void is only supported in :returns");
        }

        assert!(
            form(
                "func",
                vec![
                    atom("f"),
                    kw("args"),
                    list(vec![kw("any"), atom("value")]),
                    kw("returns"),
                    kw("void"),
                    kw("body"),
                    atom("value"),
                ],
            )
            .is_ok()
        );
    }

    #[test]
    fn nested_void_validation_respects_quote_and_bound_form_heads() {
        let quoted = list(vec![
            atom("quote"),
            list(vec![
                atom("fn"),
                list(vec![kw("void"), atom("value")]),
                atom("value"),
            ]),
        ]);
        assert!(validate_nested_void_annotations(std::slice::from_ref(&quoted)).is_empty());
        assert!(validate_nested_fn_params(&[quoted]).is_empty());

        let malformed_quoted = list(vec![
            atom("quote"),
            list(vec![atom("fn"), list(vec![atom("value")]), atom("value")]),
        ]);
        let legacy_shape = validate_nested_fn_params(&[malformed_quoted]);
        assert_eq!(legacy_shape.len(), 1);
        assert!(legacy_shape[0].message.contains("expected type keyword"));

        let bound_quote = list(vec![
            atom("func"),
            atom("quote"),
            kw("args"),
            list(vec![]),
            kw("body"),
            list(vec![
                atom("quote"),
                list(vec![
                    atom("fn"),
                    list(vec![kw("void"), atom("value")]),
                    atom("value"),
                ]),
            ]),
        ]);
        let resolved = crate::resolver::resolve(&[bound_quote]);
        let diagnostics = validate_nested_void_annotations(&resolved);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(
            diagnostics[0].message,
            ":void is only supported in :returns"
        );
    }

    #[test]
    fn nested_void_validation_does_not_descend_into_invalid_function_headers() {
        let invalid_header = list(vec![
            atom("func"),
            atom("f"),
            kw("args"),
            list(vec![list(vec![
                atom("bind"),
                kw("void"),
                atom("value"),
                atom("foreign"),
            ])]),
            kw("body"),
            num(1.0),
        ]);
        let resolved = crate::resolver::resolve(&[invalid_header]);
        assert!(validate_nested_void_annotations(&resolved).is_empty());
    }

    #[test]
    fn test_classify_bind_three_args_non_keyword_type_error() {
        let result = form("bind", vec![atom("bad"), atom("name"), num(1.0)]);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("type keyword as first argument")
        );
    }

    #[test]
    fn test_classify_bind_wrong_arg_count() {
        let result = form("bind", vec![atom("x")]);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("requires at least 2 arguments")
        );
    }

    #[test]
    fn test_classify_bind_group() {
        let result = form("bind", vec![atom("a"), atom("b"), atom("c"), atom("d")]);
        match result.unwrap() {
            SurfaceForm::BindGroup { bindings, .. } => {
                assert_eq!(bindings.len(), 2);
                assert_eq!(bindings[0].name.as_atom(), Some("a"));
                assert_eq!(bindings[0].value.as_atom(), Some("b"));
                assert_eq!(bindings[1].name.as_atom(), Some("c"));
                assert_eq!(bindings[1].value.as_atom(), Some("d"));
            }
            other => panic!("expected BindGroup, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_bind_group_typed_pair() {
        let result = form(
            "bind",
            vec![
                kw("string"),
                atom("email"),
                string("a@example.test"),
                atom("role"),
                string("admin"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::BindGroup { bindings, .. } => {
                assert_eq!(bindings.len(), 2);
                assert_eq!(bindings[0].type_ann.as_ref().unwrap().name, "string");
                assert_eq!(bindings[0].name.as_atom(), Some("email"));
                assert!(bindings[1].type_ann.is_none());
            }
            other => panic!("expected BindGroup, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_bind_group_duplicate_name_error() {
        let result = form("bind", vec![atom("a"), num(1.0), atom("a"), num(2.0)]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("more than once"));
    }

    #[test]
    fn test_classify_exports() {
        let result = form("exports", vec![atom("valid-record?"), atom("normalize")]).unwrap();
        match result {
            SurfaceForm::Exports { names, .. } => {
                assert_eq!(names.len(), 2);
                assert_eq!(names[0].as_atom(), Some("valid-record?"));
            }
            other => panic!("expected Exports, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_exports_rejects_duplicate() {
        let result = form("exports", vec![atom("x"), atom("x")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("more than once"));
    }

    #[test]
    fn test_classify_exports_keeps_declared_type_requests_structured() {
        let source = crate::reader::read("(exports Outcome (type Label))").unwrap();
        let form = classify_form(&source[0]).unwrap();
        let SurfaceForm::Exports {
            names, type_names, ..
        } = form
        else {
            panic!("expected exports form");
        };
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].as_atom(), Some("Outcome"));
        assert_eq!(type_names.len(), 1);
        assert_eq!(type_names[0].as_atom(), Some("Label"));
    }

    #[test]
    fn test_classify_exports_rejects_invalid_declared_type_request_shapes() {
        for source in [
            "(exports (type))",
            "(exports (type Owner extra))",
            "(exports (other Owner))",
            "(exports (type :Owner))",
        ] {
            let parsed = crate::reader::read(source).expect("invalid request still reads");
            assert!(classify_form(&parsed[0]).is_err(), "{source}");
        }
    }

    #[test]
    fn test_classify_cond() {
        let result = form(
            "cond",
            vec![
                list(vec![atom("admin?"), string("admin")]),
                list(vec![kw("else"), string("user")]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Cond { clauses, .. } => {
                assert_eq!(clauses.len(), 2);
                assert!(clauses[0].test.is_some());
                assert!(clauses[1].test.is_none());
            }
            other => panic!("expected Cond, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_cond_rejects_else_before_end() {
        let result = form(
            "cond",
            vec![
                list(vec![kw("else"), string("user")]),
                list(vec![atom("admin?"), string("admin")]),
            ],
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("must be last"));
    }

    // ---------------------------------------------------------------
    // classify_obj
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_obj_valid_pairs() {
        let result = form(
            "obj",
            vec![kw("name"), string("alice"), kw("age"), num(30.0)],
        )
        .unwrap();
        match result {
            SurfaceForm::Obj { pairs, .. } => {
                assert_eq!(pairs.len(), 2);
                assert_eq!(pairs[0].0, "name");
                assert_eq!(pairs[1].0, "age");
            }
            other => panic!("expected Obj, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_obj_empty() {
        let result = form("obj", vec![]).unwrap();
        match result {
            SurfaceForm::Obj { pairs, .. } => assert!(pairs.is_empty()),
            other => panic!("expected Obj, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_obj_odd_count_error() {
        let result = form("obj", vec![kw("name"), string("alice"), kw("age")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("even number"));
    }

    #[test]
    fn test_classify_obj_non_keyword_error() {
        let result = form("obj", vec![atom("name"), string("alice")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("expected keyword"));
    }

    // ---------------------------------------------------------------
    // classify_cell
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_cell_valid() {
        let result = form("cell", vec![num(0.0)]).unwrap();
        assert!(matches!(result, SurfaceForm::Cell { .. }));
    }

    #[test]
    fn test_classify_cell_zero_args_error() {
        let result = form("cell", vec![]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 1"));
    }

    #[test]
    fn test_classify_cell_too_many_args_error() {
        let result = form("cell", vec![num(1.0), num(2.0)]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 1"));
    }

    // ---------------------------------------------------------------
    // classify_express
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_express_valid() {
        let result = form("express", vec![atom("my-cell")]).unwrap();
        match result {
            SurfaceForm::Express { target, .. } => {
                assert_eq!(target.as_atom(), Some("my-cell"));
            }
            other => panic!("expected Express, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_express_zero_args_error() {
        let result = form("express", vec![]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 1"));
    }

    #[test]
    fn test_classify_express_too_many_args_error() {
        let result = form("express", vec![atom("a"), atom("b")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 1"));
    }

    // ---------------------------------------------------------------
    // classify_swap
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_swap_two_args() {
        let result = form("swap!", vec![atom("c"), atom("inc")]).unwrap();
        match result {
            SurfaceForm::Swap {
                target,
                func,
                extra_args,
                ..
            } => {
                assert_eq!(target.as_atom(), Some("c"));
                assert_eq!(func.as_atom(), Some("inc"));
                assert!(extra_args.is_empty());
            }
            other => panic!("expected Swap, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_swap_with_extra_args() {
        let result = form("swap!", vec![atom("c"), atom("add"), num(5.0)]).unwrap();
        match result {
            SurfaceForm::Swap { extra_args, .. } => {
                assert_eq!(extra_args.len(), 1);
            }
            other => panic!("expected Swap, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_swap_too_few_args() {
        let result = form("swap!", vec![atom("c")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 2"));
    }

    #[test]
    fn test_classify_multi_set_valid_and_malformed_groups() {
        let valid = form(
            "multi-set!",
            vec![list(vec![
                list(vec![atom("box:x"), num(1.0)]),
                list(vec![atom("box:y"), num(2.0)]),
            ])],
        )
        .unwrap();
        assert!(matches!(valid, SurfaceForm::MultiSet { clauses, .. } if clauses.len() == 2));
        assert!(
            form("multi-set!", vec![list(vec![])])
                .unwrap_err()
                .message
                .contains("at least one")
        );
        assert!(
            form(
                "multi-set!",
                vec![list(vec![list(vec![atom("x"), num(1.0)])])]
            )
            .unwrap_err()
            .message
            .contains("property path")
        );
    }

    #[test]
    fn test_classify_multi_swap_accepts_extra_arguments() {
        let valid = form(
            "multi-swap!",
            vec![list(vec![list(vec![
                atom("cell"),
                atom("update"),
                num(2.0),
            ])])],
        )
        .unwrap();
        assert!(matches!(valid, SurfaceForm::MultiSwap { clauses, .. } if clauses[0].2.len() == 1));
        assert!(
            form("multi-swap!", vec![list(vec![list(vec![atom("cell")])])])
                .unwrap_err()
                .message
                .contains("target and updater")
        );
    }

    #[test]
    fn test_classify_swap_zero_args_error() {
        let result = form("swap!", vec![]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 2"));
    }

    // ---------------------------------------------------------------
    // classify_reset
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_reset_valid() {
        let result = form("reset!", vec![atom("c"), num(42.0)]).unwrap();
        match result {
            SurfaceForm::Reset { target, value, .. } => {
                assert_eq!(target.as_atom(), Some("c"));
                assert!(matches!(value, SExpr::Number { value: v, .. } if v == 42.0));
            }
            other => panic!("expected Reset, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_reset_one_arg_error() {
        let result = form("reset!", vec![atom("c")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 2"));
    }

    #[test]
    fn test_classify_reset_three_args_error() {
        let result = form("reset!", vec![atom("c"), num(1.0), num(2.0)]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 2"));
    }

    // ---------------------------------------------------------------
    // classify_set_symbol
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_set_symbol_valid() {
        let result = form("set-symbol!", vec![atom("obj"), atom("key"), num(42.0)]).unwrap();
        match result {
            SurfaceForm::SetSymbol {
                obj, key, value, ..
            } => {
                assert_eq!(obj.as_atom(), Some("obj"));
                assert_eq!(key.as_atom(), Some("key"));
                assert!(matches!(value, SExpr::Number { value: v, .. } if v == 42.0));
            }
            other => panic!("expected SetSymbol, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_set_symbol_with_expression_key() {
        let result = form(
            "set-symbol!",
            vec![
                atom("this"),
                list(vec![atom("Symbol"), string("meta")]),
                atom("value"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::SetSymbol { key, .. } => {
                if let SExpr::List { values, .. } = &key {
                    assert_eq!(values[0].as_atom(), Some("Symbol"));
                } else {
                    panic!("expected list key");
                }
            }
            other => panic!("expected SetSymbol, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_set_symbol_too_few_args_error() {
        let result = form("set-symbol!", vec![atom("obj"), atom("key")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("3 arguments"));
    }

    #[test]
    fn test_classify_set_symbol_too_many_args_error() {
        let result = form(
            "set-symbol!",
            vec![atom("obj"), atom("key"), num(1.0), num(2.0)],
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("3 arguments"));
    }

    #[test]
    fn test_classify_set_symbol_zero_args_error() {
        let result = form("set-symbol!", vec![]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("3 arguments"));
    }

    // ---------------------------------------------------------------
    // classify_threading -- all four variants
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_thread_first() {
        let result = form("->", vec![atom("x"), atom("inc"), atom("double")]).unwrap();
        match result {
            SurfaceForm::ThreadFirst { initial, steps, .. } => {
                assert_eq!(initial.as_atom(), Some("x"));
                assert_eq!(steps.len(), 2);
                assert!(matches!(&steps[0], ThreadingStep::Bare(_)));
            }
            other => panic!("expected ThreadFirst, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_thread_last() {
        let result = form("->>", vec![atom("x"), list(vec![atom("map"), atom("f")])]).unwrap();
        match result {
            SurfaceForm::ThreadLast { steps, .. } => {
                assert_eq!(steps.len(), 1);
                assert!(matches!(&steps[0], ThreadingStep::Call(_)));
            }
            other => panic!("expected ThreadLast, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_some_thread_first() {
        let result = form("some->", vec![atom("x"), atom("f")]).unwrap();
        assert!(matches!(result, SurfaceForm::SomeThreadFirst { .. }));
    }

    #[test]
    fn test_classify_some_thread_last() {
        let result = form("some->>", vec![atom("x"), atom("f")]).unwrap();
        assert!(matches!(result, SurfaceForm::SomeThreadLast { .. }));
    }

    #[test]
    fn test_classify_threading_too_few_args() {
        let result = form("->", vec![atom("x")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 2"));
    }

    #[test]
    fn test_classify_threading_zero_args_error() {
        let result = form("->>", vec![]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 2"));
    }

    #[test]
    fn test_classify_threading_mixed_steps() {
        let result = form(
            "->",
            vec![
                atom("x"),
                atom("inc"),
                list(vec![atom("add"), num(5.0)]),
                atom("double"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::ThreadFirst { steps, .. } => {
                assert_eq!(steps.len(), 3);
                assert!(matches!(&steps[0], ThreadingStep::Bare(_)));
                assert!(matches!(&steps[1], ThreadingStep::Call(_)));
                assert!(matches!(&steps[2], ThreadingStep::Bare(_)));
            }
            other => panic!("expected ThreadFirst, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // classify_type
    // ---------------------------------------------------------------

    #[test]
    fn required_constructor_clause_diagnostics_point_to_offending_syntax() {
        for (source, message, offending) in [
            ("(type Flag Ready)", ":constructors", "Ready"),
            ("(type Flag :unknown (Ready))", ":constructors", ":unknown"),
            ("(type Flag :constructors ())", "nonempty list", "()"),
            ("(type Flag :constructors Ready)", "nonempty list", "Ready"),
            (
                "(type Flag :constructors (Ready) :constructors (On))",
                "only one",
                ":constructors (On)",
            ),
            (
                "(type Flag :constructors (Ready :green Blue))",
                "constructor must be",
                ":green",
            ),
        ] {
            let forms = crate::reader::read(source).expect("complete source");
            let diagnostic = classify_form(&forms[0]).expect_err("invalid declaration");
            assert!(
                diagnostic.message.contains(message),
                "{source}: {diagnostic:?}"
            );
            assert_eq!(
                diagnostic.span.start.column as usize,
                source.find(offending).unwrap() + 1,
                "{source}"
            );
        }
    }

    #[test]
    fn test_classify_type_atom_constructors() {
        let result = form(
            "type",
            vec![
                atom("Color"),
                kw("constructors"),
                list(vec![atom("Red"), atom("Green"), atom("Blue")]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Type {
                name, constructors, ..
            } => {
                assert_eq!(name, "Color");
                assert_eq!(constructors.len(), 3);
                assert_eq!(constructors[0].name, "Red");
                assert!(constructors[0].fields.is_empty());
            }
            other => panic!("expected Type, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_type_list_constructor_with_fields() {
        let result = form(
            "type",
            vec![
                atom("Shape"),
                kw("constructors"),
                list(vec![list(vec![
                    atom("Circle"),
                    kw("number"),
                    atom("radius"),
                ])]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Type { constructors, .. } => {
                assert_eq!(constructors.len(), 1);
                assert_eq!(constructors[0].name, "Circle");
                assert_eq!(constructors[0].fields.len(), 1);
                assert_eq!(constructors[0].fields[0].name, "radius");
                assert_eq!(constructors[0].fields[0].type_ann.name, "number");
            }
            other => panic!("expected Type, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_type_too_few_args() {
        let result = form("type", vec![atom("Color")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains(":constructors"));
    }

    #[test]
    fn test_classify_type_zero_args_error() {
        let result = form("type", vec![]);
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_type_non_atom_name() {
        let result = form("type", vec![num(42.0), atom("X")]);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().message,
            "type: first argument must be a type name"
        );
    }

    #[test]
    fn test_classify_parametric_type_head_and_nested_field_application() {
        let result = form(
            "type",
            vec![
                list(vec![atom("Envelope"), atom("T")]),
                kw("constructors"),
                list(vec![list(vec![
                    atom("Nested"),
                    list(vec![kw("Option"), kw("T")]),
                    atom("value"),
                ])]),
            ],
        )
        .expect("parameterized owner and application classify");
        let SurfaceForm::Type {
            name,
            parameters,
            constructors,
            ..
        } = result
        else {
            panic!("expected Type declaration")
        };
        assert_eq!(name, "Envelope");
        assert_eq!(
            parameters
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            ["T"]
        );
        assert_eq!(constructors[0].fields[0].type_ann.name, "Option");
        let field_type = &constructors[0].field_types[0];
        assert!(field_type.is_application);
        assert_eq!(field_type.name, "Option");
        assert_eq!(field_type.arguments[0].name, "T");
        assert!(!field_type.arguments[0].is_application);
    }

    #[test]
    fn parametric_escape_scan_skips_authenticated_match_patterns_but_checks_expressions() {
        let forms = crate::reader::read(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind (:Option :number) result (Option:Some 0))\n\
             (match result ((Option:Some value) value) (Option:None 0))",
        )
        .expect("match source reads");
        assert!(
            parametric_declaration_diagnostics(&forms).is_empty(),
            "qualified heads in match patterns are syntax, not constructor values"
        );

        let escaped = crate::reader::read(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (console:log Option:Some)",
        )
        .expect("owner escape source reads");
        assert!(
            !parametric_declaration_diagnostics(&escaped).is_empty(),
            "a constructor value outside an admitted checked context remains rejected"
        );
    }

    #[test]
    fn test_classify_type_empty_list_constructor_error() {
        let result = form(
            "type",
            vec![atom("T"), kw("constructors"), list(vec![list(vec![])])],
        );
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("constructor must be an atom or nonempty list")
        );
    }

    #[test]
    fn test_classify_type_non_atom_constructor_name_error() {
        let result = form(
            "type",
            vec![
                atom("T"),
                kw("constructors"),
                list(vec![list(vec![num(1.0)])]),
            ],
        );
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("constructor name must be an atom")
        );
    }

    #[test]
    fn test_classify_type_invalid_constructor_form() {
        // A keyword as a constructor is neither atom nor list-with-values
        let result = form(
            "type",
            vec![atom("T"), kw("constructors"), list(vec![kw("bad")])],
        );
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("constructor must be an atom or nonempty list")
        );
    }

    #[test]
    fn test_classify_type_mixed_constructors() {
        let result = form(
            "type",
            vec![
                atom("Result"),
                kw("constructors"),
                list(vec![
                    atom("Loading"),
                    list(vec![atom("Ok"), kw("any"), atom("value")]),
                    list(vec![atom("Err"), kw("string"), atom("msg")]),
                ]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Type { constructors, .. } => {
                assert_eq!(constructors.len(), 3);
                assert!(constructors[0].fields.is_empty());
                assert_eq!(constructors[1].fields.len(), 1);
                assert_eq!(constructors[2].fields.len(), 1);
                assert_eq!(constructors[2].fields[0].type_ann.name, "string");
            }
            other => panic!("expected Type, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // classify_func
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_func_zero_arg_shorthand() {
        let result = form(
            "func",
            vec![atom("main"), list(vec![atom("console.log"), string("hi")])],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { name, clauses, .. } => {
                assert_eq!(name, "main");
                assert_eq!(clauses.len(), 1);
                assert!(clauses[0].args.is_empty());
                assert_eq!(clauses[0].body.len(), 1);
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_single_clause_keyword_mode() {
        let result = form(
            "func",
            vec![
                atom("add"),
                kw("args"),
                list(vec![kw("number"), atom("a"), kw("number"), atom("b")]),
                kw("body"),
                list(vec![atom("+"), atom("a"), atom("b")]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { name, clauses, .. } => {
                assert_eq!(name, "add");
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 2);
                assert_eq!(clauses[0].args[0].bound_names(), vec!["a"]);
                assert_eq!(clauses[0].args[1].bound_names(), vec!["b"]);
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_multi_clause() {
        let result = form(
            "func",
            vec![
                atom("greet"),
                list(vec![kw("args"), list(vec![]), kw("body"), atom("a")]),
                list(vec![
                    kw("args"),
                    list(vec![kw("string"), atom("name")]),
                    kw("body"),
                    atom("b"),
                ]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 2);
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_with_returns_pre_post() {
        let result = form(
            "func",
            vec![
                atom("double"),
                kw("args"),
                list(vec![kw("number"), atom("x")]),
                kw("returns"),
                kw("number"),
                kw("pre"),
                list(vec![atom(">"), atom("x"), num(0.0)]),
                kw("post"),
                list(vec![atom(">"), atom("result"), atom("x")]),
                kw("body"),
                list(vec![atom("*"), atom("x"), num(2.0)]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                let c = &clauses[0];
                assert!(c.returns.is_some());
                assert_eq!(c.returns.as_ref().unwrap().name, "number");
                assert!(c.pre.is_some());
                assert!(c.post.is_some());
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_no_name_error() {
        let result = form("func", vec![]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least a name"));
    }

    #[test]
    fn test_classify_func_non_atom_name_error() {
        let result = form("func", vec![num(1.0)]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("function name"));
    }

    #[test]
    fn test_classify_func_name_only_no_body_error() {
        let result = form("func", vec![atom("f")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("body"));
    }

    #[test]
    fn test_classify_func_clause_missing_body_error() {
        let result = form("func", vec![atom("f"), kw("args"), list(vec![])]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains(":body"));
    }

    #[test]
    fn test_classify_func_multi_clause_non_list_error() {
        let result = form(
            "func",
            vec![
                atom("f"),
                list(vec![kw("args"), list(vec![]), kw("body"), atom("a")]),
                atom("not-a-clause"),
            ],
        );
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("clause must be a list")
        );
    }

    #[test]
    fn test_classify_func_zero_arg_multiple_body_exprs() {
        let result = form("func", vec![atom("main"), atom("expr1"), atom("expr2")]).unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses[0].body.len(), 2);
                assert!(clauses[0].args.is_empty());
                assert!(clauses[0].returns.is_none());
                assert!(clauses[0].pre.is_none());
                assert!(clauses[0].post.is_none());
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_single_clause_returns_non_keyword_atom_is_ignored() {
        // Preserve the historical atom behavior; list-shaped annotations are
        // rejected separately because they look like a type application.
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![]),
                kw("returns"),
                atom("not-a-keyword"),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert!(clauses[0].returns.is_none());
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_preserves_applied_return_annotation_at_annotation() {
        let source = "(func f :args () :returns (:Option :number) :body 42)";
        let expr = crate::reader::read(source).unwrap().remove(0);
        let classified = crate::classifier::classify_expr(&expr).unwrap();
        let SurfaceForm::Func { clauses, .. } = classified else {
            panic!("expected Func")
        };
        let annotation = clauses[0]
            .returns
            .as_ref()
            .expect("return application retained");
        let application = annotation
            .application
            .as_ref()
            .expect("application retained");
        assert_eq!(annotation.name, "Option");
        assert_eq!(application.name, "Option");
        assert_eq!(application.arguments.len(), 1);
        assert_eq!(application.arguments[0].name, "number");
        let annotation_start = source.find("(:Option").unwrap();
        let start_column = annotation_start as u32 + 1;
        assert_eq!(application.span.start.line, 1);
        assert_eq!(application.span.start.column, start_column);
        assert_eq!(
            application.span.end.column,
            start_column + "(:Option :number)".len() as u32
        );
    }

    #[test]
    fn test_classify_func_rejects_malformed_list_return_annotation_at_annotation() {
        let source = "(func f :args () :returns (:number) :body 42)";
        let expr = crate::reader::read(source).unwrap().remove(0);
        let error = crate::classifier::classify_expr(&expr).unwrap_err();
        assert_eq!(error.message, ":returns expects a type keyword, got a list");
        let annotation_start = source.find("(:number)").unwrap();
        assert_eq!(error.span.start.line, 1);
        assert_eq!(error.span.start.column, annotation_start as u32 + 1);
    }

    #[test]
    fn test_classify_multi_clause_func_rejects_list_shaped_return_annotation() {
        let source = "(func f (:args (:number n) :returns :number :body n) (:args (:string s) :returns (:Option :number) :body 42))";
        let expr = crate::reader::read(source).unwrap().remove(0);
        let error = crate::classifier::classify_expr(&expr).unwrap_err();

        assert_eq!(error.message, ":returns expects a type keyword, got a list");
        let annotation_start = source.find("(:Option").unwrap();
        assert_eq!(error.span.start.line, 1);
        assert_eq!(error.span.start.column, annotation_start as u32 + 1);
    }

    #[test]
    fn test_classify_genfunc_rejects_list_shaped_return_annotation() {
        let source =
            "(genfunc stream :args () :returns (:Option :number) :yields :number :body (yield 42))";
        let expr = crate::reader::read(source).unwrap().remove(0);
        let error = crate::classifier::classify_expr(&expr).unwrap_err();

        assert_eq!(error.message, ":returns expects a type keyword, got a list");
        let annotation_start = source.find("(:Option").unwrap();
        assert_eq!(error.span.start.line, 1);
        assert_eq!(error.span.start.column, annotation_start as u32 + 1);
    }

    #[test]
    fn test_classify_func_single_clause_args_not_list() {
        // :args followed by a non-list should yield empty args
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                atom("not-a-list"),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert!(clauses[0].args.is_empty());
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // classify_match
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_match_basic() {
        let result = form(
            "match",
            vec![
                atom("x"),
                list(vec![num(1.0), string("one")]),
                list(vec![num(2.0), string("two")]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Match {
                target, clauses, ..
            } => {
                assert_eq!(target.as_atom(), Some("x"));
                assert_eq!(clauses.len(), 2);
                assert!(matches!(&clauses[0].pattern, Pattern::Literal(_)));
            }
            other => panic!("expected Match, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_match_with_guard() {
        let result = form(
            "match",
            vec![
                atom("x"),
                list(vec![
                    atom("n"),
                    kw("when"),
                    list(vec![atom(">"), atom("n"), num(0.0)]),
                    string("positive"),
                ]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Match { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert!(clauses[0].guard.is_some());
                assert!(
                    matches!(&clauses[0].pattern, Pattern::Binding { name, .. } if name == "n")
                );
            }
            other => panic!("expected Match, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_match_too_few_args() {
        let result = form("match", vec![atom("x")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least one clause"));
    }

    #[test]
    fn test_classify_match_zero_args_error() {
        let result = form("match", vec![]);
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_match_clause_not_list() {
        let result = form("match", vec![atom("x"), atom("bad")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("must be a list"));
    }

    #[test]
    fn test_classify_match_clause_too_short() {
        let result = form("match", vec![atom("x"), list(vec![atom("y")])]);
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_match_guard_no_body_error() {
        // (match x (n :when guard)) -- guard consumes positions, no body left
        let result = form(
            "match",
            vec![atom("x"), list(vec![atom("n"), kw("when"), atom("guard")])],
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("must have a body"));
    }

    #[test]
    fn test_classify_match_multiple_body_exprs() {
        let result = form(
            "match",
            vec![
                atom("x"),
                list(vec![atom("n"), atom("body1"), atom("body2")]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Match { clauses, .. } => {
                assert_eq!(clauses[0].body.len(), 2);
                assert!(clauses[0].guard.is_none());
            }
            other => panic!("expected Match, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_match_nested_constructor_pattern() {
        let result = form(
            "match",
            vec![
                atom("x"),
                list(vec![
                    list(vec![atom("Some"), list(vec![atom("Just"), atom("v")])]),
                    atom("body"),
                ]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Match { clauses, .. } => match &clauses[0].pattern {
                Pattern::Constructor { name, bindings, .. } => {
                    assert_eq!(name, "Some");
                    assert_eq!(bindings.len(), 1);
                    assert!(matches!(
                        &bindings[0],
                        Pattern::Constructor { name, .. } if name == "Just"
                    ));
                }
                other => panic!("expected Constructor, got {other:?}"),
            },
            other => panic!("expected Match, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_match_wildcard_pattern() {
        let result = form(
            "match",
            vec![atom("x"), list(vec![atom("_"), string("default")])],
        )
        .unwrap();
        match result {
            SurfaceForm::Match { clauses, .. } => {
                assert!(matches!(&clauses[0].pattern, Pattern::Wildcard(_)));
            }
            other => panic!("expected Match, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // classify_pattern
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_pattern_wildcard() {
        let pat = classify_pattern(&atom("_")).unwrap();
        assert!(matches!(pat, Pattern::Wildcard(_)));
    }

    #[test]
    fn test_classify_pattern_binding() {
        let pat = classify_pattern(&atom("x")).unwrap();
        assert!(matches!(pat, Pattern::Binding { name, .. } if name == "x"));
    }

    #[test]
    fn test_classify_pattern_literal_true() {
        let pat = classify_pattern(&atom("true")).unwrap();
        assert!(matches!(pat, Pattern::Literal(_)));
    }

    #[test]
    fn test_classify_pattern_literal_false() {
        let pat = classify_pattern(&atom("false")).unwrap();
        assert!(matches!(pat, Pattern::Literal(_)));
    }

    #[test]
    fn test_classify_pattern_literal_null() {
        let pat = classify_pattern(&atom("null")).unwrap();
        assert!(matches!(pat, Pattern::Literal(_)));
    }

    #[test]
    fn test_classify_pattern_literal_undefined() {
        let pat = classify_pattern(&atom("undefined")).unwrap();
        assert!(matches!(pat, Pattern::Literal(_)));
    }

    #[test]
    fn test_classify_pattern_number_literal() {
        let pat = classify_pattern(&num(42.0)).unwrap();
        assert!(matches!(pat, Pattern::Literal(_)));
    }

    #[test]
    fn test_classify_pattern_string_literal() {
        let pat = classify_pattern(&string("hi")).unwrap();
        assert!(matches!(pat, Pattern::Literal(_)));
    }

    #[test]
    fn test_classify_pattern_keyword_literal() {
        let pat = classify_pattern(&kw("status")).unwrap();
        assert!(matches!(pat, Pattern::Literal(_)));
    }

    #[test]
    fn test_classify_pattern_bool_literal() {
        let pat = classify_pattern(&boolean(true)).unwrap();
        assert!(matches!(pat, Pattern::Literal(_)));
    }

    #[test]
    fn test_classify_pattern_zero_field_constructor() {
        let pat = classify_pattern(&atom("None")).unwrap();
        match pat {
            Pattern::Constructor { name, bindings, .. } => {
                assert_eq!(name, "None");
                assert!(bindings.is_empty());
            }
            other => panic!("expected Constructor, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_pattern_constructor_with_bindings() {
        let pat = classify_pattern(&list(vec![atom("Some"), atom("x")])).unwrap();
        match pat {
            Pattern::Constructor { name, bindings, .. } => {
                assert_eq!(name, "Some");
                assert_eq!(bindings.len(), 1);
                assert!(matches!(&bindings[0], Pattern::Binding { name, .. } if name == "x"));
            }
            other => panic!("expected Constructor, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_pattern_constructor_multiple_bindings() {
        // (Pair a b)
        let pat = classify_pattern(&list(vec![atom("Pair"), atom("a"), atom("b")])).unwrap();
        match pat {
            Pattern::Constructor { bindings, .. } => {
                assert_eq!(bindings.len(), 2);
            }
            other => panic!("expected Constructor, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_pattern_obj() {
        let pat = classify_pattern(&list(vec![
            atom("obj"),
            kw("name"),
            atom("n"),
            kw("age"),
            atom("a"),
        ]))
        .unwrap();
        match pat {
            Pattern::Obj { pairs, .. } => {
                assert_eq!(pairs.len(), 2);
                assert_eq!(pairs[0].0, "name");
                assert_eq!(pairs[1].0, "age");
            }
            other => panic!("expected Obj pattern, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_pattern_obj_odd_count_error() {
        let pat = classify_pattern(&list(vec![atom("obj"), kw("name")]));
        assert!(pat.is_err());
        assert!(pat.unwrap_err().message.contains("keyword-binding pairs"));
    }

    #[test]
    fn test_classify_pattern_obj_non_keyword_error() {
        let pat = classify_pattern(&list(vec![atom("obj"), atom("bad"), atom("x")]));
        assert!(pat.is_err());
        assert!(pat.unwrap_err().message.contains("expected keyword"));
    }

    #[test]
    fn test_classify_pattern_unrecognized_list_error() {
        let pat = classify_pattern(&list(vec![atom("foo"), atom("bar")]));
        assert!(pat.is_err());
        assert!(pat.unwrap_err().message.contains("unrecognized pattern"));
    }

    #[test]
    fn test_classify_pattern_empty_list_error() {
        let pat = classify_pattern(&list(vec![]));
        assert!(pat.is_err());
        assert!(pat.unwrap_err().message.contains("invalid pattern"));
    }

    #[test]
    fn test_classify_pattern_null_sexpr() {
        let expr = SExpr::Null { span: s() };
        let pat = classify_pattern(&expr);
        assert!(matches!(pat, Ok(Pattern::Literal(SExpr::Null { .. }))));
    }

    // ---------------------------------------------------------------
    // classify_if_let
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_if_let_two_args() {
        let result = form(
            "if-let",
            vec![list(vec![atom("x"), atom("val")]), string("then")],
        )
        .unwrap();
        match result {
            SurfaceForm::IfLet {
                pattern,
                then_body,
                else_body,
                ..
            } => {
                assert!(matches!(pattern, Pattern::Binding { name, .. } if name == "x"));
                assert!(matches!(then_body, SExpr::String { .. }));
                assert!(else_body.is_none());
            }
            other => panic!("expected IfLet, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_if_let_three_args() {
        let result = form(
            "if-let",
            vec![
                list(vec![atom("x"), atom("val")]),
                string("then"),
                string("else"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::IfLet { else_body, .. } => {
                assert!(else_body.is_some());
            }
            other => panic!("expected IfLet, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_if_let_too_few_args() {
        let result = form("if-let", vec![list(vec![atom("x"), atom("v")])]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("2-3 arguments"));
    }

    #[test]
    fn test_classify_if_let_too_many_args() {
        let result = form(
            "if-let",
            vec![
                list(vec![atom("x"), atom("v")]),
                atom("a"),
                atom("b"),
                atom("c"),
            ],
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("2-3 arguments"));
    }

    #[test]
    fn test_classify_if_let_non_list_binding_error() {
        let result = form("if-let", vec![atom("bad"), atom("body")]);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("first argument must be (pattern expr)")
        );
    }

    #[test]
    fn test_classify_if_let_binding_wrong_length_error() {
        let result = form("if-let", vec![list(vec![atom("x")]), atom("body")]);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("first argument must be (pattern expr)")
        );
    }

    #[test]
    fn test_classify_if_let_binding_three_elements_error() {
        let result = form(
            "if-let",
            vec![list(vec![atom("x"), atom("y"), atom("z")]), atom("body")],
        );
        assert!(result.is_err());
    }

    // ---------------------------------------------------------------
    // classify_when_let
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_when_let_valid() {
        let result = form(
            "when-let",
            vec![
                list(vec![atom("x"), atom("val")]),
                atom("body1"),
                atom("body2"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::WhenLet { pattern, body, .. } => {
                assert!(matches!(pattern, Pattern::Binding { name, .. } if name == "x"));
                assert_eq!(body.len(), 2);
            }
            other => panic!("expected WhenLet, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_when_let_too_few_args() {
        let result = form("when-let", vec![list(vec![atom("x"), atom("v")])]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 2"));
    }

    #[test]
    fn test_classify_when_let_non_list_binding_error() {
        let result = form("when-let", vec![atom("bad"), atom("body")]);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("first argument must be (pattern expr)")
        );
    }

    #[test]
    fn test_classify_when_let_zero_args_error() {
        let result = form("when-let", vec![]);
        assert!(result.is_err());
    }

    // ---------------------------------------------------------------
    // classify_fn
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_fn_valid() {
        let result = form(
            "fn",
            vec![
                list(vec![kw("number"), atom("x")]),
                list(vec![atom("*"), atom("x"), num(2.0)]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Fn { params, body, .. } => {
                assert_eq!(params.len(), 1);
                assert_eq!(params[0].bound_names(), vec!["x"]);
                assert_eq!(body.len(), 1);
            }
            other => panic!("expected Fn, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_fn_empty_params() {
        let result = form("fn", vec![list(vec![]), atom("body")]).unwrap();
        match result {
            SurfaceForm::Fn { params, body, .. } => {
                assert!(params.is_empty());
                assert_eq!(body.len(), 1);
            }
            other => panic!("expected Fn, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_fn_multiple_body_exprs() {
        let result = form("fn", vec![list(vec![]), atom("a"), atom("b"), atom("c")]).unwrap();
        match result {
            SurfaceForm::Fn { body, .. } => {
                assert_eq!(body.len(), 3);
            }
            other => panic!("expected Fn, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_fn_too_few_args() {
        let result = form("fn", vec![list(vec![])]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("params and body"));
    }

    #[test]
    fn test_classify_fn_zero_args_error() {
        let result = form("fn", vec![]);
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_fn_non_list_params_error() {
        let result = form("fn", vec![atom("bad"), atom("body")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("parameter list"));
    }

    // ---------------------------------------------------------------
    // classify_lambda
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_lambda_valid() {
        let result = form(
            "lambda",
            vec![
                list(vec![kw("string"), atom("s")]),
                list(vec![atom("console.log"), atom("s")]),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Lambda { params, body, .. } => {
                assert_eq!(params.len(), 1);
                assert_eq!(params[0].bound_names(), vec!["s"]);
                assert_eq!(body.len(), 1);
            }
            other => panic!("expected Lambda, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_lambda_empty_params() {
        let result = form("lambda", vec![list(vec![]), atom("body")]).unwrap();
        match result {
            SurfaceForm::Lambda { params, .. } => {
                assert!(params.is_empty());
            }
            other => panic!("expected Lambda, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_lambda_too_few_args() {
        let result = form("lambda", vec![list(vec![])]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("params and body"));
    }

    #[test]
    fn test_classify_lambda_zero_args_error() {
        let result = form("lambda", vec![]);
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_lambda_non_list_params_error() {
        let result = form("lambda", vec![atom("bad"), atom("body")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("parameter list"));
    }

    // ---------------------------------------------------------------
    // classify_conj
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_conj_valid() {
        let result = form("conj", vec![atom("arr"), num(42.0)]).unwrap();
        match result {
            SurfaceForm::Conj { arr, value, .. } => {
                assert_eq!(arr.as_atom(), Some("arr"));
                assert!(matches!(value, SExpr::Number { value: v, .. } if v == 42.0));
            }
            other => panic!("expected Conj, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_conj_one_arg_error() {
        let result = form("conj", vec![atom("arr")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 2"));
    }

    #[test]
    fn test_classify_conj_three_args_error() {
        let result = form("conj", vec![atom("a"), atom("b"), atom("c")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 2"));
    }

    #[test]
    fn test_classify_conj_zero_args_error() {
        let result = form("conj", vec![]);
        assert!(result.is_err());
    }

    // ---------------------------------------------------------------
    // classify_assoc
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_assoc_valid() {
        let result = form("assoc", vec![atom("obj"), kw("name"), string("alice")]).unwrap();
        match result {
            SurfaceForm::Assoc { obj, pairs, .. } => {
                assert_eq!(obj.as_atom(), Some("obj"));
                assert_eq!(pairs.len(), 1);
                assert_eq!(pairs[0].0, "name");
            }
            other => panic!("expected Assoc, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_assoc_multiple_pairs() {
        let result = form(
            "assoc",
            vec![atom("o"), kw("a"), num(1.0), kw("b"), num(2.0)],
        )
        .unwrap();
        match result {
            SurfaceForm::Assoc { pairs, .. } => assert_eq!(pairs.len(), 2),
            other => panic!("expected Assoc, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_assoc_too_few_args() {
        let result = form("assoc", vec![atom("obj"), kw("k")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 3"));
    }

    #[test]
    fn test_classify_assoc_zero_args_error() {
        let result = form("assoc", vec![]);
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_assoc_odd_pair_count_error() {
        let result = form("assoc", vec![atom("obj"), kw("a"), num(1.0), kw("b")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("keyword-value pairs"));
    }

    #[test]
    fn test_classify_assoc_non_keyword_error() {
        let result = form("assoc", vec![atom("obj"), atom("bad"), num(1.0)]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("expected keyword"));
    }

    // ---------------------------------------------------------------
    // classify_dissoc
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_dissoc_valid() {
        let result = form("dissoc", vec![atom("obj"), kw("name")]).unwrap();
        match result {
            SurfaceForm::Dissoc { obj, keys, .. } => {
                assert_eq!(obj.as_atom(), Some("obj"));
                assert_eq!(keys, vec!["name"]);
            }
            other => panic!("expected Dissoc, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_dissoc_multiple_keys() {
        let result = form("dissoc", vec![atom("obj"), kw("a"), kw("b"), kw("c")]).unwrap();
        match result {
            SurfaceForm::Dissoc { keys, .. } => assert_eq!(keys.len(), 3),
            other => panic!("expected Dissoc, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_dissoc_too_few_args() {
        let result = form("dissoc", vec![atom("obj")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 2"));
    }

    #[test]
    fn test_classify_dissoc_zero_args_error() {
        let result = form("dissoc", vec![]);
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_dissoc_non_keyword_key_error() {
        let result = form("dissoc", vec![atom("obj"), atom("bad")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("expected keyword"));
    }

    // ---------------------------------------------------------------
    // classify_macro_def
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_macro_def_valid() {
        let result = form("macro", vec![atom("my-macro"), atom("body")]).unwrap();
        match result {
            SurfaceForm::MacroDef { name, raw, .. } => {
                assert_eq!(name, "my-macro");
                if let SExpr::List { values, .. } = &raw {
                    assert_eq!(values[0].as_atom(), Some("macro"));
                    assert_eq!(values.len(), 3);
                } else {
                    panic!("expected raw to be a list");
                }
            }
            other => panic!("expected MacroDef, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_macro_def_name_only() {
        let result = form("macro", vec![atom("m")]).unwrap();
        match result {
            SurfaceForm::MacroDef { name, .. } => assert_eq!(name, "m"),
            other => panic!("expected MacroDef, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_macro_def_no_name_error() {
        let result = form("macro", vec![]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("requires a name"));
    }

    #[test]
    fn test_classify_macro_def_non_atom_name_error() {
        let result = form("macro", vec![num(1.0)]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("name must be an atom"));
    }

    // ---------------------------------------------------------------
    // classify_import_macros
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_import_macros_valid() {
        let result = form("import-macros", vec![string("./macros.lykn")]).unwrap();
        match result {
            SurfaceForm::ImportMacros { raw, .. } => {
                if let SExpr::List { values, .. } = &raw {
                    assert_eq!(values[0].as_atom(), Some("import-macros"));
                    assert_eq!(values.len(), 2);
                } else {
                    panic!("expected raw to be a list");
                }
            }
            other => panic!("expected ImportMacros, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_import_macros_empty() {
        let result = form("import-macros", vec![]).unwrap();
        match result {
            SurfaceForm::ImportMacros { raw, .. } => {
                if let SExpr::List { values, .. } = &raw {
                    assert_eq!(values.len(), 1);
                } else {
                    panic!("expected raw to be a list");
                }
            }
            other => panic!("expected ImportMacros, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_import_macros_multiple_args() {
        let result = form(
            "import-macros",
            vec![string("./a.lykn"), string("./b.lykn")],
        )
        .unwrap();
        assert!(matches!(result, SurfaceForm::ImportMacros { .. }));
    }

    // ---------------------------------------------------------------
    // parse_typed_params (exercised through fn/lambda/type)
    // ---------------------------------------------------------------

    #[test]
    fn test_typed_params_trailing_keyword_error() {
        let result = form("fn", vec![list(vec![kw("number")]), atom("body")]);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("has no parameter name")
        );
    }

    #[test]
    fn test_typed_params_non_keyword_type_error() {
        let result = form(
            "fn",
            vec![list(vec![atom("badtype"), atom("x")]), atom("body")],
        );
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("expected type keyword")
        );
    }

    #[test]
    fn test_typed_params_non_atom_name_error() {
        let result = form(
            "fn",
            vec![list(vec![kw("number"), num(42.0)]), atom("body")],
        );
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("parameter name must be an atom")
        );
    }

    #[test]
    fn test_typed_params_multiple_params() {
        let result = form(
            "fn",
            vec![
                list(vec![
                    kw("number"),
                    atom("x"),
                    kw("string"),
                    atom("y"),
                    kw("bool"),
                    atom("z"),
                ]),
                atom("body"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Fn { params, .. } => {
                assert_eq!(params.len(), 3);
                assert_eq!(params[0].dispatch_type(), "number");
                assert_eq!(params[0].bound_names(), vec!["x"]);
                assert_eq!(params[1].dispatch_type(), "string");
                assert_eq!(params[1].bound_names(), vec!["y"]);
                assert_eq!(params[2].dispatch_type(), "bool");
                assert_eq!(params[2].bound_names(), vec!["z"]);
            }
            other => panic!("expected Fn, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // Destructured parameters (DD-25)
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_func_object_destructure() {
        // (func f :args ((object :string name :number age)) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("object"),
                    kw("string"),
                    atom("name"),
                    kw("number"),
                    atom("age"),
                ])]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 1);
                match &clauses[0].args[0] {
                    ParamShape::DestructuredObject { fields, .. } => {
                        assert_eq!(fields.len(), 2);
                        match &fields[0] {
                            DestructuredField::Simple(tp) => {
                                assert_eq!(tp.name, "name");
                                assert_eq!(tp.type_ann.name, "string");
                            }
                            other => panic!("expected Simple, got {other:?}"),
                        }
                        match &fields[1] {
                            DestructuredField::Simple(tp) => {
                                assert_eq!(tp.name, "age");
                                assert_eq!(tp.type_ann.name, "number");
                            }
                            other => panic!("expected Simple, got {other:?}"),
                        }
                    }
                    other => panic!("expected DestructuredObject, got {other:?}"),
                }
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_array_destructure_with_rest() {
        // (func f :args ((array :number first (rest :number remaining))) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("array"),
                    kw("number"),
                    atom("first"),
                    list(vec![atom("rest"), kw("number"), atom("remaining")]),
                ])]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 1);
                match &clauses[0].args[0] {
                    ParamShape::DestructuredArray { elements, .. } => {
                        assert_eq!(elements.len(), 2);
                        match &elements[0] {
                            ArrayParamElement::Typed(tp) => {
                                assert_eq!(tp.name, "first");
                                assert_eq!(tp.type_ann.name, "number");
                            }
                            other => panic!("expected Typed, got {other:?}"),
                        }
                        match &elements[1] {
                            ArrayParamElement::Rest(tp) => {
                                assert_eq!(tp.name, "remaining");
                                assert_eq!(tp.type_ann.name, "number");
                            }
                            other => panic!("expected Rest, got {other:?}"),
                        }
                    }
                    other => panic!("expected DestructuredArray, got {other:?}"),
                }
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_mixed_destructured_and_simple() {
        // (func f :args ((object :string name) :string action) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![
                    list(vec![atom("object"), kw("string"), atom("name")]),
                    kw("string"),
                    atom("action"),
                ]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 2);
                assert!(matches!(
                    &clauses[0].args[0],
                    ParamShape::DestructuredObject { fields, .. } if fields.len() == 1
                ));
                assert!(matches!(
                    &clauses[0].args[1],
                    ParamShape::Simple(tp) if tp.name == "action" && tp.type_ann.name == "string"
                ));
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_fn_with_object_destructuring() {
        // (fn ((object :string name)) x)
        let result = form(
            "fn",
            vec![
                list(vec![list(vec![atom("object"), kw("string"), atom("name")])]),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Fn { params, body, .. } => {
                assert_eq!(params.len(), 1);
                match &params[0] {
                    ParamShape::DestructuredObject { fields, .. } => {
                        assert_eq!(fields.len(), 1);
                        match &fields[0] {
                            DestructuredField::Simple(tp) => {
                                assert_eq!(tp.name, "name");
                            }
                            other => panic!("expected Simple, got {other:?}"),
                        }
                    }
                    other => panic!("expected DestructuredObject, got {other:?}"),
                }
                assert_eq!(body.len(), 1);
            }
            other => panic!("expected Fn, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_empty_object_destructure_error() {
        // (func f :args ((object)) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![atom("object")])]),
                kw("body"),
                atom("x"),
            ],
        );
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("empty destructuring pattern")
        );
    }

    #[test]
    fn test_classify_func_bare_name_in_object_destructure_error() {
        // (func f :args ((object name)) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![atom("object"), atom("name")])]),
                kw("body"),
                atom("x"),
            ],
        );
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("missing type annotation")
        );
    }

    #[test]
    fn test_classify_func_nested_destructure_in_name_position_error() {
        // (func f :args ((object :string (object :string inner))) :body x)
        // Nested destructuring in name position (after :string keyword) should error
        // because field name must be an atom — use (alias ...) syntax instead.
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("object"),
                    kw("string"),
                    list(vec![atom("object"), kw("string"), atom("inner")]),
                ])]),
                kw("body"),
                atom("x"),
            ],
        );
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .message
                .contains("field name must be an atom")
        );
    }

    #[test]
    fn test_classify_func_default_in_destructure() {
        // (func f :args ((object (default :string name "anon"))) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("object"),
                    list(vec![
                        atom("default"),
                        kw("string"),
                        atom("name"),
                        string("anon"),
                    ]),
                ])]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 1);
                match &clauses[0].args[0] {
                    ParamShape::DestructuredObject { fields, .. } => {
                        assert_eq!(fields.len(), 1);
                        match &fields[0] {
                            DestructuredField::Simple(tp) => {
                                assert_eq!(tp.name, "name");
                                assert_eq!(tp.type_ann.name, "string");
                                assert!(tp.default_value.is_some());
                            }
                            other => panic!("expected Simple, got {other:?}"),
                        }
                    }
                    other => panic!("expected DestructuredObject, got {other:?}"),
                }
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // classify_genfunc
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_genfunc_with_yields() {
        let result = classify_surface_form(
            "genfunc",
            &[
                atom("gen"),
                kw("args"),
                list(vec![kw("number"), atom("n")]),
                kw("yields"),
                kw("number"),
                kw("body"),
                list(vec![atom("yield"), atom("n")]),
            ],
            Span::default(),
        )
        .unwrap();
        match result {
            SurfaceForm::Genfunc { name, clauses, .. } => {
                assert_eq!(name, "gen");
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 1);
                assert!(clauses[0].yields.is_some());
                assert_eq!(clauses[0].yields.as_ref().unwrap().name, "number");
            }
            other => panic!("expected Genfunc, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_genfunc_zero_arg_shorthand() {
        let result = classify_surface_form(
            "genfunc",
            &[atom("gen"), list(vec![atom("yield"), num(1.0)])],
            Span::default(),
        )
        .unwrap();
        match result {
            SurfaceForm::Genfunc { name, clauses, .. } => {
                assert_eq!(name, "gen");
                assert_eq!(clauses.len(), 1);
                assert!(clauses[0].args.is_empty());
                assert!(clauses[0].yields.is_none());
            }
            other => panic!("expected Genfunc, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_genfunc_no_name_error() {
        let result = classify_surface_form("genfunc", &[], Span::default());
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_genfunc_no_body_error() {
        let result = classify_surface_form("genfunc", &[atom("gen")], Span::default());
        assert!(result.is_err());
    }

    // ---------------------------------------------------------------
    // classify_genfn
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_genfn_with_yields() {
        let result = classify_surface_form(
            "genfn",
            &[
                list(vec![kw("number"), atom("n")]),
                kw("yields"),
                kw("string"),
                list(vec![atom("yield"), atom("n")]),
            ],
            Span::default(),
        )
        .unwrap();
        match result {
            SurfaceForm::Genfn {
                params,
                yields,
                body,
                ..
            } => {
                assert_eq!(params.len(), 1);
                assert!(yields.is_some());
                assert_eq!(yields.as_ref().unwrap().name, "string");
                assert_eq!(body.len(), 1);
            }
            other => panic!("expected Genfn, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_genfn_without_yields() {
        let result = classify_surface_form(
            "genfn",
            &[list(vec![]), list(vec![atom("yield"), num(1.0)])],
            Span::default(),
        )
        .unwrap();
        match result {
            SurfaceForm::Genfn { yields, body, .. } => {
                assert!(yields.is_none());
                assert_eq!(body.len(), 1);
            }
            other => panic!("expected Genfn, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_genfn_too_few_args_error() {
        let result = classify_surface_form("genfn", &[list(vec![])], Span::default());
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_genfn_yields_missing_body_error() {
        // (genfn () :yields :number) — has :yields and type but no body
        let result = classify_surface_form(
            "genfn",
            &[list(vec![]), kw("yields"), kw("number")],
            Span::default(),
        );
        assert!(result.is_err());
    }

    // ---------------------------------------------------------------
    // classify_surface_form -- unknown surface form
    // ---------------------------------------------------------------

    #[test]
    fn test_unknown_surface_form_error() {
        let result = classify_surface_form("definitely-unknown", &[], Span::default());
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("unknown surface form"));
    }

    // ---------------------------------------------------------------
    // Computed head edge cases
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_form_keyword_head_is_function_call() {
        let expr = list(vec![kw("dynamic"), atom("arg")]);
        let result = classify_form(&expr).unwrap();
        match result {
            SurfaceForm::FunctionCall { head, .. } => {
                assert!(matches!(head, SExpr::Keyword { .. }));
            }
            other => panic!("expected FunctionCall, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_form_number_head_is_function_call() {
        let expr = list(vec![num(42.0), atom("arg")]);
        let result = classify_form(&expr).unwrap();
        assert!(matches!(result, SurfaceForm::FunctionCall { .. }));
    }

    #[test]
    fn test_classify_form_computed_head_no_args() {
        let expr = list(vec![list(vec![atom("get-fn")])]);
        let result = classify_form(&expr).unwrap();
        match result {
            SurfaceForm::FunctionCall { args, .. } => {
                assert!(args.is_empty());
            }
            other => panic!("expected FunctionCall, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // Kernel form passthrough variants
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_form_various_kernel_forms() {
        for kf in &["if", "while", "for", "import", "+", "==="] {
            let expr = list(vec![atom(kf), atom("x")]);
            let result = classify_form(&expr).unwrap();
            assert!(
                matches!(result, SurfaceForm::KernelPassthrough { .. }),
                "expected KernelPassthrough for {kf}"
            );
        }
        let kernel_let = crate::reader::read("(kernel:let x 1)").expect("kernel escape reads");
        assert!(matches!(
            crate::classifier::classify_expr(&kernel_let[0]).unwrap(),
            SurfaceForm::KernelPassthrough { .. }
        ));
        let raw_let = crate::reader::read("(let x 1)").expect("raw kernel form reads");
        assert!(matches!(
            crate::classifier::classify_expr_kernel_only(&raw_let[0]).unwrap(),
            SurfaceForm::KernelPassthrough { .. }
        ));
    }

    #[test]
    fn test_classify_form_bool_is_kernel_passthrough() {
        let result = classify_form(&boolean(true)).unwrap();
        assert!(matches!(result, SurfaceForm::KernelPassthrough { .. }));
    }

    #[test]
    fn test_classify_form_keyword_is_kernel_passthrough() {
        let result = classify_form(&kw("something")).unwrap();
        assert!(matches!(result, SurfaceForm::KernelPassthrough { .. }));
    }

    // ---------------------------------------------------------------
    // classify_eq (DD-22)
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_eq_binary() {
        let result = form("=", vec![atom("a"), atom("b")]).unwrap();
        match result {
            SurfaceForm::Eq { args, .. } => {
                assert_eq!(args.len(), 2);
                assert_eq!(args[0].as_atom(), Some("a"));
                assert_eq!(args[1].as_atom(), Some("b"));
            }
            other => panic!("expected Eq, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_eq_variadic() {
        let result = form("=", vec![atom("a"), atom("b"), atom("c")]).unwrap();
        match result {
            SurfaceForm::Eq { args, .. } => {
                assert_eq!(args.len(), 3);
            }
            other => panic!("expected Eq, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_eq_too_few_args() {
        let result = form("=", vec![atom("a")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 2 arguments"));
    }

    // ---------------------------------------------------------------
    // classify_not_eq (DD-22)
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_not_eq_binary() {
        let result = form("!=", vec![atom("a"), atom("b")]).unwrap();
        match result {
            SurfaceForm::NotEq { left, right, .. } => {
                assert_eq!(left.as_atom(), Some("a"));
                assert_eq!(right.as_atom(), Some("b"));
            }
            other => panic!("expected NotEq, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_not_eq_wrong_arg_count() {
        let result = form("!=", vec![atom("a")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 2 arguments"));

        let result = form("!=", vec![atom("a"), atom("b"), atom("c")]);
        assert!(result.is_err());
    }

    // ---------------------------------------------------------------
    // classify_and (DD-22)
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_and_binary() {
        let result = form("and", vec![atom("a"), atom("b")]).unwrap();
        match result {
            SurfaceForm::And { args, .. } => {
                assert_eq!(args.len(), 2);
                assert_eq!(args[0].as_atom(), Some("a"));
                assert_eq!(args[1].as_atom(), Some("b"));
            }
            other => panic!("expected And, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_and_variadic() {
        let result = form("and", vec![atom("a"), atom("b"), atom("c"), atom("d")]).unwrap();
        match result {
            SurfaceForm::And { args, .. } => {
                assert_eq!(args.len(), 4);
            }
            other => panic!("expected And, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_and_too_few_args() {
        let result = form("and", vec![atom("a")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 2 arguments"));
    }

    // ---------------------------------------------------------------
    // classify_or (DD-22)
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_or_binary() {
        let result = form("or", vec![atom("a"), atom("b")]).unwrap();
        match result {
            SurfaceForm::Or { args, .. } => {
                assert_eq!(args.len(), 2);
                assert_eq!(args[0].as_atom(), Some("a"));
                assert_eq!(args[1].as_atom(), Some("b"));
            }
            other => panic!("expected Or, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_or_variadic() {
        let result = form("or", vec![atom("a"), atom("b"), atom("c"), atom("d")]).unwrap();
        match result {
            SurfaceForm::Or { args, .. } => {
                assert_eq!(args.len(), 4);
            }
            other => panic!("expected Or, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_or_too_few_args() {
        let result = form("or", vec![atom("a")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("at least 2 arguments"));
    }

    // ---------------------------------------------------------------
    // classify_not (DD-22)
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_not_unary() {
        let result = form("not", vec![atom("x")]).unwrap();
        match result {
            SurfaceForm::Not { operand, .. } => {
                assert_eq!(operand.as_atom(), Some("x"));
            }
            other => panic!("expected Not, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_not_wrong_arg_count() {
        let result = form("not", vec![atom("a"), atom("b")]);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.contains("exactly 1 argument"));

        let result = form("not", vec![]);
        assert!(result.is_err());
    }

    // ---------------------------------------------------------------
    // DD-22: =, != are surface forms, not kernel passthroughs
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_eq_is_surface_form_not_kernel() {
        // `=` should be classified as a surface Eq form, NOT a kernel passthrough
        let expr = list(vec![atom("="), atom("a"), atom("b")]);
        let result = classify_form(&expr).unwrap();
        assert!(
            matches!(result, SurfaceForm::Eq { .. }),
            "expected Eq surface form, got {result:?}"
        );
    }

    #[test]
    fn test_classify_ne_is_surface_form_not_kernel() {
        // `!=` should be classified as a surface NotEq form, NOT a kernel passthrough
        let expr = list(vec![atom("!="), atom("a"), atom("b")]);
        let result = classify_form(&expr).unwrap();
        assert!(
            matches!(result, SurfaceForm::NotEq { .. }),
            "expected NotEq surface form, got {result:?}"
        );
    }

    #[test]
    fn test_classify_and_or_not_are_surface_forms() {
        // and, or, not should be surface forms, NOT function calls
        let expr = list(vec![atom("and"), atom("a"), atom("b")]);
        let result = classify_form(&expr).unwrap();
        assert!(matches!(result, SurfaceForm::And { .. }));

        let expr = list(vec![atom("or"), atom("a"), atom("b")]);
        let result = classify_form(&expr).unwrap();
        assert!(matches!(result, SurfaceForm::Or { .. }));

        let expr = list(vec![atom("not"), atom("x")]);
        let result = classify_form(&expr).unwrap();
        assert!(matches!(result, SurfaceForm::Not { .. }));
    }

    // ---------------------------------------------------------------
    // DD-25: default values in destructured parameters
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_func_object_default() {
        // (func f :args ((object :string name (default :number age 0))) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("object"),
                    kw("string"),
                    atom("name"),
                    list(vec![atom("default"), kw("number"), atom("age"), num(0.0)]),
                ])]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 1);
                match &clauses[0].args[0] {
                    ParamShape::DestructuredObject { fields, .. } => {
                        assert_eq!(fields.len(), 2);
                        match &fields[0] {
                            DestructuredField::Simple(tp) => {
                                assert_eq!(tp.name, "name");
                                assert_eq!(tp.type_ann.name, "string");
                                assert!(tp.default_value.is_none());
                            }
                            other => panic!("expected Simple, got {other:?}"),
                        }
                        match &fields[1] {
                            DestructuredField::Simple(tp) => {
                                assert_eq!(tp.name, "age");
                                assert_eq!(tp.type_ann.name, "number");
                                assert!(tp.default_value.is_some());
                            }
                            other => panic!("expected Simple, got {other:?}"),
                        }
                    }
                    other => panic!("expected DestructuredObject, got {other:?}"),
                }
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_array_default() {
        // (func f :args ((array :string first (default :number second 99))) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("array"),
                    kw("string"),
                    atom("first"),
                    list(vec![
                        atom("default"),
                        kw("number"),
                        atom("second"),
                        num(99.0),
                    ]),
                ])]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 1);
                match &clauses[0].args[0] {
                    ParamShape::DestructuredArray { elements, .. } => {
                        assert_eq!(elements.len(), 2);
                        match &elements[0] {
                            ArrayParamElement::Typed(tp) => {
                                assert_eq!(tp.name, "first");
                                assert!(tp.default_value.is_none());
                            }
                            other => panic!("expected Typed, got {other:?}"),
                        }
                        match &elements[1] {
                            ArrayParamElement::Typed(tp) => {
                                assert_eq!(tp.name, "second");
                                assert_eq!(tp.type_ann.name, "number");
                                assert!(tp.default_value.is_some());
                            }
                            other => panic!("expected Typed, got {other:?}"),
                        }
                    }
                    other => panic!("expected DestructuredArray, got {other:?}"),
                }
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_default_error_wrong_arity() {
        // (default :number age) — only 3 elements, requires 4
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("object"),
                    list(vec![atom("default"), kw("number"), atom("age")]),
                ])]),
                kw("body"),
                atom("x"),
            ],
        );
        assert!(result.is_err());
        let msg = result.unwrap_err().message;
        assert!(
            msg.contains("default"),
            "error should mention 'default', got: {msg}"
        );
    }

    // ---------------------------------------------------------------
    // DD-25: nested destructuring
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_func_nested_object_with_alias() {
        // (func f :args ((object :string id (alias :any c (object :string name)))) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("object"),
                    kw("string"),
                    atom("id"),
                    list(vec![
                        atom("alias"),
                        kw("any"),
                        atom("c"),
                        list(vec![atom("object"), kw("string"), atom("name")]),
                    ]),
                ])]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 1);
                match &clauses[0].args[0] {
                    ParamShape::DestructuredObject { fields, .. } => {
                        assert_eq!(fields.len(), 2);
                        match &fields[0] {
                            DestructuredField::Simple(tp) => {
                                assert_eq!(tp.name, "id");
                            }
                            other => panic!("expected Simple for first field, got {other:?}"),
                        }
                        match &fields[1] {
                            DestructuredField::Nested {
                                alias_name,
                                type_ann,
                                pattern,
                                ..
                            } => {
                                assert_eq!(alias_name, "c");
                                assert_eq!(type_ann.name, "any");
                                match pattern.as_ref() {
                                    ParamShape::DestructuredObject {
                                        fields: inner_fields,
                                        ..
                                    } => {
                                        assert_eq!(inner_fields.len(), 1);
                                        match &inner_fields[0] {
                                            DestructuredField::Simple(tp) => {
                                                assert_eq!(tp.name, "name");
                                                assert_eq!(tp.type_ann.name, "string");
                                            }
                                            other => {
                                                panic!("expected Simple in nested, got {other:?}")
                                            }
                                        }
                                    }
                                    other => {
                                        panic!(
                                            "expected DestructuredObject in nested, got {other:?}"
                                        )
                                    }
                                }
                            }
                            other => panic!("expected Nested, got {other:?}"),
                        }
                    }
                    other => panic!("expected DestructuredObject, got {other:?}"),
                }
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_nested_in_array() {
        // (func f :args ((array (object :string name) :number score)) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("array"),
                    list(vec![atom("object"), kw("string"), atom("name")]),
                    kw("number"),
                    atom("score"),
                ])]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 1);
                match &clauses[0].args[0] {
                    ParamShape::DestructuredArray { elements, .. } => {
                        assert_eq!(elements.len(), 2);
                        match &elements[0] {
                            ArrayParamElement::Nested { pattern, .. } => match pattern.as_ref() {
                                ParamShape::DestructuredObject { fields, .. } => {
                                    assert_eq!(fields.len(), 1);
                                    match &fields[0] {
                                        DestructuredField::Simple(tp) => {
                                            assert_eq!(tp.name, "name");
                                            assert_eq!(tp.type_ann.name, "string");
                                        }
                                        other => panic!("expected Simple in nested, got {other:?}"),
                                    }
                                }
                                other => {
                                    panic!("expected DestructuredObject in Nested, got {other:?}")
                                }
                            },
                            other => panic!("expected Nested, got {other:?}"),
                        }
                        match &elements[1] {
                            ArrayParamElement::Typed(tp) => {
                                assert_eq!(tp.name, "score");
                                assert_eq!(tp.type_ann.name, "number");
                            }
                            other => panic!("expected Typed, got {other:?}"),
                        }
                    }
                    other => panic!("expected DestructuredArray, got {other:?}"),
                }
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_nested_without_alias_error() {
        // (func f :args ((object (object :string name))) :body x)
        // Bare nested object in object fields must use alias syntax.
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![
                    atom("object"),
                    list(vec![atom("object"), kw("string"), atom("name")]),
                ])]),
                kw("body"),
                atom("x"),
            ],
        );
        assert!(result.is_err());
        let msg = result.unwrap_err().message;
        assert!(
            msg.contains("alias"),
            "error should mention 'alias', got: {msg}"
        );
    }

    #[test]
    fn test_classify_fn_nested() {
        // (fn ((object :string id (alias :any c (object :string name)))) x)
        let result = form(
            "fn",
            vec![
                list(vec![list(vec![
                    atom("object"),
                    kw("string"),
                    atom("id"),
                    list(vec![
                        atom("alias"),
                        kw("any"),
                        atom("c"),
                        list(vec![atom("object"), kw("string"), atom("name")]),
                    ]),
                ])]),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Fn { params, .. } => {
                assert_eq!(params.len(), 1);
                match &params[0] {
                    ParamShape::DestructuredObject { fields, .. } => {
                        assert_eq!(fields.len(), 2);
                        assert!(matches!(&fields[0], DestructuredField::Simple(_)));
                        assert!(matches!(&fields[1], DestructuredField::Nested { .. }));
                    }
                    other => panic!("expected DestructuredObject, got {other:?}"),
                }
            }
            other => panic!("expected Fn, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // Top-level default and rest in :args
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_func_toplevel_default() {
        // (func f :args (:string name (default :string greeting "Hello")) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![
                    kw("string"),
                    atom("name"),
                    list(vec![
                        atom("default"),
                        kw("string"),
                        atom("greeting"),
                        string("Hello"),
                    ]),
                ]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 2);
                // First param: simple :string name
                match &clauses[0].args[0] {
                    ParamShape::Simple(tp) => {
                        assert_eq!(tp.name, "name");
                        assert_eq!(tp.type_ann.name, "string");
                        assert!(tp.default_value.is_none());
                        assert!(!tp.is_rest);
                    }
                    other => panic!("expected Simple, got {other:?}"),
                }
                // Second param: default :string greeting "Hello"
                match &clauses[0].args[1] {
                    ParamShape::Simple(tp) => {
                        assert_eq!(tp.name, "greeting");
                        assert_eq!(tp.type_ann.name, "string");
                        assert!(tp.default_value.is_some());
                        assert!(
                            matches!(&tp.default_value, Some(SExpr::String { value, .. }) if value == "Hello")
                        );
                        assert!(!tp.is_rest);
                    }
                    other => panic!("expected Simple with default, got {other:?}"),
                }
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_toplevel_rest() {
        // (func f :args (:string level (rest :any messages)) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![
                    kw("string"),
                    atom("level"),
                    list(vec![atom("rest"), kw("any"), atom("messages")]),
                ]),
                kw("body"),
                atom("x"),
            ],
        )
        .unwrap();
        match result {
            SurfaceForm::Func { clauses, .. } => {
                assert_eq!(clauses.len(), 1);
                assert_eq!(clauses[0].args.len(), 2);
                // First param: simple :string level
                match &clauses[0].args[0] {
                    ParamShape::Simple(tp) => {
                        assert_eq!(tp.name, "level");
                        assert!(!tp.is_rest);
                    }
                    other => panic!("expected Simple, got {other:?}"),
                }
                // Second param: rest :any messages
                match &clauses[0].args[1] {
                    ParamShape::Simple(tp) => {
                        assert_eq!(tp.name, "messages");
                        assert_eq!(tp.type_ann.name, "any");
                        assert!(tp.is_rest);
                        assert!(tp.default_value.is_none());
                    }
                    other => panic!("expected Simple with is_rest, got {other:?}"),
                }
            }
            other => panic!("expected Func, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_func_rest_not_last_error() {
        // (func f :args ((rest :any r) :string x) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![
                    list(vec![atom("rest"), kw("any"), atom("r")]),
                    kw("string"),
                    atom("x"),
                ]),
                kw("body"),
                atom("x"),
            ],
        );
        assert!(result.is_err());
        let msg = result.unwrap_err().message;
        assert!(
            msg.contains("rest parameter must be the last"),
            "expected error about rest position, got: {msg}"
        );
    }

    #[test]
    fn test_classify_func_multiple_rest_error() {
        // (func f :args ((rest :any a) (rest :any b)) :body x)
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![
                    list(vec![atom("rest"), kw("any"), atom("a")]),
                    list(vec![atom("rest"), kw("any"), atom("b")]),
                ]),
                kw("body"),
                atom("x"),
            ],
        );
        assert!(result.is_err());
        let msg = result.unwrap_err().message;
        assert!(
            msg.contains("only one rest"),
            "expected error about multiple rest params, got: {msg}"
        );
    }

    #[test]
    fn test_classify_func_default_wrong_arity_error() {
        // (func f :args ((default :number x)) :body x) — only 3 elements, requires 4
        let result = form(
            "func",
            vec![
                atom("f"),
                kw("args"),
                list(vec![list(vec![atom("default"), kw("number"), atom("x")])]),
                kw("body"),
                atom("x"),
            ],
        );
        assert!(result.is_err());
        let msg = result.unwrap_err().message;
        assert!(
            msg.contains("default"),
            "expected error about default arity, got: {msg}"
        );
    }

    // ---------------------------------------------------------------
    // Class tests
    // ---------------------------------------------------------------

    #[test]
    fn test_classify_class_basic() {
        // (class Foo () (constructor (x) (bind y 42)))
        let result = form(
            "class",
            vec![
                atom("Foo"),
                list(vec![]),
                list(vec![
                    atom("constructor"),
                    list(vec![atom("x")]),
                    list(vec![atom("bind"), atom("y"), num(42.0)]),
                ]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class {
                name,
                superclass,
                members,
                ..
            } => {
                assert_eq!(name.as_atom(), Some("Foo"));
                assert!(matches!(superclass, SExpr::List { values, .. } if values.is_empty()));
                assert_eq!(members.len(), 1);
                match &members[0] {
                    ClassMemberForm::Method {
                        prefix,
                        body,
                        is_static,
                        is_async,
                    } => {
                        assert_eq!(prefix[0].as_atom(), Some("constructor"));
                        assert!(!is_static);
                        assert!(!is_async);
                        assert_eq!(body.len(), 1);
                        if let SExpr::List { values, .. } = &body[0] {
                            assert_eq!(values[0].as_atom(), Some("bind"));
                        } else {
                            panic!("expected list");
                        }
                    }
                    other => panic!("expected Method, got {other:?}"),
                }
            }
            other => panic!("expected Class, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_with_superclass() {
        // (class Dog (Animal) (constructor () (bind x 1)))
        let result = form(
            "class",
            vec![
                atom("Dog"),
                list(vec![atom("Animal")]),
                list(vec![
                    atom("constructor"),
                    list(vec![]),
                    list(vec![atom("bind"), atom("x"), num(1.0)]),
                ]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class {
                superclass,
                members,
                ..
            } => {
                if let SExpr::List { values, .. } = superclass {
                    assert_eq!(values.len(), 1);
                    assert_eq!(values[0].as_atom(), Some("Animal"));
                }
                assert_eq!(members.len(), 1);
            }
            other => panic!("expected Class, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_method_with_surface_forms() {
        // (class Foo () (greet (name) (set! this:name name)))
        let result = form(
            "class",
            vec![
                atom("Foo"),
                list(vec![]),
                list(vec![
                    atom("greet"),
                    list(vec![atom("name")]),
                    list(vec![atom("set!"), atom("this:name"), atom("name")]),
                ]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class { members, .. } => {
                assert_eq!(members.len(), 1);
                match &members[0] {
                    ClassMemberForm::Method { body, .. } => {
                        assert_eq!(body.len(), 1);
                        if let SExpr::List { values, .. } = &body[0] {
                            assert_eq!(values[0].as_atom(), Some("set!"));
                        } else {
                            panic!("expected list");
                        }
                    }
                    other => panic!("expected Method, got {other:?}"),
                }
            }
            other => panic!("expected Class, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_static_method() {
        // (class Foo () (static (create () (bind x 1))))
        let result = form(
            "class",
            vec![
                atom("Foo"),
                list(vec![]),
                list(vec![
                    atom("static"),
                    list(vec![
                        atom("create"),
                        list(vec![]),
                        list(vec![atom("bind"), atom("x"), num(1.0)]),
                    ]),
                ]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class { members, .. } => match &members[0] {
                ClassMemberForm::Method {
                    is_static,
                    is_async,
                    body,
                    ..
                } => {
                    assert!(is_static);
                    assert!(!is_async);
                    if let SExpr::List { values, .. } = &body[0] {
                        assert_eq!(values[0].as_atom(), Some("bind"));
                    } else {
                        panic!("expected list");
                    }
                }
                other => panic!("expected Method, got {other:?}"),
            },
            other => panic!("expected Class, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_async_method() {
        // (class Foo () (async (fetch-data () (bind x 1))))
        let result = form(
            "class",
            vec![
                atom("Foo"),
                list(vec![]),
                list(vec![
                    atom("async"),
                    list(vec![
                        atom("fetch-data"),
                        list(vec![]),
                        list(vec![atom("bind"), atom("x"), num(1.0)]),
                    ]),
                ]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class { members, .. } => match &members[0] {
                ClassMemberForm::Method {
                    is_static,
                    is_async,
                    ..
                } => {
                    assert!(!is_static);
                    assert!(is_async);
                }
                other => panic!("expected Method, got {other:?}"),
            },
            other => panic!("expected Class, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_static_async_method() {
        // (class Foo () (static (async (create () (bind x 1)))))
        let result = form(
            "class",
            vec![
                atom("Foo"),
                list(vec![]),
                list(vec![
                    atom("static"),
                    list(vec![
                        atom("async"),
                        list(vec![
                            atom("create"),
                            list(vec![]),
                            list(vec![atom("bind"), atom("x"), num(1.0)]),
                        ]),
                    ]),
                ]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class { members, .. } => match &members[0] {
                ClassMemberForm::Method {
                    is_static,
                    is_async,
                    ..
                } => {
                    assert!(is_static);
                    assert!(is_async);
                }
                other => panic!("expected Method, got {other:?}"),
            },
            other => panic!("expected Class, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_field() {
        // (class Foo () (field name))
        let result = form(
            "class",
            vec![
                atom("Foo"),
                list(vec![]),
                list(vec![atom("field"), atom("name")]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class { members, .. } => match &members[0] {
                ClassMemberForm::Field {
                    prefix,
                    init,
                    is_static,
                } => {
                    assert_eq!(prefix[0].as_atom(), Some("field"));
                    assert_eq!(prefix[1].as_atom(), Some("name"));
                    assert!(init.is_none());
                    assert!(!is_static);
                }
                other => panic!("expected Field, got {other:?}"),
            },
            other => panic!("expected Class, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_field_with_init() {
        // (class Foo () (field count (bind x 0)))
        // — field init is classified
        let result = form(
            "class",
            vec![
                atom("Foo"),
                list(vec![]),
                list(vec![atom("field"), atom("count"), num(42.0)]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class { members, .. } => {
                match &members[0] {
                    ClassMemberForm::Field { init, .. } => {
                        assert!(init.is_some());
                        // 42.0 is stored as raw SExpr
                        assert!(matches!(init.as_ref().unwrap(), SExpr::Number { .. }));
                    }
                    other => panic!("expected Field, got {other:?}"),
                }
            }
            other => panic!("expected Class, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_getter_setter() {
        // (class Foo () (get value () (bind x 1)) (set value (v) (set! this:v v)))
        let result = form(
            "class",
            vec![
                atom("Foo"),
                list(vec![]),
                list(vec![
                    atom("get"),
                    atom("value"),
                    list(vec![]),
                    list(vec![atom("bind"), atom("x"), num(1.0)]),
                ]),
                list(vec![
                    atom("set"),
                    atom("value"),
                    list(vec![atom("v")]),
                    list(vec![atom("set!"), atom("this:v"), atom("v")]),
                ]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class { members, .. } => {
                assert_eq!(members.len(), 2);
                // getter
                match &members[0] {
                    ClassMemberForm::Method { prefix, body, .. } => {
                        assert_eq!(prefix[0].as_atom(), Some("get"));
                        assert_eq!(prefix[1].as_atom(), Some("value"));
                        if let SExpr::List { values, .. } = &body[0] {
                            assert_eq!(values[0].as_atom(), Some("bind"));
                        } else {
                            panic!("expected list");
                        }
                    }
                    other => panic!("expected Method for getter, got {other:?}"),
                }
                // setter
                match &members[1] {
                    ClassMemberForm::Method { prefix, body, .. } => {
                        assert_eq!(prefix[0].as_atom(), Some("set"));
                        if let SExpr::List { values, .. } = &body[0] {
                            assert_eq!(values[0].as_atom(), Some("set!"));
                        } else {
                            panic!("expected list");
                        }
                    }
                    other => panic!("expected Method for setter, got {other:?}"),
                }
            }
            other => panic!("expected Class, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_expr() {
        // (class-expr () (constructor () (bind x 1)))
        let result = form(
            "class-expr",
            vec![
                list(vec![]),
                list(vec![
                    atom("constructor"),
                    list(vec![]),
                    list(vec![atom("bind"), atom("x"), num(1.0)]),
                ]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::ClassExpr { members, .. } => {
                assert_eq!(members.len(), 1);
                match &members[0] {
                    ClassMemberForm::Method { body, .. } => {
                        if let SExpr::List { values, .. } = &body[0] {
                            assert_eq!(values[0].as_atom(), Some("bind"));
                        } else {
                            panic!("expected list");
                        }
                    }
                    other => panic!("expected Method, got {other:?}"),
                }
            }
            other => panic!("expected ClassExpr, got {other:?}"),
        }
    }

    #[test]
    fn test_classify_class_error_too_few_args() {
        // (class Foo) — missing superclass list
        let result = form("class", vec![atom("Foo")]);
        assert!(result.is_err());
    }

    #[test]
    fn test_classify_class_threading_in_body() {
        // (class Foo () (process (x) (-> x (+ 1))))
        let result = form(
            "class",
            vec![
                atom("Foo"),
                list(vec![]),
                list(vec![
                    atom("process"),
                    list(vec![atom("x")]),
                    list(vec![atom("->"), atom("x"), list(vec![atom("+"), num(1.0)])]),
                ]),
            ],
        )
        .unwrap();

        match &result {
            SurfaceForm::Class { members, .. } => match &members[0] {
                ClassMemberForm::Method { body, .. } => {
                    assert_eq!(body.len(), 1);
                    if let SExpr::List { values, .. } = &body[0] {
                        assert_eq!(values[0].as_atom(), Some("->"));
                    } else {
                        panic!("expected list");
                    }
                }
                other => panic!("expected Method, got {other:?}"),
            },
            other => panic!("expected Class, got {other:?}"),
        }
    }

    // ── DD-58 strict mode tests (M18) ────────────────────────────

    #[test]
    fn test_strict_mode_rejects_kernel_only_form() {
        // (const x 42) in strict mode should produce a diagnostic
        let expr = list(vec![atom("const"), atom("x"), num(42.0)]);
        let result = super::classify_form_strict(&expr);
        assert!(result.is_err(), "strict mode should reject bare 'const'");
        let diag = result.unwrap_err();
        assert!(
            diag.message.contains("const"),
            "diagnostic should name the form, got: {}",
            diag.message
        );
        assert!(
            diag.message.contains("kernel:const") || diag.message.contains("bind"),
            "diagnostic should suggest alternative, got: {}",
            diag.message
        );
    }

    #[test]
    fn test_strict_mode_accepts_surface_form() {
        // (bind x 42) should classify correctly under strict mode
        let expr = list(vec![atom("bind"), atom("x"), num(42.0)]);
        let result = super::classify_form_strict(&expr);
        assert!(result.is_ok(), "strict mode should accept 'bind'");
    }

    #[test]
    fn test_strict_mode_accepts_passthrough_form() {
        // (+ a b) should classify as KernelPassthrough under strict mode
        let expr = list(vec![atom("+"), atom("a"), atom("b")]);
        let result = super::classify_form_strict(&expr);
        assert!(result.is_ok(), "strict mode should accept '+'");
    }

    #[test]
    fn test_strict_mode_kernel_escape_still_works() {
        // (kernel:const x 42) should work under strict mode
        let expr = list(vec![atom("kernel:const"), atom("x"), num(42.0)]);
        let result = super::classify_form_strict(&expr);
        assert!(result.is_ok(), "kernel: escape should work under strict");
        match result.unwrap() {
            SurfaceForm::KernelPassthrough { raw, .. } => {
                if let SExpr::List { values, .. } = &raw {
                    assert_eq!(values[0].as_atom(), Some("const"));
                } else {
                    panic!("expected list");
                }
            }
            other => panic!("expected KernelPassthrough, got {other:?}"),
        }
    }

    // ── DD-58 Phase 1 polish tests (A-1..A-5, B-1..B-3) ────────────

    // A-1: form-class-specific diagnostics
    #[test]
    fn test_strict_mode_diagnostic_const_class() {
        let expr = list(vec![atom("const"), atom("x"), num(42.0)]);
        let diag = super::classify_form_strict(&expr).unwrap_err();
        assert!(
            diag.message.contains("bind"),
            "const should suggest bind, got: {}",
            diag.message
        );
    }

    #[test]
    fn test_strict_mode_diagnostic_function_class() {
        let expr = list(vec![
            atom("function"),
            atom("f"),
            list(vec![]),
            atom("body"),
        ]);
        let diag = super::classify_form_strict(&expr).unwrap_err();
        assert!(
            diag.message.contains("'func'")
                || diag.message.contains("'fn'")
                || diag.message.contains("'lambda'"),
            "function should suggest 'func'/'fn'/'lambda', got: {}",
            diag.message
        );
    }

    // Per DD-58 refinement log 2026-05-17 quote/quasiquote correction:
    // quote and quasiquote are flavor (b) passthrough, NOT kernel-only.
    // The reader macros 'expr and `expr produce them from surface source;
    // they must classify cleanly under strict mode, not be rejected.
    // (The pre-correction test asserting "no surface alternative"
    // diagnostic for quote is inverted here — quote must pass strict.)
    #[test]
    fn test_strict_mode_quote_passes_as_surface_form() {
        let expr = list(vec![atom("quote"), atom("x")]);
        let result = super::classify_form_strict(&expr);
        assert!(
            result.is_ok(),
            "quote must pass strict mode (it is flavor (b) passthrough \
             per DD-58 refinement log 2026-05-17 correction); got: {:?}",
            result
        );
    }

    #[test]
    fn test_strict_mode_quasiquote_passes_as_surface_form() {
        let expr = list(vec![atom("quasiquote"), atom("x")]);
        let result = super::classify_form_strict(&expr);
        assert!(
            result.is_ok(),
            "quasiquote must pass strict mode (it is flavor (b) passthrough \
             per DD-58 refinement log 2026-05-17 correction); got: {:?}",
            result
        );
    }

    // A-2: did-you-mean for invalid kernel: forms
    #[test]
    fn test_kernel_prefix_did_you_mean_close_match() {
        let expr = list(vec![atom("kernel:functoin"), atom("x")]);
        let diag = classify_form(&expr).unwrap_err();
        assert!(
            diag.message.contains("function"),
            "should suggest 'function' for typo 'functoin', got: {}",
            diag.message
        );
    }

    #[test]
    fn test_kernel_prefix_did_you_mean_no_close_match() {
        let expr = list(vec![atom("kernel:absolutelynothing"), atom("x")]);
        let diag = classify_form(&expr).unwrap_err();
        assert!(
            !diag.message.contains("did you mean"),
            "should NOT suggest for very distant form, got: {}",
            diag.message
        );
    }

    // A-3: async under strict mode — must NOT classify as FunctionCall
    #[test]
    fn test_strict_mode_async_classifies_correctly() {
        let inner = list(vec![
            atom("function"),
            atom("f"),
            list(vec![]),
            list(vec![atom("return"), num(1.0)]),
        ]);
        let expr = list(vec![atom("async"), inner]);
        let result = super::classify_form_strict(&expr);
        assert!(
            result.is_ok(),
            "strict mode should accept (async ...), got: {:?}",
            result.err()
        );
        assert!(
            !matches!(result.as_ref().unwrap(), SurfaceForm::FunctionCall { .. }),
            "async should NOT be classified as FunctionCall under strict; got FunctionCall"
        );
    }

    // A-4: ternary (?) under strict mode — must route to KernelPassthrough
    #[test]
    fn test_strict_mode_ternary_classifies_correctly() {
        let expr = list(vec![atom("?"), atom("cond"), atom("t"), atom("e")]);
        let result = super::classify_form_strict(&expr);
        assert!(
            result.is_ok(),
            "strict mode should accept (? ...), got: {:?}",
            result.err()
        );
        assert!(
            matches!(
                result.as_ref().unwrap(),
                SurfaceForm::KernelPassthrough { .. }
            ),
            "? should classify as KernelPassthrough under strict, got: {:?}",
            result.unwrap()
        );
    }

    // A-5: dynamic-import under strict mode — must route to KernelPassthrough
    #[test]
    fn test_strict_mode_dynamic_import_classifies_correctly() {
        let expr = list(vec![
            atom("dynamic-import"),
            SExpr::String {
                value: "module-path".to_string(),
                span: s(),
            },
        ]);
        let result = super::classify_form_strict(&expr);
        assert!(
            result.is_ok(),
            "strict mode should accept (dynamic-import ...), got: {:?}",
            result.err()
        );
        assert!(
            matches!(
                result.as_ref().unwrap(),
                SurfaceForm::KernelPassthrough { .. }
            ),
            "dynamic-import should classify as KernelPassthrough under strict, got: {:?}",
            result.unwrap()
        );
    }

    // B-1: empty kernel: form name
    #[test]
    fn test_kernel_prefix_empty_form_name() {
        let expr = list(vec![atom("kernel:"), atom("x")]);
        let result = classify_form(&expr);
        assert!(result.is_err(), "empty kernel: form name should error");
    }

    // B-2: kernel:if routes to kernel, not surface if
    #[test]
    fn test_kernel_if_routes_to_kernel_both_modes() {
        let expr = list(vec![atom("kernel:if"), atom("c"), atom("t"), atom("e")]);
        // Lax mode
        let lax = classify_form(&expr).unwrap();
        assert!(
            matches!(lax, SurfaceForm::KernelPassthrough { .. }),
            "lax: expected KernelPassthrough"
        );
        // Strict mode
        let strict = super::classify_form_strict(&expr).unwrap();
        assert!(
            matches!(strict, SurfaceForm::KernelPassthrough { .. }),
            "strict: expected KernelPassthrough"
        );
    }

    // B-3: user macro invocation under strict mode (unknown head → FunctionCall, not rejection)
    #[test]
    fn test_strict_mode_unknown_head_is_function_call_not_rejection() {
        let expr = list(vec![atom("my-custom-macro"), atom("arg1"), atom("arg2")]);
        let result = super::classify_form_strict(&expr);
        assert!(
            result.is_ok(),
            "unknown head in strict mode should be FunctionCall, not error"
        );
        match result.unwrap() {
            SurfaceForm::FunctionCall { .. } => {}
            other => panic!("expected FunctionCall for unknown head, got: {other:?}"),
        }
    }

    // ── DD-58 kernel: prefix tests (M17-3, M17-4) ──────────────────

    #[test]
    fn test_kernel_prefix_invalid_form_produces_diagnostic() {
        // (kernel:nonexistent ...) should produce a diagnostic error
        let expr = list(vec![atom("kernel:nonexistent"), atom("x")]);
        let result = classify_form(&expr);
        assert!(result.is_err(), "expected error for invalid kernel form");
        let diag = result.unwrap_err();
        assert!(
            diag.message.contains("nonexistent"),
            "diagnostic should name the invalid form, got: {}",
            diag.message
        );
        assert!(
            diag.message.contains("kernel"),
            "diagnostic should mention kernel, got: {}",
            diag.message
        );
    }

    #[test]
    fn test_kernel_prefix_routes_to_kernel_passthrough() {
        // (kernel:if c t e) should classify as KernelPassthrough with
        // the prefix stripped — the raw SExpr has "if" as head, not "kernel:if"
        let expr = list(vec![atom("kernel:if"), atom("c"), atom("t"), atom("e")]);
        let result = classify_form(&expr).unwrap();
        match result {
            SurfaceForm::KernelPassthrough { raw, .. } => {
                if let SExpr::List { values, .. } = &raw {
                    assert_eq!(
                        values[0].as_atom(),
                        Some("if"),
                        "kernel: prefix should be stripped from head"
                    );
                } else {
                    panic!("expected list in KernelPassthrough.raw");
                }
            }
            other => panic!("expected KernelPassthrough, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // arc15 slice05 — nested fn-family parameter validation
    // ---------------------------------------------------------------

    #[test]
    fn test_nested_fn_param_validation_flags_bare_param_list() {
        let expr = list(vec![
            atom("bind"),
            atom("f"),
            list(vec![atom("fn"), list(vec![atom("x")]), atom("x")]),
        ]);
        let diags = validate_nested_fn_params(&[expr]);
        assert_eq!(diags.len(), 1);
        assert!(
            diags[0].message.contains("expected type keyword"),
            "expected typed-param diagnostic, got: {}",
            diags[0].message
        );
    }

    #[test]
    fn test_nested_fn_param_validation_covers_lambda_and_genfn() {
        for head in ["lambda", "genfn"] {
            let expr = list(vec![
                atom("bind"),
                atom("f"),
                list(vec![atom(head), list(vec![atom("x")]), atom("x")]),
            ]);
            let diags = validate_nested_fn_params(&[expr]);
            assert_eq!(diags.len(), 1, "expected one diagnostic for {head}");
            assert!(
                diags[0].message.contains("expected type keyword"),
                "expected typed-param diagnostic for {head}, got: {}",
                diags[0].message
            );
        }
    }

    #[test]
    fn test_nested_fn_param_validation_allows_valid_typed_fn() {
        let expr = list(vec![
            atom("bind"),
            atom("f"),
            list(vec![
                atom("fn"),
                list(vec![kw("number"), atom("x")]),
                atom("x"),
            ]),
        ]);
        assert!(validate_nested_fn_params(&[expr]).is_empty());
    }

    #[test]
    fn test_nested_fn_param_validation_leaves_non_param_arity_residual() {
        let expr = list(vec![
            atom("label"),
            atom("fn"),
            list(vec![
                atom("block"),
                list(vec![
                    atom("fn"),
                    SExpr::Number {
                        value: 987.0,
                        span: s(),
                    },
                ]),
            ]),
        ]);
        assert!(validate_nested_fn_params(&[expr]).is_empty());
    }

    // ---------------------------------------------------------------
    // arc10 slice04 — no-else if in expression position
    // ---------------------------------------------------------------

    fn no_else_if_errs(src: &str) -> Vec<Diagnostic> {
        let forms = crate::reader::read(src).expect("parse");
        validate_no_else_if_expressions(&forms)
    }

    #[test]
    fn test_no_else_if_expression_validation_flags_value_contexts() {
        for src in [
            "(bind label (if (> 1 0) \"items\"))",
            "(console:log (if cond \"yes\"))",
            "(while (if cond true) (console:log \"loop\"))",
            "(switch (if cond 1) (1 (console:log \"a\")))",
            "(bind o (obj :label (if cond \"yes\")))",
            "(class Foo () (field label (if cond \"yes\")))",
            "(func show (bind label (if cond \"yes\")))",
        ] {
            let diags = no_else_if_errs(src);
            assert_eq!(diags.len(), 1, "expected one diagnostic for {src}");
            assert_eq!(diags[0].severity, Severity::Error);
            assert!(
                diags[0]
                    .message
                    .contains("if in expression position requires an else branch"),
                "expected DD-50 diagnostic, got: {}",
                diags[0].message
            );
        }
    }

    #[test]
    fn test_no_else_if_expression_validation_allows_statement_contexts() {
        for src in [
            "(if (> 1 0) (console:log \"items\"))",
            "(while true (if cond (console:log \"items\")))",
            "(block (if cond (console:log \"items\")))",
            "(func show :args (:boolean cond) :body (if cond (console:log \"items\")))",
            "(try (if cond (throw (new Error \"e\"))) (catch e (console:log e)))",
            "(try (throw (new Error \"e\")) (catch e (if cond (console:log e))))",
            "(try (throw (new Error \"e\")) (finally (if cond (console:log \"done\"))))",
            "(switch x (1 (if (= y 0) (console:log \"a\")) (break)) (default (break)))",
            "(class Foo () (constructor () (if cond (console:log \"items\"))))",
            "(class Foo () (get label () (if cond (console:log \"items\"))))",
            "(class Foo () (set label (value) (if cond (console:log value))))",
            "(class Foo () (static (show () (if cond (console:log \"items\")))))",
            "(class Foo () (async (show () (if cond (console:log \"items\")))))",
        ] {
            assert!(
                no_else_if_errs(src).is_empty(),
                "statement-position no-else if should be valid for {src}"
            );
        }
    }

    #[test]
    fn test_no_else_if_scoped_let_uses_body_position_and_value_initializers() {
        for src in [
            "(for (kernel:let i 0) (< i 4) (kernel:+= i 1) (let (x i) (if (= x 1) (continue)) (if (= x 3) (break))))",
            "(bind result (let (x 1) (if cond (console:log x)) x))",
            "(kernel:let x (if cond 1 2))",
        ] {
            assert!(no_else_if_errs(src).is_empty(), "{src}");
        }
        for src in [
            "(let (x (if cond 1)) x)",
            "(bind result (let (x 1) (if cond x)))",
            "(bind result (let ((array (default x (if cond 1))) #a()) x))",
            "(kernel:let x (if cond 1))",
        ] {
            assert_eq!(no_else_if_errs(src).len(), 1, "{src}");
        }
    }

    #[test]
    fn test_no_else_if_expression_validation_allows_else_branch() {
        assert!(no_else_if_errs("(bind label (if cond \"yes\" \"no\"))").is_empty());
        assert!(no_else_if_errs("(return (if cond \"yes\" \"no\"))").is_empty());
    }

    #[test]
    fn test_try_guard_roles_follow_protected_catch_and_cleanup_sequences() {
        for src in [
            "(func f :body (try (if cond (throw error)) true (catch e false)))",
            "(func f :body (try 1 (catch e (if cond (log e)) 2) (finally (if cond (log 1)) (log 2))))",
            "(try (work) (catch e (if cond (log e))) (finally (if cond (log 1))))",
            "(func f :body (kernel:try (if cond (log 1)) 2 (catch e (if cond (log e)) 3)))",
            "(bind result (try (if cond (log 1)) 2 (catch e 3)))",
        ] {
            assert!(no_else_if_errs(src).is_empty(), "valid try roles: {src}");
        }
        for src in [
            "(func f :body (try (if cond 1) (catch e 2)))",
            "(func f :body (try 1 (catch e (if cond 2))))",
            "(func f :body (try (bind value (if true 7)) value (catch e 2)))",
            "(func f :body (try (consume (if cond 1)) 2 (finally 3)))",
            "(func f :body (kernel:try (bind value (if cond 1)) value (finally 3)))",
            "(try 1 (catch (object (default x (if cond 1))) x))",
        ] {
            let diagnostics = no_else_if_errs(src);
            assert_eq!(diagnostics.len(), 1, "consumed try value: {src}");
            assert!(diagnostics[0].message.contains("requires an else branch"));
        }
    }

    #[test]
    fn try_catch_nested_binding_defaults_are_consumed_values() {
        let valid = "(try 1 (catch (spread (object (alias key (array (rest (default x (if cond 1 2)))) (if cond 3 4)))) x))";
        assert!(no_else_if_errs(valid).is_empty());
        let invalid = "(try 1 (catch (spread (object (alias key (array (rest (default x (if cond 1)))) (if cond 3)))) x))";
        let diagnostics = no_else_if_errs(invalid);
        assert_eq!(diagnostics.len(), 2);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.message.contains("requires an else branch"))
        );
    }

    #[test]
    fn test_cond_expression_validation_requires_else() {
        let diags = no_else_if_errs("(bind label (cond ((= role \"admin\") \"Admin\")))");
        assert_eq!(diags.len(), 1);
        assert!(
            diags[0]
                .message
                .contains("cond in expression position requires an :else clause")
        );
        assert!(
            no_else_if_errs("(bind label (cond ((= role \"admin\") \"Admin\") (:else \"User\")))")
                .is_empty()
        );
    }

    #[test]
    fn test_cond_expression_validation_allows_statement_without_else() {
        assert!(no_else_if_errs("(cond ((= role \"admin\") (console:log \"Admin\")))").is_empty());
    }

    #[test]
    fn test_no_else_if_expression_validation_tracks_match_clause_roles() {
        for src in [
            "(match value ((Box x) (if cond (console:log x)) 42) (_ 0))",
            "(match value (\"Box\" (if cond (console:log \"Box\")) 42))",
            "(match value (x (if cond (console:log x)) 42))",
            "(bind result (match value ((Box x) (if cond (console:log x)) 42) (_ 0)))",
            "(match value ((Box x) (if cond (console:log x))))",
            "(match value ((obj :value x) (if cond (console:log x)) 42) (_ 0))",
            "(func f :args (:boolean cond) :returns :number :body (match value ((Box x) (if cond (console:log x)) 42) (_ 0)))",
            "(bind f (fn (:boolean cond) (match value ((Box x) (if cond (console:log x)) 42) (_ 0))))",
            "(bind x (do (match value ((Box x) (if cond (console:log x)) 42) (_ 0)) 7))",
            "(bind x (if cond (match value ((Box x) (if cond (console:log x)) 42) (_ 0)) 7))",
            "(func f :args (:boolean cond) :returns :void :body (match value ((Box x) (if cond (console:log x)))))",
        ] {
            assert!(
                no_else_if_errs(src).is_empty(),
                "valid statement/value roles rejected: {src}"
            );
        }
    }

    #[test]
    fn test_no_else_if_expression_validation_rejects_match_values() {
        let errors = [
            "(bind result (match (if cond 1) (_ 0)))",
            "(bind result (match value ((Box x) :when (if cond true) x) (_ 0)))",
            "(bind result (match value ((Box x) (consume (if cond 1))) (_ 0)))",
            "(bind result (match value ((Box x) (bind y (if cond 1)) y) (_ 0)))",
            "(return (match value ((Box x) (return (if cond 1))) (_ 0)))",
            "(bind result (match value ((Box x) (if cond (console:log x))) (_ 0)))",
            "(bind result (do 0 (match value ((Box x) (if cond (console:log x))) (_ 0))))",
            "(bind result (if cond (match value ((Box x) (if cond (console:log x))) (_ 0)) 0))",
            "(func f :args (:boolean cond) :returns :number :body 0 (match value ((Box x) (if cond (console:log x))) (_ 0)))",
            "(bind f (fn (:boolean cond) 0 (match value ((Box x) (if cond (console:log x))) (_ 0))))",
        ];
        for src in errors {
            let diags = no_else_if_errs(src);
            assert_eq!(
                diags.len(),
                1,
                "expected one no-else diagnostic for {src}: {diags:?}"
            );
            assert!(
                diags[0]
                    .message
                    .contains("if in expression position requires an else branch"),
                "unexpected diagnostic for {src}: {}",
                diags[0].message
            );
        }
    }

    #[test]
    fn test_genfunc_precondition_remains_a_value() {
        let genfunc = no_else_if_errs(
            "(genfunc g :args (:boolean cond) :yields :number :pre (if cond true) :body (yield 1))",
        );
        assert_eq!(genfunc.len(), 1, "genfunc precondition remains a value");
        assert!(genfunc[0].message.contains("requires an else branch"));
    }

    #[test]
    fn test_function_keeps_keyword_tail_after_statement_match_prefix() {
        assert!(no_else_if_errs(
            "(func f :args (:boolean cond) :returns :keyword :body (match x (_ (if cond (console:log \"x\")))) :done)"
        )
        .is_empty());
    }

    #[test]
    fn test_genfn_match_tail_remains_a_statement() {
        assert!(
            no_else_if_errs("(bind stream (genfn () (match x (_ (if cond (yield 1))))))")
                .is_empty()
        );
    }

    #[test]
    fn test_no_else_if_expression_validation_keeps_match_grammar_owned_by_classifier() {
        for src in ["(match value (_))", "(match value (n :when guard))"] {
            let forms =
                crate::reader::read(src).expect("reader accepts malformed match for classifier");
            assert!(validate_no_else_if_expressions(&forms).is_empty());
            assert!(
                classify_form(&forms[0]).is_err(),
                "classifier must own malformed match grammar: {src}"
            );
        }
    }

    #[test]
    fn test_exports_declaration_validation() {
        let forms = crate::reader::read("(func normalize record record)\n(exports normalize)")
            .expect("parse");
        assert!(validate_exports_declarations(&forms).is_empty());

        let forms = crate::reader::read("(exports missing)").expect("parse");
        let diags = validate_exports_declarations(&forms);
        assert_eq!(diags.len(), 1);
        assert!(
            diags[0]
                .message
                .contains("unknown top-level binding 'missing'")
        );

        let forms = crate::reader::read("(func normalize record (exports normalize) record)")
            .expect("parse");
        let diags = validate_exports_declarations(&forms);
        assert_eq!(diags.len(), 1);
        assert!(
            diags[0]
                .message
                .contains("only allowed at module top level")
        );

        let forms = crate::reader::read(
            "(exports (type Outcome))\n(type Outcome :constructors ((Accepted)))",
        )
        .expect("parse type export");
        assert!(validate_exports_declarations(&forms).is_empty());

        let forms = crate::reader::read(
            "(type Outcome :constructors ((Accepted)))\n(exports (type Outcome))\n(exports (type Outcome))",
        )
        .expect("parse duplicate type export");
        assert!(
            validate_exports_declarations(&forms)
                .iter()
                .any(|diagnostic| diagnostic
                    .message
                    .contains("requested for export more than once"))
        );

        let nested = crate::reader::read(
            "(func f :args () :returns :number :body (exports (type Outcome)))",
        )
        .expect("parse nested type export");
        assert!(
            nested_declared_type_export_diagnostics(&nested)
                .iter()
                .any(|diagnostic| diagnostic.message.contains("only at top level"))
        );
    }

    fn resolved_export_diags(source: &str) -> Vec<Diagnostic> {
        let forms = crate::reader::read(source).expect("parse export regression source");
        let forms = crate::resolver::resolve(&forms);
        validate_exports_declarations(&forms)
    }

    #[test]
    fn exports_accept_named_async_func_and_genfunc_in_either_order() {
        for source in [
            "(exports fetch-value)\n(async (func fetch-value :args (:number value) :returns :number :body value))",
            "(async (func fetch-value :args (:number value) :returns :number :body value))\n(exports fetch-value)",
            "(exports values)\n(async (genfunc values :args () :yields :number :body (yield 42)))",
            "(async (genfunc values :args () :yields :number :body (yield 42)))\n(exports values)",
        ] {
            assert!(
                resolved_export_diags(source).is_empty(),
                "expected async named binding to be exportable: {source}"
            );
        }
    }

    #[test]
    fn exports_do_not_promote_async_parameters_or_nested_named_functions() {
        for source in [
            "(exports value)\n(async (func outer :args (:number value) :body value))",
            "(exports inner)\n(func outer :args () :body (async (func inner :args () :body 42)))",
            "(exports value)\n(async (bind value 42))",
            "(exports fetch-value)\n(async (func fetch-value :args () :body 42) extra)",
            "(func async :args (:any value) :body value)\n(exports fetch-value)\n(async (func fetch-value :args () :body 42))",
        ] {
            let diags = resolved_export_diags(source);
            assert_eq!(diags.len(), 1, "expected unknown export for {source}");
            assert!(
                diags[0]
                    .message
                    .contains("exports references unknown top-level binding"),
                "expected export-scope diagnostic, got: {}",
                diags[0].message
            );
        }
    }

    #[test]
    fn exports_keep_duplicate_and_nested_declaration_checks() {
        let duplicate = resolved_export_diags(
            "(func fetch-value :args () :body 42)\n(exports fetch-value fetch-value)",
        );
        assert_eq!(duplicate.len(), 1);
        assert!(
            duplicate[0]
                .message
                .contains("lists 'fetch-value' more than once")
        );

        let nested = resolved_export_diags("(func outer :args () :body (exports outer))");
        assert_eq!(nested.len(), 1);
        assert!(
            nested[0]
                .message
                .contains("only allowed at module top level")
        );
    }

    // ---------------------------------------------------------------
    // DD-64 (arc15) — reject method-on-expression
    // ---------------------------------------------------------------

    /// Count of DD-64 method-on-expression diagnostics for `src`.
    fn method_errs(src: &str) -> Vec<Diagnostic> {
        let forms = crate::reader::read(src).expect("parse");
        validate_method_calls(&forms)
    }

    #[test]
    fn dd64_rejects_the_three_canonical_shapes() {
        // express / new / arithmetic receivers — top-level and nested.
        for src in [
            "((express parts):join \"\")",
            "((new TextEncoder):encode s)",
            "((/ cents 100):toFixed 2)",
            "(bind r ((express parts):join \"\"))", // nested in a bind value
            "(foo (bar ((express p):join \"\")))",  // deep in an argument
        ] {
            let errs = method_errs(src);
            assert_eq!(errs.len(), 1, "expected one DD-64 error for {src:?}");
            assert_eq!(errs[0].severity, Severity::Error);
            assert!(
                errs[0].message.contains("parenthesized expression"),
                "message for {src:?}: {}",
                errs[0].message
            );
            // the fix-it names threading and the string-literal escape
            let sug = errs[0].suggestion.as_deref().unwrap_or("");
            assert!(sug.contains("(-> <expr>"), "fix-it should thread: {sug}");
        }
    }

    #[test]
    fn dd64_array_literal_receiver_is_rejected() {
        // `#a(1 2 3):map` reads as `((array 1 2 3) :map …)` — a List head.
        assert_eq!(method_errs("(bind m (#a(1 2 3):map double))").len(), 1);
    }

    #[test]
    fn dd64_match_guard_is_exempt_structurally() {
        // `((Some v) :when (> v 0) body)` is a guarded match clause — same
        // List-head + keyword-arg0 shape as the trap, exempt *by position*
        // (arc15 slice02 follow-up B; slice01 wrongly rejected it).
        assert!(
            method_errs("(match x ((Some v) :when (> v 0) \"pos\") (_ \"neg\"))").is_empty(),
            "match :when guard clause must not be flagged"
        );
    }

    #[test]
    fn dd64_when_method_outside_match_is_still_a_trap() {
        // The exemption is structural, NOT a keyword carve-out: `:when` on a
        // parenthesized expression *outside* a match clause is still the trap
        // (closes the `.when()` silent-miscompile hole).
        assert_eq!(method_errs("((express p):when arg)").len(), 1);
        assert_eq!(method_errs("(bind r ((express p):when arg))").len(), 1);
    }

    #[test]
    fn dd64_match_subject_and_clause_body_still_checked() {
        // Only the clause *list* is exempt — the subject (index 1) and clause
        // bodies/guards are still checked.
        assert_eq!(
            method_errs("(match ((express p):join \"\") (_ \"x\"))").len(),
            1,
            "trap in the match subject"
        );
        assert_eq!(
            method_errs("(match x ((Some v) ((express p):join \"\")) (_ \"y\"))").len(),
            1,
            "trap in a clause body"
        );
    }

    #[test]
    fn dd64_does_not_over_reject() {
        // atom method, threading (keyword head), bare-keyword property step,
        // IIFE / curried (compound head + non-keyword first arg), plain calls.
        for src in [
            "(parts:join \"\")",
            "(-> (express parts) (:join \"\"))",
            "(-> (new TextEncoder) (:encode \"hi\"))",
            "(-> (express errors) :length)",
            "((fn (:number x) (* x 2)) 5)",
            "((make-adder 3) 4)",
            "(func f :args (:number a) :body a)",
            "(console:log msg)",
        ] {
            assert!(
                method_errs(src).is_empty(),
                "must NOT reject {src:?}: {:?}",
                method_errs(src)
                    .iter()
                    .map(|d| &d.message)
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn dd64_exact_callable_input_types_are_syntax() {
        for spelling in ["function", "->"] {
            for inputs in ["(:number (:Box :number))", "((:Box :number) :number)"] {
                let src = format!("(bind (:{spelling} {inputs} :number) second (fn () 42))");
                assert!(method_errs(&src).is_empty(), "{src}");
            }
        }
    }

    #[test]
    fn dd64_annotation_positions_preserve_executable_checks() {
        for spelling in ["function", "->"] {
            let ty = format!("(:{spelling} ((:Box :number) :number) :number)");
            for src in [
                format!("(bind {ty} f (fn () 42))"),
                format!("(let ({ty} f (fn () 42)) 42)"),
                format!("(func f :args ({ty} g) :returns {ty} :body g)"),
                format!("(fn ({ty} g) g)"),
                format!("(type Task :constructors ((Run {ty} op)))"),
            ] {
                assert!(method_errs(&src).is_empty(), "{src}");
            }
            for src in [
                format!("(func f :args ({ty} g) :returns :number :body ((array 1 2):join \"\"))"),
                format!("(fn ({ty} g (default :number x ((array 1 2):join \"\"))) x)"),
                format!("(-> value (:{spelling} ((array 1 2):join \"\") :number))"),
                format!("(bind first (:{spelling} ((array 1 2):join \"\") :number) other 1)"),
                "(match ((array 1 2):join \"\") ((Some x) :when true x))".into(),
                "(match x ((Some v) :when ((array 1 2):join \"\") v))".into(),
                "(match x ((Some v) :when true ((array 1 2):join \"\")))".into(),
            ] {
                let errors = method_errs(&src);
                assert_eq!(errors.len(), 1, "{src}");
                assert!(
                    errors[0].message.contains("parenthesized expression"),
                    "{src}"
                );
            }
        }
    }

    #[test]
    fn dd64_span_points_at_the_receiver() {
        // `((express parts):join "")` — the error span is the receiver list,
        // which starts at column 2 (after the outer `(`).
        let errs = method_errs("((express parts):join \"\")");
        assert_eq!(errs.len(), 1);
        assert_eq!(
            errs[0].span.start.column, 2,
            "span should mark the receiver"
        );
    }
}
