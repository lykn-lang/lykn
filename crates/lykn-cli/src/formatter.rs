//! lykn formatter
//!
//! Pretty-prints s-expressions with consistent indentation.
//! Follows common Lisp/Scheme formatting conventions.

use crate::reader::SExpr;
use lykn_lang::error::LyknError;
use lykn_lang::reader::lexer::{self, SourceView, Token};
use lykn_lang::reader::parser;
use lykn_lang::reader::source_loc::Span;

/// Format source while retaining every non-whitespace lexeme and comment.
///
/// The compiler reader and its public AST formatter remain unchanged. Forms
/// whose spelling cannot safely be reconstructed are copied as authored.
///
/// # Errors
/// Returns a reader diagnostic for malformed input, unsupported reader markers,
/// or a source mapping / preservation check that cannot be established.
pub fn format_source(source: &str) -> Result<String, LyknError> {
    let source_contains_carriage_returns = source.contains('\r');
    let view = lexer::source_view(source)?;
    reject_unsupported_markers(source, &view)?;
    let tokens = view
        .tokens
        .iter()
        .map(|token| token.token.clone())
        .collect::<Vec<_>>();
    let exprs = parser::parse(&tokens)?;
    let mut output = String::with_capacity(source.len());
    let mut cursor = 0;
    for expr in &exprs {
        let Some((start, end)) = span_range(expr.span(), &view) else {
            return Err(LyknError::Read {
                message: "formatter could not map a parsed form to source bytes".into(),
                location: expr.span().start,
            });
        };
        if start < cursor || end < start {
            return Err(LyknError::Read {
                message: "formatter found overlapping source form ranges".into(),
                location: expr.span().start,
            });
        }
        output.push_str(&source[cursor..start]);
        let body = &source[start..end];
        if must_preserve_form(source, body, start, end, &view, expr) {
            output.push_str(body);
        } else {
            let rendered = render_source_expr(expr, &view, source, 0)?;
            let adds_line_breaks = rendered.matches('\n').count() > body.matches('\n').count();
            if source_contains_carriage_returns && adds_line_breaks {
                output.push_str(body);
            } else {
                output.push_str(&rendered);
            }
        }
        cursor = end;
    }
    output.push_str(&source[cursor..]);

    // Validate the emitted text through the exact canonical reader path and
    // compare source-bearing lexemes/comments, independent of changed offsets.
    let candidate = lexer::source_view(&output)?;
    let _ = parser::parse(
        &candidate
            .tokens
            .iter()
            .map(|token| token.token.clone())
            .collect::<Vec<_>>(),
    )?;
    if raw_material(source, &view) != raw_material(&output, &candidate) {
        return Err(LyknError::Read {
            message: "formatter output changed token or comment source".into(),
            location: Default::default(),
        });
    }
    Ok(output)
}

fn raw_material<'a>(source: &'a str, view: &SourceView) -> Vec<&'a str> {
    let mut pieces = view
        .tokens
        .iter()
        .map(|token| (token.range.start, &source[token.range.clone()]))
        .chain(
            view.comments
                .iter()
                .map(|comment| (comment.range.start, &source[comment.range.clone()])),
        )
        .collect::<Vec<_>>();
    pieces.sort_by_key(|(start, _)| *start);
    pieces.into_iter().map(|(_, text)| text).collect()
}

fn span_range(span: Span, view: &SourceView) -> Option<(usize, usize)> {
    let start = view
        .tokens
        .binary_search_by_key(&(span.start.line, span.start.column), |token| {
            (token.token.span.start.line, token.token.span.start.column)
        })
        .ok()?;
    let end = view
        .tokens
        .binary_search_by_key(&(span.end.line, span.end.column), |token| {
            (token.token.span.end.line, token.token.span.end.column)
        })
        .ok()?;
    let start = view.tokens[start].range.start;
    let end = view.tokens[end].range.end;
    Some((start, end))
}

fn must_preserve_form(
    source: &str,
    body: &str,
    start: usize,
    end: usize,
    view: &SourceView,
    expr: &SExpr,
) -> bool {
    if matches!(expr, SExpr::Cons { .. }) || body.contains('\r') {
        return true;
    }
    if body.starts_with('\'')
        || body.starts_with('`')
        || body.starts_with(',')
        || body.starts_with('#')
    {
        return true;
    }
    if body.contains('"') && body.contains('\n') {
        // Any raw newline in a string's token is a multiline literal; lexer
        // spans let us distinguish it from structural newlines.
        if view.tokens.iter().any(|token| {
            token.range.start >= start
                && token.range.end <= end
                && matches!(token.token.token, Token::String(_))
                && body[token.range.start - start..token.range.end - start].contains('\n')
        }) {
            return true;
        }
    }
    view.comments.iter().any(|comment| {
        (comment.range.start >= start && comment.range.start < end)
            || (comment.range.start >= end
                && !source[end..comment.range.start].contains('\n')
                && source[end..comment.range.start].trim().is_empty())
    })
}

fn reject_unsupported_markers(source: &str, view: &SourceView) -> Result<(), LyknError> {
    for (index, token) in view.tokens.iter().enumerate() {
        if token.token.token == Token::Hash {
            let rest = &source[token.range.end..];
            let parser_block_marker = view.tokens.get(index + 1).is_some_and(
                |next| matches!(&next.token.token, Token::Atom(atom) if atom.starts_with('|')),
            );
            if rest.starts_with(';') || rest.starts_with('|') || parser_block_marker {
                return Err(LyknError::Read {
                    message: "formatter cannot safely preserve #; or #| reader markers".into(),
                    location: token.token.span.start,
                });
            }
        }
    }
    Ok(())
}

fn render_source_expr(
    expr: &SExpr,
    view: &SourceView,
    source: &str,
    indent: usize,
) -> Result<String, LyknError> {
    if let SExpr::List { values, span } = expr {
        let (start, end) = span_range(*span, view).ok_or_else(|| LyknError::Read {
            message: "formatter could not map a parsed list to source bytes".into(),
            location: span.start,
        })?;
        let original = &source[start..end];
        if original.starts_with('\'')
            || original.starts_with('`')
            || original.starts_with(',')
            || original.starts_with('#')
            || values
                .iter()
                .any(|value| matches!(value, SExpr::Cons { .. }))
        {
            return Ok(original.to_owned());
        }
        if values.is_empty() {
            return Ok(original.to_owned());
        }
        let rendered = values
            .iter()
            .map(|value| render_source_expr(value, view, source, indent + 2))
            .collect::<Result<Vec<_>, _>>()?;
        let inline = format!("({})", rendered.join(" "));
        if inline.len() + indent <= 80 && !inline.contains('\n') {
            return Ok(inline);
        }
        let mut output = format!("({}", rendered[0]);
        for value in &rendered[1..] {
            output.push('\n');
            output.push_str(&" ".repeat(indent + 2));
            output.push_str(value);
        }
        output.push(')');
        return Ok(output);
    }
    let span = expr.span();
    if let Some((start, end)) = span_range(span, view) {
        return Ok(source[start..end].to_owned());
    }
    // Prefix desugaring synthesizes AST nodes; those enclosing forms are
    // protected by the caller, so an unmappable leaf indicates bad mapping.
    Err(LyknError::Read {
        message: "formatter could not map a parsed token to source bytes".into(),
        location: span.start,
    })
}

pub fn format_exprs(exprs: &[SExpr], indent: usize) -> String {
    let mut out = String::new();
    for (i, expr) in exprs.iter().enumerate() {
        out.push_str(&format_expr(expr, indent));
        if i + 1 < exprs.len() {
            out.push('\n');
            if indent == 0 {
                out.push('\n');
            }
        }
    }
    out.push('\n');
    out
}

fn format_expr(expr: &SExpr, indent: usize) -> String {
    match expr {
        a @ SExpr::Atom { .. } => a.as_atom().unwrap().to_string(),
        SExpr::String { value, .. } => format!("\"{}\"", escape_string(value)),
        SExpr::Number { value, .. } => {
            if *value == (*value as i64) as f64 {
                format!("{}", *value as i64)
            } else {
                format!("{value}")
            }
        }
        SExpr::Keyword { value, .. } => format!(":{value}"),
        SExpr::Bool { value, .. } => {
            if *value {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        SExpr::Null { .. } => "null".to_string(),
        SExpr::List { values, .. } => format_list(values, indent),
        SExpr::Cons { car, cdr, .. } => {
            format!("({} . {})", format_expr(car, 0), format_expr(cdr, 0))
        }
    }
}

fn format_list(values: &[SExpr], indent: usize) -> String {
    if values.is_empty() {
        return "()".to_string();
    }

    let single = format_single_line(values);
    if single.len() + indent <= 80 && !single.contains('\n') {
        return format!("({single})");
    }

    let head = format_expr(&values[0], 0);
    let child_indent = indent + 2;
    let child_prefix = " ".repeat(child_indent);

    let mut out = format!("({head}");
    for val in &values[1..] {
        let formatted = format_expr(val, child_indent);
        out.push('\n');
        out.push_str(&child_prefix);
        out.push_str(&formatted);
    }
    out.push(')');
    out
}

fn format_single_line(values: &[SExpr]) -> String {
    values
        .iter()
        .map(|v| format_expr(v, 0))
        .collect::<Vec<_>>()
        .join(" ")
}

fn escape_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;
    use lykn_lang::reader::source_loc::Span;

    fn s() -> Span {
        Span::default()
    }

    fn atom(name: &str) -> SExpr {
        SExpr::atom(name, s())
    }

    fn num(n: f64) -> SExpr {
        SExpr::Number {
            value: n,
            span: s(),
        }
    }

    fn string(v: &str) -> SExpr {
        SExpr::String {
            value: v.into(),
            span: s(),
        }
    }

    fn list(vals: Vec<SExpr>) -> SExpr {
        SExpr::List {
            values: vals,
            span: s(),
        }
    }

    #[test]
    fn format_single_atom() {
        assert_eq!(format_exprs(&[atom("hello")], 0), "hello\n");
    }

    #[test]
    fn format_integer_number() {
        assert_eq!(format_exprs(&[num(42.0)], 0), "42\n");
    }

    #[test]
    #[allow(clippy::approx_constant)] // 3.14 is a sample float, not π
    fn format_float_number() {
        assert_eq!(format_exprs(&[num(3.14)], 0), "3.14\n");
    }

    #[test]
    fn format_string_simple() {
        assert_eq!(format_exprs(&[string("hello")], 0), "\"hello\"\n");
    }

    #[test]
    fn format_string_with_escapes() {
        assert_eq!(
            format_exprs(&[string("a\nb\t\"c\\")], 0),
            "\"a\\nb\\t\\\"c\\\\\"\n"
        );
    }

    #[test]
    fn format_empty_list() {
        assert_eq!(format_exprs(&[list(vec![])], 0), "()\n");
    }

    #[test]
    fn format_short_list() {
        assert_eq!(
            format_exprs(&[list(vec![atom("+"), num(1.0), num(2.0)])], 0),
            "(+ 1 2)\n"
        );
    }

    #[test]
    fn format_long_list_wraps() {
        let mut vals = vec![atom("function-with-a-very-long-name")];
        for _ in 0..5 {
            vals.push(string("some-really-long-argument-value"));
        }
        let result = format_exprs(&[list(vals)], 0);
        assert!(result.contains('\n'));
        assert!(result.starts_with("(function-with-a-very-long-name"));
    }

    #[test]
    fn format_multiple_top_level_exprs() {
        let result = format_exprs(&[atom("a"), atom("b")], 0);
        assert_eq!(result, "a\n\nb\n");
    }

    #[test]
    fn format_nested_list() {
        let inner = list(vec![atom("+"), num(1.0), num(2.0)]);
        let outer = list(vec![atom("define"), atom("x"), inner]);
        assert_eq!(format_exprs(&[outer], 0), "(define x (+ 1 2))\n");
    }

    #[test]
    fn format_indented_children() {
        let exprs = [list(vec![atom("define"), atom("x")])];
        assert_eq!(format_exprs(&exprs, 4), "(define x)\n");
    }

    #[test]
    fn escape_string_empty() {
        assert_eq!(escape_string(""), "");
    }

    #[test]
    fn escape_string_no_special() {
        assert_eq!(escape_string("hello"), "hello");
    }

    #[test]
    fn escape_string_all_special() {
        assert_eq!(escape_string("\\\"\n\t"), "\\\\\\\"\\n\\t");
    }

    // --- New variant tests ---

    #[test]
    fn format_keyword() {
        let kw = SExpr::Keyword {
            value: "name".into(),
            span: s(),
        };
        assert_eq!(format_exprs(&[kw], 0), ":name\n");
    }

    #[test]
    fn format_bool_true() {
        let b = SExpr::Bool {
            value: true,
            span: s(),
        };
        assert_eq!(format_exprs(&[b], 0), "true\n");
    }

    #[test]
    fn format_bool_false() {
        let b = SExpr::Bool {
            value: false,
            span: s(),
        };
        assert_eq!(format_exprs(&[b], 0), "false\n");
    }

    #[test]
    fn format_null() {
        let n = SExpr::Null { span: s() };
        assert_eq!(format_exprs(&[n], 0), "null\n");
    }

    #[test]
    fn format_cons() {
        let c = SExpr::Cons {
            car: Box::new(num(1.0)),
            cdr: Box::new(num(2.0)),
            span: s(),
        };
        assert_eq!(format_exprs(&[c], 0), "(1 . 2)\n");
    }

    #[test]
    fn format_list_with_keywords() {
        let exprs = [list(vec![
            atom("obj"),
            SExpr::Keyword {
                value: "name".into(),
                span: s(),
            },
            string("lykn"),
        ])];
        assert_eq!(format_exprs(&exprs, 0), "(obj :name \"lykn\")\n");
    }

    #[test]
    fn format_source_compacts_lists_without_rewriting_lexemes() {
        let source = "(  obj   :name   \"lykn\" )\n";
        let formatted = format_source(source).unwrap();
        assert_eq!(formatted, "(obj :name \"lykn\")\n");
        assert_eq!(format_source(&formatted).unwrap(), formatted);
    }

    #[test]
    fn format_source_preserves_comments_and_opaque_forms() {
        let source = "; notice\n(  ordinary   value )\n( keep ; inside\n   authored ) ; close\n'(#a(#16rFF -0 1.00 \"café\") . tail)\n";
        let formatted = format_source(source).unwrap();
        assert!(formatted.starts_with("; notice\n(ordinary value)\n"));
        assert!(formatted.contains("( keep ; inside\n   authored ) ; close"));
        assert!(formatted.contains("'(#a(#16rFF -0 1.00 \"café\") . tail)"));
        assert_eq!(format_source(&formatted).unwrap(), formatted);
    }

    #[test]
    fn format_source_rejects_datum_and_block_comment_markers() {
        for source in ["#; (ignored) value", "#| comment |# value"] {
            assert!(format_source(source).is_err(), "source: {source}");
        }
        assert!(format_source("\"#; #|\" ; #; #|\n(value)").is_ok());
    }

    #[test]
    fn format_source_keeps_crlf_and_multiline_literal_bodies() {
        let source = "(  one   two )\r\n(template \"{role, select,\n owner {Welcome}\n other {Hello}\n}\")\r\n";
        let formatted = format_source(source).unwrap();
        assert!(formatted.starts_with("(one two)\r\n"));
        assert!(formatted.contains("\"{role, select,\n owner {Welcome}\n other {Hello}\n}\""));
        assert_eq!(format_source(&formatted).unwrap(), formatted);
    }

    #[test]
    fn format_source_preserves_empty_and_comment_only_eof_state() {
        assert_eq!(format_source("").unwrap(), "");
        for source in ["; only comment", "(value) ; trailing", "; final comment"] {
            assert_eq!(format_source(source).unwrap(), source);
        }
    }
}
