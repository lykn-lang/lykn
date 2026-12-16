# Generator discard staging in checked formal projection

[Delivery 22](../cc-prompt-iteration22.md) continues TB-02 from the
[published generator rest release](release-generator-rest-promotion.md)
at `3243dd68cc74b948f7c1da0a285377236ad87116`. Luna 6 High
implemented native and public compiler changes. Sol 6.1 High
independently reviewed the combined candidate.
Source commit `94d40c3b56e3e709efbc984a2408fb4149203307` has
tree `0727e1c1558e2f089a5e562e57881e32d2ee4df4`.

A discard introduces no Source binding. The call still evaluates
scalar defaults, object getters and defaults, and iterator operations
in their original order. A bare array `_` advances the iterator
without reading the result's value. A typed discard reads its value
so the checked generator can guard it at first resume. Typed rest
discards check the original rest values even if earlier setup edits
the visible `arguments` object.

The release baseline exposed two failure shapes. A typed array
discard could produce a nameless declaration in native checked output.
A generator with discard defaults could miss a selected-parent guard
on native, while public/browser could reject a valid parent by
looking up an absent value. The repair carries the selected value
and each checked discard by its compiler binding identity. Private
discard values with no later guard need no frame slot. A body or
default closure can still read an outer `_` or a named `_value`
binding independently of any discard.

The runtime probes retain the first authoring attempt with an
ambiguous formal layout and the fixture attempt that used a
top-level `kernel:=` to install a global. In the latter case the
published native route emitted an equality expression. The final
fixture uses an explicit property definition and retains bare `_`
reads to verify lookup. The evidence preserves the compiler
observation independently of the discard repair.

TB-02 remains open for owned formal/body redeclarations, typed
projection through iteration, and unproved binding roles. TB-04
retains the final composition and guidance obligations.

## Independent validation

The first canonical `make check` passed with 2,173 Rust tests across
59 groups, 1,754 JS and Lykn tests with 91 steps, and 486 documentation
tests. Six cold M6 populations and 20 byte comparisons passed.
DD-37 measured 75,726 gzip bytes against the 81,920-byte gate.

The actual isolated kernel transport test passed from an empty Deno
cache. It exercised 72 generated-module executions across 18 positive
fixtures, two compiler modes, and two execution routes, followed by a
forbidden `arguments` binding check. Public/browser and the fragment
route passed the focused two-test suite.

The independent replay checked each discarded object's identity and
guard order, an iterator whose elided value would throw if read, an
original invalid rest value after a getter repaired visible
`arguments`, and async cancellation before the first resume. The
checked and stripped results verify which effects and guards belong
to each phase.

Four tracked and four independently authored Sources matched all
32 expected Source traces and 16 kernel-writer traces. The original
independent lookup control used `(bind _ "outer")`, which correctly
discards the value. Its retained attempt ends in a lookup failure.
The final control uses a real global property and verifies that same
outer lookup in all six routes. The implementation's focused KJSON
run also hit a subprocess permission error under the desktop sandbox.
The rerun with the existing test's host access and the independent
fresh canonical run passed.

GitHub verified the accepted candidate on
`codex/adt-typed-boundaries-15`. The published `release/0.6.x`
tip is `3243dd68`.
[Accepted task commit](https://github.com/lykn-lang/lykn/commit/94d40c3b56e3e709efbc984a2408fb4149203307)

## Replay evidence

The [replay packet](generator-discard-replay.tar.gz) contains 1248
files, all verified byte-for-byte after extraction. Its SHA-256 is
`b6490401951f3a3d96a7db50fbfad856db4dcabc099175469e2a922fa2f49576`.
Start with `cdc/review.md` for exact commands, results and acceptance
rows. The packet includes the cold-cache inventory, the release
reproductions and the original failed authoring conditions.
