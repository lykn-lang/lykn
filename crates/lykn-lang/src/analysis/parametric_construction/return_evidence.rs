//! Conservative, definition-only evidence for optional source annotations.
//! This deliberately accepts a smaller language than ordinary inference.
use super::{
    BuiltinDtsType as Builtin, CollectedAnalysisInputs, DeclarationId, ResolvedType, TypeTerm,
    merge_type_terms,
};
use crate::ast::{
    sexpr::{NameRes, SExpr},
    surface::{ParamShape, SurfaceForm, TypeAnnotation},
};
use crate::reader::source_loc::Span;
use std::collections::HashMap;

struct Proof<'a> {
    forms: &'a [SurfaceForm],
    collected: &'a CollectedAnalysisInputs,
}

type Scope = HashMap<String, TypeTerm>;

pub(in crate::analysis) fn return_annotations(
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> Vec<(Span, String)> {
    let proof = Proof { forms, collected };
    let mut result = Vec::new();
    for form in forms {
        let SurfaceForm::Func { clauses, .. } = form else {
            continue;
        };
        for clause in clauses {
            if clause.returns.is_some() || clause.pre.is_some() || clause.post.is_some() {
                continue;
            }
            let Some(mut scope) = proof.parameters(&clause.args, &HashMap::new()) else {
                continue;
            };
            if let Some(term) = proof.body(&clause.body, &mut scope)
                && (!matches!(term, TypeTerm::Function { .. })
                    || matches!(clause.body.as_slice(), [body] if matches!(
                        crate::classifier::classify_nested_statement(body), Some(SurfaceForm::Fn { .. }))))
                && (!matches!(term, TypeTerm::Application { .. })
                    || clause.body.iter().all(portable_applied_conditions))
                && let Some(spelling) = proof.spelling(&term)
            {
                result.push((clause.span, spelling));
            }
        }
    }
    result
}

// Public checked applied returns recognise comparisons of direct primitive
// operands. Keep the optional edit within that portable expression subset.
fn portable_applied_conditions(expr: &SExpr) -> bool {
    let Some(parts) = expr.as_syntax_list() else {
        return true;
    };
    let head = parts.first().and_then(SExpr::as_form_head);
    let direct = |e: &SExpr| {
        matches!(
            e,
            SExpr::Atom(_) | SExpr::Number { .. } | SExpr::String { .. } | SExpr::Bool { .. }
        )
    };
    let condition = |e: &SExpr| {
        direct(e)
            || e.as_syntax_list().is_some_and(|p| {
                matches!(
                    p.first().and_then(SExpr::as_form_head),
                    Some("=" | "!=" | "<" | ">" | "<=" | ">=")
                ) && p.len() == 3
                    && p[1..].iter().all(direct)
            })
    };
    if matches!(head, Some("if" | "?")) && !parts.get(1).is_some_and(condition) {
        return false;
    }
    if head == Some("cond")
        && !parts[1..].iter().all(|branch| {
            branch.as_syntax_list().is_some_and(|p| {
                p.len() == 2 && (p[0].as_keyword() == Some("else") || condition(&p[0]))
            })
        })
    {
        return false;
    }
    parts.iter().all(portable_applied_conditions)
}

impl Proof<'_> {
    fn annotation(&self, annotation: &TypeAnnotation) -> Option<TypeTerm> {
        if annotation.application.is_some() {
            return None;
        }
        let builtin = match annotation.name.as_str() {
            "number" => Builtin::Number,
            "string" => Builtin::String,
            "boolean" => Builtin::Boolean,
            _ => {
                let occurrence = annotation.occurrence?;
                let owner = self
                    .collected
                    .lexical_owners
                    .annotation_owners()
                    .find_map(|(id, owner)| (id == occurrence).then_some(owner))?;
                let ordinal = self.collected.local_types.owner_source_ordinal(owner)?;
                let declaration = self
                    .collected
                    .local_types
                    .declaration_at_forms(self.forms, ordinal)?;
                if !declaration.parameters.is_empty() {
                    return None;
                }
                return Some(TypeTerm::Nominal(owner.declaration.clone()));
            }
        };
        Some(TypeTerm::Builtin(builtin))
    }

    fn parameters(&self, params: &[ParamShape], outer: &Scope) -> Option<Scope> {
        let mut scope = outer.clone();
        let mut names = std::collections::HashSet::new();
        for param in params {
            let ParamShape::Simple(param) = param else {
                return None;
            };
            if param.is_rest || param.default_value.is_some() || !names.insert(&param.name) {
                return None;
            }
            // Unknown annotations still mask an outer binding of the same name.
            scope.insert(
                param.name.clone(),
                self.annotation(&param.type_ann)
                    .unwrap_or(TypeTerm::Builtin(Builtin::Any)),
            );
        }
        Some(scope)
    }

    fn body(&self, body: &[SExpr], scope: &mut Scope) -> Option<TypeTerm> {
        let (last, prefix) = body.split_last()?;
        for expr in prefix {
            self.expression(expr, scope)?;
        }
        if matches!(
            crate::classifier::classify_nested_statement(last),
            Some(SurfaceForm::Bind { .. } | SurfaceForm::BindGroup { .. })
        ) {
            return None;
        }
        self.expression(last, scope)
    }

    fn binding(
        &self,
        name: &SExpr,
        ann: Option<&TypeAnnotation>,
        value: &SExpr,
        scope: &mut Scope,
    ) -> Option<TypeTerm> {
        let name = name.as_atom()?;
        if name == "_" {
            return None;
        }
        let term = self.expression(value, scope)?;
        // A partial constructor may acquire evidence only at a branch join.
        self.spelling(&term)?;
        if let Some(ann) = ann
            && self.annotation(ann)? != term
        {
            return None;
        }
        scope.insert(name.to_owned(), term.clone());
        Some(term)
    }

    fn expression(&self, expr: &SExpr, scope: &mut Scope) -> Option<TypeTerm> {
        use TypeTerm::Builtin as B;
        match expr {
            SExpr::Number { value, .. } if value.is_finite() => return Some(B(Builtin::Number)),
            SExpr::String { .. } => return Some(B(Builtin::String)),
            SExpr::Bool { .. } => return Some(B(Builtin::Boolean)),
            _ => {}
        }
        // Constructor identity is resolved by the same lexical owner pass as checking.
        let parts = expr.as_syntax_list();
        let constructor_head = parts.and_then(|xs| xs.first()).unwrap_or(expr);
        if let Some(id) = constructor_head.qualified_call_id() {
            let owners = &self.collected.lexical_owners;
            let case = if parts.is_some() {
                owners.qualified_call_case(id)
            } else {
                owners.qualified_value_case(id)
            }?;
            let ordinal = self
                .collected
                .local_types
                .owner_source_ordinal(&case.owner)?;
            let declaration = self
                .collected
                .local_types
                .declaration_at_forms(self.forms, ordinal)?;
            let constructor = declaration.constructors.get(case.constructor_index)?;
            let actuals = parts.map_or(&[][..], |xs| &xs[1..]);
            if actuals.len() != constructor.fields.len() {
                return None;
            }
            let owner = case.owner.declaration.clone();
            let generic = self
                .collected
                .local_types
                .generic_graph
                .as_ref()
                .and_then(|graph| graph.owners.iter().find(|g| g.owner.declaration == owner));
            let mut slots = vec![None; declaration.parameters.len()];
            for (index, actual) in actuals.iter().enumerate() {
                let term = self.expression(actual, &mut scope.clone())?;
                // Reject incomplete nested values until their own branches establish all slots.
                self.spelling(&term)?;
                if let Some(generic) = generic {
                    let field = generic.fields.iter().find(|f| {
                        f.constructor == constructor.name
                            && f.field == constructor.fields[index].name
                    })?;
                    self.match_field(&field.ty, &term, &owner, &mut slots)?;
                } else {
                    let field = constructor.field_types.get(index)?;
                    let expected = match field.name.as_str() {
                        "number" => B(Builtin::Number),
                        "string" => B(Builtin::String),
                        "boolean" => B(Builtin::Boolean),
                        _ => {
                            let field_owner = self.collected.local_types.external_field_owner(
                                ordinal,
                                case.constructor_index,
                                index,
                            )?;
                            TypeTerm::Nominal(field_owner.declaration.clone())
                        }
                    };
                    if term != expected {
                        return None;
                    }
                }
            }
            return if generic.is_none() {
                Some(TypeTerm::Nominal(owner))
            } else if slots.iter().all(Option::is_some) {
                Some(TypeTerm::Application {
                    owner,
                    arguments: slots.into_iter().flatten().collect(),
                })
            } else {
                Some(TypeTerm::PartialApplication {
                    owner,
                    arguments: slots,
                })
            };
        }
        if expr.name_res() == NameRes::BindingRef {
            return scope.get(expr.as_atom()?).cloned();
        }
        match crate::classifier::classify_nested_statement(expr) {
            Some(SurfaceForm::Bind {
                name,
                type_ann,
                value,
                ..
            }) => return self.binding(&name, type_ann.as_ref(), &value, scope),
            Some(SurfaceForm::BindGroup { bindings, .. }) => {
                let mut last = None;
                for b in bindings {
                    last = Some(self.binding(&b.name, b.type_ann.as_ref(), &b.value, scope)?);
                }
                return last;
            }
            Some(SurfaceForm::Let { bindings, body, .. }) => {
                let mut inner = scope.clone();
                for b in bindings {
                    self.binding(&b.name, b.type_ann.as_ref(), &b.value, &mut inner)?;
                }
                return self.body(&body, &mut inner);
            }
            Some(SurfaceForm::Do { body, .. }) => return self.body(&body, &mut scope.clone()),
            Some(SurfaceForm::Fn { params, body, .. }) => {
                let mut inner = self.parameters(&params, scope)?;
                let arguments = params
                    .iter()
                    .map(|p| match p {
                        ParamShape::Simple(p) => self.annotation(&p.type_ann),
                        _ => None,
                    })
                    .collect::<Option<Vec<_>>>()?;
                let result = self.body(&body, &mut inner)?;
                self.spelling(&result)?;
                return Some(TypeTerm::Function {
                    arguments,
                    result: Box::new(result),
                });
            }
            _ => {}
        }
        let (head, args) = parts?.split_first()?;
        match (head.as_form_head()?, args) {
            ("if" | "?", [test, yes, no]) => {
                if let SExpr::Bool { value, .. } = test {
                    return self.expression(if *value { yes } else { no }, &mut scope.clone());
                }
                let test = self.expression(test, &mut scope.clone())?;
                if !matches!(
                    test,
                    B(Builtin::Boolean | Builtin::Number | Builtin::String)
                ) {
                    return None;
                }
                let yes = self.expression(yes, &mut scope.clone())?;
                let no = self.expression(no, &mut scope.clone())?;
                merge_type_terms(&yes, &no)
            }
            ("cond", branches) => {
                let mut result = None;
                for branch in branches {
                    let [test, value] = branch.as_syntax_list()? else {
                        return None;
                    };
                    let terminal = test.as_keyword() == Some("else")
                        || matches!(test, SExpr::Bool { value: true, .. });
                    if matches!(test, SExpr::Bool { value: false, .. }) {
                        continue;
                    }
                    if !terminal {
                        let test = self.expression(test, &mut scope.clone())?;
                        if !matches!(
                            test,
                            B(Builtin::Boolean | Builtin::Number | Builtin::String)
                        ) {
                            return None;
                        }
                    }
                    let value = self.expression(value, &mut scope.clone())?;
                    result = Some(match result {
                        Some(previous) => merge_type_terms(&previous, &value)?,
                        None => value,
                    });
                    if terminal {
                        return result;
                    }
                }
                None
            }
            ("not", [a]) => {
                let a = self.expression(a, &mut scope.clone())?;
                matches!(a, B(Builtin::Boolean | Builtin::Number | Builtin::String))
                    .then_some(B(Builtin::Boolean))
            }
            ("=" | "!=" | "<" | ">" | "<=" | ">=", [a, b]) => {
                let a = self.expression(a, &mut scope.clone())?;
                let b = self.expression(b, &mut scope.clone())?;
                (matches!(a, B(Builtin::Boolean | Builtin::Number | Builtin::String))
                    && matches!(b, B(Builtin::Boolean | Builtin::Number | Builtin::String)))
                .then_some(B(Builtin::Boolean))
            }
            (op @ ("+" | "-" | "*"), [a, b]) => {
                let left = self.expression(a, &mut scope.clone())?;
                let right = self.expression(b, &mut scope.clone())?;
                if op == "+"
                    && (left == B(Builtin::String) || right == B(Builtin::String))
                    && matches!(
                        left,
                        B(Builtin::Number | Builtin::String | Builtin::Boolean)
                    )
                    && matches!(
                        right,
                        B(Builtin::Number | Builtin::String | Builtin::Boolean)
                    )
                {
                    return Some(B(Builtin::String));
                }
                let safe_literal = |x: &SExpr| {
                    matches!(x, SExpr::Number { value, .. }
                    if value.is_finite() && (op != "*" || *value != 0.0))
                };
                (left == B(Builtin::Number)
                    && right == B(Builtin::Number)
                    && (safe_literal(a) || safe_literal(b)))
                .then_some(B(Builtin::Number))
            }
            _ => None,
        }
    }

    fn match_field(
        &self,
        field: &ResolvedType,
        term: &TypeTerm,
        owner: &DeclarationId,
        slots: &mut [Option<TypeTerm>],
    ) -> Option<()> {
        match (field, term) {
            (
                ResolvedType::Parameter {
                    owner: field_owner,
                    slot,
                },
                _,
            ) if field_owner == owner => {
                let target = slots.get_mut(*slot)?;
                if target.as_ref().is_some_and(|old| old != term) {
                    return None;
                }
                *target = Some(term.clone());
            }
            (ResolvedType::Builtin(a), TypeTerm::Builtin(b)) if a == b => {}
            (ResolvedType::MonomorphicOwner(a), TypeTerm::Nominal(b)) if a == b => {}
            (
                ResolvedType::Application {
                    owner: a,
                    arguments: aa,
                },
                TypeTerm::Application {
                    owner: b,
                    arguments: bb,
                },
            ) if a == b && aa.len() == bb.len() => {
                for (a, b) in aa.iter().zip(bb) {
                    self.match_field(a, b, owner, slots)?;
                }
            }
            _ => return None,
        }
        Some(())
    }

    fn spelling(&self, term: &TypeTerm) -> Option<String> {
        let name = |id: &DeclarationId| {
            (0..self.forms.len()).find_map(|i| {
                let owner = self.collected.local_types.owner_at(i)?;
                (owner.declaration == *id)
                    .then(|| {
                        self.collected
                            .local_types
                            .source_owner_name(&owner, self.forms)
                    })
                    .flatten()
                    .map(str::to_owned)
            })
        };
        match term {
            TypeTerm::Builtin(Builtin::Number) => Some(":number".into()),
            TypeTerm::Builtin(Builtin::String) => Some(":string".into()),
            TypeTerm::Builtin(Builtin::Boolean) => Some(":boolean".into()),
            TypeTerm::Nominal(id) => Some(format!(":{}", name(id)?)),
            TypeTerm::Application { owner, arguments } => Some(format!(
                "(:{} {})",
                name(owner)?,
                arguments
                    .iter()
                    .map(|t| self.spelling(t))
                    .collect::<Option<Vec<_>>>()?
                    .join(" ")
            )),
            TypeTerm::Function { arguments, result } => Some(format!(
                "(:-> ({}) {})",
                arguments
                    .iter()
                    .map(|t| self.spelling(t))
                    .collect::<Option<Vec<_>>>()?
                    .join(" "),
                self.spelling(result)?
            )),
            _ => None,
        }
    }
}
