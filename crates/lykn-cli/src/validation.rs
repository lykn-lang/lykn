use lykn_lang::ast::sexpr::SExpr;
use lykn_lang::diagnostics::Diagnostic;

pub(crate) fn first_compile_validation_group(forms: &[SExpr]) -> Option<Vec<Diagnostic>> {
    let groups = [
        lykn_lang::binding::validate_reserved_names(forms),
        lykn_lang::classifier::validate_method_calls(forms),
        lykn_lang::classifier::validate_nested_fn_params(forms),
        lykn_lang::classifier::validate_nested_void_annotations(forms),
        lykn_lang::classifier::validate_no_else_if_expressions(forms),
        lykn_lang::classifier::validate_exports_declarations(forms),
        lykn_lang::classifier::validate_await_context(forms),
    ];
    groups.into_iter().find(|group| !group.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_nonempty_compile_group_keeps_the_established_priority() {
        let cases = [
            (
                "(func default :args () :body 42)\n(exports default)",
                "reserved word",
            ),
            ("(bind r ((express parts):join \"\"))", "method call"),
            ("(bind f (fn (x) x))", "expected type keyword"),
            ("(bind label (if (> 1 0) \"items\"))", "else branch"),
            ("(exports missing)", "unknown top-level binding"),
        ];
        for start in 0..cases.len() {
            let source = cases[start..]
                .iter()
                .map(|(source, _)| *source)
                .collect::<Vec<_>>()
                .join("\n");
            let forms = lykn_lang::reader::read(&source).expect("suffix fixture reads");
            let forms = lykn_lang::resolver::resolve(&forms);
            let diagnostics = first_compile_validation_group(&forms)
                .expect("suffix fixture has a nonempty validation group");
            assert!(
                diagnostics[0].message.contains(cases[start].1),
                "suffix starting at case {start} should report {:?}, got {:?}",
                cases[start].1,
                diagnostics[0].message
            );
        }
    }

    #[test]
    fn existing_method_call_error_precedes_nested_void_policy() {
        let source = concat!(
            "(bind r ((express parts):join \"\"))\n",
            "(func outer :args () :body (bind :void value foreign))",
        );
        let forms = lykn_lang::reader::read(source).expect("priority fixture reads");
        let forms = lykn_lang::resolver::resolve(&forms);
        let diagnostics = first_compile_validation_group(&forms)
            .expect("both method-call and nested void findings exist");
        assert!(
            diagnostics[0]
                .message
                .contains("method call on a parenthesized expression")
        );
    }
}
