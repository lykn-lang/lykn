pub mod func_check;
mod lexical_owners;
mod local_types;
pub mod maranget;
pub mod match_check;
mod match_subject;
pub mod pattern;
pub mod prelude;
pub mod scope;
mod type_names;
pub mod type_registry;

use crate::ast::sexpr::SExpr;
use crate::ast::surface::{ClassMemberForm, Pattern, SurfaceForm, ThreadingStep, TypeAnnotation};
use crate::binding::{BindingKind, binding_names_in_pattern};
use crate::diagnostics::{Diagnostic, Severity};
use crate::reader::source_loc::Span;
use lexical_owners::FunctionLocator;
use lexical_owners::{FieldLocator, LexicalOwners, ModuleBindingLocator, OwnerFacts};
use local_types::LocalTypes;
use scope::ScopeTracker;
use std::fmt;
pub(crate) use type_names::BuiltinDtsType;
use type_registry::TypeRegistry;

/// A surface program and the registry produced by successful semantic analysis.
///
/// The fields are private so emitters cannot accidentally combine forms with a
/// registry from another analysis run.
///
/// # Examples
///
/// ```
/// use lykn_lang::{analysis::analyze, classifier, emitter, reader, resolver};
///
/// let parsed = reader::read("(bind answer 42)")?;
/// let resolved = resolver::resolve(&parsed);
/// let forms = classifier::classify(&resolved).expect("source classifies");
/// let unit = analyze(forms).expect("source analyzes");
/// let kernel = emitter::emit(&unit, false)?;
/// assert!(!kernel.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Construction is intentionally restricted to [`analyze`].
/// This example supplies valid values for every field, so privacy is the only
/// reason the construction is rejected.
///
/// ```compile_fail,E0451
/// use lykn_lang::{analysis::{analyze, AnalyzedUnit}, ast::surface::SurfaceForm};
/// let original: AnalyzedUnit = analyze(Vec::<SurfaceForm>::new()).unwrap();
/// let _forged = AnalyzedUnit { forms: Vec::<SurfaceForm>::new(), ..original };
/// ```
#[derive(Debug)]
pub struct AnalyzedUnit {
    forms: Vec<SurfaceForm>,
    type_registry: TypeRegistry,
    local_types: LocalTypes,
    lexical_owners: OwnerFacts,
    diagnostics: Vec<Diagnostic>,
}

impl AnalyzedUnit {
    /// Returns the forms that were analyzed, in source order.
    pub fn forms(&self) -> &[SurfaceForm] {
        &self.forms
    }

    /// Returns the successful analysis diagnostics in original order.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub(crate) fn type_registry(&self) -> &TypeRegistry {
        &self.type_registry
    }

    pub(crate) fn declared_type_at(
        &self,
        source_ordinal: usize,
    ) -> Option<local_types::TypeDeclaration<'_>> {
        self.local_types
            .declaration_at_forms(&self.forms, source_ordinal)
    }

    pub(crate) fn captured_field_type_name(
        &self,
        source_ordinal: usize,
        constructor_index: usize,
        field_index: usize,
    ) -> Option<&str> {
        let owner = self.lexical_owners.field_owner(FieldLocator {
            source_ordinal,
            constructor_index,
            field_index,
        })?;
        self.local_types.owner_name(owner, &self.forms)
    }

    pub(crate) fn captured_function_type_name(
        &self,
        source_ordinal: usize,
        annotation: &str,
    ) -> Option<&str> {
        let owner = self
            .lexical_owners
            .function_owner(&FunctionLocator::root(source_ordinal), annotation)?;
        self.local_types.owner_name(owner, &self.forms)
    }

    pub(crate) fn captured_module_binding_type_name(
        &self,
        source_ordinal: usize,
        pair: usize,
    ) -> Option<&str> {
        let owner = self
            .lexical_owners
            .module_binding_owner(ModuleBindingLocator {
                source_ordinal,
                pair,
            })?;
        self.local_types.owner_name(owner, &self.forms)
    }
}

/// Diagnostics from an analysis run that did not produce an [`AnalyzedUnit`].
///
/// The diagnostic slice retains every original diagnostic, including warnings
/// and informational messages. Its display form renders errors in source
/// analysis order.
#[derive(Debug)]
pub struct AnalysisFailure {
    diagnostics: Vec<Diagnostic>,
}

impl AnalysisFailure {
    /// Returns all diagnostics from the failed analysis, in original order.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

impl fmt::Display for AnalysisFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for diagnostic in self
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Error)
        {
            if !first {
                writeln!(f)?;
            }
            write!(f, "{diagnostic}")?;
            first = false;
        }
        Ok(())
    }
}

impl std::error::Error for AnalysisFailure {}

/// Run all analysis passes and return an owned unit only when no errors occur.
///
/// The input vector is retained by the successful unit, so emitters consume
/// only forms paired with the registry generated from those same forms.
///
/// # Errors
///
/// Returns every diagnostic if one or more errors were found; otherwise
/// warnings and informational diagnostics are retained by the returned unit.
///
/// ```compile_fail
/// use lykn_lang::{analysis::type_registry::TypeRegistry, ast::surface::SurfaceForm, emitter};
/// # let forms: Vec<SurfaceForm> = Vec::new();
/// let registry = TypeRegistry::default();
/// let _ = emitter::emit(&forms, &registry, false);
/// ```
pub fn analyze(forms: Vec<SurfaceForm>) -> Result<AnalyzedUnit, AnalysisFailure> {
    let mut collected = collect_analysis_inputs(&forms);
    let mut match_observations = match_subject::observe_forms(&forms, &collected)
        .into_iter()
        .peekable();
    let mut lexical_owners = LexicalOwners::new(collected.forward_owners);

    // Phase 2: Checks + scope tracking
    for (source_ordinal, form) in forms.iter().enumerate() {
        lexical_owners.observe_form(&forms, source_ordinal, form, &collected.local_types);
        let mut proved_direct_root = false;
        while match_observations
            .peek()
            .is_some_and(|observation| observation.root_ordinal == source_ordinal)
        {
            let Some(mut observation) = match_observations.next() else {
                break;
            };
            if matches!(
                observation.proof,
                match_subject::SubjectProof::Proven { .. }
            ) {
                proved_direct_root |= observation.path.is_empty();
                collected
                    .diagnostics
                    .append(&mut observation.pending_diagnostics);
            }
            if let Some(diagnostic) = observation.explicit_any_diagnostic.take() {
                collected.diagnostics.push(diagnostic);
            }
        }
        if !proved_direct_root {
            collected.diagnostics.extend(form.check(
                &collected.registry,
                &collected.local_types,
                &forms,
            ));
        }
        form.track_scope(&mut collected.scope);
    }

    for name in exported_runtime_names(&forms) {
        collected.scope.mark_exported(&name);
    }

    collected
        .diagnostics
        .extend(collected.scope.collect_diagnostics());

    if collected
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        return Err(AnalysisFailure {
            diagnostics: collected.diagnostics,
        });
    }

    Ok(AnalyzedUnit {
        forms,
        type_registry: collected.registry,
        local_types: collected.local_types,
        lexical_owners: lexical_owners.finish(),
        diagnostics: collected.diagnostics,
    })
}

struct CollectedAnalysisInputs {
    registry: TypeRegistry,
    scope: ScopeTracker,
    diagnostics: Vec<Diagnostic>,
    local_types: LocalTypes,
    forward_owners: std::collections::HashMap<String, local_types::OwnerRef>,
}

fn collect_analysis_inputs(forms: &[SurfaceForm]) -> CollectedAnalysisInputs {
    let mut registry = TypeRegistry::default();
    let mut scope = ScopeTracker::new();
    let mut diagnostics = Vec::new();
    let mut local_types = LocalTypes::default();
    let mut forward_owners = std::collections::HashMap::new();

    // Phase 1: Collection
    prelude::register_prelude_types(&mut registry);
    for (source_ordinal, form) in forms.iter().enumerate() {
        if let Some(declaration) = local_types::direct_type(form) {
            match local_types.register(declaration, source_ordinal) {
                Ok(()) => {
                    if let Some(owner) = local_types.owner_at(source_ordinal) {
                        forward_owners.insert(declaration.name.to_string(), owner);
                    }
                    let type_def = local_types
                        .type_def_at(forms, source_ordinal)
                        .expect("a just-registered type resolves in its owning forms");
                    let cases = local_types.cases_at(source_ordinal);
                    if let Err(diagnostic) =
                        registry.register_type_with_local_cases(type_def, cases)
                    {
                        diagnostics.push(diagnostic);
                    }
                }
                Err(mut type_diagnostics) => diagnostics.append(&mut type_diagnostics),
            }
            for constructor in declaration.constructors {
                scope.introduce(&constructor.name, constructor.name_span, false, true);
            }
            if !declaration.inline_export {
                scope.introduce(declaration.name, declaration.name_span, false, false);
            }
        }
    }

    CollectedAnalysisInputs {
        registry,
        scope,
        diagnostics,
        local_types,
        forward_owners,
    }
}

// ---------------------------------------------------------------------------
// Analyze trait — per-form analysis dispatch (DD-20)
// ---------------------------------------------------------------------------

/// Trait for static analysis of surface forms.
///
/// Each phase of analysis is a separate method with a default no-op
/// implementation. Forms that participate in a phase override the
/// relevant method.
trait Analyze {
    /// Phase 2: Run semantic checks (exhaustiveness, overlap, etc.).
    fn check(
        &self,
        _registry: &TypeRegistry,
        _local_types: &LocalTypes,
        _forms: &[SurfaceForm],
    ) -> Vec<Diagnostic> {
        vec![]
    }

    /// Phase 2: Track scope introductions and references.
    fn track_scope(&self, _scope: &mut ScopeTracker) {}
}

impl Analyze for SurfaceForm {
    fn check(
        &self,
        registry: &TypeRegistry,
        local_types: &LocalTypes,
        forms: &[SurfaceForm],
    ) -> Vec<Diagnostic> {
        match self {
            SurfaceForm::Match { .. } => {
                match_check::check_match_with_local_types(self, registry, local_types, forms)
            }
            SurfaceForm::Func { clauses, .. } if clauses.len() > 1 => {
                func_check::check_func_overlap(self, registry)
            }
            SurfaceForm::Bind {
                name,
                type_ann: Some(ann),
                value,
                span,
            } => check_bind_literal_type(name, ann, value, *span),
            SurfaceForm::BindGroup { bindings, .. } => bindings
                .iter()
                .filter_map(|binding| {
                    binding.type_ann.as_ref().map(|ann| {
                        check_bind_literal_type(&binding.name, ann, &binding.value, binding.span)
                    })
                })
                .flatten()
                .collect(),
            SurfaceForm::Let { bindings, .. } => bindings
                .iter()
                .filter_map(|binding| {
                    binding.type_ann.as_ref().map(|ann| {
                        check_bind_literal_type(&binding.name, ann, &binding.value, binding.span)
                    })
                })
                .flatten()
                .collect(),
            _ => vec![],
        }
    }

    fn track_scope(&self, scope: &mut ScopeTracker) {
        match self {
            SurfaceForm::Bind {
                name, value, span, ..
            } => {
                // Walk the value expression first so references to earlier
                // bindings are recorded before we introduce this one.
                track_references_in_expr(value, scope);
                if let Some(atom) = name.as_atom().filter(|name| *name != "_") {
                    scope.introduce(atom, *span, false, false);
                }
            }
            SurfaceForm::BindGroup { bindings, .. } => {
                for binding in bindings {
                    track_references_in_expr(&binding.value, scope);
                    for site in binding_names_in_pattern(&binding.name, BindingKind::Bind) {
                        scope.introduce(&site.name, site.span, false, false);
                    }
                }
            }
            SurfaceForm::Let { bindings, body, .. } => {
                scope.enter_scope();
                for binding in bindings {
                    track_references_in_expr(&binding.value, scope);
                    for site in binding_names_in_pattern(&binding.name, BindingKind::Bind) {
                        scope.introduce(&site.name, site.span, false, false);
                    }
                }
                for expr in body {
                    track_references_in_expr(expr, scope);
                }
                scope.exit_scope();
            }
            SurfaceForm::Exports { names, .. } => {
                for name in names {
                    if let Some(atom) = name.as_atom() {
                        scope.reference(atom, name.span());
                    }
                }
            }
            SurfaceForm::Func {
                name,
                name_span,
                clauses,
                ..
            } => {
                scope.introduce(name, *name_span, false, false);
                for clause in clauses {
                    scope.enter_scope();
                    for param in &clause.args {
                        for tp in param.typed_params() {
                            if tp.name != "_" {
                                scope.introduce(&tp.name, tp.name_span, false, false);
                            }
                        }
                    }
                    // Walk the body so references to params (and outer
                    // bindings) are recorded inside this scope.
                    for expr in &clause.body {
                        track_references_in_expr(expr, scope);
                    }
                    if let Some(pre) = &clause.pre {
                        track_references_in_expr(pre, scope);
                    }
                    if let Some(post) = &clause.post {
                        track_references_in_expr(post, scope);
                    }
                    scope.exit_scope();
                }
            }
            SurfaceForm::Match {
                target, clauses, ..
            } => {
                track_references_in_expr(target, scope);
                for clause in clauses {
                    scope.enter_scope();
                    introduce_pattern_bindings(&clause.pattern, scope);
                    if let Some(guard) = &clause.guard {
                        track_references_in_expr(guard, scope);
                    }
                    for expr in &clause.body {
                        track_references_in_expr(expr, scope);
                    }
                    scope.exit_scope();
                }
            }
            SurfaceForm::Cond { clauses, .. } => {
                for clause in clauses {
                    if let Some(test) = &clause.test {
                        track_references_in_expr(test, scope);
                    }
                    track_references_in_expr(&clause.result, scope);
                }
            }
            SurfaceForm::Genfunc {
                name,
                name_span,
                clauses,
                ..
            } => {
                scope.introduce(name, *name_span, false, false);
                for clause in clauses {
                    scope.enter_scope();
                    for param in &clause.args {
                        for tp in param.typed_params() {
                            if tp.name != "_" {
                                scope.introduce(&tp.name, tp.name_span, false, false);
                            }
                        }
                    }
                    for expr in &clause.body {
                        track_references_in_expr(expr, scope);
                    }
                    if let Some(pre) = &clause.pre {
                        track_references_in_expr(pre, scope);
                    }
                    if let Some(post) = &clause.post {
                        track_references_in_expr(post, scope);
                    }
                    scope.exit_scope();
                }
            }
            SurfaceForm::Genfn { params, body, .. } => {
                scope.enter_scope();
                for param in params {
                    for tp in param.typed_params() {
                        if tp.name != "_" {
                            scope.introduce(&tp.name, tp.name_span, false, false);
                        }
                    }
                }
                for expr in body {
                    track_references_in_expr(expr, scope);
                }
                scope.exit_scope();
            }
            SurfaceForm::Fn { params, body, .. } | SurfaceForm::Lambda { params, body, .. } => {
                scope.enter_scope();
                for param in params {
                    for tp in param.typed_params() {
                        if tp.name != "_" {
                            scope.introduce(&tp.name, tp.name_span, false, false);
                        }
                    }
                }
                for expr in body {
                    track_references_in_expr(expr, scope);
                }
                scope.exit_scope();
            }
            SurfaceForm::FunctionCall { head, args, .. } => {
                track_call_head(head, scope);
                for arg in args {
                    track_references_in_expr(arg, scope);
                }
            }
            SurfaceForm::KernelPassthrough { raw, .. } => match raw {
                SExpr::Atom(_) => track_references_in_expr(raw, scope),
                SExpr::List { values, .. }
                    if values.first().and_then(SExpr::as_form_head) == Some("get") =>
                {
                    for operand in values.iter().skip(1).take(2) {
                        track_references_in_expr(operand, scope);
                    }
                }
                _ => {}
            },
            SurfaceForm::IfLet {
                expr,
                pattern,
                then_body,
                else_body,
                ..
            } => {
                track_references_in_expr(expr, scope);
                scope.enter_scope();
                introduce_pattern_bindings(pattern, scope);
                track_references_in_expr(then_body, scope);
                scope.exit_scope();
                if let Some(eb) = else_body {
                    track_references_in_expr(eb, scope);
                }
            }
            SurfaceForm::WhenLet {
                expr,
                pattern,
                body,
                ..
            } => {
                track_references_in_expr(expr, scope);
                scope.enter_scope();
                introduce_pattern_bindings(pattern, scope);
                for e in body {
                    track_references_in_expr(e, scope);
                }
                scope.exit_scope();
            }
            SurfaceForm::Express { target, .. } => {
                track_references_in_expr(target, scope);
            }
            SurfaceForm::Cell { value, .. } => {
                track_references_in_expr(value, scope);
            }
            SurfaceForm::Swap {
                target,
                func,
                extra_args,
                ..
            } => {
                track_references_in_expr(target, scope);
                track_references_in_expr(func, scope);
                for arg in extra_args {
                    track_references_in_expr(arg, scope);
                }
            }
            SurfaceForm::Reset { target, value, .. } | SurfaceForm::Set { target, value, .. } => {
                track_references_in_expr(target, scope);
                track_references_in_expr(value, scope);
            }
            SurfaceForm::SetSymbol {
                obj, key, value, ..
            } => {
                track_references_in_expr(obj, scope);
                track_references_in_expr(key, scope);
                track_references_in_expr(value, scope);
            }
            SurfaceForm::ThreadFirst { initial, steps, .. }
            | SurfaceForm::ThreadLast { initial, steps, .. }
            | SurfaceForm::SomeThreadFirst { initial, steps, .. }
            | SurfaceForm::SomeThreadLast { initial, steps, .. } => {
                track_references_in_expr(initial, scope);
                for step in steps {
                    match step {
                        ThreadingStep::Bare(e) => track_references_in_expr(e, scope),
                        ThreadingStep::Call(exprs) => {
                            for e in exprs {
                                track_references_in_expr(e, scope);
                            }
                        }
                    }
                }
            }
            SurfaceForm::Obj { pairs, .. } => {
                for (_, expr) in pairs {
                    track_references_in_expr(expr, scope);
                }
            }
            SurfaceForm::Conj { arr, value, .. } => {
                track_references_in_expr(arr, scope);
                track_references_in_expr(value, scope);
            }
            SurfaceForm::Assoc { obj, pairs, .. } => {
                track_references_in_expr(obj, scope);
                for (_, expr) in pairs {
                    track_references_in_expr(expr, scope);
                }
            }
            SurfaceForm::Dissoc { obj, .. } => {
                track_references_in_expr(obj, scope);
            }
            SurfaceForm::Eq { args, .. }
            | SurfaceForm::And { args, .. }
            | SurfaceForm::Or { args, .. } => {
                for arg in args {
                    track_references_in_expr(arg, scope);
                }
            }
            SurfaceForm::NotEq { left, right, .. } => {
                track_references_in_expr(left, scope);
                track_references_in_expr(right, scope);
            }
            SurfaceForm::Not { operand, .. } => {
                track_references_in_expr(operand, scope);
            }
            SurfaceForm::Class { name, members, .. } => {
                track_references_in_expr(name, scope);
                track_class_member_scopes(members, scope);
            }
            SurfaceForm::ClassExpr { members, .. } => {
                track_class_member_scopes(members, scope);
            }
            // Type, MacroDef, ImportMacros — no user
            // references to track beyond what `collect` already handles.
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

fn exported_runtime_names(forms: &[SurfaceForm]) -> Vec<String> {
    let mut names = Vec::new();
    for form in forms {
        match form {
            SurfaceForm::Exports {
                names: export_names,
                ..
            } => {
                names.extend(
                    export_names
                        .iter()
                        .filter_map(|name| name.as_atom().map(str::to_string)),
                );
            }
            SurfaceForm::Export { inner, .. } => collect_inline_export_names(inner, &mut names),
            _ => {}
        }
    }
    names
}

fn collect_inline_export_names(form: &SurfaceForm, out: &mut Vec<String>) {
    match form {
        SurfaceForm::Bind { name, .. } => {
            if let Some(atom) = name.as_atom() {
                out.push(atom.to_string());
            }
        }
        SurfaceForm::BindGroup { bindings, .. } => {
            for binding in bindings {
                if let Some(atom) = binding.name.as_atom() {
                    out.push(atom.to_string());
                }
            }
        }
        SurfaceForm::Func { name, .. } | SurfaceForm::Genfunc { name, .. } => {
            out.push(name.clone())
        }
        SurfaceForm::Type { constructors, .. } => {
            out.extend(constructors.iter().map(|ctor| ctor.name.clone()));
        }
        SurfaceForm::Class { name, .. } => {
            if let Some(atom) = name.as_atom() {
                out.push(atom.to_string());
            }
        }
        _ => {}
    }
}

/// Check whether a `bind` form's literal value is compatible with its type
/// annotation. Returns a diagnostic error when there is a mismatch.
fn check_bind_literal_type(
    name: &SExpr,
    ann: &TypeAnnotation,
    value: &SExpr,
    span: Span,
) -> Vec<Diagnostic> {
    // :any matches everything
    if ann.name == "any" {
        return vec![];
    }

    let lit_type = match literal_js_type(value) {
        Some(t) => t,
        None => return vec![], // not a literal — nothing to check statically
    };

    // Special case: NaN is typeof "number" in JS, but it should fail :number
    let is_nan = value.as_atom() == Some("NaN");

    let compatible = if is_nan {
        // NaN fails :number (and every other type annotation)
        false
    } else {
        lit_type == ann.name
    };

    if compatible {
        vec![]
    } else {
        let binding_name = name.as_atom().unwrap_or("<expr>");
        vec![Diagnostic {
            severity: Severity::Error,
            message: format!(
                "bind '{}': type annotation :{} is incompatible with {} literal",
                binding_name, ann.name, lit_type,
            ),
            span,
            suggestion: Some(format!(
                "change the type annotation to :{} or use a different value",
                lit_type,
            )),
        }]
    }
}

/// Return the JS type name for literal S-expressions.
///
/// Returns `None` for non-literal expressions (function calls, atoms that
/// aren't boolean/null/NaN, etc.).
fn literal_js_type(expr: &SExpr) -> Option<&'static str> {
    match expr {
        SExpr::Number { .. } => Some("number"),
        SExpr::String { .. } => Some("string"),
        SExpr::Bool { .. } => Some("boolean"),
        SExpr::Null { .. } => Some("null"),
        a @ SExpr::Atom { .. } => match a.as_atom().unwrap() {
            "true" | "false" => Some("boolean"),
            "null" => Some("null"),
            "NaN" => Some("number"),
            _ => None,
        },
        SExpr::List { values, .. } => {
            let head = values.first().and_then(|v| v.as_atom())?;
            match head {
                "array" => Some("array"),
                "obj" | "object" => Some("object"),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Introduce all binding names from a pattern into the current scope.
fn introduce_pattern_bindings(pat: &Pattern, scope: &mut ScopeTracker) {
    match pat {
        Pattern::Binding { name, span } => {
            scope.introduce(name, *span, false, false);
        }
        Pattern::Constructor { bindings, .. } => {
            for b in bindings {
                introduce_pattern_bindings(b, scope);
            }
        }
        Pattern::Obj { pairs, .. } => {
            for (_, p) in pairs {
                introduce_pattern_bindings(p, scope);
            }
        }
        _ => {}
    }
}

/// Track scope for classified class members.
///
/// For each method body, enters a new scope, walks the classified body forms,
/// then exits the scope.
fn track_class_member_scopes(members: &[ClassMemberForm], scope: &mut ScopeTracker) {
    for member in members {
        match member {
            ClassMemberForm::Method { prefix, body, .. } => {
                for expr in prefix {
                    track_references_in_expr(expr, scope);
                }
                scope.enter_scope();
                for expr in body {
                    track_references_in_expr(expr, scope);
                }
                scope.exit_scope();
            }
            ClassMemberForm::Field { prefix, init, .. } => {
                for expr in prefix {
                    track_references_in_expr(expr, scope);
                }
                if let Some(init_expr) = init {
                    track_references_in_expr(init_expr, scope);
                }
            }
            ClassMemberForm::Raw(raw) => {
                track_references_in_expr(raw, scope);
            }
        }
    }
}

/// A member chain reads its receiver. The remaining segments name properties.
fn track_atom_reference(value: &str, span: Span, scope: &mut ScopeTracker) {
    let receiver = value
        .split_once(':')
        .map_or(value, |(receiver, _)| receiver);
    scope.reference(receiver, span);
}

/// Namespace forms are syntax only when dispatch resolves them as forms.
/// Unknown js: heads fall through to an ordinary member call.
fn track_call_head(head: &SExpr, scope: &mut ScopeTracker) {
    if let Some(name) = head.as_form_head()
        && (matches!(
            name,
            "js:call" | "js:bind" | "js:eval" | "js:eq" | "js:typeof"
        ) || name.starts_with("kernel:"))
    {
        return;
    }
    track_references_in_expr(head, scope);
}

/// Walk expression reads using the same resolution-aware head dispatch as
/// emission. Structural top-level kernel forms are handled separately.
fn track_references_in_expr(expr: &SExpr, scope: &mut ScopeTracker) {
    match expr {
        a @ SExpr::Atom { .. } => {
            let (value, span) = a.atom_parts().unwrap();
            track_atom_reference(value, span, scope);
        }
        SExpr::List { values, .. } => {
            if let Some(head) = values.first() {
                track_call_head(head, scope);
            }
            for v in values.iter().skip(1) {
                track_references_in_expr(v, scope);
            }
        }
        SExpr::Cons { car, cdr, .. } => {
            track_references_in_expr(car, scope);
            track_references_in_expr(cdr, scope);
        }
        // Keywords, strings, numbers, bools, null — no references.
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::sexpr::SExpr;
    use crate::ast::surface::{
        BindBinding, Constructor, FuncClause, MatchClause, ParamShape, Pattern, SurfaceForm,
        TypeAnnotation, TypedParam,
    };
    use crate::reader::source_loc::Span;

    fn span() -> Span {
        Span::default()
    }

    fn reference_diagnostics(source: &str) -> Vec<(String, u32, u32)> {
        let parsed = crate::reader::read(source).expect("source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("source classifies");
        let unit = analyze(forms).expect("source analyzes");
        let mut diagnostics: Vec<_> = unit
            .diagnostics()
            .iter()
            .map(|diagnostic| {
                (
                    diagnostic.message.clone(),
                    diagnostic.span.start.line,
                    diagnostic.span.start.column,
                )
            })
            .collect();
        diagnostics.sort();
        diagnostics
    }

    #[test]
    fn member_reference_reads_only_receiver_and_computed_keys() {
        for expression in [
            "person:name",
            "(console:log person:profile:name)",
            "(person:describe)",
            "(get person :name)",
            "(get person \"name\")",
            "(some-> person (get :name))",
            "(console:log (get person :name))",
        ] {
            let source = format!("(bind person (obj :name \"Ada\"))\n(bind name 1)\n{expression}");
            assert_eq!(
                reference_diagnostics(&source),
                vec![("unused binding 'name'".into(), 2, 1)],
                "{expression}"
            );
        }
        assert!(
            reference_diagnostics("(bind person (obj))\n(bind key \"name\")\n(get person key)")
                .is_empty()
        );
        assert!(
            reference_diagnostics(
                "(bind person (obj))\n(bind key \"name\")\n(console:log (get person key))"
            )
            .is_empty()
        );
    }

    #[test]
    fn member_reference_respects_nearest_scope_and_namespace_heads() {
        let diagnostics = reference_diagnostics(
            "(bind person (obj))\n(func describe :args (:object person) :body person:name)\n(console:log (describe (obj)))",
        );
        assert_eq!(
            diagnostics,
            vec![
                ("binding 'person' shadows an outer binding".into(), 2, 31),
                ("unused binding 'person'".into(), 1, 1),
            ]
        );
        let diagnostics = reference_diagnostics(
            "(bind person (obj))\n(let (person (obj :name \"Ada\")) person:name)",
        );
        assert_eq!(
            diagnostics,
            vec![
                ("binding 'person' shadows an outer binding".into(), 2, 7),
                ("unused binding 'person'".into(), 1, 1),
            ]
        );
        let diagnostics = reference_diagnostics("(bind js 1)\n(console:log (js:typeof 1))");
        assert_eq!(diagnostics, vec![("unused binding 'js'".into(), 1, 1)]);
        for expression in ["js:field", "(js:method)"] {
            assert!(
                reference_diagnostics(&format!("(bind js (obj))\n{expression}")).is_empty(),
                "{expression}"
            );
        }
        assert!(
            reference_diagnostics("(bind js (obj))\n(console:log (js:call js:method))").is_empty()
        );
    }

    // --- Cross-form reference tracking tests ---

    #[test]
    fn test_bind_then_function_call_no_unused_warning() {
        // (bind greeting "hello")
        // (console:log greeting)
        let forms = vec![
            SurfaceForm::Bind {
                name: SExpr::atom("greeting", span()),
                type_ann: None,
                value: SExpr::String {
                    value: "hello".into(),
                    span: span(),
                },
                span: span(),
            },
            SurfaceForm::FunctionCall {
                head: SExpr::atom("console:log", span()),
                args: vec![SExpr::atom("greeting", span())],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("analysis succeeds");
        let unused: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.message.contains("unused"))
            .collect();
        assert!(
            unused.is_empty(),
            "expected no unused warnings, got: {unused:?}"
        );
    }

    #[test]
    fn test_bind_without_reference_warns_unused() {
        // (bind x 1) — with no reference anywhere
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: None,
            value: SExpr::Number {
                value: 1.0,
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("analysis succeeds");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'x'")),
            "expected unused warning for 'x'"
        );
    }

    #[test]
    fn test_func_params_referenced_in_body_no_unused_warning() {
        // (func add :args (:number a :number b) :returns :number :body (+ a b))
        // (console:log (add 1 2))
        let forms = vec![
            SurfaceForm::Func {
                name: "add".into(),
                name_span: span(),
                clauses: vec![FuncClause {
                    args: vec![
                        ParamShape::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: "number".into(),
                                span: span(),
                            },
                            name: "a".into(),
                            name_span: span(),
                            default_value: None,
                            is_rest: false,
                        }),
                        ParamShape::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: "number".into(),
                                span: span(),
                            },
                            name: "b".into(),
                            name_span: span(),
                            default_value: None,
                            is_rest: false,
                        }),
                    ],
                    returns: Some(TypeAnnotation {
                        name: "number".into(),
                        span: span(),
                    }),
                    pre: None,
                    post: None,
                    body: vec![SExpr::List {
                        values: vec![
                            SExpr::atom("+", span()),
                            SExpr::atom("a", span()),
                            SExpr::atom("b", span()),
                        ],
                        span: span(),
                    }],
                    span: span(),
                }],
                span: span(),
            },
            SurfaceForm::FunctionCall {
                head: SExpr::atom("console:log", span()),
                args: vec![SExpr::List {
                    values: vec![
                        SExpr::atom("add", span()),
                        SExpr::Number {
                            value: 1.0,
                            span: span(),
                        },
                        SExpr::Number {
                            value: 2.0,
                            span: span(),
                        },
                    ],
                    span: span(),
                }],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("analysis succeeds");
        let unused: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.message.contains("unused"))
            .collect();
        assert!(
            unused.is_empty(),
            "expected no unused warnings, got: {unused:?}"
        );
    }

    #[test]
    fn test_func_unused_param_still_warns() {
        // A function where param 'b' is never referenced in the body
        let forms = vec![
            SurfaceForm::Func {
                name: "f".into(),
                name_span: span(),
                clauses: vec![FuncClause {
                    args: vec![
                        ParamShape::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: "number".into(),
                                span: span(),
                            },
                            name: "a".into(),
                            name_span: span(),
                            default_value: None,
                            is_rest: false,
                        }),
                        ParamShape::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: "number".into(),
                                span: span(),
                            },
                            name: "b".into(),
                            name_span: span(),
                            default_value: None,
                            is_rest: false,
                        }),
                    ],
                    returns: None,
                    pre: None,
                    post: None,
                    body: vec![SExpr::atom("a", span())],
                    span: span(),
                }],
                span: span(),
            },
            SurfaceForm::FunctionCall {
                head: SExpr::atom("f", span()),
                args: vec![SExpr::Number {
                    value: 1.0,
                    span: span(),
                }],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("analysis succeeds");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'b'")),
            "expected unused warning for 'b'"
        );
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'a'")),
            "should NOT warn about 'a'"
        );
    }

    // --- Original tests ---

    #[test]
    fn test_analyze_empty_forms() {
        let result = analyze(Vec::new()).expect("empty analysis succeeds");
        assert!(result.diagnostics().is_empty());
        // Prelude types should be registered
        assert!(result.type_registry().lookup_type("Option").is_some());
        assert!(result.type_registry().lookup_type("Result").is_some());
    }

    #[test]
    fn test_analyze_registers_user_type() {
        let forms = vec![SurfaceForm::Type {
            name: "Color".into(),
            name_span: span(),
            constructors: vec![
                Constructor {
                    name: "Red".into(),
                    name_span: span(),
                    fields: vec![],
                    span: span(),
                },
                Constructor {
                    name: "Green".into(),
                    name_span: span(),
                    fields: vec![],
                    span: span(),
                },
                Constructor {
                    name: "Blue".into(),
                    name_span: span(),
                    fields: vec![],
                    span: span(),
                },
            ],
            span: span(),
        }];
        let result = analyze(forms).expect("type analysis succeeds");
        assert!(result.type_registry().lookup_type("Color").is_some());
        assert!(result.type_registry().lookup_constructor("Red").is_some());
    }

    #[test]
    fn test_analyze_detects_non_exhaustive_match() {
        // Register Option type via prelude, then match only Some
        let forms = vec![SurfaceForm::Match {
            target: SExpr::atom("x", span()),
            clauses: vec![MatchClause {
                pattern: Pattern::Constructor {
                    name: "Some".into(),
                    name_span: span(),
                    bindings: vec![Pattern::Wildcard(span())],
                    span: span(),
                },
                guard: None,
                body: vec![SExpr::atom("1", span())],
                span: span(),
            }],
            span: span(),
        }];
        let result = analyze(forms).expect_err("non-exhaustive match fails");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("None"))
        );
    }

    // --- Bind literal type mismatch tests ---

    #[test]
    fn test_bind_number_literal_matches_number_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
            }),
            value: SExpr::Number {
                value: 42.0,
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("matching literal succeeds");
        let errors: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(
            errors.is_empty(),
            "matching literal should not error: {errors:?}"
        );
    }

    #[test]
    fn test_bind_string_literal_mismatches_number_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
            }),
            value: SExpr::String {
                value: "hello".into(),
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect_err("mismatch should produce an error");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("bind 'x'")
                    && d.message.contains(":number")
                    && d.message.contains("string")),
            "error message should mention bind name, annotation, and literal type"
        );
    }

    #[test]
    fn test_scoped_let_string_literal_mismatches_number_annotation() {
        let forms = vec![SurfaceForm::Let {
            bindings: vec![BindBinding {
                name: SExpr::atom("n", span()),
                type_ann: Some(TypeAnnotation {
                    name: "number".into(),
                    span: span(),
                }),
                value: SExpr::String {
                    value: "wrong".into(),
                    span: span(),
                },
                span: span(),
            }],
            body: vec![SExpr::atom("n", span())],
            span: span(),
        }];
        let result = analyze(forms).expect_err("mismatched scoped-let literal fails");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("bind 'n'")
                    && d.message.contains(":number")
                    && d.message.contains("string")),
            "error should name the binding, annotation, and literal type"
        );
    }

    #[test]
    fn test_bind_any_annotation_accepts_any_literal() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "any".into(),
                span: span(),
            }),
            value: SExpr::String {
                value: "hello".into(),
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("any annotation accepts literal");
        let errors: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(
            errors.is_empty(),
            ":any should accept any literal: {errors:?}"
        );
    }

    #[test]
    fn test_bind_nan_fails_number_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
            }),
            value: SExpr::atom("NaN", span()),
            span: span(),
        }];
        let result = analyze(forms).expect_err("NaN should fail :number annotation");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.severity == Severity::Error)
        );
    }

    #[test]
    fn test_bind_non_literal_no_static_check() {
        // (bind :number x (compute)) — non-literal, no static error
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
            }),
            value: SExpr::List {
                values: vec![SExpr::atom("compute", span())],
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("non-literal bind is not statically checked");
        let errors: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(
            errors.is_empty(),
            "non-literal should not produce static error: {errors:?}"
        );
    }

    #[test]
    fn test_bind_null_fails_number_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("y", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
            }),
            value: SExpr::Null { span: span() },
            span: span(),
        }];
        let result = analyze(forms).expect_err("null should fail :number annotation");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.severity == Severity::Error)
        );
    }

    // --- Scope tracking for additional form variants ---

    fn atom(name: &str) -> SExpr {
        SExpr::atom(name, span())
    }

    fn num(n: f64) -> SExpr {
        SExpr::Number {
            value: n,
            span: span(),
        }
    }

    fn simple_tp(name: &str) -> ParamShape {
        ParamShape::Simple(TypedParam {
            type_ann: TypeAnnotation {
                name: "number".into(),
                span: span(),
            },
            name: name.into(),
            name_span: span(),
            default_value: None,
            is_rest: false,
        })
    }

    #[test]
    fn test_fn_params_tracked_in_scope() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("result"),
                type_ann: None,
                value: SExpr::List {
                    values: vec![],
                    span: span(),
                },
                span: span(),
            },
            SurfaceForm::Fn {
                params: vec![simple_tp("x")],
                body: vec![atom("x")],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("fn analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'x'")),
            "fn param 'x' is used in body"
        );
    }

    #[test]
    fn test_cell_express_swap_reset_track_references() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("c"),
                type_ann: None,
                value: num(0.0),
                span: span(),
            },
            SurfaceForm::Cell {
                value: atom("c"),
                span: span(),
            },
        ];
        let result = analyze(forms).expect("cell analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'c'")),
            "'c' is referenced in cell"
        );
    }

    #[test]
    fn test_obj_tracks_value_references() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("v"),
                type_ann: None,
                value: num(1.0),
                span: span(),
            },
            SurfaceForm::Obj {
                pairs: vec![("key".into(), atom("v"))],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("object analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'v'")),
            "'v' is referenced in obj"
        );
    }

    #[test]
    fn test_eq_tracks_references() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("a"),
                type_ann: None,
                value: num(1.0),
                span: span(),
            },
            SurfaceForm::Bind {
                name: atom("b"),
                type_ann: None,
                value: num(2.0),
                span: span(),
            },
            SurfaceForm::Eq {
                args: vec![atom("a"), atom("b")],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("threading analysis succeeds");
        let unused: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.message.contains("unused"))
            .collect();
        assert!(unused.is_empty(), "a and b are used in eq: {unused:?}");
    }

    #[test]
    fn test_threading_tracks_references() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("x"),
                type_ann: None,
                value: num(5.0),
                span: span(),
            },
            SurfaceForm::ThreadFirst {
                initial: atom("x"),
                steps: vec![ThreadingStep::Call(vec![atom("+"), num(3.0)])],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("scope analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'x'")),
            "'x' is referenced in thread-first"
        );
    }

    #[test]
    fn test_if_let_introduces_pattern_bindings() {
        let forms = vec![SurfaceForm::IfLet {
            pattern: Pattern::Binding {
                name: "val".into(),
                span: span(),
            },
            expr: atom("something"),
            then_body: atom("val"),
            else_body: None,
            span: span(),
        }];
        let result = analyze(forms).expect("if-let analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'val'")),
            "'val' is used in then_body"
        );
    }

    #[test]
    fn test_bind_bool_matches_boolean_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("flag", span()),
            type_ann: Some(TypeAnnotation {
                name: "boolean".into(),
                span: span(),
            }),
            value: SExpr::Bool {
                value: true,
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("boolean bind analysis succeeds");
        let errors: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "bool should match :boolean: {errors:?}");
    }

    #[test]
    fn analysis_failure_retains_errors_warnings_spans_and_suggestions() {
        let parsed =
            crate::reader::read("(bind :number age \"wrong\")").expect("mismatch source reads");
        let expected_span = parsed[0].span();
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("mismatch source classifies");

        let failure = analyze(forms).expect_err("literal mismatch must fail analysis");
        let diagnostics = failure.diagnostics();
        let error = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.severity == Severity::Error)
            .expect("failure retains error diagnostic");
        assert_eq!(error.span, expected_span);
        assert!(error.message.contains("age"));
        assert_eq!(
            error.suggestion.as_deref(),
            Some("change the type annotation to :string or use a different value")
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.severity == Severity::Warning)
        );
        assert!(
            failure
                .to_string()
                .contains("suggestion: change the type annotation")
        );
        assert!(!failure.to_string().contains("warning:"));
    }

    #[test]
    fn successful_analysis_retains_non_error_diagnostics_and_owned_forms() {
        let parsed = crate::reader::read("(bind unused 1)").expect("source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("source classifies");
        let unit = analyze(forms).expect("unused binding is a warning");

        assert_eq!(unit.forms().len(), 1);
        assert!(
            unit.diagnostics()
                .iter()
                .any(|diagnostic| diagnostic.severity == Severity::Warning)
        );
        assert!(
            unit.diagnostics()
                .iter()
                .all(|diagnostic| diagnostic.severity != Severity::Error)
        );
    }
}
