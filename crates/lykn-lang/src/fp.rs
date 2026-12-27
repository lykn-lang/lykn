//! Compiler-owned local composition imports.
use crate::ast::sexpr::SExpr;

pub(crate) fn reserved_import(expr: &SExpr) -> bool {
    expr.as_syntax_list().is_some_and(|parts| {
        matches!(
            parts.first().and_then(SExpr::as_atom),
            Some("import" | "kernel:import")
        ) && matches!(parts.get(1), Some(SExpr::String { value, .. }) if value == "@lykn/fp")
    })
}

pub(crate) fn import_bindings(expr: &SExpr) -> Option<Vec<(String, String)>> {
    if !reserved_import(expr) {
        return None;
    }
    let parts = expr.as_syntax_list()?;
    if parts.len() != 3 || parts[0].as_atom() != Some("import") {
        return None;
    }
    let names = parts[2]
        .as_syntax_list()
        .filter(|names| !names.is_empty())?;
    let mut bindings: Vec<(String, String)> = Vec::new();
    for name in names {
        let (operation, local) = if let Some(alias) = name.as_syntax_list() {
            if alias.len() != 3 || alias[0].as_atom() != Some("alias") {
                return None;
            }
            (alias[1].as_atom()?, alias[2].as_atom()?)
        } else {
            (name.as_atom()?, name.as_atom()?)
        };
        if !matches!(operation, ">>=" | ">=>" | ">>>")
            || !valid_local(local)
            || bindings.iter().any(|(_, binding)| {
                crate::codegen::names::emitted_identifier_key(binding)
                    == crate::codegen::names::emitted_identifier_key(local)
            })
        {
            return None;
        }
        bindings.push((operation.to_owned(), local.to_owned()));
    }
    Some(bindings)
}

fn valid_local(local: &str) -> bool {
    if matches!(local, ">>=" | ">=>" | ">>>") {
        return true;
    }
    let emitted = crate::codegen::names::to_js_identifier(local);
    let mut chars = emitted.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first == '_' || first == '$' || first.is_ascii_alphabetic())
        && chars.all(|c| c == '_' || c == '$' || c.is_ascii_alphanumeric())
        && crate::binding::validate_reserved_binding(
            local,
            crate::binding::BindingKind::ImportLocal,
            Default::default(),
        )
        .is_none()
}
