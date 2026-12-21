//! Bounded checking for direct local generic ADT construction.
//!
//! This slice intentionally proves only primitive constructor payloads and
//! explicit top-level typed-bind contexts. Runtime owner identity remains in
//! `LocalTypes`; instantiated arguments exist only in this analysis module.

use crate::{
    ast::{
        sexpr::{NameRes, SExpr},
        surface::{SurfaceForm, TypeAnnotation, TypeReference},
    },
    diagnostics::{Diagnostic, Severity},
    reader::source_loc::Span,
};

use super::{
    LexicalOwners,
    local_types::{DeclarationId, GenericTypeOwner, LocalTypes, OwnerRef, ResolvedType},
    type_names::BuiltinDtsType,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum TypeTerm {
    Builtin(BuiltinDtsType),
    Nominal(DeclarationId),
    Parameter {
        owner: DeclarationId,
        slot: usize,
    },
    Application {
        owner: DeclarationId,
        arguments: Vec<TypeTerm>,
    },
    /// Inference-only result used until normal branch evidence can be joined.
    PartialApplication {
        owner: DeclarationId,
        arguments: Vec<Option<TypeTerm>>,
    },
}

/// Check generic constructor calls in the native L2 C1 envelope.
pub(super) fn check(
    forms: &[SurfaceForm],
    local_types: &LocalTypes,
    lexical_owners: &LexicalOwners,
) -> Vec<Diagnostic> {
    let mut checker = Checker {
        forms,
        local_types,
        lexical_owners,
        diagnostics: Vec::new(),
        facts: std::collections::HashMap::new(),
        signatures: std::collections::HashMap::new(),
    };
    checker.collect_callable_signatures();
    checker.check_callable_bodies();
    for form in forms {
        match form {
            SurfaceForm::Bind {
                name,
                type_ann,
                value,
                ..
            } => {
                checker.check_initializer(name, value, type_ann.as_ref());
            }
            SurfaceForm::BindGroup { bindings, .. } => {
                for binding in bindings {
                    checker.check_initializer(
                        &binding.name,
                        &binding.value,
                        binding.type_ann.as_ref(),
                    );
                }
            }
            SurfaceForm::Let { .. } => {
                // Local construction is intentionally a later checkpoint.
            }
            SurfaceForm::Express { target, .. } => {
                checker.check_expr(target, None);
                checker.facts.clear();
            }
            SurfaceForm::Cell { value, .. } => {
                checker.check_expr(value, None);
                checker.facts.clear();
            }
            SurfaceForm::Obj { pairs, .. } => {
                for (_, value) in pairs {
                    checker.check_expr(value, None);
                }
                checker.facts.clear();
            }
            SurfaceForm::FunctionCall { head, args, span } => {
                checker.check_direct_call(head, args, *span);
                checker.facts.clear();
            }
            SurfaceForm::Type { .. } => {}
            _ => {
                // Callable and nested control-flow boundaries are handled by
                // later L2 checkpoints. Keep their own source intact here.
                checker.facts.clear();
            }
        }
    }
    checker.diagnostics
}

struct Checker<'a> {
    forms: &'a [SurfaceForm],
    local_types: &'a LocalTypes,
    lexical_owners: &'a LexicalOwners,
    diagnostics: Vec<Diagnostic>,
    facts: std::collections::HashMap<String, TypeTerm>,
    signatures: std::collections::HashMap<String, CallableSignature>,
}

#[derive(Clone)]
struct CallableSignature {
    arguments: Vec<Option<TypeTerm>>,
    returns: Option<TypeTerm>,
}

impl Checker<'_> {
    fn collect_callable_signatures(&mut self) {
        let mut candidates = Vec::new();
        for form in self.forms {
            if let SurfaceForm::Func {
                name,
                clauses,
                span,
                ..
            } = form
            {
                let has_application = clauses.iter().any(|clause| {
                    clause
                        .returns
                        .as_ref()
                        .is_some_and(|ann| ann.application.is_some())
                        || clause.args.iter().any(|shape| {
                            shape
                                .typed_params()
                                .iter()
                                .any(|parameter| parameter.type_ann.application.is_some())
                        })
                });
                if !has_application {
                    continue;
                }
                if clauses.len() != 1
                    || !clauses[0].args.iter().all(|shape| {
                        matches!(shape, crate::ast::surface::ParamShape::Simple(parameter)
                        if !parameter.is_rest && parameter.default_value.is_none())
                    })
                {
                    self.diagnostics.push(diagnostic(
                        format!("applied-signature function `{name}` requires one clause with fixed simple positional parameters"),
                        *span,
                        Some("use a direct local single-clause func with fixed positional parameters".into()),
                    ));
                    continue;
                }
                candidates.push((name.clone(), clauses[0].clone(), *span));
            }
        }
        for (name, clause, span) in candidates {
            if self
                .forms
                .iter()
                .filter(
                    |form| matches!(form, SurfaceForm::Func { name: other, .. } if other == &name),
                )
                .count()
                != 1
                || self.callable_name_is_shadowed(&name)
                || self.callable_name_escapes(&name)
            {
                self.diagnostics.push(diagnostic(
                    format!(
                        "applied-signature function `{name}` is not a checked direct local callable"
                    ),
                    span,
                    Some(
                        "keep it local and use direct calls without aliases, shadowing, or exports"
                            .into(),
                    ),
                ));
                continue;
            }
            let arguments = clause
                .args
                .iter()
                .map(|shape| match shape {
                    crate::ast::surface::ParamShape::Simple(parameter) => parameter
                        .type_ann
                        .application
                        .as_deref()
                        .and_then(|reference| self.resolve_type_reference(reference)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            let returns = clause
                .returns
                .as_ref()
                .and_then(|ann| ann.application.as_deref())
                .and_then(|reference| self.resolve_type_reference(reference));
            let arguments_valid =
                clause
                    .args
                    .iter()
                    .zip(&arguments)
                    .all(|(shape, term)| match shape {
                        crate::ast::surface::ParamShape::Simple(parameter)
                            if parameter.type_ann.application.is_some() =>
                        {
                            term.is_some()
                        }
                        _ => true,
                    });
            let return_valid = clause
                .returns
                .as_ref()
                .is_none_or(|ann| ann.application.is_none() || returns.is_some());
            if arguments_valid && return_valid {
                self.signatures
                    .insert(name, CallableSignature { arguments, returns });
            }
        }
    }

    fn check_callable_bodies(&mut self) {
        let functions = self
            .forms
            .iter()
            .filter_map(|form| match form {
                SurfaceForm::Func { name, clauses, .. }
                    if self.signatures.contains_key(name) && clauses.len() == 1 =>
                {
                    Some((name.clone(), clauses[0].clone()))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        for (name, clause) in functions {
            let signature = self
                .signatures
                .get(&name)
                .cloned()
                .expect("collected signature");
            self.facts.clear();
            for (shape, expected) in clause.args.iter().zip(&signature.arguments) {
                if let (crate::ast::surface::ParamShape::Simple(parameter), Some(expected)) =
                    (shape, expected)
                {
                    self.facts.insert(parameter.name.clone(), expected.clone());
                }
            }
            for (index, expression) in clause.body.iter().enumerate() {
                if let Some(expected) = signature.returns.as_ref() {
                    self.check_explicit_returns(expression, expected);
                    if index + 1 == clause.body.len()
                        && !is_return_expression(expression)
                        && normal_outcome(expression)
                    {
                        self.check_expected_return(expression, expected);
                    } else {
                        self.check_expr(expression, None);
                    }
                } else {
                    self.check_expr(expression, None);
                }
                if self.has_opaque_call(expression) {
                    self.facts.clear();
                }
            }
            self.facts.clear();
        }
    }

    fn check_explicit_returns(&mut self, expression: &SExpr, expected: &TypeTerm) {
        match expression {
            SExpr::List { values, .. } => {
                if is_return_expression(expression) {
                    if let Some(value) = values.get(1) {
                        self.check_expected_return(value, expected);
                    }
                    return;
                }
                for child in values {
                    self.check_explicit_returns(child, expected);
                }
            }
            SExpr::Cons { car, cdr, .. } => {
                self.check_explicit_returns(car, expected);
                self.check_explicit_returns(cdr, expected);
            }
            _ => {}
        }
    }

    fn check_expected_return(&mut self, expression: &SExpr, expected: &TypeTerm) {
        let diagnostic_count = self.diagnostics.len();
        if self.infer_expr(expression, Some(expected)).is_none()
            && self.diagnostics.len() == diagnostic_count
        {
            self.diagnostics.push(diagnostic(
                format!(
                    "function return has no checked construction evidence for {}",
                    self.term_name(expected)
                ),
                expression.span(),
                None,
            ));
        }
    }

    fn callable_name_is_shadowed(&self, name: &str) -> bool {
        let mut shadowed = false;
        for form in self.forms {
            let mut expressions = Vec::new();
            match form {
                SurfaceForm::Bind {
                    name: binding,
                    value,
                    ..
                } => {
                    expressions.push(binding);
                    expressions.push(value);
                }
                SurfaceForm::BindGroup { bindings, .. } => {
                    for binding in bindings {
                        expressions.push(&binding.name);
                        expressions.push(&binding.value);
                    }
                }
                SurfaceForm::Func { clauses, .. } => {
                    for clause in clauses {
                        for shape in &clause.args {
                            for parameter in shape.typed_params() {
                                if parameter.name == name {
                                    shadowed = true;
                                }
                            }
                        }
                        expressions.extend(clause.body.iter());
                    }
                }
                SurfaceForm::Express { target, .. } => expressions.push(target),
                SurfaceForm::Cell { value, .. } => expressions.push(value),
                SurfaceForm::FunctionCall { head, args, .. } => {
                    expressions.push(head);
                    expressions.extend(args.iter());
                }
                SurfaceForm::Obj { pairs, .. } => {
                    expressions.extend(pairs.iter().map(|(_, value)| value))
                }
                SurfaceForm::Type { .. } => {}
                _ => {
                    shadowed = true;
                }
            }
            for expression in expressions {
                shadowed |= expression_defines_name(expression, name);
            }
        }
        shadowed
    }

    fn callable_name_escapes(&self, name: &str) -> bool {
        fn allowed_calls(expr: &SExpr, name: &str) -> bool {
            match expr {
                SExpr::Atom(_) => {
                    expr.as_atom() != Some(name) || expr.name_res() != NameRes::BindingRef
                }
                SExpr::List { values, .. } => {
                    let is_direct_call = values.first().is_some_and(|head| {
                        head.as_atom() == Some(name) && head.name_res() == NameRes::BindingRef
                    });
                    values.iter().enumerate().all(|(index, child)| {
                        if index == 0 && is_direct_call {
                            true
                        } else {
                            allowed_calls(child, name)
                        }
                    })
                }
                SExpr::Cons { car, cdr, .. } => {
                    allowed_calls(car, name) && allowed_calls(cdr, name)
                }
                _ => true,
            }
        }
        for form in self.forms {
            let expressions = match form {
                SurfaceForm::Bind { value, .. } => vec![value],
                SurfaceForm::BindGroup { bindings, .. } => {
                    bindings.iter().map(|binding| &binding.value).collect()
                }
                SurfaceForm::Func { clauses, .. } => clauses
                    .iter()
                    .flat_map(|clause| clause.body.iter())
                    .collect(),
                SurfaceForm::Express { target, .. } => vec![target],
                SurfaceForm::Cell { value, .. } => vec![value],
                SurfaceForm::FunctionCall { head, args, .. } => {
                    if head.as_atom() == Some(name) && head.name_res() == NameRes::BindingRef {
                        args.iter().collect()
                    } else {
                        std::iter::once(head).chain(args.iter()).collect()
                    }
                }
                SurfaceForm::Obj { pairs, .. } => pairs.iter().map(|(_, value)| value).collect(),
                SurfaceForm::Type { .. } => continue,
                _ => return true,
            };
            if expressions
                .into_iter()
                .any(|expression| !allowed_calls(expression, name))
            {
                return true;
            }
        }
        false
    }

    fn check_initializer(
        &mut self,
        name: &SExpr,
        value: &SExpr,
        annotation: Option<&TypeAnnotation>,
    ) {
        let diagnostic_count = self.diagnostics.len();
        let expected = annotation.and_then(|ann| self.resolve_annotation(ann));
        let actual = self.infer_expr(value, expected.as_ref());
        if self.diagnostics.len() == diagnostic_count
            && let (Some(expected), None) = (expected.as_ref(), actual.as_ref())
        {
            self.diagnostics.push(diagnostic(
                format!("typed bind expects {}, but its initializer has no checked construction evidence", self.term_name(expected)),
                value.span(),
                Some("initialize the bind with a qualified constructor whose payloads can be checked here".into()),
            ));
        }
        if let Some(actual) = actual.as_ref()
            && !self.is_complete(actual)
        {
            self.report_unresolved(actual, value.span());
        }
        let name = match name.as_atom().filter(|name| *name != "_") {
            Some(name) => name.to_string(),
            None => return,
        };
        let crosses_opaque_call = self.has_opaque_call(value);
        if crosses_opaque_call {
            self.facts.clear();
        }
        if let Some(actual) = actual.filter(|term| self.is_complete(term)) {
            self.facts.insert(name, actual);
        }
    }

    fn resolve_annotation(&mut self, ann: &TypeAnnotation) -> Option<TypeTerm> {
        if let Some(application) = ann.application.as_deref() {
            return self.resolve_type_reference(application);
        }
        if let Some(generic) = self.generic_owner_named(&ann.name) {
            self.diagnostics.push(diagnostic(
                format!(
                    "generic owner `{}` needs all {} type arguments in this bind",
                    generic.name,
                    generic.parameter_names.len()
                ),
                ann.span,
                Some("write a complete typed bind such as `(:Owner :number)`".into()),
            ));
        }
        None
    }

    fn resolve_type_reference(&mut self, reference: &TypeReference) -> Option<TypeTerm> {
        if !reference.is_application {
            if let Some(builtin) = BuiltinDtsType::parse(&reference.name) {
                if matches!(builtin, BuiltinDtsType::Void | BuiltinDtsType::Promise) {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "type argument `:{}` is not supported for local ADT construction",
                            reference.name
                        ),
                        reference.span,
                        None,
                    ));
                    return None;
                }
                return Some(TypeTerm::Builtin(builtin));
            }
            if let Some(generic) = self.generic_owner_named(&reference.name) {
                self.diagnostics.push(diagnostic(
                    format!("generic owner `{}` must be fully applied", generic.name),
                    reference.span,
                    None,
                ));
                return None;
            }
            if let Some(owner) = self.owner_named(&reference.name) {
                return Some(TypeTerm::Nominal(owner.declaration));
            }
            self.diagnostics.push(diagnostic(
                format!(
                    "unknown type argument `:{}` in local ADT application",
                    reference.name
                ),
                reference.name_span,
                None,
            ));
            return None;
        }

        let Some(generic) = self.generic_owner_named(&reference.name).cloned() else {
            self.diagnostics.push(diagnostic(
                format!(
                    "type application `:{}` does not name a local parameterized owner",
                    reference.name
                ),
                reference.name_span,
                None,
            ));
            return None;
        };
        if reference.arguments.len() != generic.parameter_names.len() {
            self.diagnostics.push(diagnostic(
                format!(
                    "type application `{}` expects {} arguments, got {}",
                    generic.name,
                    generic.parameter_names.len(),
                    reference.arguments.len()
                ),
                reference.span,
                None,
            ));
            return None;
        }
        let arguments = reference
            .arguments
            .iter()
            .map(|argument| self.resolve_type_reference(argument))
            .collect::<Option<Vec<_>>>()?;
        Some(TypeTerm::Application {
            owner: generic.owner.declaration,
            arguments,
        })
    }

    fn check_expr(&mut self, expr: &SExpr, expected: Option<&TypeTerm>) {
        let _ = self.infer_expr(expr, expected);
    }

    fn check_direct_call(&mut self, head: &SExpr, actuals: &[SExpr], span: Span) {
        let Some(name) = head
            .as_atom()
            .filter(|_| head.name_res() == NameRes::BindingRef)
        else {
            for actual in actuals {
                self.check_expr(actual, None);
            }
            return;
        };
        let Some(signature) = self.signatures.get(name).cloned() else {
            for actual in actuals {
                self.check_expr(actual, None);
            }
            return;
        };
        if actuals.len() != signature.arguments.len() {
            self.diagnostics.push(diagnostic(
                format!(
                    "applied-signature function `{name}` expects {} arguments, got {}",
                    signature.arguments.len(),
                    actuals.len()
                ),
                span,
                None,
            ));
            return;
        }
        for (argument, expected) in actuals.iter().zip(signature.arguments) {
            if let Some(expected) = expected {
                let before = self.diagnostics.len();
                let actual = self.infer_expr(argument, Some(&expected));
                if actual.is_none() && self.diagnostics.len() == before {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "argument to `{name}` has no checked construction evidence for {}",
                            self.term_name(&expected)
                        ),
                        argument.span(),
                        None,
                    ));
                }
            } else {
                self.check_expr(argument, None);
            }
        }
    }

    fn infer_expr(&mut self, expr: &SExpr, expected: Option<&TypeTerm>) -> Option<TypeTerm> {
        if self.is_generic_value(expr) || self.is_generic_call(expr) {
            return self.infer_constructor(expr, expected);
        }
        if let Some(values) = expr.as_list()
            && let Some(head) = values.first()
            && head.name_res() == NameRes::BindingRef
            && self
                .signatures
                .contains_key(head.as_atom().unwrap_or_default())
        {
            self.check_direct_call(head, &values[1..], expr.span());
            // C3 checks the signature boundary but intentionally does not
            // promote the function result to a constructor producer fact.
            return None;
        }
        if let Some(term) = self.literal_type(expr).map(TypeTerm::Builtin) {
            return self.check_expected(term, expected, expr.span());
        }
        if let Some(name) = expr.as_atom() {
            if let Some(term) = self.facts.get(name).cloned() {
                return self.check_expected(term, expected, expr.span());
            }
            if let Some(owner) = self.generic_owner_for_value_name(name) {
                self.diagnostics.push(diagnostic(
                    format!(
                        "generic owner `{}` cannot escape as an untyped value or constructor alias",
                        owner.name
                    ),
                    expr.span(),
                    Some("construct a qualified case directly inside a checked bind".into()),
                ));
                return None;
            }
            return None;
        }
        let SExpr::List { values, .. } = expr else {
            return None;
        };
        match values.first().and_then(SExpr::as_form_head) {
            Some("if" | "?") => self.infer_if(values, expected, expr.span()),
            Some("cond") => self.infer_cond(values, expected, expr.span()),
            Some("do") => {
                for expression in values.iter().skip(1).take(values.len().saturating_sub(2)) {
                    self.check_expr(expression, None);
                    if self.has_opaque_call(expression) {
                        self.facts.clear();
                    }
                }
                values
                    .last()
                    .and_then(|result| self.infer_expr(result, expected))
            }
            Some("throw" | "return") => None,
            _ => {
                for value in values {
                    self.check_expr(value, None);
                }
                if expected == Some(&TypeTerm::Builtin(BuiltinDtsType::Any)) {
                    Some(TypeTerm::Builtin(BuiltinDtsType::Any))
                } else {
                    None
                }
            }
        }
    }

    fn infer_if(
        &mut self,
        values: &[SExpr],
        expected: Option<&TypeTerm>,
        span: Span,
    ) -> Option<TypeTerm> {
        let test = values.get(1)?;
        if let Some(selected) = literal_boolean(test) {
            return if selected {
                values
                    .get(2)
                    .and_then(|branch| self.infer_expr(branch, expected))
            } else {
                values
                    .get(3)
                    .and_then(|branch| self.infer_expr(branch, expected))
            };
        }
        let branches = values.get(2..values.len().min(4))?;
        if expected.is_none()
            && !branches
                .iter()
                .any(|branch| self.contains_parametric_expression(branch))
        {
            for branch in branches {
                self.check_expr(branch, None);
            }
            return None;
        }
        self.join_branches(branches, expected, span, values.len() < 4)
    }

    fn infer_cond(
        &mut self,
        values: &[SExpr],
        expected: Option<&TypeTerm>,
        span: Span,
    ) -> Option<TypeTerm> {
        let mut branches = Vec::new();
        let mut has_else = false;
        let mut complete = false;
        for clause in values.iter().skip(1).filter_map(SExpr::as_list) {
            if clause.len() < 2 {
                continue;
            }
            if is_else_clause(&clause[0]) {
                has_else = true;
                complete = true;
                branches.push(&clause[1]);
            } else if literal_boolean(&clause[0]) == Some(false) {
                continue;
            } else {
                branches.push(&clause[1]);
                if literal_boolean(&clause[0]) == Some(true) {
                    complete = true;
                    break;
                }
            }
        }
        if branches.is_empty() {
            return None;
        }
        if expected.is_none()
            && !branches
                .iter()
                .any(|branch| self.contains_parametric_expression(branch))
        {
            for branch in branches {
                self.check_expr(branch, None);
            }
            return None;
        }
        let refs = branches
            .iter()
            .map(|branch| (*branch).clone())
            .collect::<Vec<_>>();
        self.join_branches(&refs, expected, span, !complete && !has_else)
    }

    fn join_branches(
        &mut self,
        branches: &[SExpr],
        expected: Option<&TypeTerm>,
        span: Span,
        implicit_undefined: bool,
    ) -> Option<TypeTerm> {
        let mut joined = None;
        for branch in branches {
            if !normal_outcome(branch) {
                continue;
            }
            let term = self.infer_expr(branch, expected)?;
            if let Some(previous) = &joined {
                if let Some(merged) = merge_type_terms(previous, &term) {
                    joined = Some(merged);
                } else {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "normal branches have incompatible constructor instances: {} and {}",
                            self.term_name(previous),
                            self.term_name(&term)
                        ),
                        branch.span(),
                        Some(
                            "make the normal branches construct the same exact type instance"
                                .into(),
                        ),
                    ));
                    return None;
                }
            } else {
                joined = Some(term);
            }
        }
        if implicit_undefined && joined.is_some() {
            self.diagnostics.push(diagnostic(
                "conditional has a normal path without a value for this typed bind".into(),
                span,
                Some("add an else branch with the same exact constructor instance".into()),
            ));
            return None;
        }
        joined
    }

    fn infer_constructor(&mut self, expr: &SExpr, expected: Option<&TypeTerm>) -> Option<TypeTerm> {
        let (id, actuals, span) = match expr {
            SExpr::List { values, span } => {
                (values.first()?.qualified_call_id()?, &values[1..], *span)
            }
            SExpr::Atom(_) => (expr.qualified_call_id()?, &[][..], expr.span()),
            _ => return None,
        };
        let case = self
            .lexical_owners
            .qualified_call_case(id)
            .or_else(|| self.lexical_owners.qualified_value_case(id))
            .cloned()?;
        let generic = self.generic_owner_for(&case.owner).cloned()?;
        let expected_arguments = match expected {
            Some(TypeTerm::Application { owner, arguments })
                if *owner == generic.owner.declaration =>
            {
                if arguments.len() != generic.parameter_names.len() {
                    return None;
                }
                Some(arguments.clone())
            }
            Some(TypeTerm::Application { .. }) => {
                self.diagnostics.push(diagnostic(
                    format!(
                        "constructor belongs to `{}` but the expected type has another owner",
                        generic.name
                    ),
                    span,
                    None,
                ));
                return None;
            }
            Some(other) => {
                self.diagnostics.push(diagnostic(
                    format!(
                        "qualified constructor for `{}` cannot initialize {}",
                        generic.name,
                        self.term_name(other)
                    ),
                    span,
                    None,
                ));
                return None;
            }
            None => None,
        };
        let ordinal = self.local_types.owner_source_ordinal(&case.owner)?;
        let declaration = self.local_types.declaration_at_forms(self.forms, ordinal)?;
        let constructor = declaration.constructors.get(case.constructor_index)?;
        let mut inferred = expected_arguments.map_or_else(
            || vec![None; generic.parameter_names.len()],
            |arguments| arguments.into_iter().map(Some).collect(),
        );

        for (index, actual) in actuals.iter().enumerate() {
            let Some(field_decl) = constructor.fields.get(index) else {
                continue;
            };
            let Some(field) = generic.fields.iter().find(|field| {
                field.constructor == constructor.name && field.field == field_decl.name
            }) else {
                continue;
            };
            match &field.ty {
                ResolvedType::Parameter { owner, slot } if *owner == generic.owner.declaration => {
                    let expected_field = inferred[*slot].clone();
                    let actual_term = self.infer_expr(actual, expected_field.as_ref());
                    let Some(actual_term) = actual_term else {
                        self.diagnostics.push(diagnostic(
                            format!("cannot establish the payload type for {}.{} from this constructor argument", generic.name, generic.parameter_names[*slot]),
                            actual.span(),
                            Some("use a directly known value or supply a compatible complete typed bind".into()),
                        ));
                        continue;
                    };
                    if inferred[*slot]
                        .as_ref()
                        .is_some_and(|previous| previous != &actual_term)
                    {
                        self.diagnostics.push(diagnostic(
                            format!(
                                "constructor payload conflicts with {}.{}",
                                generic.name, generic.parameter_names[*slot]
                            ),
                            actual.span(),
                            None,
                        ));
                    } else {
                        inferred[*slot] = Some(actual_term);
                    }
                }
                _ => {
                    let Some(expected_field) =
                        self.instantiate_field(&field.ty, &generic, &inferred)
                    else {
                        continue;
                    };
                    if self.infer_expr(actual, Some(&expected_field)).is_none() {
                        self.diagnostics.push(diagnostic(
                            format!("constructor payload for `{}:{}` does not satisfy its declared field type", generic.name, constructor.name),
                            actual.span(),
                            None,
                        ));
                    }
                }
            }
        }

        if inferred.iter().all(Option::is_some) {
            Some(TypeTerm::Application {
                owner: generic.owner.declaration,
                arguments: inferred.into_iter().flatten().collect(),
            })
        } else {
            Some(TypeTerm::PartialApplication {
                owner: generic.owner.declaration,
                arguments: inferred,
            })
        }
    }

    fn instantiate_field(
        &self,
        field: &ResolvedType,
        generic: &GenericTypeOwner,
        arguments: &[Option<TypeTerm>],
    ) -> Option<TypeTerm> {
        match field {
            ResolvedType::Builtin(builtin) => Some(TypeTerm::Builtin(*builtin)),
            ResolvedType::MonomorphicOwner(owner) => Some(TypeTerm::Nominal(owner.clone())),
            ResolvedType::Parameter { owner, slot } if *owner == generic.owner.declaration => {
                arguments.get(*slot)?.clone()
            }
            ResolvedType::Parameter { owner, slot } => Some(TypeTerm::Parameter {
                owner: owner.clone(),
                slot: *slot,
            }),
            ResolvedType::Application {
                owner,
                arguments: nested,
            } => Some(TypeTerm::Application {
                owner: owner.clone(),
                arguments: nested
                    .iter()
                    .map(|argument| self.instantiate_field(argument, generic, arguments))
                    .collect::<Option<Vec<_>>>()?,
            }),
        }
    }

    fn check_expected(
        &mut self,
        actual: TypeTerm,
        expected: Option<&TypeTerm>,
        span: Span,
    ) -> Option<TypeTerm> {
        let Some(expected) = expected else {
            return Some(actual);
        };
        if expected == &TypeTerm::Builtin(BuiltinDtsType::Any) || expected == &actual {
            return Some(expected.clone());
        }
        self.diagnostics.push(diagnostic(
            format!(
                "constructor payload type {} does not match expected {}",
                self.term_name(&actual),
                self.term_name(expected)
            ),
            span,
            None,
        ));
        None
    }

    fn contains_parametric_expression(&self, expr: &SExpr) -> bool {
        if self.is_generic_call(expr) || self.is_generic_value(expr) {
            return true;
        }
        if let Some(name) = expr.as_atom() {
            return self.facts.get(name).is_some_and(is_parametric_term);
        }
        match expr {
            SExpr::List { values, .. } => values
                .iter()
                .any(|value| self.contains_parametric_expression(value)),
            SExpr::Cons { car, cdr, .. } => {
                self.contains_parametric_expression(car) || self.contains_parametric_expression(cdr)
            }
            _ => false,
        }
    }

    fn is_complete(&self, term: &TypeTerm) -> bool {
        match term {
            TypeTerm::PartialApplication { .. } | TypeTerm::Parameter { .. } => false,
            TypeTerm::Application { arguments, .. } => {
                arguments.iter().all(|argument| self.is_complete(argument))
            }
            TypeTerm::Builtin(_) | TypeTerm::Nominal(_) => true,
        }
    }

    fn report_unresolved(&mut self, term: &TypeTerm, span: Span) {
        match term {
            TypeTerm::PartialApplication { owner, arguments } => {
                if let Some(generic) = self.generic_owner_by_id(owner).cloned() {
                    for (slot, argument) in arguments.iter().enumerate() {
                        if argument.is_none() {
                            self.diagnostics.push(diagnostic(
                                format!("cannot infer {}.{} from this constructor; the type argument is unresolved", generic.name, generic.parameter_names[slot]),
                                span,
                                Some(format!("add a complete typed bind such as `(:{} {})`", generic.name, vec![":number"; generic.parameter_names.len()].join(" "))),
                            ));
                        } else if let Some(argument) = argument {
                            self.report_unresolved(argument, span);
                        }
                    }
                }
            }
            TypeTerm::Application { arguments, .. } => {
                for argument in arguments {
                    self.report_unresolved(argument, span);
                }
            }
            _ => {}
        }
    }

    fn literal_type(&self, expr: &SExpr) -> Option<BuiltinDtsType> {
        match expr {
            SExpr::String { .. } => Some(BuiltinDtsType::String),
            SExpr::Number { .. } => Some(BuiltinDtsType::Number),
            SExpr::Bool { .. } => Some(BuiltinDtsType::Boolean),
            _ => None,
        }
    }

    fn is_generic_call(&self, expr: &SExpr) -> bool {
        let SExpr::List { values, .. } = expr else {
            return false;
        };
        values
            .first()
            .and_then(SExpr::qualified_call_id)
            .and_then(|id| self.lexical_owners.qualified_call_case(id))
            .is_some_and(|case| self.generic_owner_for(&case.owner).is_some())
    }

    fn is_generic_value(&self, expr: &SExpr) -> bool {
        expr.qualified_call_id()
            .and_then(|id| self.lexical_owners.qualified_value_case(id))
            .is_some_and(|case| self.generic_owner_for(&case.owner).is_some())
    }

    fn has_opaque_call(&self, expr: &SExpr) -> bool {
        if self.is_generic_value(expr) {
            return false;
        }
        if let SExpr::List { values, .. } = expr {
            if self.is_generic_call(expr) {
                return values
                    .iter()
                    .skip(1)
                    .any(|argument| self.has_opaque_call(argument));
            }
            match values.first().and_then(SExpr::as_form_head) {
                Some(
                    "if" | "cond" | "do" | "throw" | "return" | "obj" | "object" | "array"
                    | "quote",
                ) => values
                    .iter()
                    .skip(1)
                    .any(|child| self.has_opaque_call(child)),
                _ => true,
            }
        } else {
            false
        }
    }

    fn generic_owner_named(&self, name: &str) -> Option<&GenericTypeOwner> {
        self.local_types
            .generic_graph
            .as_ref()?
            .owners
            .iter()
            .find(|owner| owner.name == name)
    }

    fn generic_owner_for_value_name(&self, name: &str) -> Option<&GenericTypeOwner> {
        let owner_name = name.split_once(':').map_or(name, |(owner, _)| owner);
        self.generic_owner_named(owner_name)
    }

    fn generic_owner_for(&self, owner: &OwnerRef) -> Option<&GenericTypeOwner> {
        self.local_types
            .generic_graph
            .as_ref()?
            .owners
            .iter()
            .find(|generic| generic.owner == *owner)
    }

    fn owner_named(&self, name: &str) -> Option<OwnerRef> {
        self.forms.iter().enumerate().find_map(|(ordinal, _form)| {
            let declaration = self.local_types.declaration_at_forms(self.forms, ordinal)?;
            (declaration.name == name)
                .then(|| self.local_types.owner_at(ordinal))
                .flatten()
        })
    }

    fn term_name(&self, term: &TypeTerm) -> String {
        match term {
            TypeTerm::Builtin(builtin) => format!(":{}", builtin_name(*builtin)),
            TypeTerm::Nominal(owner) => self
                .owner_name_by_id(owner)
                .unwrap_or("<nominal>")
                .to_owned(),
            TypeTerm::Parameter { slot, .. } => format!("<parameter {slot}>"),
            TypeTerm::Application { owner, arguments } => {
                let name = self
                    .generic_owner_by_id(owner)
                    .map_or("<owner>", |generic| generic.name.as_str());
                format!(
                    "{}<{}>",
                    name,
                    arguments
                        .iter()
                        .map(|argument| self.term_name(argument))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            TypeTerm::PartialApplication { owner, arguments } => {
                let name = self
                    .generic_owner_by_id(owner)
                    .map_or("<owner>", |generic| generic.name.as_str());
                format!(
                    "{}<{}>",
                    name,
                    arguments
                        .iter()
                        .map(|argument| argument
                            .as_ref()
                            .map_or("?".to_owned(), |term| self.term_name(term)))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        }
    }

    fn generic_owner_by_id(&self, id: &DeclarationId) -> Option<&GenericTypeOwner> {
        self.local_types
            .generic_graph
            .as_ref()?
            .owners
            .iter()
            .find(|owner| owner.owner.declaration == *id)
    }

    fn owner_name_by_id(&self, id: &DeclarationId) -> Option<&str> {
        self.forms.iter().enumerate().find_map(|(ordinal, _)| {
            let owner = self.local_types.owner_at(ordinal)?;
            (owner.declaration == *id).then(|| self.local_types.owner_name(&owner, self.forms))?
        })
    }
}

fn diagnostic(message: String, span: Span, suggestion: Option<String>) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        message,
        span,
        suggestion,
    }
}

fn builtin_name(ty: BuiltinDtsType) -> &'static str {
    match ty {
        BuiltinDtsType::Number => "number",
        BuiltinDtsType::String => "string",
        BuiltinDtsType::Boolean => "boolean",
        BuiltinDtsType::Function => "function",
        BuiltinDtsType::Object => "object",
        BuiltinDtsType::Array => "array",
        BuiltinDtsType::Symbol => "symbol",
        BuiltinDtsType::Bigint => "bigint",
        BuiltinDtsType::Any => "any",
        BuiltinDtsType::Void => "void",
        BuiltinDtsType::Promise => "promise",
    }
}

fn literal_boolean(expr: &SExpr) -> Option<bool> {
    match expr {
        SExpr::Bool { value, .. } => Some(*value),
        _ => match expr.as_atom()? {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
    }
}

fn is_return_expression(expr: &SExpr) -> bool {
    expr.as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::as_form_head)
        == Some("return")
}

fn expression_defines_name(expr: &SExpr, name: &str) -> bool {
    match expr {
        SExpr::Atom(_) => expr.as_atom() == Some(name) && expr.name_res() == NameRes::BindingDef,
        SExpr::List { values, .. } => values
            .iter()
            .any(|child| expression_defines_name(child, name)),
        SExpr::Cons { car, cdr, .. } => {
            expression_defines_name(car, name) || expression_defines_name(cdr, name)
        }
        _ => false,
    }
}

fn is_else_clause(expression: &SExpr) -> bool {
    matches!(expression, SExpr::Keyword { value, .. } if value == "else")
}

fn normal_outcome(expression: &SExpr) -> bool {
    let Some(values) = expression.as_list() else {
        return true;
    };
    match values.first().and_then(SExpr::as_form_head) {
        Some("throw" | "return") => false,
        Some("do") => values.iter().skip(1).all(normal_outcome),
        Some("let") => values
            .get(2..)
            .is_none_or(|body| body.iter().all(normal_outcome)),
        Some("if" | "?") => values
            .get(2..4)
            .is_none_or(|branches| branches.iter().any(normal_outcome)),
        Some("cond") => {
            let mut has_else = false;
            let mut has_normal_result = false;
            for clause in values.iter().skip(1).filter_map(SExpr::as_list) {
                if clause.first().is_some_and(is_else_clause) {
                    has_else = true;
                }
                if clause.last().is_some_and(normal_outcome) {
                    has_normal_result = true;
                }
            }
            has_normal_result || !has_else
        }
        _ => true,
    }
}

fn is_parametric_term(term: &TypeTerm) -> bool {
    match term {
        TypeTerm::Application { .. } | TypeTerm::PartialApplication { .. } => true,
        TypeTerm::Builtin(_) | TypeTerm::Nominal(_) | TypeTerm::Parameter { .. } => false,
    }
}

fn merge_type_terms(left: &TypeTerm, right: &TypeTerm) -> Option<TypeTerm> {
    match (left, right) {
        (
            TypeTerm::Application {
                owner: left_owner,
                arguments: left_args,
            },
            TypeTerm::Application {
                owner: right_owner,
                arguments: right_args,
            },
        ) if left_owner == right_owner => {
            let arguments = left_args
                .iter()
                .zip(right_args)
                .map(|(left, right)| merge_type_terms(left, right))
                .collect::<Option<Vec<_>>>()?;
            (left_args.len() == right_args.len()).then_some(TypeTerm::Application {
                owner: left_owner.clone(),
                arguments,
            })
        }
        (
            TypeTerm::PartialApplication {
                owner: left_owner,
                arguments: left_args,
            },
            TypeTerm::PartialApplication {
                owner: right_owner,
                arguments: right_args,
            },
        ) if left_owner == right_owner && left_args.len() == right_args.len() => {
            let arguments = left_args
                .iter()
                .zip(right_args)
                .map(|(left, right)| merge_optional_terms(left, right))
                .collect::<Option<Vec<_>>>()?;
            if arguments.iter().all(Option::is_some) {
                Some(TypeTerm::Application {
                    owner: left_owner.clone(),
                    arguments: arguments.into_iter().flatten().collect(),
                })
            } else {
                Some(TypeTerm::PartialApplication {
                    owner: left_owner.clone(),
                    arguments,
                })
            }
        }
        (
            TypeTerm::Application { owner, arguments },
            TypeTerm::PartialApplication {
                owner: partial_owner,
                arguments: partial_args,
            },
        )
        | (
            TypeTerm::PartialApplication {
                owner: partial_owner,
                arguments: partial_args,
            },
            TypeTerm::Application { owner, arguments },
        ) if owner == partial_owner && arguments.len() == partial_args.len() => {
            let full = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
            let merged = full
                .iter()
                .zip(partial_args)
                .map(|(left, right)| merge_optional_terms(left, right))
                .collect::<Option<Vec<_>>>()?;
            Some(TypeTerm::Application {
                owner: owner.clone(),
                arguments: merged.into_iter().flatten().collect(),
            })
        }
        _ if left == right => Some(left.clone()),
        _ => None,
    }
}

fn merge_optional_terms(
    left: &Option<TypeTerm>,
    right: &Option<TypeTerm>,
) -> Option<Option<TypeTerm>> {
    match (left, right) {
        (Some(left), Some(right)) => merge_type_terms(left, right).map(Some),
        (Some(term), None) | (None, Some(term)) => Some(Some(term.clone())),
        (None, None) => Some(None),
    }
}

#[cfg(test)]
mod tests {
    fn analyze(source: &str) -> Result<super::super::AnalyzedUnit, super::super::AnalysisFailure> {
        let parsed = crate::reader::read(source).expect("test source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("test source classifies");
        super::super::analyze_strict_source(forms)
    }

    const OPTION: &str = "(type (Option T) (Some :T value) None)\n";
    const RESULT: &str = "(type (Result T E) (Ok :T value) (Err :E error))\n";

    #[test]
    fn test_generic_some_infers_literal_payload_and_keeps_nominal_owner() {
        let unit = analyze(&format!("{OPTION}(bind some (Option:Some 42))"))
            .expect("Some's direct primitive payload supplies T");
        let kernel = crate::emitter::emit(&unit, false).expect("native source emits");
        let js = crate::codegen::emit_module_js(&kernel).expect("native JS emits");
        assert!(js.contains("Option"));
        assert!(js.contains("some"));
    }

    #[test]
    fn test_typed_bind_context_resolves_empty_case_and_erases_arguments() {
        let unit = analyze(&format!(
            "{OPTION}(bind (:Option :number) n Option:None)\n\
             (bind (:Option :string) s Option:None)\n\
             (console:log n s)"
        ))
        .expect("the same singleton can carry distinct static instances");
        let kernel = crate::emitter::emit(&unit, false).expect("native source emits");
        let js = crate::codegen::emit_module_js(&kernel).expect("native JS emits");
        assert_eq!(js.matches("const Option =").count(), 1, "{js}");
        assert!(js.contains("Option.None"));
        assert!(js.contains("console.log(n, s)"));
    }

    #[test]
    fn test_untyped_empty_case_rejects_unresolved_type_parameter() {
        let failure = analyze(&format!("{OPTION}(bind missing Option:None)"))
            .expect_err("None cannot infer T without context");
        assert!(failure.to_string().contains("Option.T"));
        assert!(failure.to_string().contains("typed bind"));
    }

    #[test]
    fn test_type_application_rejects_monomorphic_owner_without_generic_graph() {
        let failure = analyze(
            "(type Reading (Sample :number value))\n\
             (bind (:Reading :number) sample (Reading:Sample 42))",
        )
        .expect_err("applications are validated even without any generic declarations");
        assert!(
            failure
                .to_string()
                .contains("does not name a local parameterized owner")
        );
    }

    #[test]
    fn test_callable_return_and_parameter_contexts_check_both_adt_families() {
        analyze(
            "(type (Option T) (Some :T value) None)\n\
             (type (Result T E) (Ok :T value) (Err :E error))\n\
             (func none :args () :returns (:Option :number) :body Option:None)\n\
             (func ok :args () :returns (:Result :number :string) :body (Result:Ok 42))\n\
             (func accept-option :args ((:Option :number) value) :body (console:log value:tag))\n\
             (func accept-result :args ((:Result :number :string) value) :body (console:log value:tag))\n\
             (func accept-option-some :args ((:Option :number) value) :body (console:log value:value))\n\
             (func accept-result-ok :args ((:Result :number :string) value) :body (console:log value:value))\n\
             (func with-count :args (:number count (:Option :number) value) :body (console:log count value:tag))\n\
             (accept-option Option:None)\n\
             (accept-option-some (Option:Some 42))\n\
             (accept-result (Result:Err \"missing\"))\n\
             (accept-result-ok (Result:Ok 42))\n\
             (with-count 2 (Option:Some 3))\n\
             (console:log (none) (ok))",
        )
        .expect("fully applied callable boundaries check directly constructed cases");
    }

    #[test]
    fn test_callable_parameter_context_reaches_direct_call_inside_ordinary_expression() {
        analyze(
            "(type (Option T) (Some :T value) None)\n\
             (func f :args ((:Option :number) value) :body value)\n\
             (console:log (get (f Option:None) \"tag\"))",
        )
        .expect("a direct call's parameter context applies inside ordinary surrounding calls");
    }

    #[test]
    fn test_question_conditional_reports_payload_conflict_before_generic_evidence() {
        let failure = analyze(
            "(type (Option T) (Some :T value) None)\n\
             (bind (:Option :string) value (? (Boolean 1) Option:None (Option:Some 42)))",
        )
        .expect_err("both reachable branches must agree with the applied bind context");
        assert!(failure.to_string().contains("Option.T"));
        assert!(
            !failure
                .to_string()
                .contains("no checked construction evidence")
        );
    }

    #[test]
    fn test_callable_return_context_checks_join_and_abrupt_alternative() {
        analyze(
            "(type (Option T) (Some :T value) None)\n\
             (func make :args () :returns (:Option :number) :body\n\
               (if true (Option:Some 42) (throw (new Error \"stop\"))))",
        )
        .expect("return contexts check normal exits and ignore abrupt alternatives");

        let failure = analyze(
            "(type (Option T) (Some :T value) None)\n\
             (func make :args () :returns (:Option :number) :body\n\
             (if flag (Option:Some 42) (return (Option:Some \"wrong\"))))",
        )
        .expect_err("explicit return expressions inside branch bodies are checked");
        assert!(failure.to_string().contains("Option.T"));
    }

    #[test]
    fn test_callable_contexts_reject_wrong_payloads_and_do_not_infer_call_results() {
        for source in [
            "(type (Option T) (Some :T value) None)\n\
             (func wrong :args () :returns (:Option :number) :body (Option:Some \"wrong\"))",
            "(type (Option T) (Some :T value) None)\n\
             (func accept :args ((:Option :number) value) :body value)\n\
             (accept (Option:Some \"wrong\"))",
            "(type (Option T) (Some :T value) None)\n\
             (func make :args () :returns (:Option :number) :body Option:None)\n\
             (bind (:Option :number) value (make))",
            "(type (Option T) (Some :T value) None)\n\
             (func foreign :args () :returns (:Option :number) :body external-value)",
            "(type (Option T) (Some :T value) None)\n\
             (func mutate :args ((:Option :number) value) :returns (:Option :number) :body\n\
               (do (Object:assign value (obj :value \"wrong\")) value))",
        ] {
            analyze(source)
                .expect_err("callable contexts reject mismatch and do not create result facts");
        }
    }

    #[test]
    fn test_applied_signature_alias_is_diagnosed_instead_of_skipped() {
        let failure = analyze(
            "(type (Option T) (Some :T value) None)\n\
             (func accept :args ((:Option :number) value) :body value)\n\
             (bind alias accept)\n\
             (accept Option:None)",
        )
        .expect_err("a callable alias cannot reuse a checked direct signature");
        assert!(
            failure
                .to_string()
                .contains("not a checked direct local callable")
        );
    }

    #[test]
    fn test_result_ok_requires_error_context_but_typed_bind_supplies_it() {
        let ambiguous = analyze(&format!("{RESULT}(bind answer (Result:Ok 42))"))
            .expect_err("Ok cannot choose Result.E");
        assert!(ambiguous.to_string().contains("Result.E"));

        analyze(&format!(
            "{RESULT}(bind (:Result :number :string) answer (Result:Ok 42))"
        ))
        .expect("the complete typed bind supplies the absent error argument");
    }

    #[test]
    fn test_typed_bind_rejects_conflicting_payload_and_accepts_explicit_any() {
        let mismatch = analyze(&format!(
            "{OPTION}(bind (:Option :number) wrong (Option:Some \"tea\"))"
        ))
        .expect_err("typed context must reject the incompatible payload");
        assert!(mismatch.to_string().contains("Option.T"));

        analyze(&format!(
            "{OPTION}(bind (:Option :any) dynamic (Option:Some \"tea\"))"
        ))
        .expect("explicit any is a dynamic choice, not inferred recovery");
    }

    #[test]
    fn test_typed_bind_rejects_initializer_without_constructor_evidence() {
        let failure = analyze(&format!("{OPTION}(bind (:Option :number) wrong 42)"))
            .expect_err("a typed application does not make a primitive an Option");
        assert!(failure.to_string().contains("Option"));
    }

    #[test]
    fn test_generic_owner_and_dynamic_constructor_aliases_are_rejected() {
        for source in [
            format!("{OPTION}(bind owner Option)"),
            format!("{OPTION}(bind make (get Option \"Some\"))"),
            format!("{OPTION}(bind make Option:Some) (console:log (make \"unchecked\"))"),
        ] {
            let failure =
                analyze(&source).expect_err("generic owner/case cannot escape as dynamic code");
            assert!(
                failure.to_string().contains("cannot escape")
                    || failure.to_string().contains("unresolved"),
                "unexpected diagnostic for `{source}`: {failure}"
            );
        }
    }

    #[test]
    fn test_nested_generic_substitution_and_direct_binding_facts() {
        analyze(
            "(type (Option T) (Some :T value) None)\n\
             (type (Envelope T) (Value :T value) (Nested (:Option :T) item))\n\
             (bind number 42)\n\
             (bind (:Envelope :number) wrapped (Envelope:Nested (Option:Some number)))\n\
             (bind (:Option (:Option :number)) nested (Option:Some (Option:Some number)))",
        )
        .expect("nested type arguments substitute through direct constructor fields");
    }

    #[test]
    fn test_recursive_generic_substitution_preserves_ordered_instance() {
        analyze(
            "(type (List T) (Nil) (Cons :T head (:List :T) tail))\n\
             (bind (:List :number) values (List:Cons 1 List:Nil))",
        )
        .expect("regular recursion substitutes the exact outer type argument");

        let failure = analyze(
            "(type (List T) (Nil) (Cons :T head (:List :T) tail))\n\
             (bind (:List :number) values (List:Cons 1 (List:Cons \"bad\" List:Nil)))",
        )
        .expect_err("a nested recursive payload keeps the outer instance invariant");
        assert!(failure.to_string().contains("List.T"));
    }

    #[test]
    fn test_exact_normal_branch_join_and_unreachable_branch() {
        analyze(
            "(type (Option T) (Some :T value) None)\n\
             (bind flag true)\n\
             (bind same (if flag (Option:Some 1) (Option:Some 2)))\n\
             (bind one (if flag (Option:Some 1) (throw (new Error \"stop\"))))",
        )
        .expect("matching normal branch instances join, and throwing paths contribute no type");

        let failure = analyze(
            "(type (Option T) (Some :T value) None)\n\
             (bind flag true)\n\
             (bind mixed (if flag (Option:Some 1) (Option:Some \"two\")))",
        )
        .expect_err("normal branches with different instances cannot join");
        assert!(
            failure
                .to_string()
                .contains("incompatible constructor instances")
        );
    }

    #[test]
    fn test_partial_result_join_unifies_disjoint_constructor_facts() {
        analyze(
            "(type (Result T E) (Ok :T value) (Err :E error))\n\
             (bind flag true)\n\
             (bind result (if flag (Result:Ok 42) (Result:Err \"offline\")))",
        )
        .expect("the normal branches jointly determine Result.T and Result.E");

        analyze(
            "(type (Option T) (Some :T value) None)\n\
             (bind value (if false (Option:Some \"dead\") Option:None))",
        )
        .expect_err("a dead Some branch cannot supply the type for a live None branch");

        let failure = analyze(
            "(type (Result T E) (Ok :T value) (Err :E error))\n\
             (bind result (cond (false (Result:Err \"dead\")) (:else (Result:Ok 42))))",
        )
        .expect_err("a keyword :else is complete and dead clauses do not contribute");
        assert!(failure.to_string().contains("Result.E"));
    }

    #[test]
    fn test_literal_boolean_if_ignores_dead_branch_evidence_and_mismatch() {
        analyze(
            "(type (Option T) (Some :T value) None)\n\
             (bind selected (if true (Option:Some 42) (Option:Some \"dead\")))",
        )
        .expect("literal true selects only its reachable construction branch");
        analyze(
            "(type (Option T) (Some :T value) None)\n\
             (bind selected (if false (Option:Some 42) (Option:Some \"live\")))",
        )
        .expect("literal false selects only its reachable construction branch");

        let failure = analyze(
            "(type (Result T E) (Ok :T value) (Err :E error))\n\
             (bind selected (if true (Result:Ok 42) (Result:Err \"dead\")))",
        )
        .expect_err("an unreachable error branch cannot resolve Result.E");
        assert!(failure.to_string().contains("Result.E"));
    }

    #[test]
    fn test_ordinary_conditional_keeps_legacy_expression_handling() {
        analyze(
            "(type (Option T) (Some :T value) None)\n\
             (bind flag (= 1 1))\n\
             (bind value (if flag 42 \"forty two\"))\n\
             (console:log value)",
        )
        .expect("unrelated ordinary branch types stay on the existing dynamic expression path");
    }

    #[test]
    fn test_existing_instance_cannot_widen_or_survive_opaque_initializer() {
        for source in [
            "(type (Option T) (Some :T value) None)\n\
             (bind source (Option:Some 42))\n\
             (bind (:Option :any) widened source)",
            "(type (Option T) (Some :T value) None)\n\
             (bind source (Option:Some 42))\n\
             (bind ignored (Object:assign source (obj :value \"wrong\")))\n\
             (bind (:Option :number) reused source)",
        ] {
            analyze(source)
                .expect_err("generic instances are invariant and opaque calls invalidate facts");
        }
    }

    #[test]
    fn test_opaque_expression_is_a_conservative_binding_fact_barrier() {
        let failure = analyze(
            "(type (Option T) (Some :T value) None)\n\
             (bind (:Option :number) original (Option:Some 1))\n\
             (Object:assign original (obj :value \"bad\"))\n\
             (bind copied (Option:Some original))",
        )
        .expect_err("an opaque call invalidates reusable constructor payload facts");
        assert!(
            failure
                .to_string()
                .contains("cannot establish the payload type")
        );
    }
}
