# Formatter baseline and approved examples

The source worktree is `~/lab/lykn/lang/.worktrees/0.6.x` on
`release/0.6.x` at `115eb9a4f0bc14f697a977c67bf594ec0d8e7d44`.
The release advanced from `7fb021a3` during this review. The additional
commit changes native match usefulness analysis, and the formatter, reader,
example and runtime-test source paths are byte-identical across those two tips.
The focused runtime and formatter commands below used the real CLI built at
`115eb9a4` in the accepted guard-analysis worktree.
[Independent source gate](../../../project03-language-evolution/arc01-compiler-semantic-integrity/slice23-guard-aware-match-usefulness/cdc-verification.md#full-source-gate-reproduced)

## Current golden inputs

The Operator confirmed that the updated, reviewed layouts are the gold
standard on 2026-12-14. These 17 paths are exactly the Project 10 port set.
Git comparison against the separately reviewed `aba88478` source was
empty for all 17. The pin includes the scoped-let and alignment work
from `fec7d158` and the single explicit `@lykn/consl` import and call-site
changes from `30a73e42`. The earlier formatter packets remain historical.
[Consl layout review](../../../project09-htmx-port/arc08-consl/slice05-docs-and-examples/artifacts/layout-review.md#operator-disposition-and-exact-source-preservation) ·
[Scoped-let golden history](scoped-let-golden-review.md)

SHA-256 digests below come from the clean release tree. Use the
revision-qualified source paths as expected bytes and materialize scratch
inputs from them. Do not repin merely because a source branch advances.

```text
6bee6f932c1fc8d80e50b6dfbb826de691a0baf75a56f29f914c6f814ab01f81  examples/surface/account-transitions.lykn
59100db38c35e3c346d6d495b394f5fca1c693e7a2b1f0cff743730df7ff0cec  examples/surface/church-numerals.lykn
c5093bb59f7ec0f8558798f8a8e71222f545ccba4d2c48bf624505ca384fe514  examples/surface/closure-objects.lykn
8d088988b2a7999b4699aba6533b687e9fdd1957ffa98121a5eb55c6d3d45d46  examples/surface/collection-folds.lykn
ffa2f9837d0a552ca27da3abd6e852853c96aaa669c1d80343972b41227361e8  examples/surface/factorial-cli.lykn
04c4956e509dd0c9f26bbeea8a80807c3fb862aeb4b187c37765a114c5e5f149  examples/surface/fetch-sequential-and-concurrent.lykn
9647ca7a7e7bb0dd629cd0c339759a4e9fc55705f255e793a92df304e9a2d83e  examples/surface/fish-messages.lykn
d378af012026969ab6c1585a3908a8d6e2971c2941c5b5ad0295bd4790d3c739  examples/surface/fizzbuzz.lykn
9a62918fdabd4bace4810f2a7eee7378379866d12daeb833c7c64a86973256e2  examples/surface/geometry-and-units.lykn
879a2c7f1a79b710029cdf94d3ad53057d4f1fd6c6f68b10030c6c9e0877d7e9  examples/surface/goal-planning.lykn
dc14c246003fe155a3c99303611d0de2adb03e941f0b889ac35eacc9fe8280c6  examples/surface/guessing-game.lykn
76cc17add00df969d6ac8ea50af1ea78a6ee2cee571a7456d29705268550e2b3  examples/surface/handler-replacement.lykn
3e2f8909503cce19a097d23b3d4490031c66ac4a1774f7c828e0428cc80f908b  examples/surface/in-memory-record-queries.lykn
f09b310bcdeb608935aeacd7e983b3be4723d8cb833fefbf8042b2ff151a7f23  examples/surface/message-channel.lykn
27c3a5f8ff559dd70bf2aa41351ec4b180cdd7449734299b9595bf7314630135  examples/surface/message-counter.lykn
7e4ed0977a08662ba50d6f96d5a4674132a477f61dbee55ed7058f621b3413a0  examples/surface/message-ring.lykn
8ff9b5bb8e2d7f847b1508529278e48cd26b601480b263b4cff993c03f8c4fc9  examples/surface/short-circuit-macro.lykn
```

The independently tested `recursive-functions.lykn` is a supplemental
specimen for a destructured argument, multi-clause function heads,
literal and structural `match` cases, and mutual recursion. It is separate
from the 17-port population. Its SHA-256 at the same pin is
`6f92dc18e29f7748f4f2519e6cd488124dd26e1855aa56ae4e37a30d8149f90e`.

## Observed baseline

| Check | Result |
| --- | --- |
| Live GitHub issue | #10 is open. The original compact head and label/value requests still apply, including configurable width. |
| Concrete issue fixture | A `json-response` function with `:args (:any data :number status)`, `:returns :any` and `:body (return data)` still splits the head and all three clauses in stdout mode. |
| Real default check | `lykn fmt --check` reported 17 of 17 ported files and the supplemental recursion file as unformatted, with exit 1. Recomputed source hashes matched. `fmt --help` exposes write and check modes and no width option. |
| Source spelling and comments | A scratch file with a leading notice, inline comments, an import and `#a(#16rFF -0 1.00 "café")` lost all comments. The literal printed as `(array 255 0 1 "café")`. A comment-only file became one newline. |
| Block and datum edge cases | A nested `#\| … \|#` scratch control printed comment contents and close markers as bare forms. A `#;` control exited with an unknown-dispatch diagnostic. Handle these cases conservatively at the formatter boundary and retain the actual reader constraints. |
| Current mode contract | In a scratch copy of the issue fixture, combined `--write --check` returned 1 for the unformatted file and preserved its exact bytes. Rechecking the two stdout previews returned 0. |
| Authored width | Ignoring pure comment lines, exactly two of the 17 files have a line over 80 Unicode scalar columns. Both lines are ASCII and 86 columns wide. They are the `unsolved` initializer in goal planning and the argument list in fish messages. No source code line in the 17 plus the supplemental file exceeds 88 scalar columns. |
| Exact-pin runtime replay | `lykn test` selected the 18 port-suite cases and the one recursive case. All 19 passed using the staged local `@lykn/consl` package. The independent full gate on the same compiler tree passed 1,711 JS/Lykn tests with 76 steps and 485 documentation tests, as well as the Rust suites. |
| Legacy threading example | The actual run still exits 1 with `ReferenceError: str is not defined`. Use `in-memory-record-queries.lykn` for the runnable thread alignment fixture. |

[Issue #10](https://github.com/lykn-lang/lykn/issues/10) ·
[Formatter source, unchanged from 7fb021a3](https://github.com/lykn-lang/lykn/blob/7fb021a320762b9cfc7059081071ae29d6b7d015/crates/lykn-cli/src/formatter.rs) ·
[Staged package setup](https://github.com/lykn-lang/lykn/blob/7fb021a320762b9cfc7059081071ae29d6b7d015/lib/consl/README.md#local-package-resolution)

## Design implications

The formatter renders a normalized `SExpr` in
`crates/lykn-cli/src/formatter.rs`. It cannot recover exact comments or
literal lexemes from those values. The native reader already knows the
lexical boundaries, but its current token output drops comment trivia
and normalizes strings and numbers. The flat fit calculation uses
UTF-8 byte length plus indent and omits the enclosing parentheses.

The proposed first implementation checkpoint is a formatter-only view of raw
token ranges and supported comment trivia using the canonical lexing rules.
Move only whitespace and keep source-adjacent material in place. Keep the
regular compiler reader path and the separately scheduled DD-62 compiler
provenance contract intact. A check of the normalized tree alone would miss
the reproduced losses. Require exact lexeme and comment comparison, and pair
it with native validation and before/after runtime assertions on scratch
copies with the real staged package.
[DD-62 release boundary](../../../project02-language-toolchain-alignment/arc14-comment-retention/arc-plan.md)

## Long ICU template specimen

The Operator identified the long template in
`examples/surface/i18n-notifications.lykn`. The committed source at
`115eb9a4` has long single-line literals for access and dashboard
messages. The source draft keeps each ICU message as one literal and
places line breaks in selector and plural syntax between arms.
Whitespace within rendered text is intact. The guide explains where
authors can break across lines and when ordinary concat-mode fragments
are appropriate.

The real release compiler ran before and after with the staged local
`@lykn/consl` package. Both produced byte-identical generated JavaScript
and identical 12-line stdout. The updated guide generated 17 doctest
blocks with 0 skipped and all 17 passed. The example passed native
check and lint. Its source reaches the formatter work as a supplemental
literal-preservation control; the 17 adopted hashes are unchanged.

The formatter must retain the literal's bytes, including line breaks,
indentation inside quotes, escapes and intended message whitespace.
It can wrap the surrounding call and keyword arguments. An indivisible
long prose token can exceed the width budget. An ICU-specific literal
rewriter or a general reader extension is a separate design.

The tested example draft SHA-256 is
`f4f7ce3d63b7aac32f1da127c96ff33d0c4b70a73d9ba464e40000debe9b0d10`
for the example. The accompanying guide draft SHA-256 is
`df687e80cab9baab80ac05af7defaa81449b697a2d2db1a82050e45633147cc1`.

Canonical `make check` exited 0 on the isolated `115eb9a4` snapshot
with only those two edits applied. Rust and build/lint gates passed,
the JS/Lykn suite passed 1,711 tests with 76 steps, and all 485
documentation tests passed. The two source drafts remain in the
release worktree for the Operator's review.
