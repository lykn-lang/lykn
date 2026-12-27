# Arc22 · Required constructor lists

**Accepted locally on 2026-12-26.** All six criteria passed on
compiler `d0ef1e3d` and Book `5618abd`. [Independent verification](slice04-teaching-and-acceptance/cdc-verification.md)
· [Evidence checksums](sha256.txt).

[Acceptance ledger](ledger.md) · [Source review](artifacts/source-review.md) · [Retrospective](retrospective.md) · [Composition handoff](slice04-teaching-and-acceptance/artifacts/composition-handoff.md)

## What to write

```lykn
(type Flag :constructors (Ready))

(type (Option T) :constructors ((Some :T value) None))
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))

(type (Response A)
  :constructors
  ((Reply
     (:Result (:Option :A) :string) answer)))

(bind (:Response :number) received
  (Response:Reply (Result:Ok (Option:Some 7))))
(bind ready Flag:Ready)
(console:log ready:tag received:answer:value:value)
```

The example prints `Ready 7`. The type owns the alternatives. Each fielded alternative groups its
name and type-first fields. Matching, passing a constructor to a
function and exporting an owner keep their separate roles. An export
such as `(exports (type Flag))` refers to a declaration. The former
positional declaration syntax is rejected. There is no migration mode.

## Review trail

| Work | Local result |
| --- | --- |
| [S01](slice01-declaration-grammar/closing-report.md) | Required nonempty clause in both compilers, 494b1cba. |
| [S02](slice02-modules-and-generation/closing-report.md) | Generated declarations, imports, browser profiles and keyword-preserving macro expansion, 2400fa8b. |
| [S02b](slice02b-reader-intent/closing-report.md) | General structural list checks and reader origins, 4f0a55e1. An authored `#a(Case)` can no longer introduce two constructor names. `(array Case)` remains a legal list of names. |
| [S03](slice03-tooling-and-consumers/closing-report.md) | Diagnostic preservation, formatter, fixtures, library and example replay, d7b8da60 and 97cf6271. Section boundary test corrected at ecebfc3f. |
| [S04](slice04-teaching-and-acceptance/closing-report.md) | Guides and skill at 42604b50, two lint fixes at d0ef1e3d, Book and its fence tool at 5618abd. |

The final compiler branch is `codex/p03-a22-constructors`, eight
commits from ac262de0. Book branch `codex/book-a22-constructors`
is one commit from ed248c7. Both ranges are linear. Full identifiers,
test counts, rendering checks and reproduction commands are in S04.
This review covers local candidates. Promotion, hosted checks and
publication remain separate.

## API and evidence boundaries

- Rust callers building or exhaustively matching `SExpr::List` must
  account for `origin: Option<ReaderOrigin>`. Use `as_syntax_list`
  for structural roles. The Public JS reader can add `origin` to list
  nodes. These facts belong to syntax. Runtime values retain their shape.
- The [discovery register](../../backlog/discoveries.md) closes
  D-2612-RLIT locally. Keep literal dispatch under shadowing (RVAL),
  object keys (RKEY), duplicate names (MDUP), the stray delimiter
  (RPAR), chained singleton access (QTAG), and imported and local
  payload evidence (IBDG and LBDG)
  separate. S02b also records existing macro span and scalar limits.
- Standalone Book execution cannot resolve the testing macro provider
  for one Chapter 29 example (BK29). All 553 pass inside the compiler
  project. The Book audit tool uses `info` for its Markdown language
  annotation. `tag` identifies the actual case.
- This arc supplies the declaration grammar. Arc21 owns `:implements`
  and the binding proof. Project21 owns the comparison across families.
  Neither operator generalisation nor the Option and Result libraries
  ship in this change.
