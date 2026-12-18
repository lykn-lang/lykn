# Scoped let await completion delivery

The repair follows Duncan's authorization on December 17 and
the [green S27 release promotion](../slice27-native-await-precedence/artifacts/promotion-receipt.md).
Luna 6 High implemented the compiler and shared regression
changes. The first pinned candidate `ad609a62` passed
canonical validation. The final two-commit task tip is
[`4be6c3ee`](https://github.com/lykn-lang/lykn/commit/4be6c3ee307d674281461b81df7915fa13f943fc),
tree `2b77f19db57c257bc28083f3da7e913e6ebc7204`,
on published base `be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc`.

## Original failure and completed scope

The original valid seven-line scoped-let statement emitted await
inside a synchronous IIFE on public Source and browser, while
native returned 8. The eight-family release replay also showed
native and public failures in genuine expression values with
awaited bindings, Promise-valued tails and destructuring
defaults. Native accepted the checked scoped-let tail but its
generated wrapper failed to parse. Public rejected that tail
during function classification. A nested async callback control
already passed.

Under the existing
[Arc07 scoped-let contract](../../arc07-scoped-let/artifacts/scoped-let-design.md),
the typed scoped-let tail is valid Source. The earlier S27
assessment of that particular probe as invalid authoring was
incorrect. Its original records are preserved.

The public expander now uses an ordinary position-sensitive
`do` region and an identity-bearing completion temporary for
ambiguous value/statement positions. The existing direct
statement and consumed-result paths remain available. In a
statement the writer can emit a lexical block with source
control targets. In a genuine value context the existing
async carrier preserves the exact Promise-valued body result
after suspension. Explicit expression contexts in the public
writer cover array elements, constructor arguments and class
field initializers. Canonical and embedded source copies match.

Native scoped-let value emission reuses the direct lexical
region and the existing current-scope await detection and
boxed async value carrier. The class field initializer is
emitted in its actual value context. The native preflight
classifier now applies scoped-let binding/sequence roles,
including pattern defaults, preserving valid no-else guards in
statement bodies and the diagnostic in consumed value positions.

The final correction recognizes explicit `kernel:let` as a
statement in public Source function-body classification. The
released negative witness had generated an invalid typed result
initializer. Public/browser now diagnose it as a statement-only
form, consistent with the already rejecting native route.

The first root baseline, test authoring and focused failure
receipts remain in the replay. Producer materialization and tests
exposed the array, constructor and field roles and the newly
prepared statement-flow baseline exposed the validator defect.
Each was corrected within the scoped-let contract. The first
canonical run stopped on use of `new Number` in a fixture;
the corrected fixture constructs a Date with the same numeric
argument discriminator. The prior no-check probe remains
historical setup evidence, with accepted gates using the actual
repository configuration.

The new checked/stripped KJSON regression uses a shared test
support extraction of the existing locked public writer setup.
It reads the repository's pinned astring entry and runs in a
standalone cache condition. The existing generator transport
population and its assertions are retained. No package or
language syntax change was required.

## Independent acceptance and bubble-up

Sol 6.1 High independently accepted all three LA rows on the
final task tip. The 49 frozen Sources passed seven actual
routes each, for 343 executions. All final value oracles, exit
statuses and runtime stderr expectations matched. The seven
explicit kernel-let rejection diagnostics also passed. The
previous 22 S27/S14 Sources were replayed with their accepted
oracles, including the original conditional await witness.

The observed scoped-let microtask trace agrees with the
single-carrier reference at `[[1,1],2]`. Exact Promise identity,
lazy selected branch, selected error identity, sequential
shadowing, deferred callback construction and scope/control
effects passed. A separate prior-release comparator established
the existing explicit-return postcondition behavior, allowing
the independent scoped-let test to preserve that result without
imposing a broader contract change.

Canonical validation passed 2,228 Rust tests across 65 result
groups, 1,779 Deno tests with 117 steps, and 491 documentation
tests. Six embedded compiler populations and 20 byte
comparisons passed. Independent initially empty Deno caches
proved both the existing 108 module transport plus strict
negative and the new 26 scoped-let checked/stripped native
kernel JSON writer executions. DD-37 measured 78,270 gzip
bytes against the 81,920-byte gate.

LA-01 through LA-03 are independently reproduced.
See [verification](cdc-verification.md) and
[retrospective](cdc-retrospective.md). The scoped-let
compiler repair is complete on the task branch, with
the prior Arc07 design and guidance evidence preserved.

## Replay packet and publication

The [replay archive](artifacts/scoped-let-await-replay.tar.gz)
contains 4,681 files. Extraction reproduced the staged packet
byte-for-byte. SHA-256
`681c22535114a96c79556f2304f8f1cdff8e0d7905020ff12950c49504add2d9`.
Start with `independent/compact/review.md` and its adjacent
commands, attempts and retrospective. The archive preserves
the root and producer baseline/correction history, the independent
prospective oracles and released controls, actual compiler outputs
and exits, both cache inventories and complete canonical receipts.

The final two linear commits are published on
[the task branch](https://github.com/lykn-lang/lykn/tree/codex/scoped-let-await).
Release integration awaits the next authorized promotion.
