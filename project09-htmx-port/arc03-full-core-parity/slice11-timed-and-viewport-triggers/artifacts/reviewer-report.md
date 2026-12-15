# Independent S11 source-readiness review

**Status: source-readiness only.** This records the pre-implementation contract
review after S04 acceptance. It does not accept implementation, package output,
native behavior, any TT row, or S11 completion. The frozen upstream source is
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`; the accepted Lykn entry is
`b9f0b7187d812823d6b4158810633f4ebb7a9851`. The prior source/body review and
static Chai 4.5.0 derivation were retained rather than repeated broadly.

I read the issued `cc-prompt.md`, `slice-plan.md`, `ledger.md` and complete
23-row `source-assertion-map.md`, then checked the current accepted S04 trigger,
process, request and deinitialization boundaries against the pinned upstream
handlers. The prompt's implementation spine follows the source: ordinary
filters, handled-for, consume, target, once and changed state precede leading
throttle/delay handling; throttle is leading-edge; zero variants remain
immediate; timeout/event/spec identity remains source-owned. It correctly
requires lazy `listenerInfos`, `firstInitCompleted` before after-process, and
actual timer cleanup rather than record deletion alone.

The eventless-load/poll distinction is accurate. Upstream's load filter input
is a constructed `load` Event with `{elt}` and is not dispatched; its request
handler receives no triggering Event. Poll filtering receives a constructed
`hx:poll:trigger` Event with `{triggerSpec, target}`, also not dispatched, while
the polling request has no triggering Event and does not emit `htmx:trigger`.
The `286` cancellation occurs only in the accepted `beforeSwap.shouldSwap`
branch. Therefore the paired actual no-swap-286 control and explicit
pre-boundary in-flight/queued-response accounting are necessary and correctly
specified; queue policy remains S06.

The geometry and assertion-strength boundaries also match source. Revealed
delivery uses the real scroll/resize watcher and waits for after-process on an
uninitialized node. Intersection uses the real observer and tests
`entry.isIntersecting`, not `intersectionRatio >= threshold`, so a measured
full-to-quarter crossing while still intersecting plus a separate zero control
is discriminating. Case1272's pinned Chai assertion is strict
`detail.source !== null`; undefined passes, while explicit null would fail.
The prompt keeps that exact predicate and labels additional metadata as
observation, not a stronger gate.

The Lykn guide application preserves the specified strengths: synchronous task
ordering and native macrotasks (async IDs01/11/31), no busy-waiting (ID03),
captured identity across callbacks (closures06–08; values01–02), and cells for
private mutable scalars (values20). The generic trailing-throttle example is
not substituted for the pinned leading-edge behavior. The no-Python/no-mock
source-only research rules and real-browser/native-substrate requirements are
explicit.

I found no consequential author-readiness gap in the issued packet. Exact
23-case bodies and follow-through remain mapped as pending actual evidence;
private API calls retain S09, values/validation S05, queue behavior S06, and
timed declarations remain owned by this slice. This finding authorizes no
claim about an implementation, generated package, browser result or TT
acceptance. Those require the frozen candidate, exact package/gate evidence,
and root's actual native receipts followed by independent final review.
## Frozen c9 source and emitted-code review (provisional)

I reviewed immutable source `c9ccdb5168e410aa0fbfa2757dfa6dae1dc451fc` against
the pinned handler contracts above. Its only changed paths from accepted S04
`b9f0b7187d812823d6b4158810633f4ebb7a9851` are `lib/htmx/runtime.lykn` and
`lib/htmx/README.md`. The runtime changes factor ordinary action invocation,
add per-spec load/poll/revealed/intersect installation and timer callbacks,
preserve lazy `listenerInfos`, clear owned polling timeout on deinit, and set
the original request owner's cancellation flag only inside the accepted
`shouldSwap` response branch. README's bounded feature claims match those
source paths. Static review found no consequential mismatch in timer ordering,
captured Event identity, undefined request Event, filter Event detail, state
ownership or source cleanup behavior.

For an independent emitted-code check, I extracted the exact c9 runtime to
`/private/tmp/lykn-p09-s11-c9-review.EftKil/runtime.lykn` and compiled it with
the pinned CLI `/private/tmp/lykn-p09-a03-tools.eZbgXx/lykn` using
`--source-context-path` for the original package location. Compilation exited
0 and emitted
`/private/tmp/lykn-p09-s11-c9-review.EftKil/runtime.js`. The extracted source
SHA-256 is `9d9f83b4666b37bd19cc28da1af540b25aa4d7a3395a74f909168f8175bbebed`;
emitted JavaScript SHA-256 is
`573a334699f0b3566af55578033e36a62596999d617f1b533d160ac4260b8f86`. The
output retains original Event parameters in delayed/throttled callbacks,
`globalThis["undefined"]` for load/poll request calls, the actual poll filter
Event payload, lazy listener registration, and the accepted286 branch. The
compiler emitted unused-binding warnings; I preserve them as diagnostics and
do not treat compilation alone as runtime evidence.

This review is limited to source and compiler output. It establishes no
generated package, browser behavior, timer/geometry result, or TT-row pass.
Exact build/dist/manifest/graph/IIFE checks and root's real native receipts
remain necessary before any implementation acceptance.
