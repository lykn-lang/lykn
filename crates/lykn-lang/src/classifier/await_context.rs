//! Validate suspension in expanded, resolved source before lowering introduces
//! synthetic functions. Each callable and class initializer owns its context.

use crate::ast::sexpr::SExpr;
use crate::diagnostics::{Diagnostic, Severity};
use crate::lexical_regions::{
    ClassMemberGrammar, ClassMemberRegions, FunctionGrammar, at_path, class_regions,
    function_regions, pattern_expression_values,
};
use crate::semantic_roles::{ObjectPropertyRole, object_property_role};

use super::forms::bind_binding_arg_slots;

#[derive(Clone, Copy)]
enum Region {
    Module,
    Async,
    Sync,
    Formal,
    Field,
}

impl Region {
    fn restriction(self) -> Option<&'static str> {
        match self {
            Self::Module | Self::Async => None,
            Self::Sync => Some("synchronous callable"),
            Self::Formal => Some("formal initializer"),
            Self::Field => Some("class field initializer"),
        }
    }
}

fn head(expr: &SExpr) -> Option<&str> {
    expr.as_list()?.first()?.as_form_head()
}

/// Check executable slots only. The caller supplies resolved, expanded forms.
pub fn validate(forms: &[SExpr]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for form in forms {
        walk(form, Region::Module, &mut out);
    }
    out
}

fn walk(expr: &SExpr, region: Region, out: &mut Vec<Diagnostic>) {
    let values = match expr {
        SExpr::List { values, .. } => values,
        SExpr::Cons { car, cdr, .. } => {
            walk(car, region, out);
            walk(cdr, region, out);
            return;
        }
        _ => return,
    };
    let Some(first) = values.first() else {
        return;
    };
    let Some(name) = first.as_form_head() else {
        for child in values {
            walk(child, region, out);
        }
        return;
    };
    let base = name.strip_prefix("kernel:").unwrap_or(name);
    // Unknown escapes belong to the classifier's existing diagnostic path.
    if name.starts_with("kernel:") && !super::dispatch::is_kernel_form(base) {
        return;
    }
    if matches!(
        base,
        "quote"
            | "quasiquote"
            | "syntax-quote"
            | "macro"
            | "type"
            | "import"
            | "import-macros"
            | "exports"
    ) {
        return;
    }
    if matches!(base, "await" | "for-await-of")
        && let Some(reason) = region.restriction()
    {
        out.push(Diagnostic {
            severity: Severity::Error,
            message: format!("{base} is not allowed in {reason}"),
            span: first.span(),
            suggestion: Some("use an async callable or await at module level".into()),
        });
    }
    if base == "async" {
        if let Some(inner) = values.get(1) {
            if is_callable(inner) {
                callable(inner, Region::Async, out);
            } else {
                // Async grants authority only to an actual callable operand.
                walk(inner, region, out);
            }
        }
        return;
    }
    if is_callable(expr) {
        callable(expr, Region::Sync, out);
        return;
    }
    match base {
        "class" | "class-expr" => {
            if let Some(layout) = class_regions(expr) {
                // The class writer uses only the first superclass expression.
                if let Some(path) = layout.base_paths.first()
                    && let Some(base) = at_path(expr, path)
                {
                    walk(base, region, out);
                }
                for member in &layout.members {
                    class_member(expr, member, region, false, out);
                }
            }
        }
        "object" => {
            for property in &values[1..] {
                let parts = property.as_list();
                match object_property_role(property) {
                    ObjectPropertyRole::Shorthand => {}
                    ObjectPropertyRole::Value => walk(property, region, out),
                    ObjectPropertyRole::Pair => {
                        if let Some(value) = parts.and_then(|p| p.get(1)) {
                            walk(value, region, out);
                        }
                    }
                    ObjectPropertyRole::Dynamic => {
                        for value in parts.unwrap_or_default().iter().take(2) {
                            walk(value, region, out);
                        }
                    }
                    ObjectPropertyRole::Computed => {
                        if let Some(key) = parts
                            .and_then(|p| p.first())
                            .and_then(SExpr::as_list)
                            .and_then(|p| p.get(1))
                        {
                            walk(key, region, out);
                        }
                        if let Some(value) = parts.and_then(|p| p.get(1)) {
                            walk(value, region, out);
                        }
                    }
                }
            }
        }
        "obj" => {
            for pair in values[1..].chunks(2) {
                if let Some(value) = pair.get(1) {
                    walk(value, region, out);
                }
            }
        }
        "bind" | "let" if base == "bind" || values.get(1).and_then(SExpr::as_list).is_some() => {
            let args = if base == "let" {
                values.get(1).and_then(SExpr::as_list).unwrap_or_default()
            } else {
                &values[1..]
            };
            for (name, value, _) in bind_binding_arg_slots(args) {
                for default in pattern_expression_values(&args[name]) {
                    walk(default, region, out);
                }
                walk(&args[value], region, out);
            }
            if base == "let" {
                for body in &values[2..] {
                    walk(body, region, out);
                }
            }
        }
        "const" | "let" | "var" => {
            if let Some(pattern) = values.get(1) {
                for default in pattern_expression_values(pattern) {
                    walk(default, region, out);
                }
            }
            for value in values.iter().skip(2) {
                walk(value, region, out);
            }
        }
        "match" => {
            if let Some(subject) = values.get(1) {
                walk(subject, region, out);
            }
            for clause in values.iter().skip(2).filter_map(SExpr::as_list) {
                let start = if clause.get(1).and_then(SExpr::as_keyword) == Some("when") {
                    if let Some(guard) = clause.get(2) {
                        walk(guard, region, out);
                    }
                    3
                } else {
                    1
                };
                for body in clause.iter().skip(start) {
                    walk(body, region, out);
                }
            }
        }
        "cond" | "switch" => {
            let start = if base == "switch" {
                if let Some(subject) = values.get(1) {
                    walk(subject, region, out);
                }
                2
            } else {
                1
            };
            for clause in values.iter().skip(start).filter_map(SExpr::as_list) {
                for value in clause {
                    walk(value, region, out);
                }
            }
        }
        "try" | "catch" | "finally" => {
            let start = usize::from(base == "catch") + 1;
            if base == "catch"
                && let Some(pattern) = values.get(1)
            {
                for default in pattern_expression_values(pattern) {
                    walk(default, region, out);
                }
            }
            for child in values.iter().skip(start) {
                walk(child, region, out);
            }
        }
        "for-of" | "for-in" | "for-await-of" => {
            if let Some(pattern) = values.get(1) {
                for default in pattern_expression_values(pattern) {
                    walk(default, region, out);
                }
            }
            for child in values.iter().skip(2) {
                walk(child, region, out);
            }
        }
        "if-let" | "when-let" => {
            if let Some(pair) = values.get(1).and_then(SExpr::as_list)
                && let Some(value) = pair.get(1)
            {
                walk(value, region, out);
            }
            for child in values.iter().skip(2) {
                walk(child, region, out);
            }
        }
        _ => {
            for child in &values[1..] {
                walk(child, region, out);
            }
        }
    }
}

fn is_callable(expr: &SExpr) -> bool {
    matches!(
        head(expr),
        Some(
            "func"
                | "genfunc"
                | "fn"
                | "genfn"
                | "lambda"
                | "function"
                | "function*"
                | "=>"
                | "kernel:function"
                | "kernel:function*"
                | "kernel:=>"
                | "kernel:lambda"
        )
    )
}

fn callable(expr: &SExpr, region: Region, out: &mut Vec<Diagnostic>) {
    let Some(layout) = function_regions(expr) else {
        return;
    };
    for clause in &layout.clauses {
        for path in &clause.pattern_paths {
            if let Some(value) = at_path(expr, path) {
                walk(value, Region::Formal, out);
            }
        }
        // Contract classification selects the first predicate in each group.
        // Generators have no postcondition.
        let post = (layout.grammar != FunctionGrammar::SourceGenfunc)
            .then(|| clause.post_paths.first())
            .flatten();
        for path in clause
            .pre_paths
            .first()
            .into_iter()
            .chain(&clause.body_paths)
            .chain(post)
        {
            if let Some(value) = at_path(expr, path) {
                walk(value, region, out);
            }
        }
    }
}

fn class_member(
    root: &SExpr,
    member: &ClassMemberRegions,
    surrounding: Region,
    is_async: bool,
    out: &mut Vec<Diagnostic>,
) {
    let Some(expr) = at_path(root, &member.path) else {
        return;
    };
    if member.grammar == ClassMemberGrammar::Wrapper {
        let async_wrapper = expr
            .as_list()
            .and_then(|v| v.first())
            .and_then(SExpr::as_atom)
            == Some("async");
        if let Some(inner) = &member.inner {
            class_member(root, inner, surrounding, is_async || async_wrapper, out);
        }
        return;
    }
    // The writer emits non-atom field and accessor names as expressions.
    // Regular method heads are raw property names.
    if matches!(
        member.grammar,
        ClassMemberGrammar::Field | ClassMemberGrammar::Getter | ClassMemberGrammar::Setter
    ) && let Some(key) = expr.as_list().and_then(|v| v.get(1))
        && key.as_atom().is_none()
    {
        walk(key, surrounding, out);
    }
    for path in &member.pattern_paths {
        if let Some(value) = at_path(root, path) {
            walk(value, Region::Formal, out);
        }
    }
    for path in &member.init_paths {
        if let Some(value) = at_path(root, path) {
            walk(value, Region::Field, out);
        }
    }
    let region = if is_async && member.grammar == ClassMemberGrammar::Method {
        Region::Async
    } else {
        Region::Sync
    };
    for path in &member.body_paths {
        if let Some(value) = at_path(root, path) {
            walk(value, region, out);
        }
    }
}
