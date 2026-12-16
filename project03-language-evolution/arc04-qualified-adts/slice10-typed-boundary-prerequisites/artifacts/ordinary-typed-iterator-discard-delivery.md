# D27 typed positional discard in an ordinary iterator formal

[Delivery 27](../cc-prompt-iteration27.md) adds one fixed typed
positional discard to the [prior ordinary iterator shape](ordinary-iterator-projection-delivery.md).
Sol 6.1 High independently accepted
`c47022a7dc8c92f9373b2d50b44b0ac799abf9b5`, tree
`172ae674a3c0c1f385f38ec9c87379736d999fd1`, on the linear task
branch [codex/adt-typed-boundaries-20](https://github.com/lykn-lang/lykn/tree/codex/adt-typed-boundaries-20)
with sole parent
published `d7ab04f41c6e3b52706956a65ff3a0fb457fa457`.

## Preserved behavior

Ordinary single-clause `func` and `fn`, including their async forms,
can place one typed positional discard before or after the selected
object element. A bare array `_` advances the iterator without reading
the result's value. An explicit typed discard reads into the existing
compiler-private binding. A numeric discard checks that value after
setup. An explicit `:any _` makes the read without a guard. A failing
discard diagnostic still names the Source occurrence `_`.

Real destructuring keeps value reads, getter effects, iterator close
and exhaustion in the original order. The shared setter captures the
selected parent once and sets up its leaves before advancing. The
existing formal order determines whether the parent or discard guard
runs first. All setup precedes the guards, then precondition and body.
Native stripped retains the original reads and erases assertions.
Changes to ordinary eligibility leave the existing generator and
selected-clause iterator policies in effect.

## Baseline

At released `d7ab04f4` the instrumented typed-discard fixture reads its
first iterator value and skips the bare elision's value. The named
native callable checks the discard but lets a wrong selected parent
reach the body. Public and browser reject a valid parent because
their guard reads the unrelated outer sentinel. The baseline keeps
native checked and stripped, public and browser input and outputs.
The focused fixture now checks both sides of the selected property,
an async path with the discarded value read and original rejection
timing, and held geometry. The canonical source lint accepts the
fixture.

## Independent verification

Fresh `make check` passed 2,173 Rust tests across 59 result groups,
1,755 JS and Lykn tests with 94 steps, and 486 documentation tests.
All six materialized M6 populations and 20 payload parity comparisons
passed. From an empty cache, the actual transport test passed 96
generated-module evaluations across 24 fixtures and both assertion
and output modes, plus the strict `arguments` compile-negative.
The browser bundle measured 77,631 gzip bytes against the 81,920-byte
DD-37 gate.

The value audit passed 16 Source, eight native KJSON through the
public writer, and three standalone embedded Source evaluations.
Independent probes compared guard order on either side of a nominal
parent, checked that the private discard leaves a global `_` visible,
and preserved original errors when a leaf getter and iterator close
both fail. The anonymous async path preserved Promise rejection.
Root's additional four-Source-route check distinguished the factory
receiver and its three arguments from the invocation receiver and
its two arguments. The async arrow used the factory values in every
route. The two-discard ordinary signature, a generator
signature and the D26 selected-clause control kept their existing
destructuring. Actual values and emitted shapes both support those
controls. The first independent candidate run passed in full.

Generator and multi-clause typed discard composition, multiple
positional discards, defaults and rest in this geometry, and wider
iterator/binding shapes remain under TB-02.

## Replay evidence

The [replay packet](ordinary-typed-iterator-discard-replay.tar.gz)
contains 471 files verified byte-for-byte after extraction.
Its SHA-256 is `a377b4b58f4a48227922a3d717de1867ecc62711e6962a1a17941f75ce68ec28`. Start at `cdc/review.md` for the
independent commands and exact outcomes.
