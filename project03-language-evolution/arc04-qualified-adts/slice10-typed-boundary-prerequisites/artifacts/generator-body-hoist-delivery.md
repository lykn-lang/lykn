# Generator body redeclarations in checked formal projection

[Delivery 23](../cc-prompt-iteration23.md) continues TB-02 from
[published discard staging](release-generator-discard-promotion.md)
at `94d40c3b56e3e709efbc984a2408fb4149203307`. Luna 6 High
implemented the native and public paths. The combined source commit
is `bc11e71477f4f9a2e8fbd710427ec476e940fb5f` with tree
`844ea07cfe12ff4f548c006bfc0e2274f2b20c46`. Verification
continues at `b131ac88647178a1eb3dbc6f34e44771d984dbd0`, tree
`c2c02b974d537328490cbde2c2c92e79db5b0454`.
That successor updates the existing cold materialization gate's exact
generator test count from two tests and two steps to the observed
three tests and four steps. The first canonical run stopped at the
stale count after those three tests passed. The packet retains both
the failed gate and its original materialized execution.

Checked projection admits a matching direct scalar body `var`, a
unique direct body function, and the combination of those two sites.
The original generator still owns every body declaration and its
initializer. The compiler saves the parameter's value at the end of
formal initialization, then seeds the original body var before the
first-resume checks. A winning body function supplies its own initial
value. The original var initializer can later replace it at its
original execution site.

The escaped default closure in the witness updates the parameter to
13 before the first resume. The body still starts from 7. Its
initializer changes the body binding to 19, while a second closure
update changes the separate parameter to 17. The checked witness
yields `[7,13,"receiver",1]` followed by `[19,17]`. The checked
parent guard still rejects a wrong selected parent before user body
effects. These observations match the accepted
[D19 mechanism discriminator](generator-live-binding-proof.md) and the
[ECMAScript initialization order](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation).

The no-default paths use the same original body binding when the
source parameter and body var share an identity. A rest parameter can
still require live setup on that path. The tests compare that case,
uninitialized body vars, original function precedence, cancellation
and first-resume async behavior. The original declaration and
signature survive in the stripped native comparator.

Overlapping destructured and non-direct or loop-header vars,
duplicates, and catch-sensitive sites remain outside this increment.
Typed projection through iterators and unproved binding roles remain
open under TB-02. Broader composition and guidance remain under TB-04.

## Independent acceptance

Sol 6.1 High accepted the exact clean successor. Fresh canonical
`make check` passed with 2,173 Rust tests across 59 groups, 1,755 JS
and Lykn tests with 93 steps, and 486 documentation tests. All six
cold M6 populations and 20 byte comparisons passed. This complete
run followed actual rebuilds of stale release and debug executables.
The two blocked successor attempts and their freshness diagnostics
are retained.

Five positive Sources matched 20 exact native, stripped, public and
browser executions and 10 actual native-kernel/public-writer
executions. The focused public/browser/fragment suite passed three
tests and four steps. A genuinely empty Deno cache passed the
isolated kernel transport test with 80 generated-module evaluations
across 20 fixtures, two assertion modes and two routes, plus the
strict `arguments` compile-negative. DD-37 measured 76,251 gzip
bytes against the 81,920-byte gate.

The lexical-clash control recorded a separate inherited divergence.
The native release already emitted a renamed body lexical binding
for the held Source, while public and browser reported a module
syntax error. The same probe retains its held path on this candidate.

GitHub verified the accepted task branch `codex/adt-typed-boundaries-16`.
The published `release/0.6.x` tip is `94d40c3b`.
[Accepted task commit](https://github.com/lykn-lang/lykn/commit/b131ac88647178a1eb3dbc6f34e44771d984dbd0)

## Replay evidence

The [replay packet](generator-body-hoist-replay.tar.gz) contains 2293
files, all verified byte-for-byte after extraction. Its SHA-256 is
`e3514371acace154ac79f1ea64c6d48325a7a7b5da678ea65fa118a1e86326f7`.
Start with `cdc/final-review.md` for exact commands, results and acceptance
rows. `cdc/review.md` records the held initial candidate. The packet
includes the cold-cache inventory, the release reproductions and the
original failed authoring and validation conditions.
