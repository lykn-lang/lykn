//! Opt-in source edits. Only the compiler supplies type evidence. The
//! formatter remains responsible for whitespace and source preservation.
use crate::compile::{self, CompileError};
use lykn_lang::ast::sexpr::{NameRes, SExpr};
use lykn_lang::ast::surface::{FuncClause, ParamShape, SurfaceForm};
use lykn_lang::reader::lexer;
use lykn_lang::reader::source_loc::SourceLoc;
use std::num::NonZeroUsize;
use std::path::Path;

struct Insertion {
    at: SourceLoc,
    name: String,
    ty: &'static str,
    shorthand: bool,
}

pub(crate) fn report(source: &str, file: &Path) {
    match proposals(source, file) {
        Ok((_, edits)) => {
            for edit in edits {
                eprintln!(
                    "{}:{}: {}: add :returns :{}{}",
                    file.display(),
                    edit.at,
                    edit.name,
                    edit.ty,
                    if edit.shorthand { " :body" } else { "" }
                );
            }
        }
        Err(error) => eprintln!("{}: cannot suggest returns: {error}", file.display()),
    }
}

pub(crate) fn format(
    source: &str,
    file: &Path,
    width: NonZeroUsize,
) -> Result<String, CompileError> {
    let (candidate, _) = proposals(source, file)?;
    Ok(lykn_cli::formatter::format_source_with_width(
        &candidate, width,
    )?)
}

fn proposals(source: &str, file: &Path) -> Result<(String, Vec<Insertion>), CompileError> {
    let forms = lykn_lang::reader::read(source)?;
    // Formatting must never invoke a macro evaluator. Generated forms also
    // lack a one-to-one mapping back to a writable source declaration.
    if file.extension().is_some_and(|ext| ext == "lyk")
        || forms.iter().any(|form| {
            matches!(
                form.as_list()
                    .and_then(|xs| xs.first())
                    .and_then(SExpr::as_atom),
                Some("macro" | "import-macros")
            )
        })
    {
        return Ok((source.to_owned(), vec![]));
    }
    let unit = compile::analyze_source(source, file)?;
    let mut edits = Vec::new();
    for (raw, form) in forms.iter().zip(unit.forms()) {
        let SurfaceForm::Func {
            name,
            clauses,
            span,
            ..
        } = form
        else {
            continue;
        };
        let Some([head, _, tail @ ..]) = raw.as_syntax_list() else {
            continue;
        };
        if head.as_atom() != Some("func") || raw.span() != *span {
            continue;
        }
        for clause in clauses {
            let parts = if clause.span == *span {
                tail
            } else if let Some(parts) = tail
                .iter()
                .find(|part| part.span() == clause.span)
                .and_then(SExpr::as_syntax_list)
            {
                parts
            } else {
                continue;
            };
            if let Some(edit) = insertion(name, parts, clause) {
                edits.push(edit);
            }
        }
    }
    if edits.is_empty() {
        return Ok((source.to_owned(), edits));
    }
    let view = lexer::source_view(source)?;
    let mut candidate = String::with_capacity(source.len());
    let mut cursor = 0;
    for edit in &edits {
        let index = view
            .tokens
            .binary_search_by_key(&(edit.at.line, edit.at.column), |token| {
                let start = token.token.span.start;
                (start.line, start.column)
            })
            .map_err(|_| {
                CompileError::Analysis(format!("cannot locate return insertion at {}", edit.at))
            })?;
        let offset = view.tokens[index].range.start;
        let gap = source.get(cursor..offset).ok_or_else(|| {
            CompileError::Analysis(format!("overlapping return insertions at {}", edit.at))
        })?;
        candidate.push_str(gap);
        candidate.push_str(":returns :");
        candidate.push_str(edit.ty);
        if let Some((_, indent)) = gap
            .rsplit_once('\n')
            .filter(|(_, rest)| rest.trim().is_empty())
        {
            candidate.push_str(if gap.contains("\r\n") { "\r\n" } else { "\n" });
            candidate.push_str(indent);
        } else {
            candidate.push(' ');
        }
        if edit.shorthand {
            candidate.push_str(":body ");
        }
        cursor = offset;
    }
    candidate.push_str(&source[cursor..]);

    // Recheck as a whole. In particular, adding a return contract can
    // affect which calls are checked elsewhere in the same module.
    let checked = compile::analyze_source(&candidate, file)?;
    lykn_lang::emitter::emit(&checked, false)?;
    Ok((candidate, edits))
}

fn insertion(name: &str, parts: &[SExpr], clause: &FuncClause) -> Option<Insertion> {
    let [result] = clause.body.as_slice() else {
        return None;
    };
    if clause.returns.is_some()
        || clause.pre.is_some()
        || clause.post.is_some()
        || clause.args.iter().any(|p| {
            !matches!(p, ParamShape::Simple(param)
            if !param.is_rest && param.default_value.is_none())
        })
    {
        return None;
    }
    // Only edit recognised syntax. In particular never overwrite or
    // supplement a malformed, duplicated or explicitly broad annotation.
    let (anchor, shorthand) = match parts {
        [args, _, body, _]
            if args.as_keyword() == Some("args") && body.as_keyword() == Some("body") =>
        {
            (body, false)
        }
        [body, _] if body.as_keyword() == Some("body") => (body, false),
        [expr] if !expr.is_keyword() => (expr, true),
        _ => return None,
    };
    Some(Insertion {
        at: anchor.span().start,
        name: name.to_owned(),
        ty: proven_type(result, &clause.args)?,
        shorthand,
    })
}

// Prove the *runtime contract*, not just a JavaScript typeof. Keep this
// expression subset pure so neither a test nor a sibling can mutate a
// checked parameter. Never follow calls, free names, or later uses.
fn proven_type(expr: &SExpr, args: &[ParamShape]) -> Option<&'static str> {
    match expr {
        SExpr::Number { value, .. } if value.is_finite() => Some("number"),
        SExpr::String { .. } => Some("string"),
        SExpr::Bool { .. } => Some("boolean"),
        SExpr::Atom(_) if expr.name_res() == NameRes::BindingRef => {
            let name = expr.as_atom()?;
            if name == "_" {
                return None;
            }
            let mut matching = args.iter().filter_map(|arg| match arg {
                ParamShape::Simple(param) if param.name == name => Some(&param.type_ann.name),
                _ => None,
            });
            let ty = matching.next()?;
            if matching.next().is_some() {
                return None;
            }
            match ty.as_str() {
                "number" => Some("number"),
                "string" => Some("string"),
                "boolean" => Some("boolean"),
                _ => None,
            }
        }
        _ => {
            let (head, operands) = expr.as_syntax_list()?.split_first()?;
            match (head.as_form_head()?, operands) {
                ("if" | "?", [test, yes, no]) => {
                    proven_type(test, args)?;
                    let ty = proven_type(yes, args)?;
                    (proven_type(no, args)? == ty).then_some(ty)
                }
                ("cond", clauses) => {
                    let (fallback, branches) = clauses.split_last()?;
                    let [keyword, result] = fallback.as_syntax_list()? else {
                        return None;
                    };
                    if keyword.as_keyword() != Some("else") {
                        return None;
                    }
                    let ty = proven_type(result, args)?;
                    for branch in branches {
                        let [test, value] = branch.as_syntax_list()? else {
                            return None;
                        };
                        proven_type(test, args)?;
                        if proven_type(value, args)? != ty {
                            return None;
                        }
                    }
                    Some(ty)
                }
                ("not", [a]) => {
                    proven_type(a, args)?;
                    Some("boolean")
                }
                ("=" | "!=" | "<" | ">" | "<=" | ">=", [a, b]) => {
                    proven_type(a, args)?;
                    proven_type(b, args)?;
                    Some("boolean")
                }
                (op @ ("+" | "-" | "*"), [a, b]) => {
                    let left = proven_type(a, args)?;
                    let right = proven_type(b, args)?;
                    if op == "+" && (left == "string" || right == "string") {
                        return Some("string");
                    }
                    // A :number may be infinite. Opposite infinities can
                    // sum to NaN, and zero times infinity also produces NaN.
                    let safe_operand = |x: &SExpr| {
                        matches!(x,
                        SExpr::Number { value, .. } if value.is_finite() && (op != "*" || *value != 0.0))
                    };
                    (left == "number" && right == "number" && (safe_operand(a) || safe_operand(b)))
                        .then_some("number")
                }
                _ => None,
            }
        }
    }
}
