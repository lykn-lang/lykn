//! lykn formatter
//!
//! Pretty-prints s-expressions with consistent indentation.
//! Follows common Lisp/Scheme formatting conventions.

use crate::reader::SExpr;
use lykn_lang::error::LyknError;
use lykn_lang::reader::lexer::{self, SourceView, Token};
use lykn_lang::reader::parser;
use lykn_lang::reader::source_loc::Span;
use std::num::NonZeroUsize;
use unicode_width::UnicodeWidthStr;

/// Default maximum display width used by `lykn fmt`.
pub const DEFAULT_LINE_WIDTH: NonZeroUsize = NonZeroUsize::new(88).unwrap();

/// Format source while retaining every non-whitespace lexeme and comment.
///
/// The compiler reader and its public AST formatter remain unchanged. Forms
/// whose spelling cannot safely be reconstructed are copied as authored.
///
/// # Errors
/// Returns a reader diagnostic for malformed input, unsupported reader markers,
/// or a source mapping / preservation check that cannot be established.
pub fn format_source(source: &str) -> Result<String, LyknError> {
    format_source_with_width(source, DEFAULT_LINE_WIDTH)
}

/// Format source using a caller-selected display-column budget.
///
/// Existing coherent multiline structure is retained. The width guides new
/// packing and wrapping; indivisible literals and protected source may exceed it.
///
/// # Errors
/// Returns reader or source-preservation diagnostics as [`format_source`] does.
pub fn format_source_with_width(source: &str, width: NonZeroUsize) -> Result<String, LyknError> {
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
        let column = current_column(&output);
        if must_preserve_form(source, body, start, end, &view, expr)
            || (body.contains('\n')
                && max_display_width(body, column) <= width.get()
                && !needs_layout_correction(expr, &view, source))
        {
            output.push_str(body);
        } else {
            let rendered = render_source_expr(expr, &view, source, width.get(), column)?;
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

fn current_column(output: &str) -> usize {
    let line = output.rsplit('\n').next().unwrap_or(output);
    display_width(line.strip_suffix('\r').unwrap_or(line), 0)
}

fn display_width(text: &str, start_column: usize) -> usize {
    let mut column = start_column;
    let mut segment_start = 0;
    for (index, character) in text.char_indices() {
        match character {
            '\t' | '\r' | '\n' => {
                column += UnicodeWidthStr::width(&text[segment_start..index]);
                match character {
                    '\t' => column += 8 - column % 8,
                    '\r' => {}
                    '\n' => column = 0,
                    _ => unreachable!(),
                }
                segment_start = index + character.len_utf8();
            }
            _ => {}
        }
    }
    column += UnicodeWidthStr::width(&text[segment_start..]);
    column.saturating_sub(start_column)
}

fn max_display_width(text: &str, start_column: usize) -> usize {
    let mut column = start_column;
    let mut maximum = column;
    let mut segment_start = 0;
    for (index, character) in text.char_indices() {
        match character {
            '\t' | '\r' | '\n' => {
                column += UnicodeWidthStr::width(&text[segment_start..index]);
                maximum = maximum.max(column);
                match character {
                    '\t' => column += 8 - column % 8,
                    '\r' => {}
                    '\n' => column = 0,
                    _ => unreachable!(),
                }
                segment_start = index + character.len_utf8();
            }
            _ => {}
        }
    }
    column += UnicodeWidthStr::width(&text[segment_start..]);
    maximum.max(column)
}

fn raw_expr<'a>(expr: &SExpr, view: &SourceView, source: &'a str) -> Option<&'a str> {
    let (start, end) = span_range(expr.span(), view)?;
    source.get(start..end)
}

fn is_named(expr: &SExpr, name: &str) -> bool {
    expr.as_atom() == Some(name)
}

struct DataBinding<'a> {
    head: &'a [SExpr],
    name: &'a SExpr,
    value: &'a SExpr,
    items: &'a [SExpr],
    opener: &'static str,
    row_size: usize,
}

fn data_binding<'a>(
    values: &'a [SExpr],
    view: &SourceView,
    source: &str,
) -> Option<DataBinding<'a>> {
    let (value, head) = values.split_last()?;
    let ([operator, name] | [operator, SExpr::Keyword { .. }, name]) = head else {
        return None;
    };
    if !is_named(operator, "bind") || name.as_atom().is_none() {
        return None;
    }
    let SExpr::List { values, .. } = value else {
        return None;
    };
    let (constructor, items) = values.split_first()?;
    let raw = raw_expr(value, view, source)?;
    let (opener, row_size) = if raw.starts_with("#a(") {
        ("#a(", 1)
    } else if raw.starts_with("#o(") {
        ("#o(", 1)
    } else if raw.starts_with('(') {
        match constructor.as_atom()? {
            "array" => ("(array ", 1),
            "object" => ("(object ", 1),
            "obj" => ("(obj ", 2),
            _ => return None,
        }
    } else {
        return None;
    };
    Some(DataBinding {
        head,
        name,
        value,
        items,
        opener,
        row_size,
    })
}

fn data_binding_needs_layout(
    binding: &DataBinding<'_>,
    span: Span,
    view: &SourceView,
    source: &str,
) -> bool {
    let Some((start, end)) = span_range(span, view) else {
        return false;
    };
    if !source[start..end].contains('\n') {
        return false;
    }
    let (Some((name_start, name_end)), Some((value_start, _))) = (
        span_range(binding.name.span(), view),
        span_range(binding.value.span(), view),
    ) else {
        return false;
    };
    let name_column = current_column(&source[..name_start]);
    if source[start..name_start].contains('\n')
        || !source[name_end..value_start].contains('\n')
        || current_column(&source[..value_start]) != name_column
    {
        return true;
    }
    if let Some(first) = binding.items.first()
        && let Some((first_start, _)) = span_range(first.span(), view)
        && source[value_start..first_start].contains('\n')
    {
        return true;
    }
    let item_column = name_column + binding.opener.len();
    binding.items.chunks(binding.row_size).any(|row| {
        span_range(row[0].span(), view)
            .is_some_and(|(item_start, _)| current_column(&source[..item_start]) != item_column)
    })
}

fn needs_layout_correction(expr: &SExpr, view: &SourceView, source: &str) -> bool {
    let SExpr::List { values, span } = expr else {
        return false;
    };
    if let Some(binding) = data_binding(values, view, source)
        && data_binding_needs_layout(&binding, *span, view, source)
    {
        return true;
    }
    if values.first().is_some_and(|item| is_named(item, "func")) && values.len() > 1 {
        let Some((form_start, _)) = span_range(*span, view) else {
            return false;
        };
        let Some(name_range) = span_range(values[1].span(), view) else {
            return false;
        };
        let head_start = view
            .tokens
            .iter()
            .find(|token| token.range.start == form_start)
            .map(|token| token.range.end);
        if head_start.is_some_and(|head_end| source[head_end..name_range.0].contains('\n')) {
            return true;
        }
        for pair in values[2..].windows(2) {
            if raw_expr(&pair[1], view, source).is_some_and(|text| !text.contains('\n'))
                && matches!(&pair[0], SExpr::Keyword { value, .. } if matches!(value.as_str(), "args" | "returns" | "pre" | "post"))
                && let (Some((_, label_end)), Some((value_start, _))) = (
                    span_range(pair[0].span(), view),
                    span_range(pair[1].span(), view),
                )
                && source[label_end..value_start].contains('\n')
            {
                return true;
            }
        }
    }
    if values.first().is_some_and(|item| is_named(item, "async")) && values.len() == 2 {
        let Some((start, _)) = span_range(*span, view) else {
            return false;
        };
        let Some((child_start, _)) = span_range(values[1].span(), view) else {
            return false;
        };
        return matches!(&values[1], SExpr::List { values: inner, .. } if inner.first().is_some_and(|item| is_named(item, "func")))
            && !source[start..child_start].contains('\n');
    }
    values
        .iter()
        .any(|value| needs_layout_correction(value, view, source))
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
    width: usize,
    column: usize,
) -> Result<String, LyknError> {
    render_source_expr_at_limit(expr, view, source, width, column)
}

fn render_source_expr_at_limit(
    expr: &SExpr,
    view: &SourceView,
    source: &str,
    width: usize,
    column: usize,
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
        if values.first().is_some_and(|item| is_named(item, "func")) {
            let compact = render_compact_expr(expr, view, source)?;
            if !original.contains('\n') && max_display_width(&compact, column) <= width {
                return Ok(compact);
            }
            return render_function(expr, view, source, width, column);
        }
        if needs_layout_correction(expr, view, source)
            && values.first().is_some_and(|item| is_named(item, "async"))
        {
            let function = values.get(1).ok_or_else(|| LyknError::Read {
                message: "formatter could not map async function wrapper".into(),
                location: span.start,
            })?;
            let function_text =
                render_function(function, view, source, width.saturating_sub(1), column + 2)?;
            return Ok(format!(
                "(async\n{}{})",
                " ".repeat(column + 2),
                function_text
            ));
        }
        if values.is_empty() {
            return Ok(original.to_owned());
        }
        let inline = render_compact_expr(expr, view, source)?;
        let inline_fits = !inline.contains('\n') && max_display_width(&inline, column) <= width;
        if is_grouped_mutation(values)
            && values.len() == 2
            && let Some(SExpr::List {
                values: clauses, ..
            }) = values.get(1)
            && !clauses.is_empty()
            && clauses
                .iter()
                .all(|clause| matches!(clause, SExpr::List { .. }))
        {
            if !original.contains('\n') && inline_fits {
                return Ok(inline);
            }
            return render_grouped_mutation(values, clauses, view, source, width, column);
        }
        if let Some(binding) = data_binding(values, view, source) {
            if !original.contains('\n') && inline_fits {
                return Ok(inline);
            }
            return render_data_binding(&binding, view, source, width, column);
        }
        let is_object = values.first().is_some_and(|item| is_named(item, "obj"));
        if is_object && !inline_fits {
            return render_pair_list(expr, view, source, width, column, true);
        }
        if original.contains('\n')
            && let Some(local) =
                render_overwide_children_in_place(expr, view, source, width, column)?
        {
            return Ok(local);
        }
        if inline_fits {
            return Ok(inline);
        }
        if is_object {
            return render_pair_list(expr, view, source, width, column, true);
        }
        let mut output = String::from("(");
        let first_limit = width.saturating_sub(usize::from(values.len() == 1));
        let first = render_source_expr_at_limit(&values[0], view, source, first_limit, column + 1)?;
        output.push_str(&first);
        for (index, value) in values[1..].iter().enumerate() {
            output.push('\n');
            output.push_str(&" ".repeat(column + 2));
            let child_limit = width.saturating_sub(usize::from(index + 2 == values.len()));
            let rendered =
                render_source_expr_at_limit(value, view, source, child_limit, column + 2)?;
            output.push_str(&rendered);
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

fn is_grouped_mutation(values: &[SExpr]) -> bool {
    values
        .first()
        .is_some_and(|head| is_named(head, "multi-set!") || is_named(head, "multi-swap!"))
}

fn render_grouped_mutation(
    values: &[SExpr],
    clauses: &[SExpr],
    view: &SourceView,
    source: &str,
    width: usize,
    column: usize,
) -> Result<String, LyknError> {
    let mut output = String::from("(");
    output.push_str(&render_compact_expr(&values[0], view, source)?);
    output.push('\n');
    output.push_str(&" ".repeat(column + 2));
    output.push('(');
    let clause_column = column + 3;
    for (index, clause) in clauses.iter().enumerate() {
        if index > 0 {
            output.push('\n');
            output.push_str(&" ".repeat(clause_column));
        }
        let clause_width = width.saturating_sub(usize::from(index + 1 == clauses.len()) * 2);
        output.push_str(&render_source_expr(
            clause,
            view,
            source,
            clause_width,
            clause_column,
        )?);
    }
    output.push_str("))");
    Ok(output)
}

fn render_data_binding(
    binding: &DataBinding<'_>,
    view: &SourceView,
    source: &str,
    width: usize,
    column: usize,
) -> Result<String, LyknError> {
    let mut output = String::from("(");
    for part in &binding.head[..binding.head.len() - 1] {
        output.push_str(&render_compact_expr(part, view, source)?);
        output.push(' ');
    }
    // The name is the last item on the bind header, after any type annotation.
    let value_column = column + display_width(&output, column);
    output.push_str(&render_compact_expr(binding.name, view, source)?);
    let opener = if binding.items.is_empty() {
        binding.opener.trim_end()
    } else {
        binding.opener
    };
    output.push('\n');
    output.push_str(&" ".repeat(value_column));
    output.push_str(opener);
    let item_column = value_column + opener.len();
    let rows = binding.items.chunks(binding.row_size);
    let row_count = rows.len();
    for (index, row) in rows.enumerate() {
        if index > 0 {
            output.push('\n');
            output.push_str(&" ".repeat(item_column));
        }
        let row_width = width.saturating_sub(if index + 1 == row_count { 2 } else { 0 });
        let text = render_source_expr(&row[0], view, source, row_width, item_column)?;
        output.push_str(&text);
        if let [_, value] = row {
            let inline = render_compact_expr(value, view, source)?;
            let inline_column = item_column + display_width(&text, item_column) + 1;
            if !text.contains('\n')
                && !inline.contains('\n')
                && max_display_width(&inline, inline_column) <= row_width
                && !needs_layout_correction(value, view, source)
            {
                output.push(' ');
                output.push_str(&inline);
            } else {
                let value_column = item_column + 2;
                output.push('\n');
                output.push_str(&" ".repeat(value_column));
                output.push_str(&render_source_expr(
                    value,
                    view,
                    source,
                    row_width,
                    value_column,
                )?);
            }
        }
    }
    output.push_str("))");
    Ok(output)
}

fn render_compact_expr(expr: &SExpr, view: &SourceView, source: &str) -> Result<String, LyknError> {
    if let SExpr::List { values, span } = expr {
        let (start, end) = span_range(*span, view).ok_or_else(|| LyknError::Read {
            message: "formatter could not map a compact list to source bytes".into(),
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
        let mut result = String::from("(");
        for (index, value) in values.iter().enumerate() {
            if index > 0 {
                result.push(' ');
            }
            result.push_str(&render_compact_expr(value, view, source)?);
        }
        result.push(')');
        return Ok(result);
    }
    raw_expr(expr, view, source)
        .map(str::to_owned)
        .ok_or_else(|| LyknError::Read {
            message: "formatter could not map a compact token to source bytes".into(),
            location: expr.span().start,
        })
}

fn render_overwide_children_in_place(
    expr: &SExpr,
    view: &SourceView,
    source: &str,
    width: usize,
    column: usize,
) -> Result<Option<String>, LyknError> {
    let SExpr::List { values, span } = expr else {
        return Ok(None);
    };
    let Some((form_start, form_end)) = span_range(*span, view) else {
        return Ok(None);
    };
    let mut output = String::with_capacity(form_end - form_start);
    let mut cursor = form_start;
    let mut changed = false;
    for value in values {
        let Some((start, end)) = span_range(value.span(), view) else {
            return Ok(None);
        };
        let child_source = &source[start..end];
        let child_column = current_column(&source[..start]);
        let is_overwide = max_display_width(child_source, child_column) > width;
        if is_overwide || needs_layout_correction(value, view, source) {
            let rendered = render_source_expr(value, view, source, width, child_column)?;
            if rendered != child_source {
                output.push_str(&source[cursor..start]);
                output.push_str(&rendered);
                cursor = end;
                changed = true;
            }
        }
    }
    if !changed {
        return Ok(None);
    }
    output.push_str(&source[cursor..form_end]);
    if max_display_width(&output, column) <= width {
        Ok(Some(output))
    } else {
        Ok(None)
    }
}

fn render_pair_list(
    expr: &SExpr,
    view: &SourceView,
    source: &str,
    width: usize,
    column: usize,
    has_head: bool,
) -> Result<String, LyknError> {
    let SExpr::List { values, .. } = expr else {
        return render_source_expr(expr, view, source, width, column);
    };
    let content_width = width.saturating_sub(1);
    let pair_start = usize::from(has_head);
    let mut output = String::from("(");
    if has_head {
        output.push_str(&render_source_expr(
            &values[0],
            view,
            source,
            content_width,
            column + 1,
        )?);
    }
    let mut index = pair_start;
    while index < values.len() {
        let first_column = column + 2;
        let first_compact = render_compact_expr(&values[index], view, source)?;
        let second_compact = values
            .get(index + 1)
            .map(|value| render_compact_expr(value, view, source))
            .transpose()?;
        let compact_pair_fits = second_compact.as_ref().is_some_and(|second| {
            max_display_width(&format!("{first_compact} {second}"), first_column) <= content_width
        });
        let first = render_source_expr(&values[index], view, source, content_width, first_column)?;
        let second_inline = if compact_pair_fits && !first.contains('\n') {
            let second_column = first_column + display_width(&first, first_column) + 1;
            Some(render_source_expr(
                &values[index + 1],
                view,
                source,
                content_width,
                second_column,
            )?)
        } else {
            None
        };
        let pair_fits = second_inline.as_ref().is_some_and(|second| {
            !second.contains('\n')
                && max_display_width(&format!("{first} {second}"), first_column) <= content_width
        });
        output.push('\n');
        output.push_str(&" ".repeat(first_column));
        output.push_str(&first);
        if pair_fits {
            output.push(' ');
            output.push_str(second_inline.as_deref().unwrap_or_default());
            index += 2;
        } else {
            if let Some(second_value) = values.get(index + 1) {
                output.push('\n');
                output.push_str(&" ".repeat(first_column));
                let second =
                    render_source_expr(second_value, view, source, content_width, first_column)?;
                output.push_str(&second);
                index += 2;
            } else {
                index += 1;
            }
        }
    }
    output.push(')');
    Ok(output)
}

fn is_typed_argument_list(expr: &SExpr) -> bool {
    let SExpr::List { values, .. } = expr else {
        return false;
    };
    values.len() >= 2
        && values.len() % 2 == 0
        && values
            .iter()
            .step_by(2)
            .all(|value| matches!(value, SExpr::Keyword { .. }))
}

fn render_function(
    expr: &SExpr,
    view: &SourceView,
    source: &str,
    width: usize,
    column: usize,
) -> Result<String, LyknError> {
    let SExpr::List { values, span } = expr else {
        return Err(LyknError::Read {
            message: "formatter expected a function list".into(),
            location: expr.span().start,
        });
    };
    if values.len() < 2 {
        return render_compact_expr(expr, view, source);
    }
    let width = width.saturating_sub(1);
    let function_name = raw_expr(&values[1], view, source).ok_or_else(|| LyknError::Read {
        message: "formatter could not map function name to source bytes".into(),
        location: values[1].span().start,
    })?;
    let mut output = format!("(func {function_name}");
    let mut index = 2;
    while index < values.len() {
        if !matches!(values[index], SExpr::Keyword { .. }) {
            let rendered = render_source_expr(&values[index], view, source, width, column + 2)?;
            output.push('\n');
            output.push_str(&" ".repeat(column + 2));
            output.push_str(&rendered);
            index += 1;
            continue;
        }
        let label = raw_expr(&values[index], view, source).ok_or_else(|| LyknError::Read {
            message: "formatter could not map function label to source bytes".into(),
            location: values[index].span().start,
        })?;
        index += 1;
        let value_start = index;
        let is_body = label == ":body";
        if is_body {
            while index < values.len() && !matches!(values[index], SExpr::Keyword { .. }) {
                index += 1;
            }
        } else if index < values.len() {
            index += 1;
        }
        let group = &values[value_start..index];
        let label_column = column + 2;
        if is_body {
            if group.len() == 1 {
                let inline_column = label_column + label.len() + 1;
                let compact = render_compact_expr(&group[0], view, source)?;
                let inline =
                    if max_display_width(&format!("{label} {compact}"), label_column) <= width {
                        Some(render_source_expr(
                            &group[0],
                            view,
                            source,
                            width,
                            inline_column,
                        )?)
                    } else {
                        None
                    };
                if let Some(value) = inline.filter(|value| {
                    !value.contains('\n')
                        && max_display_width(&format!("{label} {value}"), label_column) <= width
                }) {
                    output.push('\n');
                    output.push_str(&" ".repeat(label_column));
                    output.push_str(label);
                    output.push(' ');
                    output.push_str(&value);
                } else {
                    output.push('\n');
                    output.push_str(&" ".repeat(label_column));
                    output.push_str(label);
                    output.push('\n');
                    output.push_str(&" ".repeat(label_column + 2));
                    let value =
                        render_source_expr(&group[0], view, source, width, label_column + 2)?;
                    output.push_str(&value);
                }
            } else {
                output.push('\n');
                output.push_str(&" ".repeat(label_column));
                output.push_str(label);
                for value in group {
                    let rendered =
                        render_source_expr(value, view, source, width, label_column + 2)?;
                    output.push('\n');
                    output.push_str(&" ".repeat(label_column + 2));
                    output.push_str(&rendered);
                }
            }
            continue;
        }
        if group.len() == 1 {
            let value_column = label_column + label.len() + 1;
            let compact = render_compact_expr(&group[0], view, source)?;
            let candidate = if label == ":args" && is_typed_argument_list(&group[0]) {
                if max_display_width(&compact, value_column) <= width {
                    Some(compact.clone())
                } else {
                    Some(render_pair_list(
                        &group[0],
                        view,
                        source,
                        width,
                        label_column + 2,
                        false,
                    )?)
                }
            } else if max_display_width(&format!("{label} {compact}"), label_column) <= width {
                Some(render_source_expr(
                    &group[0],
                    view,
                    source,
                    width,
                    value_column,
                )?)
            } else {
                None
            };
            if let Some(value) = candidate.filter(|value| {
                !value.contains('\n')
                    && max_display_width(&format!("{label} {value}"), label_column) <= width
            }) {
                output.push('\n');
                output.push_str(&" ".repeat(label_column));
                output.push_str(label);
                output.push(' ');
                output.push_str(&value);
            } else {
                output.push('\n');
                output.push_str(&" ".repeat(label_column));
                output.push_str(label);
                output.push('\n');
                output.push_str(&" ".repeat(label_column + 2));
                let value = if label == ":args" && is_typed_argument_list(&group[0]) {
                    render_pair_list(&group[0], view, source, width, label_column + 2, false)?
                } else {
                    render_source_expr(&group[0], view, source, width, label_column + 2)?
                };
                output.push_str(&value);
            }
        }
    }
    output.push(')');
    let _ = span;
    Ok(output)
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
