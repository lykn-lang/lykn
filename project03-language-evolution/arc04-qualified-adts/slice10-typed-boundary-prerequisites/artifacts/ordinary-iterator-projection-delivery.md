# Bounded typed iterator projection in ordinary callables

[Delivery 25](../cc-prompt-iteration25.md) continues TB-02 from the
[published generator iterator repair](release-generator-iterator-promotion.md)
at `42149063bcab0c6bddfc4a9c965106cf40f5a088`. Luna 6 High
implemented the native and public paths.
Sol 6.1 High independently accepted
`67f0e90d2786e5e11a3dda74db5191329407ae7d` with tree
`342aeb87d34edcec0a083d826268c83898be15dc`.

The ordinary and generator paths share the bounded shape check
and the compiler-owned setter. The setter saves the selected
object during the engine's own array destructuring assignment and
initializes the original flat leaf pattern before the next iterator
step. In an ordinary call, iterator setup and closing complete
before the selected-parent guard, precondition and body. A named
function preserves its receiver, original arguments, arity and
constructor behavior. Ordinary async functions and arrows retain
their promise rejection and settlement behavior.
[ECMAScript async body evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-functions-and-classes.html#sec-async-functions-abstract-operations)

The release baseline showed a missing native selected-parent guard
and a public/browser guard reading an unrelated outer binding.
The instrumented witness checks the valid and wrong selected values
alongside elision, early exhaustion, nested getter failure, close
failure, and the original exception when both getter and close throw.
It also covers named and anonymous async callables. The native
stripped comparator uses its original formal pattern.

One top-level array with one typed nested property and flat named
leaves enters this lane. Wider iterator shapes, formal defaults and
rest with a crossing, typed discards in the crossed pattern, body
redeclaration overlap on this lane and multi-clause iterator
projection remain open. Broader composition and guidance remain
under TB-04.

## Independent acceptance

Canonical `make check` passed on its first attempt with 2,173
Rust tests across 59 groups, 1,755 JS and Lykn tests with 94 steps,
and 486 documentation tests. Six cold M6 populations and 20 delivered
byte comparisons passed. The added held-shape observation increased
the ordinary materialized suite to six tests and eight steps. The
generator materialized suite ran three tests with four steps.
DD-37 measured 76,881 gzip bytes against the 81,920-byte gate.

The actual isolated Rust transport test passed from an empty Deno
cache with 88 generated-module evaluations across 22 fixtures, two
assertion modes and two backends, plus the strict `arguments`
compile-negative. The independent audit matched 16 Source and eight
native-kernel/public-writer evaluations. It observed the original
captured object's nominal guard after the sibling iterator step
changed the getter's return value. It also verified constructor
and receiver behavior, guard and setup rejections, async thenable
adoption and the nearby held default signature.

The first independently authored probe had an unmatched closing
parenthesis. It triggered a native reader error and the public
parser stalled. The replay stopped those processes and corrected the
ignored fixture. The audit's first signature literal also needed
a correction to match the retained original signature. Both attempts
are preserved in the packet.

GitHub verified the accepted task branch `codex/adt-typed-boundaries-18`
and release `42149063`.
[Accepted task commit](https://github.com/lykn-lang/lykn/commit/67f0e90d2786e5e11a3dda74db5191329407ae7d)

## Replay evidence

The [replay packet](ordinary-iterator-projection-replay.tar.gz) contains
980 files, verified byte-for-byte after extraction. Its SHA-256 is
`48dac4c664b074fc3e325edd0b85b731c090a1c58059548ba520eb719c8acc3f`.
Start at `cdc/review.md` for the exact commands, results and acceptance
rows. The packet includes the original malformed probe, corrected
replays, cache inventory and implementation receipts.
