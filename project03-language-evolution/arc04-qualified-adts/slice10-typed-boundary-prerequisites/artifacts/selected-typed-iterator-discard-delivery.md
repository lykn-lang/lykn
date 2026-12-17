# D29 typed positional discard in a selected iterator clause

[Delivery 29](../cc-prompt-iteration29.md) composes the
[D26 selected-clause iterator](multi-clause-iterator-projection-delivery.md)
with the [rebased D27 typed discard](ordinary-typed-iterator-discard-rebase.md).
Sol 6.1 High independently accepted `2f15f7cb3345cebacde99f05312463bc775d14de`,
tree `8b052547623d6c915dfa955478f9f224146100ec`, with sole parent
`5c53f3f7721961c0f46778e9b4232b2d7e202aa9` on
published [codex/adt-typed-boundaries-21](https://github.com/lykn-lang/lykn/tree/codex/adt-typed-boundaries-21).

## Scope

One explicitly typed positional discard joins the existing bounded
iterator geometry of a winning multi-clause `func` arm. Numeric discards
on either side consume the iterator value into a private assignment
target. The subsequent guard sees that value and names the Source
`_` in diagnostics. An explicit `:any _` reads the value without a guard.
A bare elision advances without reading the value. The selected parent
still uses the value returned by the original getter. Setup and iterator
close precede ordered guards, followed by the original clause body and
contracts.

Native and public reuse the existing bounded setter and dispatch.
The public compiler couples the original discard marker to its private
assignment target as the expanded winning-clause block is staged.
Native stripped output keeps the original reads. The source-visible
bindings stay immutable. An alternate or unmatched arm leaves the
iterator untouched. Multiple typed discards, wider geometry, overlapping
and unproved binding sites, and typed discards in the generator
iterator lane remain open under TB-02.

## Contributor validation

The shared fixture has 12 ordered observations and three dispatch or
immutability lines. It exercises before/after numeric discards,
`:any _`, bare elision, getter and close failures, exhaustion, a bad
selected parent, selected tail-try with finally and postcondition, and
the original const write rejection. Public and browser use their
existing two nested-clause test steps. Native and its KJSON through the
public writer run both assertion modes. The old one-discard hold was
preserved in earlier packets. The current hold uses two discards.

The original scratch fixture had a parenthesis error. The corrected
source passed lint and its actual runtimes. The public test also retained
its initial stale-artifact and outdated held-control observations.
Source-direct focused checks passed with 10 tests and 14 steps after
the held control was refreshed.

## Independent verification

Fresh `make check` passed 2,180 Rust tests across 59 result groups,
1,763 JS and Lykn tests with 94 steps, and 486 documentation tests.
All six M6 populations and 20 byte comparisons passed. Cold
transport evaluated 100 generated modules across 25 fixtures and both
assertion and output modes, plus the strict `arguments` compile-negative.
DD-37 passed with 77,659 gzip bytes against the 81,920-byte gate.

Four Sources passed 24 exact native, stripped, public, browser and
kernel-writer evaluations, plus four fresh standalone embedded Source
evaluations. The nominal Proxy witness verifies that the original
selected parent is guarded even after a sibling iterator advance
changes the getter's current value. The array and object clauses
can both match at runtime, and the first arm's error propagates
without entering the second. Executed two-discard selected and
standalone generator holds preserve legacy destructuring and reads.

## Replay evidence

The [replay packet](selected-typed-iterator-discard-replay.tar.gz)
contains 314 files verified byte-for-byte after extraction.
Its SHA-256 is `2f34f9654d2192f49d8a43e6608bd83c7df213a90b290bb52be4ffa5553399de`. Start at `cdc/review.md` for the
independent commands and exact results.
