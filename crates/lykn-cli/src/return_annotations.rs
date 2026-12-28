//! Opt-in source edits. The compiler supplies evidence and the formatter
//! handles whitespace. All three consumers share the same validated edits.
use crate::compile::{self, CompileError};
use lykn_lang::ast::sexpr::SExpr;
use lykn_lang::ast::surface::{FuncClause, SurfaceForm};
use lykn_lang::reader::{lexer, source_loc::SourceLoc};
use std::num::NonZeroUsize;
use std::path::Path;

struct Insertion {
    at: SourceLoc,
    name: String,
    ty: String,
    shorthand: bool,
}

pub(crate) fn report(source: &str, file: &Path) {
    match proposals(source, file) {
        Ok((_, edits)) => {
            for edit in edits {
                eprintln!(
                    "{}:{}: {}: add :returns {}{}",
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
    // Formatting must never invoke a macro evaluator or edit generated code.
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
    lykn_lang::emitter::emit(&unit, false)?;
    let evidence = unit.return_annotations();
    let mut possible = Vec::new();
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
            let Some((_, ty)) = evidence.iter().find(|(span, _)| *span == clause.span) else {
                continue;
            };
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
            if let Some(edit) = insertion(name, parts, clause, ty) {
                possible.push(edit);
            }
        }
    }
    let valid = |candidate: &str| {
        compile::analyze_source(candidate, file)
            .and_then(|unit| Ok(lykn_lang::emitter::emit(&unit, false)?))
            .is_ok()
    };
    let all = insert(source, &possible)?;
    if valid(&all) {
        return Ok((all, possible));
    }
    let mut edits = Vec::new();
    let mut candidate = source.to_owned();
    // An optional contract can affect checked uses elsewhere. Keep each
    // independently usable edit, and leave the original module errors visible.
    for edit in possible {
        edits.push(edit);
        let proposed = insert(source, &edits)?;
        if valid(&proposed) {
            candidate = proposed;
        } else {
            edits.pop();
        }
    }
    Ok((candidate, edits))
}

fn insert(source: &str, edits: &[Insertion]) -> Result<String, CompileError> {
    let view = lexer::source_view(source)?;
    let mut candidate = String::with_capacity(source.len());
    let mut cursor = 0;
    for edit in edits {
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
        candidate.push_str(":returns ");
        candidate.push_str(&edit.ty);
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
    Ok(candidate)
}

fn insertion(name: &str, parts: &[SExpr], clause: &FuncClause, ty: &str) -> Option<Insertion> {
    if clause.returns.is_some() || clause.pre.is_some() || clause.post.is_some() {
        return None;
    }
    // Public and browser compilation require an authored :args clause for
    // exact composite returns. Preserve the author's zero-argument shorthand.
    if ty.starts_with("(:")
        && !parts
            .first()
            .is_some_and(|p| p.as_keyword() == Some("args"))
    {
        return None;
    }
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
        ty: ty.to_owned(),
        shorthand,
    })
}
