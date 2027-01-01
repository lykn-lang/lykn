mod await_context;
pub mod dispatch;
pub mod forms;

use crate::ast::sexpr::SExpr;
use crate::ast::surface::SurfaceForm;
use crate::diagnostics::Diagnostic;

/// Options for the classifier. Extensible for future phases (e.g.,
/// file_kind for extension gating in DD-58 Phase 4).
#[derive(Debug, Clone, Copy, Default)]
pub struct ClassifierOptions {
    /// When true, enforce DD-58's closed-namespace rule: kernel-only
    /// forms without the `kernel:` prefix produce a diagnostic.
    /// Default: false (lax mode — existing behaviour preserved).
    pub strict: bool,
    /// When true, enforce kernel-only classification: surface forms
    /// at the top level produce a diagnostic. Used for `.lyk` files.
    /// Default: false.
    pub kernel_only: bool,
}

pub fn classify(forms: &[SExpr]) -> Result<Vec<SurfaceForm>, Vec<Diagnostic>> {
    classify_with_options(forms, ClassifierOptions::default())
}

pub fn classify_with_options(
    forms: &[SExpr],
    opts: ClassifierOptions,
) -> Result<Vec<SurfaceForm>, Vec<Diagnostic>> {
    classify_with_mode(forms, opts, false)
}

/// The producer preflight restricts this route to direct type declarations
/// and explicit type exports before classification.
pub(crate) fn classify_producer(forms: &[SExpr]) -> Result<Vec<SurfaceForm>, Vec<Diagnostic>> {
    classify_with_mode(
        forms,
        ClassifierOptions {
            strict: true,
            kernel_only: false,
        },
        true,
    )
}

fn classify_with_mode(
    forms: &[SExpr],
    opts: ClassifierOptions,
    producer: bool,
) -> Result<Vec<SurfaceForm>, Vec<Diagnostic>> {
    // Mark qualified pattern occurrences on a private expanded-source clone.
    // Surface forms and nested reclassification then retain the same exact
    // occurrence identity without changing reader-facing syntax.
    let mut prepared = forms.to_vec();
    if opts.strict && !opts.kernel_only {
        forms::mark_qualified_call_occurrences(&mut prepared);
        forms::mark_qualified_pattern_occurrences(&mut prepared);
        forms::mark_annotation_occurrences(&mut prepared);
    }
    let mut results = Vec::new();
    let mut errors = Vec::new();

    for form in &prepared {
        let result = if opts.kernel_only {
            classify_expr_kernel_only(form)
        } else if opts.strict {
            classify_expr_strict(form)
        } else {
            classify_expr(form)
        };
        match result {
            Ok(sf)
                if !opts.strict
                    && !opts.kernel_only
                    && (matches!(&sf, SurfaceForm::Type { parameters, .. } if !parameters.is_empty())
                        || matches!(&sf, SurfaceForm::GenericFunc { .. })) =>
            {
                errors.push(forms::legacy_generic_head_diagnostic(form));
            }
            Ok(sf) => results.push(sf),
            Err(diag) => errors.push(diag),
        }
    }

    if opts.strict && !opts.kernel_only {
        errors.extend(forms::nested_declared_type_export_diagnostics(&prepared));
        errors.extend(forms::parametric_declaration_diagnostics_for_mode(
            &prepared, producer,
        ));
    }

    if errors.is_empty() {
        let dialect = if opts.kernel_only {
            crate::protected_host::InputDialect::Kernel
        } else {
            crate::protected_host::InputDialect::Surface
        };
        let policy = crate::protected_host::validate_program_with_root_mode(
            &prepared,
            dialect,
            crate::protected_host::RootNameMode::ExactSource,
        );
        if policy.is_empty() {
            Ok(results)
        } else {
            Err(policy)
        }
    } else {
        Err(errors)
    }
}

pub fn classify_expr(expr: &SExpr) -> Result<SurfaceForm, Diagnostic> {
    forms::classify_form(expr)
}

/// Classify a recursively emitted statement surface using the same head gate
/// as the native emitter. A lexically bound head is a call, not a declaration.
pub(crate) fn classify_nested_statement(expr: &SExpr) -> Option<SurfaceForm> {
    classify_nested_statement_result(expr)?.ok()
}

/// Classify a nested statement form while retaining classifier failures for
/// semantic visitors that need to validate an otherwise opaque raw expression.
pub(crate) fn classify_nested_statement_result(
    expr: &SExpr,
) -> Option<Result<SurfaceForm, Diagnostic>> {
    let values = expr.as_list()?;
    let head = values.first()?.as_form_head()?;
    if dispatch::is_surface_form(head)
        || matches!(head, "async" | "export" | "class" | "class-expr")
    {
        Some(classify_expr(expr))
    } else {
        None
    }
}

/// DD-64 (arc15): reject method-call sugar on a parenthesized expression
/// (`(<paren-expr> :method …)`) at any nesting depth. See
/// [`forms::validate_method_calls`].
pub fn validate_method_calls(forms: &[SExpr]) -> Vec<Diagnostic> {
    forms::validate_method_calls(forms)
}

/// arc15 slice05: reject nested `fn`/`lambda`/`genfn` parameter-shape errors
/// before recursive emission can fall back to raw S-expressions.
pub fn validate_nested_fn_params(forms: &[SExpr]) -> Vec<Diagnostic> {
    forms::validate_nested_fn_params(forms)
}

/// Validate nested value annotations and exact function type shapes which
/// cannot be checked by top-level form classification alone.
pub fn validate_nested_void_annotations(forms: &[SExpr]) -> Vec<Diagnostic> {
    forms::validate_nested_void_annotations(forms)
}

/// DD-50 Rule 2 (arc10 slice04): reject no-else `if` forms in value-required
/// positions before codegen can emit invalid JavaScript.
pub fn validate_no_else_if_expressions(forms: &[SExpr]) -> Vec<Diagnostic> {
    forms::validate_no_else_if_expressions(forms)
}

/// Validate top-level `(exports name ...)` declarations: module-level only,
/// no duplicate export names, and every name must be a top-level runtime
/// binding in the same module.
pub fn validate_exports_declarations(forms: &[SExpr]) -> Vec<Diagnostic> {
    forms::validate_exports_declarations(forms)
}

/// Validate the direct-source boundary for L1 parametric type modules.
pub fn validate_parametric_declaration_source(forms: &[SExpr]) -> Vec<Diagnostic> {
    forms::parametric_declaration_diagnostics(forms)
}

/// Cheap raw-form guard for the strict compiler's direct-source preflight.
pub fn has_parametric_declaration_candidate(forms: &[SExpr]) -> bool {
    forms::has_parametric_declaration_candidate(forms)
}

/// DD-64 (arc15): the shared per-node method-on-expression predicate — the lint
/// rule and the compile pass both use this. See
/// [`forms::method_on_expression_diagnostic`].
pub fn method_on_expression_diagnostic(node: &SExpr) -> Option<Diagnostic> {
    forms::method_on_expression_diagnostic(node)
}

/// Check the DD-64 shape in source context. Ancestors are ordered from the
/// outermost form to the immediate parent. Type and parameter syntax and
/// guarded match clauses are excluded, while executable children are checked.
pub fn method_on_expression_diagnostic_in_context(
    node: &SExpr,
    ancestors: &[&SExpr],
) -> Option<Diagnostic> {
    forms::method_on_expression_diagnostic_in_context(node, ancestors)
}

/// DD-64 (arc15 slice02 follow-up B): the shared structural exemption — is `node`
/// a guarded `match` clause of `parent`? Both the compile walk and the lint rule
/// consult this before flagging the shape. See [`forms::is_match_clause`].
pub fn is_match_clause(node: &SExpr, parent: &SExpr) -> bool {
    forms::is_match_clause(node, parent)
}

pub fn classify_expr_strict(expr: &SExpr) -> Result<SurfaceForm, Diagnostic> {
    forms::classify_form_strict(expr)
}

pub fn classify_expr_kernel_only(expr: &SExpr) -> Result<SurfaceForm, Diagnostic> {
    forms::classify_form_kernel_only(expr)
}

/// Validate lexical suspension in expanded, resolved source.
pub fn validate_await_context(forms: &[SExpr]) -> Vec<Diagnostic> {
    await_context::validate(forms)
}
