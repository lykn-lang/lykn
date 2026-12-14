use crate::ast::sexpr::{HostReference, SExpr};
use crate::codegen::names::to_js_identifier;
use crate::reader::source_loc::Span;

use super::forms::{atom, list, str_lit};

fn has_non_hyphen_punctuation(s: &str) -> bool {
    s.chars()
        .any(|c| !c.is_alphanumeric() && c != '-' && c != '_')
}

fn display_name(lykn_name: &str) -> String {
    let js_name = to_js_identifier(lykn_name);
    if js_name != lykn_name && has_non_hyphen_punctuation(lykn_name) {
        format!("{js_name} ({lykn_name})")
    } else {
        js_name
    }
}

fn intrinsic(reference: HostReference, span: Span) -> SExpr {
    SExpr::host_reference_atom(reference, span)
}

/// Emit a runtime type-check assertion for a parameter.
///
/// Returns `None` for `:any` (no check needed). Otherwise returns a kernel
/// `(if <check> (throw (new TypeError <message>)))` form.
///
/// The `label` parameter describes the role of the value being checked
/// (e.g., `"arg"`, `"field"`, `"return"`).
pub fn emit_type_check(
    param_name: &str,
    type_keyword: &str,
    func_name: &str,
    label: &str,
    span: Span,
) -> Option<SExpr> {
    emit_type_check_value(
        &SExpr::atom(param_name, span),
        param_name,
        type_keyword,
        func_name,
        label,
        span,
    )
}

/// Emit a runtime check against an actual compiler-prepared value while
/// retaining the source spelling for the diagnostic label.
pub(super) fn emit_type_check_value(
    actual: &SExpr,
    source_name: &str,
    type_keyword: &str,
    func_name: &str,
    label: &str,
    span: Span,
) -> Option<SExpr> {
    let check = build_check(actual, type_keyword, span)?;
    let message = build_error_message(actual, source_name, type_keyword, func_name, label);
    Some(list(vec![
        atom("if"),
        check,
        list(vec![
            atom("throw"),
            list(vec![
                atom("new"),
                intrinsic(HostReference::TypeError, span),
                message,
            ]),
        ]),
    ]))
}

/// Build the negated type-check condition for the given type keyword.
///
/// Returns `None` for `:any`.
fn build_check(actual: &SExpr, type_keyword: &str, span: Span) -> Option<SExpr> {
    let p = actual.clone();
    match type_keyword {
        "any" => None,
        "number" => Some(list(vec![
            atom("||"),
            list(vec![
                atom("!=="),
                list(vec![atom("typeof"), p.clone()]),
                str_lit("number"),
            ]),
            list(vec![intrinsic(HostReference::NumberIsNaN, span), p]),
        ])),
        "string" => Some(list(vec![
            atom("!=="),
            list(vec![atom("typeof"), p]),
            str_lit("string"),
        ])),
        "boolean" => Some(list(vec![
            atom("!=="),
            list(vec![atom("typeof"), p]),
            str_lit("boolean"),
        ])),
        "function" => Some(list(vec![
            atom("!=="),
            list(vec![atom("typeof"), p]),
            str_lit("function"),
        ])),
        "symbol" => Some(list(vec![
            atom("!=="),
            list(vec![atom("typeof"), p]),
            str_lit("symbol"),
        ])),
        "bigint" => Some(list(vec![
            atom("!=="),
            list(vec![atom("typeof"), p]),
            str_lit("bigint"),
        ])),
        "object" => Some(list(vec![
            atom("||"),
            list(vec![
                atom("!=="),
                list(vec![atom("typeof"), p.clone()]),
                str_lit("object"),
            ]),
            list(vec![atom("==="), p, atom("null")]),
        ])),
        "array" => Some(list(vec![
            atom("!"),
            list(vec![intrinsic(HostReference::ArrayIsArray, span), p]),
        ])),
        "promise" => Some(list(vec![
            atom("||"),
            list(vec![
                atom("!=="),
                list(vec![atom("typeof"), p.clone()]),
                str_lit("object"),
            ]),
            list(vec![
                atom("||"),
                list(vec![atom("==="), p.clone(), atom("null")]),
                list(vec![
                    atom("!"),
                    list(vec![
                        atom("instanceof"),
                        p,
                        intrinsic(HostReference::Promise, span),
                    ]),
                ]),
            ]),
        ])),
        // User-defined type: check it's a tagged object
        _ => Some(list(vec![
            atom("||"),
            list(vec![
                atom("!=="),
                list(vec![atom("typeof"), p.clone()]),
                str_lit("object"),
            ]),
            list(vec![
                atom("||"),
                list(vec![atom("==="), p.clone(), atom("null")]),
                list(vec![atom("!"), list(vec![atom("in"), str_lit("tag"), p])]),
            ]),
        ])),
    }
}

/// Emit a return-type check that uses a user-friendly label in the error
/// message instead of the gensym variable name.
///
/// The `result_var` is the gensym variable holding the return value (used
/// for the `typeof` check), but the error message says `"return value"`
/// instead of `"result__gensym0"`.
pub fn emit_return_type_check(
    result_var: &str,
    type_keyword: &str,
    func_name: &str,
    span: Span,
) -> Option<SExpr> {
    let value = atom(result_var);
    let check = build_check(&value, type_keyword, span)?;
    let message = list(vec![
        atom("+"),
        str_lit(&format!(
            "{}: return value expected {type_keyword}, got ",
            display_name(func_name)
        )),
        list(vec![atom("typeof"), value]),
    ]);
    Some(list(vec![
        atom("if"),
        check,
        list(vec![
            atom("throw"),
            list(vec![
                atom("new"),
                intrinsic(HostReference::TypeError, span),
                message,
            ]),
        ]),
    ]))
}

/// Build the error message expression for a type mismatch.
///
/// Produces: `"funcName: label 'paramName' expected type, got " + (typeof param)`
fn build_error_message(
    actual: &SExpr,
    source_name: &str,
    type_keyword: &str,
    func_name: &str,
    label: &str,
) -> SExpr {
    list(vec![
        atom("+"),
        str_lit(&format!(
            "{}: {label} '{}' expected {type_keyword}, got ",
            display_name(func_name),
            display_name(source_name)
        )),
        list(vec![atom("typeof"), actual.clone()]),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_any_returns_none() {
        let result = emit_type_check("x", "any", "foo", "arg", Span::default());
        assert!(result.is_none());
    }

    #[test]
    fn test_number_check() {
        let result = emit_type_check("x", "number", "foo", "arg", Span::default()).unwrap();
        // Should be: (if (|| (!== (typeof x) "number") (Number:isNaN x)) (throw ...))
        if let SExpr::List { values, .. } = &result {
            assert_eq!(values[0].as_atom(), Some("if"));
            if let SExpr::List {
                values: or_vals, ..
            } = &values[1]
            {
                assert_eq!(or_vals[0].as_atom(), Some("||"));
            } else {
                panic!("expected list for check");
            }
        } else {
            panic!("expected list");
        }
    }

    #[test]
    fn test_string_check() {
        let result = emit_type_check("s", "string", "greet", "arg", Span::default()).unwrap();
        if let SExpr::List { values, .. } = &result {
            assert_eq!(values[0].as_atom(), Some("if"));
            // check is (!== (typeof s) "string")
            if let SExpr::List { values: check, .. } = &values[1] {
                assert_eq!(check[0].as_atom(), Some("!=="));
            } else {
                panic!("expected !== check");
            }
        } else {
            panic!("expected list");
        }
    }

    #[test]
    fn test_boolean_check() {
        let result = emit_type_check("b", "boolean", "f", "arg", Span::default()).unwrap();
        assert!(result.is_list());
    }

    #[test]
    fn test_function_check() {
        let result = emit_type_check("cb", "function", "f", "arg", Span::default()).unwrap();
        assert!(result.is_list());
    }

    #[test]
    fn test_symbol_check() {
        let result = emit_type_check("value", "symbol", "f", "arg", Span::default()).unwrap();
        let SExpr::List { values, .. } = &result else {
            panic!("expected type check");
        };
        let SExpr::List { values: check, .. } = &values[1] else {
            panic!("expected predicate");
        };
        assert_eq!(check[0].as_atom(), Some("!=="));
        assert_eq!(check[1].as_list().unwrap()[0].as_atom(), Some("typeof"));
        assert!(matches!(&check[2], SExpr::String { value, .. } if value == "symbol"));
    }

    #[test]
    fn test_bigint_check() {
        let result = emit_type_check("value", "bigint", "f", "arg", Span::default()).unwrap();
        let SExpr::List { values, .. } = &result else {
            panic!("expected type check");
        };
        let SExpr::List { values: check, .. } = &values[1] else {
            panic!("expected predicate");
        };
        assert_eq!(check[0].as_atom(), Some("!=="));
        assert_eq!(check[1].as_list().unwrap()[0].as_atom(), Some("typeof"));
        assert!(matches!(&check[2], SExpr::String { value, .. } if value == "bigint"));
    }

    #[test]
    fn test_object_check() {
        let result = emit_type_check("o", "object", "f", "arg", Span::default()).unwrap();
        if let SExpr::List { values, .. } = &result {
            if let SExpr::List { values: check, .. } = &values[1] {
                assert_eq!(check[0].as_atom(), Some("||"));
            } else {
                panic!("expected || check");
            }
        } else {
            panic!("expected list");
        }
    }

    #[test]
    fn test_array_check() {
        let result = emit_type_check("a", "array", "f", "arg", Span::default()).unwrap();
        if let SExpr::List { values, .. } = &result {
            if let SExpr::List { values: check, .. } = &values[1] {
                assert_eq!(check[0].as_atom(), Some("!"));
            } else {
                panic!("expected ! check");
            }
        } else {
            panic!("expected list");
        }
    }

    #[test]
    fn test_promise_check() {
        let result = emit_type_check("p", "promise", "f", "arg", Span::default()).unwrap();
        if let SExpr::List { values, .. } = &result {
            if let SExpr::List { values: check, .. } = &values[1] {
                // (|| (!== (typeof p) "object") (|| (=== p null) (! (instanceof p Promise))))
                assert_eq!(check[0].as_atom(), Some("||"));
            } else {
                panic!("expected || check");
            }
        } else {
            panic!("expected list");
        }
    }

    #[test]
    fn test_user_defined_type_check() {
        let result = emit_type_check("p", "Person", "f", "arg", Span::default()).unwrap();
        if let SExpr::List { values, .. } = &result {
            if let SExpr::List { values: check, .. } = &values[1] {
                // (|| (!== (typeof p) "object") (|| (=== p null) (! (in "tag" p))))
                assert_eq!(check[0].as_atom(), Some("||"));
            } else {
                panic!("expected || check");
            }
        } else {
            panic!("expected list");
        }
    }

    #[test]
    fn test_error_message_format() {
        let result = emit_type_check("x", "number", "add", "arg", Span::default()).unwrap();
        // Dig into (throw (new TypeError <msg>))
        if let SExpr::List { values, .. } = &result {
            if let SExpr::List {
                values: throw_vals, ..
            } = &values[2]
            {
                if let SExpr::List {
                    values: new_vals, ..
                } = &throw_vals[1]
                {
                    // new_vals = [new, TypeError, <msg>]
                    if let SExpr::List { values: msg, .. } = &new_vals[2] {
                        // msg = [+, "add: arg 'x' expected number, got ", (typeof x)]
                        assert_eq!(msg[0].as_atom(), Some("+"));
                        if let SExpr::String { value, .. } = &msg[1] {
                            assert!(value.contains("add"));
                            assert!(value.contains("arg"));
                            assert!(value.contains("'x'"));
                            assert!(value.contains("number"));
                        } else {
                            panic!("expected string literal in error message");
                        }
                    } else {
                        panic!("expected + expression for message");
                    }
                } else {
                    panic!("expected new expression");
                }
            } else {
                panic!("expected throw expression");
            }
        } else {
            panic!("expected if expression");
        }
    }

    // ── DD-49 Rule 7: error-message bridging format ──────────

    fn extract_error_msg_str(expr: &SExpr) -> String {
        // Find the string literal that contains "expected" — the error message
        let mut result = String::new();
        fn walk(expr: &SExpr, out: &mut String) {
            match expr {
                SExpr::String { value, .. } => {
                    if value.contains("expected") || value.len() > out.len() {
                        *out = value.clone();
                    }
                }
                SExpr::List { values, .. } => {
                    for v in values {
                        walk(v, out);
                    }
                }
                _ => {}
            }
        }
        walk(expr, &mut result);
        result
    }

    #[test]
    fn rule7_arg_check_with_qmark_func() {
        let result = emit_type_check("x", "string", "valid?", "arg", Span::default()).unwrap();
        let s = extract_error_msg_str(&result);
        assert!(
            s.contains("isValid (valid?):"),
            "expected bridged format, got: {s}"
        );
        assert!(s.contains("arg 'x' expected string"), "got: {s}");
    }

    #[test]
    fn rule7_no_parens_for_pure_camel_case_transformation() {
        let result = emit_type_check("x", "string", "my-func", "arg", Span::default()).unwrap();
        let s = extract_error_msg_str(&result);
        assert!(s.contains("myFunc:"), "got: {s}");
        assert!(
            !s.contains('('),
            "expected no parens when names match, got: {s}"
        );
    }

    #[test]
    fn rule7_return_check_with_qmark_func() {
        let result =
            emit_return_type_check("result__gensym0", "boolean", "valid?", Span::default())
                .unwrap();
        let s = extract_error_msg_str(&result);
        assert!(s.contains("isValid (valid?):"), "got: {s}");
        assert!(s.contains("return value expected boolean"), "got: {s}");
    }
}
