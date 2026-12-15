# Async catch-name overlaps and duplicate direct functions

Delivery 08 starts from [release promotion at 308a161e](release-pattern-vars-promotion.md)
on `codex/adt-typed-boundaries-10`. Separate Luna 6 High contexts implemented
the native and public compiler paths. Sol 6.1 High independently reviewed the
integrated source.

## Catch writes and declaration selection

A body var keeps its original hoist environment and parameter copy. Its
initializer stays at its lexical site. Under a same-name simple catch
parameter it assigns to the nearest catch binding. Other targets in a
destructured assignment still write to their respective bindings.
A bare var has no write. This preserves the caught value across await
and the separate body and parameter bindings outside the catch.
An overlapping destructured catch parameter retains the original early error.
[ECMAScript catch semantics](https://tc39.es/ecma262/2026/multipage/additional-ecmascript-features-for-web-browsers.html#sec-variablestatements-in-catch-blocks)

For each exact direct function binding, the last declaration wins.
The earlier declarations remain in individually unreachable blocks, so
their original bodies still receive syntax checks. The actual winning
declaration stays direct within the staged body block, immediately
after the first earlier block. This retains the original group's first
binding position for physical name allocation. Names with distinct
Lykn spellings remain distinct even when they share a JavaScript
identifier key. The compiler preserves the winner's name, async or
generator kind, hoisting, and lexical closures.
[ECMAScript function instantiation](https://tc39.es/ecma262/2026/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation)

A generated body var seed can still move ahead of a differently spelled
function sharing that JavaScript identifier key. Newly admitted callables
with that collision retain their original lowering. This preserves the
observable function name, including when a Lykn source binding contains
a JavaScript identifier escape. The original async callable continues
to own argument setup, suspension, and promise settlement.

## Exact verification

Source `fce60746ffb50d060f8f95f728e44d198c7c7d45` has tree
`1380071a7bb68ee2191048bfcc01fe4e48b83c79` and parent
`308a161ee6da19bbed00327af93c7df581c63aff`.

The independent first `make check` passed. The Rust gates included
1,310 native library tests. JS and Lykn passed 1,741 tests and 89 steps.
Documentation passed 485 tests, with 15 skipped blocks recorded. The
cited-path gate covered 64 documents and 601 historical citations.
Cold M6 passed five populations and 20 comparisons. All five embedded
compiler files matched the canonical copies. The browser bundle was
70,812 gzip bytes against the 81,920-byte hard limit, an increase of
599 bytes from the promoted parent measured with the same gate.

The independent Lykn replay matched all 40 observations across checked
native, stripped native, public and browser. It exercised nearest
catch writes across suspension, a malformed earlier typed function,
the winner's actual async and generator kinds, names without an early
reference, an escaped seeded-var collision, and rejection at the
actual selected parent. The focused public suite also exercised
the Source fragment and combined catch and function hoist. The
original intermediate name failures are retained beside the corrected
outputs.

The [replay packet](async-catch-function-replay.tar.gz) contains
1,103 files with SHA-256
`0732b7550e5a0e0c27d756df6cd319e5f6f0c47e044720cafbc427b524dec49e`.
Extraction reproduced every packaged file byte-for-byte. Start with
`s10-catch-functions/sol/review.md` for the independent verdict,
commands and receipts. The frozen Source and implementation findings
are beside it in the same packet.

The promoted release remains at `308a161e`. Generator callables and
iterator-crossing formal projection remain open under TB-02. The
inner generator witness checks duplicate declaration semantics within
an ordinary async callable.
