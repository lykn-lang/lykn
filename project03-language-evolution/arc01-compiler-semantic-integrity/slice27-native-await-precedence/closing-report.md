# Native await precedence delivery

The repair follows the
[published S14 promotion](../../arc04-qualified-adts/slice14-generator-iterator-typed-discard/artifacts/promotion-receipt.md)
and Duncan's authorization on 2026-12-17. Luna 6 High implemented
the nine-file change and Sol 6.1 High independently verified the
exact task commit [`be18fd34`](https://github.com/lykn-lang/lykn/commit/be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc),
tree `c3d547aafc7a23353cb1738ec787a71382dd5823`, parent
`16b2ff53f7bb21c3d9dd1aae8e786387df022c19`.

## Delivered behavior

The native writer now passes the enclosing precedence to
`emit_await` and emits its operand in the unary precedence
context. Lower-precedence forms whose existing writers do not
consume that context receive explicit grouping based on semantic
form heads. A constructor uses the existing member-level context.
This preserves both the operand's value and the expression that
consumes it. An ordinary call still emits `await fetch(url)`.

The shared fixtures cover conditional/logical/nullish operands
and exact rejection identity, member/receiver and callable
consumption, exponentiation in both directions, assignment and
compound assignment, ordinary and async arrows, an awaited
constructor, and await over yield and delegation. Their expected
values were frozen before the writer changed. Native initially
failed all six and public/browser passed. The first root consumer
probe used an unsupported raw method spelling and is retained
alongside its corrected Source. The six new shared fixtures and
both writer unit tests passed after repair. No changes were
needed to public compiler production code or Source syntax.

For example, `(await (? flag left right))` now emits
`await (flag ? left : right)`.
Likewise a member read from an await emits
`(await candidate)["value"]`, and construction emits
`new (await candidate)(0)`. The original S14 conditional
witness is exercised verbatim with its prior oracle.

## Independent review

Canonical checks passed on the pinned tree. The Rust suite
reported 2,226 tests across 65 result populations, Deno 1,777
tests with 104 steps, and 491 documentation tests. All six
embedded test populations and 20 byte comparisons passed.
Cold native/kernel-writer transport covered the existing 27
fixtures and both checked and stripped modes (108 module
executions) plus the strict negative control. DD-37 reported
78,303 gzip bytes within the 81,920-byte gate.

## Separate scoped-let finding

The independent preparation isolated a distinct current-release
Source: an async function with a scoped `let` statement,
an awaited initializer of 7, and a cell update adding its
local value of 1. Native checked/stripped and native kernel JSON
writer checked/stripped each exit zero and print 8. Public and
browser generate a synchronous IIFE containing the await and
exit one with a syntax error. This occurred on published
`16b2ff53`, before the S27 change. The invalid initial explicit
tail-let probe and the valid reduced reproduction are both
preserved. The [Project03 backlog](../../BACKLOG.md) carries
the valid reproduction for separate work on the scoped-let
lowering contract.

## Exact replay and closure

The independent reviewer executed 22 Sources across seven actual
routes, for 154 successful module evaluations. These comprise four
new prospective witnesses, the unchanged original S14 witness,
six root reproductions, six new shared fixtures and the five
retained async fixtures. Every final status, stderr and value oracle
matched. AP-01, AP-02 and AP-03 are independently done, with
[review details](cdc-verification.md) and
[lessons](cdc-retrospective.md).

The [replay archive](artifacts/native-await-precedence-replay.tar.gz)
contains 2,491 files. Extraction reproduced the staged packet
byte-for-byte. SHA-256
`a550ab98fa557137193645f6ae6b92b89b2a223247aab2058a9bb5f543d38319`.
Start with `independent/review.md` and the adjacent command and
attempt records. The packet includes the prospective and original
oracles, exact source, emitted code, runtime streams and exit
statuses, fresh cache receipts, and canonical gate results.

The bounded repair is published on
[the task branch](https://github.com/lykn-lang/lykn/tree/codex/native-await-precedence).
The slice closes at the independent task acceptance endpoint.
Release integration of this candidate and the separate scoped-let
finding remain open.
