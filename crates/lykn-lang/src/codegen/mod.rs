//! Pure-Rust JavaScript code generation from kernel `SExpr` forms.
//!
//! This module replaces the previous JSON-serialise-then-Deno pipeline with a
//! direct `SExpr` → JavaScript-text emitter. Zero external dependencies.
//!
//! # Usage
//!
//! ```rust
//! use lykn_lang::codegen::emit_module_js;
//! use lykn_lang::ast::sexpr::SExpr;
//! use lykn_lang::reader::source_loc::Span;
//!
//! let forms = vec![
//!     SExpr::List {
//!         values: vec![
//!             SExpr::atom("const", Span::default()),
//!             SExpr::atom("x", Span::default()),
//!             SExpr::Number { value: 1.0, span: Span::default() },
//!         ],
//!         span: Span::default(),
//!     },
//! ];
//! let js = emit_module_js(&forms).unwrap();
//! assert_eq!(js, "const x = 1;\n");
//! ```

pub mod emit;
pub mod format;
pub(crate) mod host_invocation;
pub(crate) mod host_references;
pub mod icu;
pub mod names;
pub mod precedence;

use crate::ast::sexpr::{NativeInitializerRole, SExpr};
use crate::error::LyknError;
use std::collections::HashSet;

use emit::emit_statement;
use format::{JsWriter, ModuleSpecifierResolver};

/// Emit a module (list of kernel forms) as JavaScript source text.
///
/// Each top-level form is emitted as a statement. The resulting string is
/// ready to be written to a `.js` file. This low-level API writes the supplied
/// kernel IR literally: Source-level discard preparation belongs to the native
/// emitter, so a caller supplying an arrow parameter named `_` gets that
/// identifier unchanged. Generated schema fields and other IR consumers rely
/// on this boundary.
pub fn emit_module_js(forms: &[SExpr]) -> Result<String, LyknError> {
    emit_module_js_inner(forms, &[], None, false)
}

/// Emit a module while resolving literal runtime module specifiers at their
/// actual import, re-export, and dynamic-import operands.
pub fn emit_module_js_with_resolver(
    forms: &[SExpr],
    resolver: ModuleSpecifierResolver,
) -> Result<String, LyknError> {
    emit_module_js_inner(forms, &[], Some(resolver), false)
}

pub(crate) fn emit_module_js_with_native_initializer_hints(
    forms: &[SExpr],
    resolver: ModuleSpecifierResolver,
    expected_initializers: &[usize],
) -> Result<String, LyknError> {
    validate_native_initializer_provenance(forms, expected_initializers)?;
    emit_module_js_inner(forms, &[], Some(resolver), true)
}

#[cfg(test)]
pub(crate) fn emit_module_with_invocations(
    forms: &[SExpr],
    requests: &[host_invocation::InvocationRequest<'_>],
) -> Result<String, LyknError> {
    emit_module_js_inner(forms, requests, None, false)
}

fn emit_module_js_inner(
    forms: &[SExpr],
    requests: &[host_invocation::InvocationRequest<'_>],
    module_specifier_resolver: Option<ModuleSpecifierResolver>,
    native_initializer_hints: bool,
) -> Result<String, LyknError> {
    if let Some(diagnostic) =
        crate::protected_host::validate_program(forms, crate::protected_host::InputDialect::Kernel)
            .into_iter()
            .next()
    {
        return Err(LyknError::Codegen(diagnostic));
    }
    let invocation = host_invocation::prepare(forms, requests)?;
    let references = host_references::prepare(forms)?;
    let slot = invocation.slot;
    let support = invocation.support;
    let mut w = JsWriter::with_invocations(
        invocation.request_names,
        support
            .as_ref()
            .map_or("", |item| item.name.as_str())
            .to_string(),
        references.names,
    );
    if let Some(resolver) = module_specifier_resolver {
        w = w.with_module_specifier_resolver(resolver);
    }
    if native_initializer_hints {
        w = w.with_native_initializer_hints();
    }
    let directives = forms
        .iter()
        .take_while(|form| matches!(form, SExpr::String { .. }))
        .count();
    for form in &forms[..directives] {
        emit_statement(&mut w, form)?;
    }
    for statement in references.statements {
        w.write(&statement);
        w.newline();
    }
    if let Some(item) = support {
        let name = item.name;
        match item.strategy {
            host_invocation::SupportStrategy::LocalFunction => w.write(&format!(
                "function {name}(fn, receiver, argv) {{ return {slot}(fn, receiver, argv); }}"
            )),
            host_invocation::SupportStrategy::InlineModuleImport => w.write(&format!(
                "import {{apply as {name}}} from \"{}\";",
                host_invocation::INLINE_APPLY_MODULE
            )),
        }
        w.newline();
    }
    for form in &forms[directives..] {
        emit_statement(&mut w, form)?;
    }
    if !w.all_invocations_consumed() {
        return Err(host_invocation::invalid_request(
            "unconsumed invocation request",
        ));
    }
    Ok(w.finish())
}

fn validate_native_initializer_provenance(
    forms: &[SExpr],
    expected: &[usize],
) -> Result<(), LyknError> {
    fn invalid() -> LyknError {
        LyknError::Codegen(crate::diagnostics::Diagnostic {
            severity: crate::diagnostics::Severity::Error,
            message: "native initializer provenance was lost, duplicated, or has an invalid shape"
                .to_owned(),
            span: crate::reader::source_loc::Span::default(),
            suggestion: None,
        })
    }

    fn count_marks(node: &SExpr) -> usize {
        let own = usize::from(node.native_initializer_mark().is_some());
        own + match node {
            SExpr::List { values, .. } => values.iter().map(count_marks).sum(),
            SExpr::Cons { car, cdr, .. } => count_marks(car) + count_marks(cdr),
            _ => 0,
        }
    }

    let expected_ordinals = expected.iter().copied().collect::<HashSet<_>>();
    if expected_ordinals.len() != expected.len() {
        return Err(invalid());
    }
    let mut owners = HashSet::new();
    let mut namespaces = HashSet::new();
    for form in forms {
        let Some(values) = form.as_list() else {
            if count_marks(form) != 0 {
                return Err(invalid());
            }
            continue;
        };
        let marker = values.first().and_then(SExpr::native_initializer_mark);
        let marks = count_marks(form);
        let Some(marker) = marker else {
            if marks != 0 {
                return Err(invalid());
            }
            continue;
        };
        if marks != 1 || values.len() != 3 || values[0].as_form_head() != Some("const") {
            return Err(invalid());
        }
        if !values[1].is_atom() {
            return Err(invalid());
        }
        let Some(initializer) = values[2].as_list() else {
            return Err(invalid());
        };
        match marker.role {
            NativeInitializerRole::OwnerTokenAllocation => {
                if initializer.len() != 1 || initializer[0].as_atom().is_none() {
                    return Err(invalid());
                }
                if !expected_ordinals.contains(&marker.source_ordinal)
                    || !owners.insert(marker.source_ordinal)
                {
                    return Err(invalid());
                }
            }
            NativeInitializerRole::NamespaceIife => {
                if initializer.len() != 1 {
                    return Err(invalid());
                }
                let Some(arrow) = initializer[0].as_list() else {
                    return Err(invalid());
                };
                if arrow.first().and_then(SExpr::as_form_head) != Some("=>")
                    || !arrow
                        .get(1)
                        .and_then(SExpr::as_list)
                        .is_some_and(|params| params.is_empty())
                    || arrow
                        .last()
                        .and_then(SExpr::as_list)
                        .and_then(|tail| tail.first())
                        .and_then(SExpr::as_form_head)
                        != Some("return")
                {
                    return Err(invalid());
                }
                if !expected_ordinals.contains(&marker.source_ordinal)
                    || !namespaces.insert(marker.source_ordinal)
                {
                    return Err(invalid());
                }
            }
        }
    }
    if owners != expected_ordinals || namespaces != expected_ordinals {
        return Err(invalid());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::source_loc::Span;
    use std::fs;

    #[test]
    fn js_writer_remains_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<JsWriter>();
    }
    use std::path::PathBuf;

    fn s() -> Span {
        Span::default()
    }

    fn atom(v: &str) -> SExpr {
        SExpr::atom(v.to_string(), s())
    }

    fn num(v: f64) -> SExpr {
        SExpr::Number {
            value: v,
            span: s(),
        }
    }

    fn str_lit(v: &str) -> SExpr {
        SExpr::String {
            value: v.to_string(),
            span: s(),
        }
    }

    fn host_ref(reference: crate::ast::sexpr::HostReference) -> SExpr {
        SExpr::host_reference_atom(reference, s())
    }

    fn list(items: Vec<SExpr>) -> SExpr {
        SExpr::List {
            values: items,
            span: s(),
        }
    }

    fn marked_initializer(
        source_ordinal: usize,
        role: NativeInitializerRole,
        initializer: SExpr,
    ) -> SExpr {
        let mut declaration = atom("const");
        declaration.mark_native_initializer(crate::ast::sexpr::NativeInitializerMark {
            source_ordinal,
            role,
        });
        list(vec![declaration, atom("owner"), initializer])
    }

    #[test]
    fn native_initializer_writer_rejects_lost_duplicate_and_malformed_roles() {
        use NativeInitializerRole::{NamespaceIife, OwnerTokenAllocation};

        let owner = marked_initializer(
            4,
            OwnerTokenAllocation,
            list(vec![atom("lyknIntrinsicSymbol0")]),
        );
        let initializer = marked_initializer(
            4,
            NamespaceIife,
            list(vec![list(vec![
                atom("=>"),
                list(vec![]),
                list(vec![atom("return"), list(vec![atom("object")])]),
            ])]),
        );
        assert!(
            validate_native_initializer_provenance(&[owner.clone(), initializer.clone()], &[4])
                .is_ok()
        );

        assert!(
            validate_native_initializer_provenance(std::slice::from_ref(&owner), &[4]).is_err()
        );
        let duplicate = marked_initializer(
            4,
            OwnerTokenAllocation,
            list(vec![atom("lyknIntrinsicSymbol0")]),
        );
        let other = marked_initializer(
            5,
            NamespaceIife,
            list(vec![list(vec![
                atom("=>"),
                list(vec![]),
                list(vec![atom("return"), list(vec![atom("object")])]),
            ])]),
        );
        assert!(
            validate_native_initializer_provenance(
                &[owner.clone(), duplicate, initializer.clone(), other],
                &[4, 5]
            )
            .is_err()
        );
        let malformed = marked_initializer(
            4,
            NamespaceIife,
            list(vec![list(vec![
                atom("=>"),
                list(vec![]),
                atom("not-an-iife"),
            ])]),
        );
        assert!(validate_native_initializer_provenance(&[owner, malformed], &[4]).is_err());
    }

    #[test]
    fn owned_host_references_lower_through_kernel_and_raw_writers() {
        use crate::ast::sexpr::HostReference;

        let forms = vec![list(vec![
            host_ref(HostReference::SymbolFor),
            str_lit("key"),
        ])];
        let lowered = host_references::lower_forms(&forms).unwrap();
        let kernel_js = emit_module_js(&lowered).unwrap();
        assert_eq!(
            kernel_js,
            "const lyknIntrinsicSymbolFor0 = Symbol.for;\nlyknIntrinsicSymbolFor0(\"key\");\n"
        );

        let raw_js = emit_module_js(&forms).unwrap();
        assert_eq!(raw_js, kernel_js);
    }

    #[test]
    fn owned_host_reference_fallback_follows_directives_and_preserves_user_root() {
        use crate::ast::sexpr::HostReference;

        let forms = vec![
            str_lit("use strict"),
            list(vec![atom("const"), atom("Symbol"), num(1.0)]),
            list(vec![host_ref(HostReference::Symbol), str_lit("key")]),
        ];
        let js = emit_module_js(&forms).unwrap();
        assert!(js.starts_with(
            "\"use strict\";\nimport {symbol as lyknIntrinsicSymbol0} from \"data:text/javascript,"
        ));
        assert!(js.contains("const Symbol = 1;"));
        assert!(js.contains("lyknIntrinsicSymbol0(\"key\");"));
    }

    #[test]
    fn owned_references_compose_with_pointer_anchored_reflect_invocations() {
        use crate::ast::sexpr::HostReference;
        use crate::codegen::host_invocation::InvocationRequest;
        use crate::protected_host::IntrinsicId;

        let mut saved = list(vec![atom("saved"), atom("receiver"), atom("argv")]);
        if let SExpr::List { values, .. } = &mut saved {
            values[0].mark_host_invocation();
        }
        let forms = vec![
            list(vec![host_ref(HostReference::SymbolFor), str_lit("key")]),
            saved,
        ];
        let request = InvocationRequest {
            id: IntrinsicId::ReflectApply,
            anchor: &forms[1],
        };
        let js = emit_module_with_invocations(&forms, &[request]).unwrap();
        assert!(js.contains("const lyknIntrinsicSymbolFor0 = Symbol.for;"));
        assert!(js.contains("lyknIntrinsicSymbolFor0(\"key\");"));
        assert!(js.contains("function lyknHostReflectApply0(fn, receiver, argv) { return Reflect.apply(fn, receiver, argv); }"));
        assert!(js.contains("lyknHostReflectApply0(saved, receiver, argv);"));
    }

    #[test]
    fn finite_host_reference_set_has_only_owned_aliases_and_fallback_exports() {
        use crate::ast::sexpr::HostReference;

        let mut forms = Vec::new();
        for root in [
            "Symbol",
            "Object",
            "Number",
            "Array",
            "Promise",
            "TypeError",
            "Error",
        ] {
            forms.push(list(vec![atom("const"), atom(root), num(0.0)]));
        }
        for reference in [
            HostReference::Symbol,
            HostReference::SymbolFor,
            HostReference::ObjectFreeze,
            HostReference::ObjectDefineProperties,
            HostReference::NumberIsNaN,
            HostReference::ArrayIsArray,
        ] {
            forms.push(list(vec![host_ref(reference), num(1.0)]));
        }
        for reference in [
            HostReference::Promise,
            HostReference::TypeError,
            HostReference::Error,
        ] {
            forms.push(list(vec![
                atom("new"),
                host_ref(reference),
                str_lit("failure"),
            ]));
        }
        let js = emit_module_js(&forms).unwrap();
        for (export, alias) in [
            ("symbol", "lyknIntrinsicSymbol0"),
            ("symbolFor", "lyknIntrinsicSymbolFor0"),
            ("objectFreeze", "lyknIntrinsicObjectFreeze0"),
            (
                "objectDefineProperties",
                "lyknIntrinsicObjectDefineProperties0",
            ),
            ("numberIsNaN", "lyknIntrinsicNumberIsNaN0"),
            ("arrayIsArray", "lyknIntrinsicArrayIsArray0"),
            ("promise", "lyknIntrinsicPromise0"),
            ("typeError", "lyknIntrinsicTypeError0"),
            ("error", "lyknIntrinsicError0"),
        ] {
            assert!(
                js.contains(&format!("{export} as {alias}")),
                "missing {export}: {js}"
            );
            assert!(js.contains(alias), "missing alias {alias}");
        }
    }

    #[test]
    fn test_emit_module_js_empty() {
        assert_eq!(emit_module_js(&[]).unwrap(), "");
    }

    #[test]
    fn test_emit_module_js_single_declaration() {
        let forms = vec![list(vec![atom("const"), atom("x"), num(1.0)])];
        assert_eq!(emit_module_js(&forms).unwrap(), "const x = 1;\n");
    }

    #[test]
    fn test_emit_module_js_multi_form_program() {
        let import = list(vec![
            atom("import"),
            str_lit("./utils.js"),
            list(vec![atom("add"), atom("sub")]),
        ]);
        let constant = list(vec![
            atom("const"),
            atom("result"),
            list(vec![atom("add"), num(1.0), num(2.0)]),
        ]);
        let export = list(vec![atom("export"), atom("default"), atom("result")]);

        let forms = vec![import, constant, export];
        let js = emit_module_js(&forms).unwrap();

        assert!(js.contains("import {add, sub} from \"./utils.js\";"));
        assert!(js.contains("const result = add(1, 2);"));
        assert!(js.contains("export default result;"));
    }

    #[test]
    fn test_emit_module_js_function_and_call() {
        let func = list(vec![
            atom("function"),
            atom("greet"),
            list(vec![atom("name")]),
            list(vec![
                atom("return"),
                list(vec![
                    atom("template"),
                    str_lit("Hello, "),
                    atom("name"),
                    str_lit("!"),
                ]),
            ]),
        ]);
        let call = list(vec![atom("greet"), str_lit("world")]);

        let forms = vec![func, call];
        let js = emit_module_js(&forms).unwrap();

        assert!(js.contains("function greet(name)"));
        assert!(js.contains("return `Hello, ${name}!`"));
        assert!(js.contains("greet(\"world\");"));
    }

    #[test]
    fn raw_codegen_keeps_supplied_underscore_parameter_literal() {
        let arrow = list(vec![atom("=>"), list(vec![atom("_")]), atom("_")]);
        let forms = vec![list(vec![atom("const"), atom("pick"), arrow])];
        assert_eq!(emit_module_js(&forms).unwrap(), "const pick = _ => _;\n");
    }

    #[test]
    fn test_emit_module_js_class() {
        let ctor = list(vec![
            atom("constructor"),
            list(vec![atom("x")]),
            list(vec![atom("="), atom("this:x"), atom("x")]),
        ]);
        let method = list(vec![
            atom("get-x"),
            list(vec![]),
            list(vec![atom("return"), atom("this:x")]),
        ]);
        let cls = list(vec![
            atom("class"),
            atom("Point"),
            list(vec![]),
            ctor,
            method,
        ]);

        let forms = vec![cls];
        let js = emit_module_js(&forms).unwrap();

        assert!(js.contains("class Point {"));
        assert!(js.contains("constructor(x)"));
        assert!(js.contains("this.x = x"));
        assert!(js.contains("getX()"));
        assert!(js.contains("return this.x"));
    }

    #[test]
    fn private_host_invocation_is_lazy_backend_and_uses_exact_node() {
        let call = list(vec![atom("saved"), atom("receiver"), atom("argv")]);
        let forms = vec![str_lit("use strict"), call];
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &forms[1],
        };
        let js = emit_module_with_invocations(&forms, &[request]).unwrap();
        assert_eq!(
            js,
            "\"use strict\";\nfunction lyknHostReflectApply0(fn, receiver, argv) { return Reflect.apply(fn, receiver, argv); }\nlyknHostReflectApply0(saved, receiver, argv);\n"
        );
    }

    #[test]
    fn private_host_invocation_uses_inline_module_for_module_reflect_binding() {
        let call = list(vec![atom("saved"), atom("receiver"), atom("argv")]);
        let forms = vec![
            list(vec![atom("const"), atom("Reflect"), atom("local")]),
            call,
        ];
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &forms[1],
        };
        let js = emit_module_with_invocations(&forms, &[request]).unwrap();
        let import = format!(
            "import {{apply as lyknHostReflectApply0}} from \"{}\";",
            host_invocation::INLINE_APPLY_MODULE
        );
        assert_eq!(js.matches(host_invocation::INLINE_APPLY_MODULE).count(), 1);
        assert!(js.contains(&import));
        assert!(js.contains("lyknHostReflectApply0(saved, receiver, argv);"));
        assert!(!js.contains("function lyknHostReflectApply0"));
    }

    #[test]
    fn private_host_invocation_requires_stable_atoms_and_owned_anchor() {
        let nested = list(vec![
            atom("saved"),
            list(vec![atom("receiver")]),
            atom("argv"),
        ]);
        let nested_forms = vec![nested];
        let nested_request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &nested_forms[0],
        };
        assert!(emit_module_with_invocations(&nested_forms, &[nested_request]).is_err());

        let member = list(vec![atom("saved"), atom("receiver:method"), atom("argv")]);
        let member_forms = vec![member];
        let member_request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &member_forms[0],
        };
        assert!(emit_module_with_invocations(&member_forms, &[member_request]).is_err());

        for invalid in ["", "this", "true", "null", "super"] {
            let call = list(vec![atom("saved"), atom(invalid), atom("argv")]);
            let forms = vec![call];
            let request = host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor: &forms[0],
            };
            assert!(emit_module_with_invocations(&forms, &[request]).is_err());
        }

        let call = list(vec![atom("saved"), atom("undefined"), atom("argv")]);
        let forms = vec![call.clone()];
        let orphan = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &call,
        };
        assert!(emit_module_with_invocations(&forms, &[orphan]).is_err());

        let call = list(vec![atom("saved"), atom("undefined"), atom("argv")]);
        let forms = vec![call];
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: &forms[0],
        };
        assert!(emit_module_with_invocations(&forms, &[request]).is_ok());
    }

    #[test]
    fn private_host_invocation_uses_module_binding_roles() {
        let module_bindings = [
            "(const Reflect! local) (saved receiver argv)",
            "(import \"./remote.js\" ((alias apply Reflect!))) (saved receiver argv)",
            "(export (function Reflect! () (return 1))) (saved receiver argv)",
            "(export default (function Reflect! () (return 1))) (saved receiver argv)",
            "(export (async (function Reflect! () (return 1)))) (saved receiver argv)",
            "(block (var Reflect! 1)) (saved receiver argv)",
        ];
        for source in module_bindings {
            let forms = fixture_forms(source);
            assert!(
                crate::protected_host::module_binds_reflect(&forms),
                "expected module Reflect binding in {source}"
            );
            let ordinary = emit_module_js(&forms).unwrap();
            assert!(!ordinary.contains(host_invocation::INLINE_APPLY_MODULE));
            assert_eq!(ordinary, emit_module_with_invocations(&forms, &[]).unwrap());
            let anchor = forms.iter().find_map(find_saved_call).unwrap();
            let request = host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor,
            };
            let requested = emit_module_with_invocations(&forms, &[request]).unwrap();
            assert_eq!(
                requested
                    .matches(host_invocation::INLINE_APPLY_MODULE)
                    .count(),
                1,
                "expected one inline module import for {source}"
            );
            assert!(requested.contains("import {apply as lyknHostReflectApply0}"));
            assert!(requested.contains("lyknHostReflectApply0(saved, receiver, argv);"));
            assert!(!requested.contains("function lyknHostReflectApply0"));
            if source.starts_with("(import") {
                assert!(
                    requested
                        .find(host_invocation::INLINE_APPLY_MODULE)
                        .unwrap()
                        < requested.find("./remote.js").unwrap()
                );
            }
        }

        let eligible = [
            "(export \"./remote.js\" (names Reflect)) (saved receiver argv)",
            "(function local (Reflect) (saved receiver argv))",
            "(const globalThis local) (saved receiver argv)",
        ];
        for source in eligible {
            let forms = fixture_forms(source);
            assert!(
                !crate::protected_host::module_binds_reflect(&forms),
                "external, nested or globalThis-only name must not bind module Reflect: {source}"
            );
            let anchor = forms.iter().find_map(find_saved_call).unwrap();
            let request = host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor,
            };
            let requested = emit_module_with_invocations(&forms, &[request]).unwrap();
            assert!(requested.contains("function lyknHostReflectApply0"));
            assert!(!requested.contains(host_invocation::INLINE_APPLY_MODULE));
        }

        let ordinary_call = fixture_forms("(bind Reflect! local) (saved receiver argv)");
        assert!(!crate::protected_host::module_binds_reflect(&ordinary_call));
        let ordinary_anchor = ordinary_call.iter().find_map(find_saved_call).unwrap();
        let ordinary_request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: ordinary_anchor,
        };
        let ordinary_output =
            emit_module_with_invocations(&ordinary_call, &[ordinary_request]).unwrap();
        assert!(ordinary_output.contains("bind(Reflect, local);"));
        assert!(ordinary_output.contains("function lyknHostReflectApply0"));
        assert!(!ordinary_output.contains(host_invocation::INLINE_APPLY_MODULE));

        let ordinary_write =
            fixture_forms("(bind Reflect! local) (saved receiver argv) (= Reflect:apply 0)");
        let expected = "host-contract v2: write to protected slot Reflect.apply";
        assert!(matches!(
            emit_module_js(&ordinary_write),
            Err(crate::error::LyknError::Codegen(diagnostic)) if diagnostic.message == expected
        ));
        let write_anchor = ordinary_write.iter().find_map(find_saved_call).unwrap();
        let write_request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor: write_anchor,
        };
        assert!(matches!(
            emit_module_with_invocations(&ordinary_write, &[write_request]),
            Err(crate::error::LyknError::Codegen(diagnostic)) if diagnostic.message == expected
        ));

        for source in [
            "(export (function Reflect! () (return 1))) (= Reflect:apply 0) (saved receiver argv)",
            "(export (async (function Reflect! () (return 1)))) (= Reflect:apply 0) (saved receiver argv)",
        ] {
            let forms = fixture_forms(source);
            assert!(crate::protected_host::module_binds_reflect(&forms));
            let ordinary = emit_module_js(&forms).unwrap();
            assert!(ordinary.contains("Reflect.apply = 0;"));
            assert!(!ordinary.contains(host_invocation::INLINE_APPLY_MODULE));
            let anchor = forms.iter().find_map(find_saved_call).unwrap();
            let request = host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor,
            };
            let requested = emit_module_with_invocations(&forms, &[request]).unwrap();
            assert_eq!(
                requested
                    .matches(host_invocation::INLINE_APPLY_MODULE)
                    .count(),
                1
            );
        }

        let multiple =
            fixture_forms("(const Reflect local) (saved receiver argv) (other target args)");
        let requests = multiple
            .iter()
            .skip(1)
            .map(|anchor| host_invocation::InvocationRequest {
                id: crate::protected_host::IntrinsicId::ReflectApply,
                anchor,
            })
            .collect::<Vec<_>>();
        let requested = emit_module_with_invocations(&multiple, &requests).unwrap();
        assert_eq!(
            requested
                .matches(host_invocation::INLINE_APPLY_MODULE)
                .count(),
            1
        );
        assert!(requested.contains("lyknHostReflectApply0(saved, receiver, argv);"));
        assert!(requested.contains("lyknHostReflectApply0(other, target, args);"));
    }

    fn fixture_forms(source: &str) -> Vec<SExpr> {
        crate::reader::read(source).unwrap()
    }

    fn find_saved_call(node: &SExpr) -> Option<&SExpr> {
        if let Some(values) = node.as_list() {
            if values.len() == 3
                && values[0].as_atom() == Some("saved")
                && values[1].as_atom() == Some("receiver")
                && values[2].as_atom() == Some("argv")
            {
                return Some(node);
            }
            for child in values {
                if let Some(found) = find_saved_call(child) {
                    return Some(found);
                }
            }
        } else if let SExpr::Cons { car, cdr, .. } = node {
            return find_saved_call(car).or_else(|| find_saved_call(cdr));
        }
        None
    }

    fn native_fixture_source(name: &str) -> &'static str {
        match name {
            "absent" => {
                include_str!("../../../../test/fixtures/lazy-protected-invocation/absent.lisp")
            }
            "provider" => {
                include_str!("../../../../test/fixtures/lazy-protected-invocation/provider.lisp")
            }
            "shaken-entry" => include_str!(
                "../../../../test/fixtures/lazy-protected-invocation/shaken-entry.lisp"
            ),
            "live-entry" => {
                include_str!("../../../../test/fixtures/lazy-protected-invocation/live-entry.lisp")
            }
            "retained-observer" => include_str!(
                "../../../../test/fixtures/lazy-protected-invocation/retained-observer.lisp"
            ),
            _ => unreachable!(),
        }
    }

    fn compile_provider_fixture() -> String {
        let forms = fixture_forms(native_fixture_source("provider"));
        let anchor = forms.iter().find_map(find_saved_call).unwrap();
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor,
        };
        emit_module_with_invocations(&forms, &[request]).unwrap()
    }

    fn compile_collision_fixture() -> String {
        let forms = fixture_forms(include_str!(
            "../../../../test/fixtures/lazy-protected-invocation/collision.lisp"
        ));
        let anchor = forms.iter().find_map(find_saved_call).unwrap();
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor,
        };
        emit_module_with_invocations(&forms, &[request]).unwrap()
    }

    fn compile_fallback_provider_fixture() -> String {
        let forms = fixture_forms(include_str!(
            "../../../../test/fixtures/lazy-protected-invocation/fallback-provider.lisp"
        ));
        let anchor = forms.iter().find_map(find_saved_call).unwrap();
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor,
        };
        emit_module_with_invocations(&forms, &[request]).unwrap()
    }

    fn compile_fallback_eval_fixture() -> String {
        let forms = fixture_forms(include_str!(
            "../../../../test/fixtures/lazy-protected-invocation/fallback-eval.lisp"
        ));
        let anchor = forms.iter().find_map(find_saved_call).unwrap();
        let request = host_invocation::InvocationRequest {
            id: crate::protected_host::IntrinsicId::ReflectApply,
            anchor,
        };
        emit_module_with_invocations(&forms, &[request]).unwrap()
    }

    fn write_fixture(root: &std::path::Path, filename: &str, contents: &str) {
        fs::create_dir_all(root).unwrap();
        fs::write(root.join(filename), contents).unwrap();
    }

    #[test]
    fn private_host_invocation_materializes_four_native_proof_inputs() {
        let (evidence_root, _temporary) = match std::env::var_os("LYKN_INTRINSIC_EVIDENCE_DIR") {
            Some(path) => (PathBuf::from(path), None),
            None => {
                let temporary = tempfile::tempdir().unwrap();
                (temporary.path().to_path_buf(), Some(temporary))
            }
        };
        let root = evidence_root.join("native");

        let absent = emit_module_js(&fixture_forms(native_fixture_source("absent"))).unwrap();
        assert!(!absent.contains("function lyknHostReflectApply"));
        assert!(!absent.contains("Reflect.apply"));
        write_fixture(&root.join("absent"), "absent.js", &absent);

        let provider = compile_provider_fixture();
        assert!(provider.contains("function lyknHostReflectApply2"));
        assert!(provider.contains("lyknHostReflectApply2(saved, receiver, argv)"));
        let shaken_entry =
            emit_module_js(&fixture_forms(native_fixture_source("shaken-entry"))).unwrap();
        write_fixture(&root.join("shaken"), "provider.js", &provider);
        write_fixture(&root.join("shaken"), "entry.js", &shaken_entry);

        write_fixture(&root.join("retained"), "provider.js", &provider);
        let observer =
            emit_module_js(&fixture_forms(native_fixture_source("retained-observer"))).unwrap();
        write_fixture(&root.join("retained"), "observer.js", &observer);

        let live_entry =
            emit_module_js(&fixture_forms(native_fixture_source("live-entry"))).unwrap();
        write_fixture(&root.join("live"), "provider.js", &provider);
        write_fixture(&root.join("live"), "entry.js", &live_entry);
        assert!(live_entry.contains("invoke("));
        assert!(live_entry.contains("function*"));

        let collision = compile_collision_fixture();
        assert!(collision.contains("function lyknHostReflectApply2(fn, receiver, argv)"));
        assert!(collision.contains("lyknHostReflectApply1"));

        let fallback_provider = compile_fallback_provider_fixture();
        assert_eq!(
            fallback_provider
                .matches(host_invocation::INLINE_APPLY_MODULE)
                .count(),
            1
        );
        assert!(fallback_provider.contains("const Reflect = \"provider\";"));
        assert!(fallback_provider.contains("const marker = Reflect;"));
        assert!(fallback_provider.contains("import {apply as lyknHostReflectApply2}"));
        assert!(fallback_provider.contains("lyknHostReflectApply2(saved, receiver, argv)"));
        assert!(!fallback_provider.contains("function lyknHostReflectApply2"));
        assert!(
            fallback_provider.find("\"use strict\";").unwrap()
                < fallback_provider.find("import {apply as").unwrap()
        );

        let fallback_eval = compile_fallback_eval_fixture();
        assert_eq!(
            fallback_eval
                .matches(host_invocation::INLINE_APPLY_MODULE)
                .count(),
            1
        );
        assert!(
            fallback_eval.contains("import {current as Reflect, advance} from \"./state.js\";")
        );
        assert!(fallback_eval.contains("import {apply as lyknHostReflectApply0}"));
        assert!(fallback_eval.contains("lyknHostReflectApply0(saved, receiver, argv)"));

        write_fixture(
            &root.join("fallback-shaken"),
            "provider.js",
            &fallback_provider,
        );
        write_fixture(&root.join("fallback-shaken"), "entry.js", &shaken_entry);
        write_fixture(
            &root.join("fallback-retained"),
            "provider.js",
            &fallback_provider,
        );
        write_fixture(&root.join("fallback-retained"), "observer.js", &observer);
        write_fixture(
            &root.join("fallback-live"),
            "provider.js",
            &fallback_provider,
        );
        write_fixture(&root.join("fallback-live"), "entry.js", &live_entry);
        let state = fixture_forms(include_str!(
            "../../../../test/fixtures/lazy-protected-invocation/fallback-state.lisp"
        ));
        write_fixture(&root.join("fallback-eval"), "eval.js", &fallback_eval);
        write_fixture(
            &root.join("fallback-eval"),
            "state.js",
            &emit_module_js(&state).unwrap(),
        );
    }
}
