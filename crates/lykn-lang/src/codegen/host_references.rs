//! Finite compiler-owned references to host values used by generated code.

use std::collections::{HashMap, HashSet};

use crate::ast::sexpr::{HostReference, SExpr};
use crate::codegen::names::reserve_emitted_atom_names;
use crate::error::LyknError;

fn all_references() -> [HostReference; 9] {
    [
        HostReference::Symbol,
        HostReference::SymbolFor,
        HostReference::ObjectFreeze,
        HostReference::ObjectDefineProperties,
        HostReference::NumberIsNaN,
        HostReference::ArrayIsArray,
        HostReference::Promise,
        HostReference::TypeError,
        HostReference::Error,
    ]
}

pub(crate) const INLINE_REFERENCES_MODULE: &str = "data:text/javascript,export%20const%20symbol%3DSymbol%3Bexport%20const%20symbolFor%3DSymbol.for%3Bexport%20const%20objectFreeze%3DObject.freeze%3Bexport%20const%20objectDefineProperties%3DObject.defineProperties%3Bexport%20const%20numberIsNaN%3DNumber.isNaN%3Bexport%20const%20arrayIsArray%3DArray.isArray%3Bexport%20const%20promise%3DPromise%3Bexport%20const%20typeError%3DTypeError%3Bexport%20const%20error%3DError%3B";

// Captures do not originate from source declarations; the validator requires
// this sentinel alongside the closed HostReference variant.
pub(crate) const NATIVE_HOST_CAPTURE_ORDINAL: usize = usize::MAX;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NativeHostCaptureExpectation {
    pub(crate) binding: String,
    pub(crate) reference: HostReference,
}

#[derive(Debug, Clone)]
pub(crate) struct LoweredHostReferences {
    pub(crate) forms: Vec<SExpr>,
    pub(crate) native_captures: Vec<NativeHostCaptureExpectation>,
}

#[derive(Debug, Clone)]
pub(crate) struct ReferenceSupport {
    pub(crate) names: HashMap<usize, String>,
    pub(crate) statements: Vec<String>,
    pub(crate) forms: Vec<SExpr>,
    pub(crate) native_captures: Vec<NativeHostCaptureExpectation>,
}

pub(crate) fn prepare(forms: &[SExpr]) -> Result<ReferenceSupport, LyknError> {
    prepare_with_policy(forms, false)
}

fn prepare_with_policy(
    forms: &[SExpr],
    native_stable_policy: bool,
) -> Result<ReferenceSupport, LyknError> {
    let mut refs = Vec::new();
    let mut used = HashSet::new();
    let mut reserved = HashSet::new();
    fn visit(
        node: &SExpr,
        refs: &mut Vec<(usize, HostReference)>,
        used: &mut HashSet<HostReference>,
        reserved: &mut HashSet<String>,
    ) {
        if let Some(reference) = node.host_reference() {
            refs.push((node as *const SExpr as usize, reference));
            used.insert(reference);
        }
        if let Some(name) = node.as_atom() {
            reserve_emitted_atom_names(name, reserved);
        }
        match node {
            SExpr::List { values, .. } => values
                .iter()
                .for_each(|child| visit(child, refs, used, reserved)),
            SExpr::Cons { car, cdr, .. } => {
                visit(car, refs, used, reserved);
                visit(cdr, refs, used, reserved);
            }
            _ => {}
        }
    }
    for form in forms {
        visit(form, &mut refs, &mut used, &mut reserved);
    }
    if used.is_empty() {
        return Ok(ReferenceSupport {
            names: HashMap::new(),
            statements: Vec::new(),
            forms: Vec::new(),
            native_captures: Vec::new(),
        });
    }
    let mut aliases = HashMap::<HostReference, String>::new();
    for reference in all_references() {
        if !used.contains(&reference) {
            continue;
        }
        let base = format!("lyknIntrinsic{}", reference.alias_stem());
        let mut suffix = 0_u64;
        let name = loop {
            let candidate = format!("{base}{suffix}");
            if !reserved.contains(&candidate) {
                break candidate;
            }
            suffix = suffix
                .checked_add(1)
                .ok_or_else(|| invalid_reference("intrinsic alias namespace exhausted"))?;
        };
        reserved.insert(name.clone());
        aliases.insert(reference, name);
    }
    let names = refs
        .into_iter()
        .map(|(address, reference)| (address, aliases[&reference].clone()))
        .collect();
    let mut statements = Vec::new();
    let mut local_forms = Vec::new();
    let mut inline = Vec::new();
    let mut native_captures = Vec::new();
    let span = crate::reader::source_loc::Span::default();
    for reference in all_references()
        .into_iter()
        .filter(|reference| aliases.contains_key(reference))
    {
        let name = &aliases[&reference];
        if crate::protected_host::module_binds_root(forms, reference.root()) {
            inline.push(format!("{} as {name}", inline_export(reference)));
        } else {
            let member = reference.member();
            let value = match member {
                Some(member) => format!("{}.{member}", reference.root()),
                None => reference.root().to_string(),
            };
            let kernel_value = match member {
                Some(member) => format!("{}:{member}", reference.root()),
                None => reference.root().to_string(),
            };
            statements.push(format!("const {name} = {value};"));
            let mut declaration = SExpr::atom("const", span);
            if native_stable_policy {
                declaration.mark_native_initializer(crate::ast::sexpr::NativeInitializerMark {
                    source_ordinal: NATIVE_HOST_CAPTURE_ORDINAL,
                    role: crate::ast::sexpr::NativeInitializerRole::HostReferenceCapture {
                        reference,
                    },
                });
                native_captures.push(NativeHostCaptureExpectation {
                    binding: name.clone(),
                    reference,
                });
            }
            local_forms.push(SExpr::List {
                values: vec![
                    declaration,
                    SExpr::atom(name, span),
                    SExpr::atom(kernel_value, span),
                ],
                span,
            });
        }
    }
    if !inline.is_empty() {
        let module_specifier = if native_stable_policy {
            stable_inline_module()
        } else {
            INLINE_REFERENCES_MODULE.to_owned()
        };
        statements.push(format!(
            "import {{{}}} from \"{}\";",
            inline.join(", "),
            module_specifier
        ));
        let imports = all_references()
            .into_iter()
            .filter_map(|reference| {
                let name = aliases.get(&reference)?;
                crate::protected_host::module_binds_root(forms, reference.root()).then(|| {
                    SExpr::List {
                        values: vec![
                            SExpr::atom("alias", span),
                            SExpr::atom(inline_export(reference), span),
                            SExpr::atom(name, span),
                        ],
                        span,
                    }
                })
            })
            .collect::<Vec<_>>();
        local_forms.push(SExpr::List {
            values: vec![
                SExpr::atom("import", span),
                SExpr::String {
                    value: module_specifier,
                    span,
                },
                SExpr::List {
                    values: imports,
                    span,
                },
            ],
            span,
        });
    }
    Ok(ReferenceSupport {
        names,
        statements,
        forms: local_forms,
        native_captures,
    })
}

fn stable_inline_module() -> String {
    let source = all_references()
        .into_iter()
        .map(|reference| {
            let value = reference.member().map_or_else(
                || reference.root().to_owned(),
                |member| format!("{}.{member}", reference.root()),
            );
            format!(
                "export const {} = /* @__PURE__ */ (() => {value})();",
                inline_export(reference)
            )
        })
        .collect::<String>();
    let mut uri = String::from("data:text/javascript,");
    for byte in source.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            uri.push(char::from(byte));
        } else {
            use std::fmt::Write as _;
            write!(uri, "%{byte:02X}").expect("writing to String cannot fail");
        }
    }
    uri
}

fn inline_export(reference: HostReference) -> &'static str {
    match reference {
        HostReference::Symbol => "symbol",
        HostReference::SymbolFor => "symbolFor",
        HostReference::ObjectFreeze => "objectFreeze",
        HostReference::ObjectDefineProperties => "objectDefineProperties",
        HostReference::NumberIsNaN => "numberIsNaN",
        HostReference::ArrayIsArray => "arrayIsArray",
        HostReference::Promise => "promise",
        HostReference::TypeError => "typeError",
        HostReference::Error => "error",
    }
}

pub(crate) fn lower_forms(forms: &[SExpr]) -> Result<Vec<SExpr>, LyknError> {
    Ok(lower_forms_with_policy(forms, false)?.forms)
}

pub(crate) fn lower_forms_with_policy(
    forms: &[SExpr],
    native_stable_policy: bool,
) -> Result<LoweredHostReferences, LyknError> {
    let mut lowered = forms.to_vec();
    let support = prepare_with_policy(&lowered, native_stable_policy)?;
    let native_captures = support.native_captures.clone();
    if !support.names.is_empty() {
        fn lower(node: &mut SExpr, names: &HashMap<usize, String>) {
            if let Some(name) = names.get(&(node as *const SExpr as usize)) {
                node.finalize_host_reference(name.clone());
            }
            match node {
                SExpr::List { values, .. } => {
                    values.iter_mut().for_each(|child| lower(child, names))
                }
                SExpr::Cons { car, cdr, .. } => {
                    lower(car, names);
                    lower(cdr, names);
                }
                _ => {}
            }
        }
        for form in &mut lowered {
            lower(form, &support.names);
        }
        let mut generated = support.forms;
        let directives = lowered
            .iter()
            .take_while(|form| matches!(form, SExpr::String { .. }))
            .count();
        generated.splice(..0, lowered.drain(..directives));
        generated.extend(lowered);
        lowered = generated;
    }
    Ok(LoweredHostReferences {
        forms: lowered,
        native_captures,
    })
}

pub(crate) fn invalid_reference(message: &str) -> LyknError {
    LyknError::Codegen(crate::diagnostics::Diagnostic {
        severity: crate::diagnostics::Severity::Error,
        message: format!("internal host reference error: {message}"),
        span: crate::reader::source_loc::Span::default(),
        suggestion: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::source_loc::Span;

    fn s() -> Span {
        Span::default()
    }

    fn atom(value: &str) -> SExpr {
        SExpr::atom(value, s())
    }

    fn list(values: Vec<SExpr>) -> SExpr {
        SExpr::List { values, span: s() }
    }

    fn decode_data_uri(uri: &str) -> String {
        let encoded = uri
            .strip_prefix("data:text/javascript,")
            .expect("stable helper is a JavaScript data URI");
        let bytes = encoded.as_bytes();
        let mut decoded = Vec::new();
        let mut index = 0;
        while index < bytes.len() {
            if bytes[index] == b'%' {
                let hex = std::str::from_utf8(&bytes[index + 1..index + 3])
                    .expect("percent escape is ASCII");
                decoded.push(u8::from_str_radix(hex, 16).expect("valid percent escape"));
                index += 3;
            } else {
                decoded.push(bytes[index]);
                index += 1;
            }
        }
        String::from_utf8(decoded).expect("helper is UTF-8 JavaScript")
    }

    #[test]
    fn stable_shadow_helper_is_fixed_ordered_and_pure_per_slot() {
        let decoded = decode_data_uri(&stable_inline_module());
        let expected = all_references()
            .into_iter()
            .map(|reference| {
                let value = reference.member().map_or_else(
                    || reference.root().to_owned(),
                    |member| format!("{}.{member}", reference.root()),
                );
                format!(
                    "export const {} = /* @__PURE__ */ (() => {value})();",
                    inline_export(reference)
                )
            })
            .collect::<String>();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.matches("export const ").count(), 9);
        assert_eq!(decoded.matches("/* @__PURE__ */").count(), 9);
    }

    #[test]
    fn native_lowering_marks_only_local_owned_snapshots_and_selects_fixed_shadow_helper() {
        let local = vec![host_ref(HostReference::SymbolFor)];
        let ordinary = lower_forms(&local).expect("ordinary lowering succeeds");
        assert!(ordinary.iter().all(|form| {
            form.as_list()
                .and_then(|values| values.first())
                .and_then(SExpr::native_initializer_mark)
                .is_none()
        }));

        let native = lower_forms_with_policy(&local, true).expect("native lowering succeeds");
        assert_eq!(native.native_captures.len(), 1);
        assert_eq!(native.native_captures[0].binding, "lyknIntrinsicSymbolFor0");
        assert_eq!(
            native.native_captures[0].reference,
            HostReference::SymbolFor
        );
        assert_eq!(
            native.forms[0].as_list().unwrap()[2].as_atom(),
            Some("Symbol:for")
        );
        assert!(
            native.forms[0].as_list().unwrap()[0]
                .native_initializer_mark()
                .is_some()
        );

        let shadowed = vec![
            list(vec![atom("const"), atom("Object"), atom("1")]),
            host_ref(HostReference::ObjectFreeze),
        ];
        let shadowed =
            lower_forms_with_policy(&shadowed, true).expect("shadowed native lowering succeeds");
        let import = shadowed
            .forms
            .iter()
            .find(|form| {
                form.as_list()
                    .and_then(|values| values.first())
                    .and_then(SExpr::as_form_head)
                    == Some("import")
            })
            .and_then(SExpr::as_list)
            .expect("shadowed host slot imports helper");
        assert!(matches!(
            &import[1],
            SExpr::String { value, .. } if value == &stable_inline_module()
        ));
        assert_eq!(shadowed.native_captures.len(), 0);
        assert_eq!(
            import[2].as_list().unwrap()[0].as_list().unwrap()[1].as_atom(),
            Some("objectFreeze")
        );
    }

    fn host_ref(reference: HostReference) -> SExpr {
        SExpr::host_reference_atom(reference, s())
    }
}
