//! Check reader-created containers in executable grammar roles after resolution.
//!
//! The macro-free expansion fast path leaves forms untouched. This walk also
//! covers check-only compilation, which stops before nested forms are emitted.

use crate::ast::sexpr::SExpr;
use crate::error::LyknError;
use crate::lexical_regions::{ClassMemberRegions, at_path};
use crate::resolver::{ScopePlan, scope_plan};

/// Validate grouping in resolved executable forms without changing the tree.
pub fn validate_reader_intent(forms: &[SExpr]) -> Result<(), LyknError> {
    for form in forms {
        visit(form)?;
    }
    Ok(())
}

fn visit(form: &SExpr) -> Result<(), LyknError> {
    let Some(values) = form.as_list() else {
        return Ok(());
    };
    let head = values.first().and_then(SExpr::as_form_head);
    if matches!(head, Some("quote" | "macro")) {
        return Ok(());
    }
    if head.is_some() {
        super::pass2::validate_reader_groups(form)?;
    } else {
        for value in values {
            visit(value)?;
        }
        return Ok(());
    }
    if head == Some("export") {
        if let Some(inner) = values.get(1)
            && inner
                .as_list()
                .and_then(|items| items.first())
                .and_then(SExpr::as_form_head)
                .is_some_and(|name| {
                    matches!(
                        name,
                        "bind" | "func" | "genfunc" | "type" | "class" | "class-expr" | "async"
                    )
                })
        {
            visit(inner)?;
        }
        return Ok(());
    }
    if matches!(head, Some("type" | "import" | "exports")) {
        return Ok(());
    }
    if matches!(head, Some("if-let" | "when-let")) {
        if let Some(value) = values
            .get(1)
            .and_then(SExpr::as_list)
            .and_then(|pair| pair.get(1))
        {
            visit(value)?;
        }
        for value in values.get(2..).unwrap_or_default() {
            visit(value)?;
        }
        return Ok(());
    }
    if matches!(head, Some("object" | "kernel:object")) {
        use crate::semantic_roles::{ObjectPropertyRole, object_property_role};
        for property in &values[1..] {
            if matches!(
                property,
                SExpr::List {
                    origin: Some(_),
                    ..
                }
            ) {
                return Err(LyknError::Read {
                    message: "object property requires a parenthesized syntax list".into(),
                    location: property.span().start,
                });
            }
            let items = property.as_list().unwrap_or_default();
            match object_property_role(property) {
                ObjectPropertyRole::Shorthand => {}
                ObjectPropertyRole::Value => visit(property)?,
                ObjectPropertyRole::Pair => {
                    if let Some(value) = items.get(1) {
                        visit(value)?;
                    }
                }
                ObjectPropertyRole::Dynamic => {
                    for value in items.iter().take(2) {
                        visit(value)?;
                    }
                }
                ObjectPropertyRole::Computed => {
                    if let Some(key) = items
                        .first()
                        .and_then(SExpr::as_list)
                        .and_then(|marker| marker.get(1))
                    {
                        visit(key)?;
                    }
                    if let Some(value) = items.get(1) {
                        visit(value)?;
                    }
                }
            }
        }
        return Ok(());
    }
    if head == Some("cond") {
        for clause in &values[1..] {
            if let Some(items) = clause.as_list() {
                for item in items {
                    visit(item)?;
                }
            }
        }
        return Ok(());
    }
    match scope_plan(form, &[]) {
        ScopePlan::ScopedLet { slots } => {
            if let Some(items) = values.get(1).and_then(SExpr::as_list) {
                for slot in slots {
                    if let Some(pattern) = items.get(slot.name_index) {
                        for value in crate::lexical_regions::pattern_expression_values(pattern) {
                            visit(value)?;
                        }
                    }
                    if let Some(value) = items.get(slot.value_index) {
                        visit(value)?;
                    }
                }
            }
            for value in &values[2..] {
                visit(value)?;
            }
        }
        ScopePlan::GroupedBind { slots } => {
            for slot in slots {
                if let Some(pattern) = values.get(slot.name_index) {
                    for value in crate::lexical_regions::pattern_expression_values(pattern) {
                        visit(value)?;
                    }
                }
                if let Some(value) = values.get(slot.value_index) {
                    visit(value)?;
                }
            }
        }
        ScopePlan::Match { subject, clauses } => {
            if let Some(subject) = subject {
                visit(subject)?;
            }
            for clause in clauses.into_iter().flatten() {
                if let Some((_, guard)) = clause.guard {
                    visit(guard)?;
                }
                for value in clause.body {
                    visit(value)?;
                }
            }
        }
        ScopePlan::SourceFunction(Some(layout)) => {
            for clause in layout.clauses {
                for path in clause
                    .pattern_paths
                    .iter()
                    .map(|p| &p.path)
                    .chain(&clause.pre_paths)
                    .chain(&clause.body_paths)
                    .chain(&clause.post_paths)
                {
                    if let Some(value) = at_path(form, path) {
                        visit(value)?;
                    }
                }
            }
        }
        ScopePlan::Class(Some(layout)) => {
            for path in &layout.base_paths {
                if let Some(value) = at_path(form, path) {
                    visit(value)?;
                }
            }
            for member in &layout.members {
                visit_member(form, member)?;
            }
        }
        ScopePlan::SourceFunction(None) | ScopePlan::Class(None) => {}
        ScopePlan::Body { body_start: 0, .. } => {
            for value in values.iter().skip(1) {
                visit(value)?;
            }
        }
        ScopePlan::Sequence if crate::resolver::single_binding_index(values).is_some() => {
            let index = crate::resolver::single_binding_index(values).unwrap();
            for (i, value) in values.iter().enumerate().skip(1) {
                if i == index {
                    for expression in crate::lexical_regions::pattern_expression_values(value) {
                        visit(expression)?;
                    }
                } else {
                    visit(value)?;
                }
            }
        }
        _ => {
            for value in values {
                visit(value)?;
            }
        }
    }
    Ok(())
}

fn visit_member(form: &SExpr, member: &ClassMemberRegions) -> Result<(), LyknError> {
    if let Some(inner) = &member.inner {
        visit_member(form, inner)?;
    }
    for path in member
        .pattern_paths
        .iter()
        .map(|p| &p.path)
        .chain(&member.body_paths)
        .chain(&member.init_paths)
    {
        if let Some(value) = at_path(form, path) {
            visit(value)?;
        }
    }
    Ok(())
}
