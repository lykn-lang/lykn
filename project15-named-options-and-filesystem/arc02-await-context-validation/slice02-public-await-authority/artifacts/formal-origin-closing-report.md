# Public formal-origin candidate

CC proposes PO-01 through PO-03 done, pending independent review. Base
`adfd87475f000697494bf26206e0bfc6a7a2de29` / tree
`eb8315ebe9ff34444f63568939f99bec8efe6a1d`. Root owns Git mutations.
This checkpoint does not implement the await policy or accept PA-01–03.

## Source and evidence

The [final inventory](formal-origin-final-source-sha256.txt) names all 22
changed or new files. The [earlier inventory](formal-origin-source-sha256.txt)
retains the pre-relocation fixture paths. The product changes are
`packages/lang/binding.js`, `packages/lang/expander-core.js` and
`packages/lang/source-formal-origins.js`, with byte-identical copies in
`crates/lykn-lang/embedded/packages/lang/`. The focused test is
`test/expander/source-formal-origins.test.js` and the 15 source inputs
are under `crates/lykn-cli/tests/fixtures/formal-origin/`.

The [probe archive](formal-origin-probes.tar.gz) has SHA-256
`eeb16be0dc540f91ebeef974ee0dc52d006d046334594ddebb1dab746ac1d9ea`.
It contains Lykn-authored observer source, its native-compiled executable,
the corrected input files, full baseline/candidate observations including
emitted JavaScript and runtime results, and initial targeted logs.
The baseline public package was archived from ee3ee6e4. The public source
is unchanged between that commit and the accepted adfd8747 base.
The scratch candidate imports the working source. The normal focused test
and canonical suite additionally exercise the built packages.

The [gate archive](formal-origin-gates.tar.gz) has SHA-256
`07499955a64673f83bd3467fbc0f2a33c2ff05c75e7f220c19f37f2d00ebbdb3`.
It retains all three canonical attempts, targeted rerun, size and cold
logs, tool versions and the final hash and mirror checks. Rust and Cargo
were 1.97.0, Deno 2.9.6 and Lykn 0.6.0.

## Findings and corrections

The eight original watchdog observations remain in the preflight archive.
Both original source inputs contain an extra closing parenthesis before
`:function async`. Their net delimiter balance is -1. The public reader
loops at the unmatched top-level closing delimiter before expansion.
The original timeouts therefore do not demonstrate a formal-binding
failure. Correcting one delimiter in each input exposed a separate,
reproducible defect. On all four routes both balanced inputs originally
reported `async argument must be a function form`. The candidate
compiles and executes all eight corrected routes with output 8. The
emission binds `async` in the selected clause and calls that binding
from the default's nested callback. Other-clause controls print 7.
The same-clause nested synchronous await inputs now emit an ordinary
binding call. Their invalid JavaScript is not counted as a successful
runtime. Await rejection belongs to S03.

The first targeted command omitted `--config project.json` and failed
to resolve package aliases. The next targeted run exposed an overly
specific escaped-identifier expectation for the lax route. The corrected
test passes 3 tests and 4 route steps. Twelve valid cases on four routes
execute, and eight forbidden-source emission checks inspect the call
shape. Tests also inspect per-clause private facts and raw computed versus
typed static key roles. The gate archive retains the failed commands'
logs and the successful rerun.

Canonical attempt 1 hit sandbox file I/O denial in the existing compiler.
Elevated attempt 2 reached lint and reported four false
`no-method-on-expression` errors on valid nested typed parameter lists.
The test inputs were moved to the established compiler-fixture directory
outside the source-lint scan, with no compiler-logic changes. This lint
role issue is a separate tooling finding for Project03. Attempt 3 passed
with local access, `CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check`.
It reports 2,264 Rust tests in 66 groups, 1,812 JS/Lykn tests across
121 steps, and 491 documentation tests. The size gate passed at 85,192
gzip bytes against 90 KiB. Cold embedded extraction compiled and ran
the macro payload with output 7. The full source and embedded package
directories compare byte for byte. `git diff --check` passed.

The first scratch setup invocation failed because its working directory
did not yet exist. A subsequent observer invocation lacked the built
browser's `target/lykn/build/lang` path and produced module-not-found
worker failures. These exploratory outputs were superseded in scratch
before archival. The tool transcript records the errors, but a full raw
file receipt was not retained. Neither run is counted as evidence.

## Implementation and remaining boundary

Private occurrence facts retain the actual per-clause parameter names
before surface emission. Each expression occurrence is copied separately.
The expander applies those names only while expanding the marked
occurrence, using the existing lexical environment and type-scope
machinery. Ordinary and deferred occurrence copies preserve the fact.
Explicit kernel callable formals use the existing kernel binder
projection. The normal generated binding and iterator machinery still
controls evaluation order and initialization.

The separate scoped-let computed-key witness from native CDC still
reports `async argument must be a function form` on public expansion.
`expandBindingPatternDefaults` does not visit the alias computed key
in its sequential scoped-let environment. S03 must account for this
distinct path when establishing await authority. Bare lax kernel
callables already use the existing kernel formal scope walker, but
currently receive no new source-origin facts. S03 must distinguish
source admission from generated wrappers when determining authority.
No broad reader or scoped-let rewrite was included here.
