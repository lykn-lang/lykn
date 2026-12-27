//! Pass 1: Local macro compilation.
//!
//! This pass extracts `(macro name params body...)` forms from the top-level,
//! compiles each to a JavaScript function body via Deno, and stores the result
//! in the macro environment. An iterative fixed-point algorithm handles macros
//! that depend on other macros defined in the same file: each pass compiles
//! macros whose dependencies are already resolved, repeating until all macros
//! are compiled or a circular dependency is detected.
//!
//! Non-macro forms are returned unchanged for Pass 2.

use crate::ast::sexpr::SExpr;
use crate::diagnostics::serializer::serialize_sexpr;
use crate::error::LyknError;

use super::deno::DenoSubprocess;
use super::{CompiledMacro, MacroEnv};

/// Compile all local `(macro ...)` definitions, returning the remaining
/// non-macro forms.
///
/// Macros are compiled in dependency order. If macro A's body references macro
/// B (which is also being defined in this file), B will be compiled first.
/// True circular dependencies produce an error.
pub fn compile_local_macros(
    forms: Vec<SExpr>,
    deno: &mut DenoSubprocess,
    env: &mut MacroEnv,
) -> Result<Vec<SExpr>, LyknError> {
    let mut macro_forms = Vec::new();
    let mut other_forms = Vec::new();
    // DD-60 D1 / DD-61 §A3: a `(macro …)` head that is lexically shadowed by a
    // preceding top-level binding (`(bind macro …)`, a destructuring binder, an
    // `import` local) is a plain call to that binding, not a macro definition —
    // mirror pass 2's light binding-scan so the two passes agree on scope.
    let mut shadowed: Vec<String> = Vec::new();

    for form in forms {
        let is_def = is_macro_def(&form) && !shadowed.iter().any(|n| n == "macro");
        // Names this top-level form declares for the siblings that follow it.
        let hoist = crate::resolver::enclosing_declaration_sites(&form, &shadowed)
            .into_iter()
            .map(|site| site.name)
            .collect::<Vec<_>>();
        if is_def {
            macro_forms.push(form);
        } else {
            other_forms.push(form);
        }
        shadowed.extend(hoist);
    }

    if macro_forms.is_empty() {
        return Ok(other_forms);
    }

    // Collect the names of all macros being defined in this batch so we
    // can detect inter-macro dependencies.
    let all_macro_names: Vec<String> = macro_forms.iter().filter_map(macro_name).collect();

    // Iterative fixed-point: each iteration should compile at least one
    // macro. If an iteration makes no progress, the remaining macros form
    // a dependency cycle.
    let mut pending = macro_forms;

    loop {
        if pending.is_empty() {
            break;
        }

        let mut still_pending = Vec::new();
        let mut progress = false;

        for form in pending {
            let name = macro_name(&form).unwrap_or_default();

            // Check whether this macro depends on any not-yet-compiled macros
            // from the current batch.
            let deps = find_local_deps(&form, &all_macro_names, env);
            if deps.iter().any(|d| !env.contains_key(d)) {
                still_pending.push(form);
            } else {
                // Check for duplicate definition.
                if env.contains_key(&name) {
                    return Err(LyknError::Read {
                        message: format!("duplicate macro definition: '{name}'"),
                        location: form.span().start,
                    });
                }

                // Compile the macro via Deno.
                if let Some(params) = form.as_list().and_then(|items| items.get(2))
                    && matches!(
                        params,
                        SExpr::List {
                            origin: Some(_),
                            ..
                        }
                    )
                {
                    return Err(LyknError::Read {
                        message: "macro parameters require a parenthesized syntax list".to_string(),
                        location: params.span().start,
                    });
                }
                let source = serialize_sexpr(&form);
                let js_body = deno.compile_macro(&source)?;

                env.insert(
                    name.clone(),
                    CompiledMacro {
                        name: name.clone(),
                        implementation: super::MacroImplementation::Lykn(js_body),
                    },
                );
                progress = true;
            }
        }

        if !progress && !still_pending.is_empty() {
            let names: Vec<String> = still_pending.iter().filter_map(macro_name).collect();
            return Err(LyknError::Read {
                message: format!("circular macro dependency among: {}", names.join(", ")),
                location: still_pending[0].span().start,
            });
        }

        pending = still_pending;
    }

    Ok(other_forms)
}

/// Check whether a form is a `(macro ...)` definition.
fn is_macro_def(form: &SExpr) -> bool {
    if let SExpr::List { values, .. } = form
        && let Some(value) = values.first().and_then(|e| e.as_atom())
    {
        return value == "macro";
    }
    false
}

/// Extract the name from a `(macro name ...)` form.
fn macro_name(form: &SExpr) -> Option<String> {
    if let SExpr::List { values, .. } = form
        && values.len() >= 2
        && let Some(name) = values[1].as_atom()
    {
        return Some(name.to_string());
    }
    None
}

/// Find atoms in the macro body that reference other macros being defined
/// in this batch but not yet compiled.
///
/// This is a conservative heuristic: it collects all atom values from the
/// body and intersects with the set of local macro names minus those already
/// in the environment.
fn find_local_deps(form: &SExpr, all_local_names: &[String], env: &MacroEnv) -> Vec<String> {
    let mut atoms = Vec::new();
    if let SExpr::List { values, .. } = form {
        // values[0] = "macro", values[1] = name, values[2] = params, values[3..] = body
        if values.len() >= 4 {
            for body_form in &values[3..] {
                collect_atoms(body_form, &mut atoms);
            }
        }
    }
    atoms.sort();
    atoms.dedup();

    // Keep only names that are local macros not yet compiled.
    atoms
        .into_iter()
        .filter(|a| all_local_names.contains(a) && !env.contains_key(a))
        .collect()
}

/// Recursively collect all atom values from an S-expression tree.
fn collect_atoms(form: &SExpr, atoms: &mut Vec<String>) {
    match form {
        a @ SExpr::Atom { .. } => atoms.push(a.as_atom().unwrap().to_string()),
        SExpr::List { values, .. } => {
            for v in values {
                collect_atoms(v, atoms);
            }
        }
        SExpr::Cons { car, cdr, .. } => {
            collect_atoms(car, atoms);
            collect_atoms(cdr, atoms);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::source_loc::Span;

    fn s() -> Span {
        Span::default()
    }

    #[test]
    fn test_is_macro_def_true() {
        let form = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("macro".to_string(), s()),
                SExpr::atom("when".to_string(), s()),
                SExpr::List {
                    origin: None,
                    values: vec![SExpr::atom("test".to_string(), s())],
                    span: s(),
                },
                SExpr::atom("body".to_string(), s()),
            ],
            span: s(),
        };
        assert!(is_macro_def(&form));
    }

    #[test]
    fn test_is_macro_def_false() {
        let form = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("define".to_string(), s()),
                SExpr::atom("x".to_string(), s()),
            ],
            span: s(),
        };
        assert!(!is_macro_def(&form));
    }

    #[test]
    fn test_is_macro_def_non_list() {
        let form = SExpr::atom("macro".to_string(), s());
        assert!(!is_macro_def(&form));
    }

    #[test]
    fn test_macro_name_extraction() {
        let form = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("macro".to_string(), s()),
                SExpr::atom("when".to_string(), s()),
                SExpr::List {
                    origin: None,
                    values: vec![],
                    span: s(),
                },
            ],
            span: s(),
        };
        assert_eq!(macro_name(&form), Some("when".to_string()));
    }

    #[test]
    fn test_macro_name_none_for_short_list() {
        let form = SExpr::List {
            origin: None,
            values: vec![SExpr::atom("macro".to_string(), s())],
            span: s(),
        };
        assert_eq!(macro_name(&form), None);
    }

    #[test]
    fn test_macro_name_none_for_non_atom_name() {
        let form = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("macro".to_string(), s()),
                SExpr::Number {
                    value: 42.0,
                    span: s(),
                },
            ],
            span: s(),
        };
        assert_eq!(macro_name(&form), None);
    }

    #[test]
    fn test_collect_atoms() {
        let form = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("if".to_string(), s()),
                SExpr::atom("test".to_string(), s()),
                SExpr::Number {
                    value: 1.0,
                    span: s(),
                },
                SExpr::List {
                    origin: None,
                    values: vec![SExpr::atom("nested".to_string(), s())],
                    span: s(),
                },
            ],
            span: s(),
        };
        let mut atoms = Vec::new();
        collect_atoms(&form, &mut atoms);
        assert_eq!(atoms, vec!["if", "test", "nested"]);
    }

    #[test]
    fn test_find_local_deps() {
        // (macro my-when (test body) (other-macro test body))
        let form = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("macro".to_string(), s()),
                SExpr::atom("my-when".to_string(), s()),
                SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("test".to_string(), s()),
                        SExpr::atom("body".to_string(), s()),
                    ],
                    span: s(),
                },
                // body references "other-macro"
                SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("other-macro".to_string(), s()),
                        SExpr::atom("test".to_string(), s()),
                    ],
                    span: s(),
                },
            ],
            span: s(),
        };

        let all_names = vec!["my-when".to_string(), "other-macro".to_string()];
        let env = MacroEnv::new();
        let deps = find_local_deps(&form, &all_names, &env);
        assert_eq!(deps, vec!["other-macro"]);
    }

    #[test]
    fn test_find_local_deps_already_compiled() {
        let form = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("macro".to_string(), s()),
                SExpr::atom("my-when".to_string(), s()),
                SExpr::List {
                    origin: None,
                    values: vec![],
                    span: s(),
                },
                SExpr::List {
                    origin: None,
                    values: vec![SExpr::atom("other-macro".to_string(), s())],
                    span: s(),
                },
            ],
            span: s(),
        };

        let all_names = vec!["my-when".to_string(), "other-macro".to_string()];

        // "other-macro" is already compiled.
        let mut env = MacroEnv::new();
        env.insert(
            "other-macro".to_string(),
            CompiledMacro {
                name: "other-macro".to_string(),
                implementation: super::super::MacroImplementation::Lykn(
                    "/* compiled */".to_string(),
                ),
            },
        );

        let deps = find_local_deps(&form, &all_names, &env);
        assert!(deps.is_empty());
    }

    #[test]
    fn test_compile_local_macros_no_macros() {
        // When there are no macro forms, all forms pass through unchanged.
        // We don't need deno for this case since the early return fires.
        let forms = [
            SExpr::List {
                origin: None,
                values: vec![
                    SExpr::atom("define".to_string(), s()),
                    SExpr::atom("x".to_string(), s()),
                ],
                span: s(),
            },
            SExpr::Number {
                value: 42.0,
                span: s(),
            },
        ];

        // We need a DenoSubprocess but it won't be used. If deno is not
        // available, verify the early return path by checking the partition.
        let macro_count = forms.iter().filter(|f| is_macro_def(f)).count();
        assert_eq!(macro_count, 0);
        // The function returns early with all forms when no macros exist.
    }
}
