# Generator iterator typed-discard delivery

Duncan authorized this deferred TB-02 shape in Autonomous Mode on
2026-12-17. Luna 6 High implemented in parallel under separate native
and public source leases. Sol 6.1 High independently reviewed the
combined candidate. The source commit is
[2872d6a5](https://github.com/lykn-lang/lykn/commit/2872d6a518b68d7f093417050f5f626d7f58e320)
on `codex/generator-iterator-typed-discard`, tree
`71a93f241961da9db88d3a58eb1c77ed220c7fc8`, with published
`90c0a9a6bc436c348019ff4b9d32701f6a1bbe8c` as its parent.

## Compiler behavior

A generator with one existing typed selected parent and one fixed,
explicitly typed positional discard uses the original call-time array
destructuring. Its original generator resumes with the captured parent
and the private discard value. Guards follow formal order at first
resume. Returning before first resume skips guards and body. A bare
array elision skips the value getter. An explicit `:any _` reads the
value without emitting a discard guard. The compiler creates no Source
binding for `_`.

The change extends the existing one-selection iterator path to named
and anonymous sync and async generators under its existing eligibility
rules. The two-selection-plus-discard shape stays on its previous path.
The D27 ordinary and D29 selected-clause projections and D28 named
synchronous two-selection projection retain their prior scope. The
slice adds no grammar, API or dependency changes.

## Published compiler and Book baseline

The D28 compiler was already published in validated composition at
`538b90af405aacf077c5442bc3ebb92ad1c7fb8c`, an ancestor of
`90c0a9a6`. Independent review on the current release and Book
reproduced 24 compiler route/case evaluations, seven chapter fences,
and the standalone trace. The published chapter commit
`248ddff50afa1937977093a86e8f7326801d96f4` is patch-equivalent to
`422d91ea` and current Book main `adf82b6` retains the exact
chapter bytes. Local release and Book main fast-forwarded to both
current GitHub tips.
[Published D28 promotion](../../slice10-typed-boundary-prerequisites/artifacts/d28-promotion.md)

The current [compiler CI](https://github.com/lykn-lang/lykn/actions/runs/50151891807)
passed six jobs at `90c0a9a6`. Current
[Book CI](https://github.com/cnbbooks/lykn/actions/runs/50151915950)
passed build and deploy at `adf82b6`.

The published baseline reached the native generator body on a wrongly
typed selected parent. Public and browser checked an unrelated outer
binding and rejected a valid original parent. The replay preserves the
original baseline driver failure and corrected six-route execution,
the initial native private-identity representation failure, a Source
equality spelling correction, and the old public assertion that still
expected this generator geometry to be held. The assertion now checks
staged output and the nearby holds remain.

## Native await grouping finding

Sol's first independent witness found that native JavaScript output for
`(await (? flag left right))` applied `await` to the condition. The
new top-level reproduction in `await-conditional/attempt02/` confirmed
the behavior on published compiler `90c0a9a6`. All six routes exited
successfully. Native checked and stripped produced `[false,false,{},{}]`
because the branch promises survived. Public, browser, and the checked
and stripped kernel writer produced `[true,true,"left","right"]`. The
stage that diverges is native JavaScript emission.

The independent generator witness moved `await` inside each conditional
branch and kept its prospective expectations. The first witness and
the reduced release reproduction are both retained. The
[async-expression slice](../../../slice15-async-expression-values/slice-plan.md)
recorded an adjacent await writer limitation and scoped its repair
to expression-value lowering. The
[Project03 backlog](../../../BACKLOG.md#native-await-of-a-conditional--2026-12-17)
tracks the reproduced writer case for separate follow-up.

## Independent acceptance

Sol 6.1 High reproduced GD-01 through GD-03 on the exact clean
candidate. Four Sources passed across seven routes, with the
independent 13-row nominal witness, the shared 18-row fixture,
the historical release reproducer and the neighboring held shape
each checked against an exact oracle. The routes were native checked
and stripped, public, browser, native kernel JSON through the public
writer checked and stripped, and actual materialized standalone
embedded. The D27/D28/D29 preservation set added 66 exact executions.

Canonical `make check` passed 2,218 Rust tests across 64 reported
populations, 1,776 Deno tests with 98 steps, and 490 documentation
tests. All six embedded test populations and 20 byte comparisons
passed. A separate initially empty-cache transport run exercised 27
fixtures through four executions each and a strict negative control.
The browser bundle was 78,303 gzip bytes against the 81,920-byte gate.

S14 is published on its [GitHub task branch](https://github.com/lykn-lang/lykn/tree/codex/generator-iterator-typed-discard)
and all three [ledger rows](../ledger.md) are closed. Integration to
`release/0.6.x` is pending. The [retrospective](../cdc-retrospective.md)
records the authoring and review lessons.

## Replay packet

The [replay archive](generator-iterator-typed-discard-replay.tar.gz)
contains 1,305 files. Extracting it reproduced the staged packet
byte-for-byte. SHA-256
`75deceaab1ea359c55a521b0cf089aed1e19f448f4694a3b671616c211698ddf`.

Start with `independent/review.md` and `independent/commands.md`.
The packet includes original and corrected Source, prospective
oracles, compiler outputs, exact invocations, runtime streams,
cache receipts, canonical gates and the release and Book checks.
