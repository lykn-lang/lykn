# Async callable projection

The async increment starts from the published ordinary task checkpoint
`d0249127`. GitHub release `53878963` is its ancestor. The release
check did not require a rebase to begin this work.
Before the integrated gate, the release advanced to `c6593d20`
with five CLI changes. The two ordinary commits replay on the
new release base in `codex/adt-typed-boundaries-07`, preserving
the already-published branch and earlier evidence pins.

## Lowering boundary

The original async callable owns raw formal capture, ordered parameter
initialization, the typed selector checks and the original await and
return operations. A body block keeps body-local lexical declarations
away from defaults. There is one async callable and therefore one
original promise-adoption boundary.

An executable Lykn negative control returns the same thenable result
through two shapes. The direct async call logs `tick-1, then, tick-2,
settled`. An extra async wrapper moves settlement after `tick-3`.
The shared production fixture requires the direct ordering. It also
observes an exception from a selector as the same rejection value,
tests a guard failure as a rejection after initialization, and sees
body mutation through the default closure across await. The receiver,
arity, arguments count and rest are observed from the real callable.

Own body var and function hoists require a separate scope lowering
and retain the existing route in this increment. A nested callable's
var is independent of the enclosing async body's hoist decision.
Native stripped emission keeps the original formal initializer route.
Generator and iterator-crossing projection remain separate obligations.

Both original compiler routes emit a JavaScript early error for a
genuine await in a formal initializer. The eligibility check must keep
that rejection. A default that creates a nested async arrow with its
own await is legal and remains eligible. Native's original non-simple
formal with an effective leading strict directive is also an early
error that staging must preserve.

The frozen public emission puts its existing parameter guard before the
same string expression. The JavaScript parser therefore sees a normal
body string. The native and public paths preserve their respective
baseline admission behavior.

## Candidate history

The two ordinary commits replayed patch-identically as `696c09fc`
and `fb697cdf`. Luna delivered the native and public staging paths in
separate contexts. The coordinator wired cold materialization, added
the distinct microtask and live-closure controls, and combined the
compiler scopes for Sol's independent review.

The first combined pin `9d5e0ed9` passed focused native, public,
browser, fragment and cold materialization replay. Its canonical
`make check` exited at source lint after successful build, Clippy,
format and syntax checks. The linter flagged the deliberate
body-local shadowing in the shared test witness. This shadowing
distinguishes source parameter scope from lexical body scope.

Correction `5edc13c3881c450c042dca991ccb4bf920b7386a` (tree
`35eb3a5546634f1669d6e5041107987a30b5b429`) places that byte-identical
witness beside the native compiler fixtures and updates the two
test readers. Existing lint coverage and all assertions remain
intact. The first-pin results remain in the replay packet.

The corrected runs passed source lint and reached Rust integration
tests. Native test preflight checks the newest Rust file, including
the edited test reader. Cargo could otherwise reuse the release and
debug binaries after this test-only change. The two preflight
failures and narrow rebuild receipts are retained alongside the
clean-build rerun on the same source pin.

## Independent verification

Sol accepted the corrected candidate after canonical `make check`.
Build, lint and the full Rust gates passed, including 1,309 native
library tests and all nine native contract predicate integration
tests. The JS/Lykn suite passed 1,741 tests and 89 steps. The
documentation suite passed 485 tests and reported 15 skipped blocks.

Cold embedded materialization passed all 20 file comparisons.
It replayed the retained 103 tests and six steps, the builtin and
selected clause subsets, ordinary formals at six tests and seven
steps, and async formals at three tests and two steps. All four
canonical and embedded compiler mirrors reviewed were byte-identical.
`make bundle-size-check` exited zero at 68,882 gzip bytes against
the 81,920-byte hard budget.

To replay the canonical gates, check out `5edc13c3` with a fresh
Cargo build directory and run `make check` followed by
`make bundle-size-check`. Set `LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR`
to an absolute output directory for cold materialization receipts.
The shared Lykn witness lives under `crates/lykn-cli/tests/fixtures/`,
with native and public runners in the delivered commit.

The [replay packet](async-callable-delivery-replay.tar.gz) contains
989 files with SHA-256
`09fa12745c3dd2ffc7613fb8d455ad6731208fbc75fbd28bd42c53cf45a0c11f`.
Extraction reproduced every packaged file byte-for-byte.
The independent final verdict and raw gates are under
`sol-corrected-pin/`.
