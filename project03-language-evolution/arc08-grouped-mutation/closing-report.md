# Grouped mutation closeout

Arc08 delivered `multi-set!` and `multi-swap!` from both compilers through
the formatter, source guidance, examples and Book. The local source branch
`codex/p03-grouped-mutation` is accepted at `edc81976`; the paired local
Book branch is accepted at `0cf05779`.

| Slice | Accepted outcome |
| --- | --- |
| [01 Compiler parity](slice01-compiler-parity/closing-report.md) | Real native and public ordered mutation, partial effects, statement and value positions, and actual staged and embedded entrypoints. |
| [02 Formatter](slice02-formatter/closing-report.md) | Compact and aligned wrapped layouts, source preservation and before/after runtime equivalence. |
| [03 Examples and Book](slice03-examples-book/closing-report.md) | Runnable surface example, guides, skill, checked public-loop repair, native parser, in-app renderer, and full source and Book gates. |

The composed result satisfies GM-01–05. Source and Book exact revisions and
the full verification counts are in the [composition review](crc-verification.md).
The typed public loop failure was discovered by Book composition and repaired
in the compiler without altering the intended Book example. Native complex
swap targets and public symbol-only targets retain the behavior of their
ordinary operations. [CDC retrospective](cdc-retrospective.md)

Arc09 starts from these accepted source and Book pins and focuses on
existing binding forms. Release integration remains a separate decision.
