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

## First native batch review (partial; no TT-row acceptance)

I reviewed the first frozen native batch at fixture pin
`111b5078dfb1ce1e3e81f89c841f72ae93a0038f` and the sealed root receipt,
SHA-256 `85ca4478d36478d418ea1bdde3ebcbb312f8a02b93e34ba687c4ea4041423598`.
The fixture lineage is source-equivalent: the pre-CUA `0ef06fbe` page had two
load filter strings with spaces that did not exercise the pinned 996/1004
syntax; `56b6e4fb` changed only those literals to `load[true]` and `load[false]`.
That pin's actual graph then exposed two compiler-emitted `value = if (...)`
syntax errors before any browser action. The next pre-CUA pin `111b5078` changed
only those two zero-helper updates to statement `if` branches with the same
count-or-zero resets. It has no `reset! ... (if ...)` residue. These were
fixture/parser and emitted-form issues, not timed product/browser failures.

The fixture diff from c9 contains six new Lykn example modules; runtime and
README product inputs are unchanged. Root linked the actual ESM/global/observer
graphs from freshly fetched concrete module URLs and matched the served runtime
and genuine classic IIFE to the c9 package proof. The package proof remains
applicable to the same staged product bytes: build/dist passed, the generated
manifest consumer and no-import control ran against their actual graphs, and
the staged adapter produced its two-module IIFE. The staged README is the
repository-root README copied by `dist`; it is distinct from
`lib/htmx/README.md`, whose revised source text was reviewed separately. Exact
111b no-dist `make test-suite` and canonical `make check` both passed on a clean
checkout (1,662 tests/76 steps; Make also 482 docs, build and lint). The earlier
sandbox-restricted run with 15 subprocess I/O failures remains preserved;
the permitted native subprocess run is the passing result. No fixture file was
staged into the package.

The retained root trace supports the bounded observed behaviors in all three
modes. All 18 emitted automated observations passed with identical vectors.
One genuine in-app `Run` click plus separate genuine native delay/throttle
button clicks were used in each mode; the 100 ms control delays measured
100.20–100.60 ms, and the leading throttle event preceded the click's document
bubble observation by 0.20–0.30 ms. The 21 programmatic click calls and 20
observed bubbled clicks reconcile with the consumed trailing-space action.
There were 17 automated-case GETs, two native-control GETs and six poll GETs
per mode, plus the explicitly incidental fixed-element reveal GET. Those
receiver classes are not silently counted as completed source cases.

I checked the case-specific trace against the original bodies. For 996, the
actual target text is `Load Me!` at after-process and beforeSwap, then `Loaded!`
at afterSwap; for 1004 it remains `Load Me!` through process/final readback,
with no request or swap. The 271 and 1343 beforeSwap/afterSwap values are
`0,1`/`1,2`, with undefined initial load `triggeringEvent` and actual click on
the later request. The positive 770 afterSwap trace records `Requests: 1` then
`Requests: 2`; this supplies the original final DOM scalar under the documented
same-task pair adaptation, without treating it as an emitted automated row.
For 839, the real burst starts empty, the first response swaps `Requests: 1`,
and the subsequent click preserves that immediate state; the later cleanup
request is extra evidence. Both zero cases' retained afterSwap traces show
`Requests: 1, 2, 3, 4` in order, with corresponding beforeSwap states empty,
1, 2, 3. These trace scalars reconcile the original intermediate assertions
without inflating the 18 automated-row count.

The poll receiver shows six real requests with origin statuses
`200,200,200,200,200,286` and undefined request `triggeringEvent`. That does
not establish accepted-versus-no-swap286 cancellation, exact polling tick
boundaries, or timeout removal; those remain pending. The incidental fixed
1080 request also does not establish the original fixed geometry/initial-state
assertions. Root marks 18 later rows pending, including poll cancellation,
revealed/intersection, inserted load, API re-init and wildcard follow-through.

This batch supports the specific executed load/filter, ordinary delay/throttle
and zero-interval observations, and the native100ms controls. It does not close
TT-01 (naked delayed trigger and other cases remain), TT-02 (inserted load and
follow-through remain), TT-03 (286 no-swap/cancel boundary and timeout cleanup
remain), TT-04 (the complete revealed population remains), TT-05 (intersection
root/threshold/error cases remain), or TT-06 (the full23-case/follow-through
map and final package/regression review remain). No TT row or S11 completion is
accepted by this partial batch.

## Selected ordinary/config regression retention (bounded TT-06 support)

I reviewed the additional selected-regression evidence in the root receipt
`root-ui-receipts.md` (SHA256
`e3d01c4dccec1ba7e5f682254cad8337e8ddfcf5beb546b7e6f3f60c6ec1c05f`). It is
attributed to an isolated detached `111b5078` source tree with the c9 runtime
and genuine IIFE. The ordinary-trigger and config fixture directories are
unchanged from accepted S04 `b9f0b718`; the root records fresh Lykn compilation,
served-byte matches, all five HTTP module graphs linked, and the 63 receiver
keys at zero before navigation. This makes the c9 package evidence applicable
to the staged product bytes without claiming it packages these fixtures.

Across upstream, staged ESM and classic, retained group A passed 39/39 per
mode, group B 152/152, and the selected changed case 13/13: 612 checks total.
The receipt records matching ordered vectors and 54 ordinary GETs, with the
two negative receiver keys remaining at zero. The selected S03 config controls
also match their bounded contracts in all three transports: the real wildcard
control sent one POST with exact `foo=bar` echoed by the target; the dynamic
own-disable control produced one initial GET and increment, rendered its first
response, then suppressed the second click after `hx-disable` was installed.
Both traces recorded cleanup for `run-response`. Receiver readback reconciled
all 63 keys; the selected run made 60 requests total (18 ordinary plus one
config GET and one wildcard POST per mode).

This is retained evidence for those selected prior behaviors only. It is not a
complete rerun of S03 or S04, does not execute S11's load/revealed wildcard or
viewport cases, and does not close TT-06 or any S11 row. The full timed and
viewport population and remaining follow-through remain open.

## Iteration 03 lifecycle review (bounded; all TT rows remain open)

I reviewed the root primary receipt `root-ui-receipts.md` at SHA256
`84027f68f3a37d478fd5c11e727fc1ff673b19ec5ee35814506f82c6c2e8c25d` against
the frozen `e81f7be483c734815a8765ddcb8ac516917515ff` fixture and the retained
3d340 source failure. The later metadata successor
`c8d1498937ed86102563738b4749033afcc508e6` has parent
`111b5078dfb1ce1e3e81f89c841f72ae93a0038f` and the same full tree as e81,
`49ac78b9717681e96a73509d16aa95e58fc9b7c5`; it preserves the reviewed source
and served-byte applicability.

The exact earlier 3d340 upstream outcome remains 9/10. Its only failure was a
phase-inconsistent expected text at the document-bubble `htmx:trigger` for
1161. The e81 runner now binds the inserted first child during afterSwap,
captures its actual parent and `Response` text, then checks that the same child
is the later trigger target and parented by the swap owner. The target's
`hx-on::trigger` handler changes its text before the document listener, so
`Done` at the bubble observer is the correct phase observation. The three-mode
root run confirms parent afterSwap, child afterProcess and child trigger
ordinals 56/57/60 with the same identity and literal text transition; the
actual delay was 54.6 ms upstream, 51.4 ms ESM and 52.3 ms classic. The one
real inserted-response GET returned 200 in each mode.

All three e81 modes completed the bounded lifecycle batch 10/10 with matching
ordered vectors. The run used one genuine Run click and two programmatic DOM
clicks per mode. I independently checked the raw terminal receiver files:
accepted poll245 had six GETs per mode with the five 200 then 286 sequence;
the unfiltered polling control had 21/20/20 real 200 GETs; the veto control
had 3/4/4 actual 286 GETs. The separate no-swap trace includes literal-false
beforeSwap and a later eligible native poll tick followed by matching
configRequest, beforeSend, XHR, beforeSwap and afterRequest identities. The
canonical cancelled key remained absent/undefined before cleanup. The extra
ESM/classic fourth veto response was XHR ordinal 32, sent before cleanup; no
mode sent a new request after cleanup. Those observed queue/in-flight details
remain bounded to these runs, with general queue ownership still assigned to
S06.

The root also reports all 93 initial keys empty and all 93 terminal histories
reconciled; 99 total actual requests across modes, with expected method and
empty bodies. Product inputs were unchanged from c9, so prior c9 stage
evidence remains applicable as product provenance. This is a bounded source,
native and receiver review only: it does not execute the pending viewport and
geometry population or the full 23-declaration/follow-through map, and it
does not close any TT row or S11.

## Exact-tree gate addendum

The root later appended its exact-tree verification and final gates to the
same primary receipt, now SHA256
`63c105b81a7baf9608524caca9d35ae0875356c5de74818c24d98deaca321766`. I
independently confirmed the parent/tree distinction: e81's parent is
`3d340ed56440d9afe0e15a6a28b5020ac917a7c6`; c8's parent is
`111b5078dfb1ce1e3e81f89c841f72ae93a0038f`; both trees are
`49ac78b9717681e96a73509d16aa95e58fc9b7c5`. This supports reuse of the e81
browser evidence for c8 by exact tree identity, not parent identity.

On detached clean c8, the root's actual standalone `make test-suite` began
with `target/lykn/dist` absent and passed 1,662 tests/76 steps; canonical
`make check` passed the same plus 482 documentation tests, build and lint.
Both exited 0 and the checkout remained clean. These checks add final source
gate coverage for the exact-tree successor; the root receipt explicitly says
the original geometry packet still requires its own exact final gate. No
viewport case, TT row or full S11 completion is accepted by this addendum.

## Revealed source witnesses (bounded; IO still pending)

I reviewed the sealed root receipt `root-ui-receipts.md` at SHA256
`d9ae3669eeac260126d5380d7e1083598483f809d31758824a96b08473fdb846` against
the exact fixture `efe204883913d7761b055641bec7541a1ba242de`. The root preserved
the earlier `/classic.js` staging 500 and c314 duplicate-binding graph failure,
then records nine actual HTTP 200 assets and complete five/three/one-module
driver/observer graphs for efe. The product files remain unchanged from c9;
the c314 stock gates apply to its source tree, but this receipt does not claim
that exact `efe` received its own full Make gate.

Across pinned upstream, staged ESM and genuine classic, the six revealed
declarations 1012/1026/1059/1080/1088/1103 plus wildcard follow-through143
passed 7/7 per mode with identical ordered vectors. The actual 1012 adaptation
uses two untrusted, bubbling `CustomEvent('revealed')` dispatches and retains
the separate `htmx.trigger` method obligation under S09. For 1026 and 1059,
all runs started at `scrollY=0`, with initial target top 1064.875 beyond the
720 px viewport. The measured post-scroll boxes had top 699.875 and bottom
719.875, visibly intersecting the viewport. The 1059 path recorded its real
revealed marker and empty/no-request state before processing the node. The
fixed-visible 1080/1088 markers were read synchronously before awaiting their
responses. For 143, the actual global `foo` became true immediately, and the
real POST's configRequest carried the `revealed` triggering Event.

I independently checked the raw terminal receiver history. Each mode made
seven GETs and one empty-body POST; 1088 had two GETs, 1103 had zero, and all
other selected keys remained zero. All 96 initial keys were empty and all 96
terminal keys reconciled, for 24 actual 200 requests total. The eight
`revealed` traces per mode comprise two fixture events and six product events,
including the unrelated-name event that correctly produced no configRequest.
These are bounded actual source-body and viewport observations. The four
IntersectionObserver cases remain pending, as do the complete 23-declaration
map, full final gates for efe, all TT-row dispositions and full S11 acceptance.

## Full declaration and follow-through walk at efe

For the final IO packet, the current 23-body disposition is:

| Upstream declaration | Current evidence or exact remaining boundary |
| --- | --- |
| 245 | Real 200×5→286, accepted cancellation state, bounded no-swap286 control and actual tick/request chain; observed arrays were empty in e81. General queued-request composition remains Arc03-S06. |
| 271 | Initial empty target, load response `Requests: 1`, later click response `Requests: 2`. |
| 466 | False global filter leaves its owner and zero receiver unchanged; live private poll filter Event/spec is observed, and the unfiltered sibling receives 200/`Called!`. |
| 770 | Same-task positive throttle burst, immediate result, 50ms phase and leading follow-up pair are covered with DOM/HTTP observations. |
| 808 | Four response-separated zero-throttle clicks reach 1→2→3→4. |
| 839 | Same-task delayed burst/immediate state and delayed delivery are observed; the final scheduled delivery is cleanup evidence beyond the original intermediate assertion. |
| 874 | Four response-separated zero-delay clicks reach 1→2→3→4. |
| 996 | Positive load filter preserves initial `Load Me!`, then real `Loaded!` response; request Event is undefined. |
| 1004 | Negative load filter leaves `Load Me!` and has zero receiver requests. |
| 1012 | Two empty owners receive separate untrusted bubbling `revealed` CustomEvents and exact responses. Direct `htmx.trigger` calls remain S09. |
| 1026 | Real offscreen→viewport scroll and response observed. The separate same-byte timing receipt records afterProcess→afterSwap upper bounds of 196/197.3/195.4ms across upstream/ESM/classic, all within the source's 250ms callback; direct `htmx.trigger(body, 'scroll')` remains S09. |
| 1042 | Actual in-app native IntersectionObserver adaptation delivered `test`; the original `HeadlessChrome` condition was false and no UA spoof was used. |
| 1059 | The approved genuine-unprocessed-node adaptation observes the marker while the target is empty, then processes and observes the real response. This supports the underlying reveal-before-process behavior; it intentionally does not execute the private `initHash` deletion, the original 250ms setup wait, or its 10ms fixture completion wait. `initHash` remains S09. |
| 1080 | Synchronous initial `foo`, automatic fixed-visible reveal and exact `test 1` are observed. |
| 1088 | Synchronous `foo`, reveal `Requests: 1`, then a separate click `Requests: 2` are observed. |
| 1103 | Fixed visible unrelated `revealedToTheWorld` leaves `foo`, with no configRequest or receiver request. |
| 1144 | Real naked delay changes `foo` to `bar` without a business request. The separate same-byte timing receipt records click→`htmx:trigger` at 11.8/12.8/11.0ms across upstream/ESM/classic, within the source's 50ms callback. Public `htmx.on/off` remains S09. |
| 1161 | Same inserted child is `Response` at afterSwap/afterProcess and `Done` at its delayed trigger after target handling; actual delay is about 51–55ms. |
| 1240 | Valid unmatched `root:{form input}` emits no syntax error or request. Separate actual non-ancestor selected-root and default-root controls discriminate the root behavior; original event/private helper methods remain S09. |
| 1256 | `intersect threshold:0.5` emits no syntax error. Native half-threshold entries move 0/false→1/true→.25/false→1/true; quarter makes no request and return-full makes the second request. Threshold0 records only 0/false→1/true and remains at one request. Original event helpers remain S09. |
| 1272 | Three genuine syntax errors were observed. `detail.error` is own/string `htmx:syntax:error`; tokens are `:`, `.`, and undefined; `detail.source` is absent/undefined, satisfying the original strict `source !== null`. No defined-source or exact error-count criterion is added. |
| 1343 | Trailing-space load 0→1 then separate click to 2 is observed. |
| 1358 | Actual timeout value is defined before removing the trigger and undefined after processing; the unchanged target and no request are checked after the source's 30ms window. |

The later verification-only packet closed the 1026 and 1144 source timing
boundaries using the same efe/c9 bytes and six existing lifecycle/revealed
pages, one per upstream/ESM/classic route and batch. Root's sealed receipt is
SHA256 `a352d27551f29af0f641fb7fd4eafce90f322efcf4aaec2ff5b15d8632382299`.
It records click→trigger for 1144 at 11.8/12.8/11.0ms, and afterProcess→afterSwap
for 1026 at 196/197.3/195.4ms; the latter is an upper bound because real scroll
followed process. The same receipt has 1059's supplementary post-process
response in about 1.1–1.4ms. Its 250ms setup and 10ms completion waits remain
original test scaffold, not extra product-latency criteria for the approved
genuine-unprocessed-node adaptation.

The explicit cross-slice methods are separate from the 23 declarations:
API423 reprocesses after `hx-swap` change and retains `test` without a second
request; wildcard136 sends the source `foo = true` body on load and wildcard143
does so on actual revealed with request Event type `revealed`. Both real routes
and method/body outcomes are observed. Selected prior ordinary/S03 regression
retention was independently reproduced on the c9 product stage. Its no-import,
generated-manifest consumer and IIFE proof remain product-provenance evidence,
not a package containing fixtures or a substitute for the exact final S11
gate. The c8 exact-tree successor has clean no-dist/Make results. Root reports
the b1e no-dist and canonical Make gates also passed clean; product-package
input remains c9 by unchanged runtime/package files. The IO-specific full
module graphs and native receipts are still pending. The direct
`htmx.trigger`, `htmx.on/off`, private `makeEvent`, and `initHash` method
assertions retain their S09 owner; general queue behavior remains S06. The
The original final IO receipt was still pending at this checkpoint; the sealed
follow-through below supersedes that status. Six TT-row disposition and full
S11 acceptance are addressed in the independent final review below.

## Held IO packet and proposed one-pass scope

I reconciled the held upstream-only b1e packet and proposed decision at
`d22b519c` against root's sealed receipt SHA256
`a195ede2d27222f6b5a6d44022016a9834777f0cd25585b07b90f416dd3c14e8`, the
source map, and the pinned runtime. The four original declarations 1042/1240/
1256/1272 and the non-ancestor-root, default-root, and threshold-zero controls
passed. The original 0.5 half-threshold control is the single failed row, so
the upstream page remains 7/8. Its target was fully inside the root at scroll
220 (root 40–240, target 40–140) and partly overlapped at scroll 295 (target
−35–65, 25px overlap). The first request occurred; no second request was
recorded. The emitted receipt omitted the full half-entry array, so the
available evidence does not distinguish an absent quarter callback from a
quarter entry whose `isIntersecting` flag was false. The four upstream GETs
and all 108 initial/terminal keys reconciled; ESM/classic were unrun. This is
an oracle/evidence gap, not a demonstrated product mismatch.

The proposed one-pass design is technically coherent after reading the
callback scope in the actual runtime (`runtime.lykn` 1079–1088; emitted
`runtime.js` 1324): `found` is allocated inside each native IntersectionObserver
callback, so it resets for a later threshold callback.
If the quarter entry is false, the product should not trigger there; the
return-to-full true entry can produce the next request. If the quarter entry
is true, its actual product delivery is captured before the return-full entry.
The zero-threshold comparator's already-observed native history had only the
initial false and full-visible true entries, with no quarter callback; in that
history it remains at one request after returning to full. Preserve that exact
one-request control and stop as inconclusive if its native history differs,
rather than assume or waive a changed outcome. The additional ninth row can
then verify the later positive half-threshold entry/request while the
threshold-zero comparator remains at one.

The proposed receipt must retain every actual half and zero entry, including
callback/entry ordinals, target, ratio, `isIntersecting`, time and measured rectangles,
plus the actual syntax error/token/source details without strengthening the
1272 `source !== null` assertion. This directly resolves the current
uncertainty without changing product policy or the existing geometry. W3C issue
432 and the pinned immutable WPT are useful corroboration for the possible
below-threshold flag behavior, but neither is evidence about the missing entry
in this browser run. I initially raised two incorrect review concerns: I
mistook `found` for an outer one-shot guard, and I treated a possible zero-root
quarter flag change as a case to accept conditionally. Both are withdrawn;
the actual callback-local scope and the observed zero-root history resolve
them. My earlier 1272 loose-inequality concern was also withdrawn after
checking the actual emitted strict `!== null` expression.

The five-return cap is exhausted and this decision is a proposal, not an
authorization. Its single upstream-first run, conditional same-byte ESM and
classic runs, preserve-old-failure rule, exact 9-row schema, full key reads,
gates and stop conditions are appropriately bounded. No source edit, native
action, S11 acceptance, or TT-row closure is implied here.

## Final IO receipt and six-row reconciliation

I reviewed root's sealed primary `root-ui-receipts.md`, SHA256
`a3b59b17a5f767334b248709d6b63bd6ea575055afde5a553787c25780b711d0`, against
the immutable fixture `eb1d2dddb8130103ff2c6f62331540eb06f90020`, the exact
native emitted runner/observer I independently compiled in
`/private/tmp/lykn-s11-review-FnZXTs`, the pinned source map and all prior
receipts. The source delta from b1e was limited to the authorized runner and
observer. My emitted runner/observer hashes
`4e5e35a114153d13391eb22d6ba3f2a2cc610d3a376e47493e5e2b3823920912` and
`69d8dd38233f97d0c0d36f61052b6980475aae5e96dd66a4aa6d373cad64a040` match
the root's hashes. I confirmed strict `!== null` emission, actual `Array.length`
reads, full native entry snapshots, and callback-local `found` scope. The root
independently verified all nine served HTTP assets and complete five, three
and one-module graphs on frozen bytes.

Upstream ran first, then ESM and classic ran once each on the same candidate.
Each native run executed nine of nine rows with identical results. Four original
declarations and three previously passing controls remained passing. The
revised half row captured the actual native sequence 0/false, 1/true,
.25/false, 1/true. No product request or lifecycle chain occurred at quarter;
the return-full entry produced the second matched request. The zero observer
recorded only its initial 0/false and full 1/true entries, no quarter or return
entry, and stayed at one request. This closes the earlier evidence gap without
changing source behavior or weakening the control. The original upstream b1e
7/8 failure remains preserved as the incorrect assumed-quarter flag oracle; it
does not overwrite this approved successor result.

All actual nested half/zero-threshold config/send/swap/completion chains were
linked by request-config and XHR identity. The root additionally checked the
actual ordinal order
`configRequest < beforeRequest < beforeSend < beforeSwap < afterSwap <
afterRequest < afterOnLoad` for every delivered nested half/zero-threshold
request. No required phase ordering is inferred from identity alone. The 1272 syntax event metadata
preserved the strict null contract: `detail.source` was absent/undefined, not
explicit null. Upstream printed three expected syntax messages; ESM/classic
console snapshots had no errors or warnings, although all three genuine syntax
events were present in their DOM traces. Generic console logging remains the
named Slice06/FC-03 scope, not an S11 logging claim.

The exact eb1 detached no-dist `make test-suite` and canonical `make check`
passed with 1,662 tests/76 steps and 482 documentation tests, exit 0 and clean
trees; the earlier b1e gates also passed as recorded above. The
stage/consumer/no-import/core graph/IIFE proof remains the actual c9
product package, to which these fixture-only changes apply because product
package inputs are byte-identical. Three-mode postflight reconciled all 108
receiver keys; each mode had five empty-body GET200 requests, with counts
1042/default-root/half-threshold/threshold0 = 1/1/2/1 and all other 32 keys
zero. No fixtures entered the stage.

On this evidence, I independently recommend acceptance of the six bounded S11
criteria:

| TT row | Review disposition | Boundary retained |
| --- | --- | --- |
| TT-01 delay/throttle | Supported by real same-task 10ms bursts, native 100ms controls, actual HTTP/DOM phases and the 50ms/250ms trace reconciliation. | General queue policy remains S06. |
| TT-02 load/filter/lifecycle | Supported by load true/false, undefined request Events, process follow-through, inserted Response→Done and API423/wildcard136 evidence. | Direct method assertions remain S09. |
| TT-03 polling/286/cleanup | Supported by real polling, accepted and no-swap 286, filter, cancellation/tick observations, and defined→undefined timeout cleanup. | General request queue composition remains S06. |
| TT-04 revealed | Supported by fixed/scroll/unprocessed geometry, markers, paired click and unrelated-name control, plus wildcard143. | Direct helper/private state methods remain S09. |
| TT-05 intersection | Supported by four source declarations, valid root/threshold controls, native full entry arrays and root/threshold return sequence in all modes. | 1042 is an explicitly named in-app adaptation; syntax console logging remains Slice06/FC-03. |
| TT-06 map/package/regressions | All 23 mapped declarations and API423/wildcard follow-through have bounded evidence; package/no-import/IIFE, selected ordinary regression controls, complete graphs and exact gates are attributed to their actual source inputs. | This does not accept all 862 ordinary declarations, Arc03 full core, API09 method calls, queue06 policy or SSE04. |

This is a distinct bounded reviewer recommendation; CDC remains responsible for
formal ledger closure and the separate retrospective. It closes no S09, S06,
FC-03, Arc04 or future full-core obligation, and does not authorize S05 source
dispatch by itself.
