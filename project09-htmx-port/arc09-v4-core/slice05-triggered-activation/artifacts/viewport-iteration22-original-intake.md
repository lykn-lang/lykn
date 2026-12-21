# S05 viewport-native design intake (read-only)

## Source and evidence boundary

- Product source home: `codex/project09-arc09-core`, clean at `47efa831`.
- Pinned upstream: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/upstream`, commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`; `src/htmx.js` SHA256 `479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b`.
- `src/htmx.js:823–840`: `intersect`/`revealed` makes an actual `IntersectionObserver` with `rootMargin`, optional resolved root and truthy parsed threshold. It observes resolved `from` elements. Its callback scans entries, acts on the first `isIntersecting` entry, calls `trigger(entry.target, 'intersect', {}, false)`, disconnects only for `revealed`, then breaks. It does not gate on `intersectionRatio`.
- `src/htmx.js:1007–1024`: ordinary cleanup emits before-cleanup, clears retained intervals/timeouts, disconnects retained observers, removes listeners, removes the powered marker, emits after-cleanup, and only then deletes `_htmx` on force. Viewport cleanup should use an ordinary real innerHTML swap and preserve the target outside the replaced region.
- Current product in the assigned source is `lib/htmx/v4-runtime.lykn`; `lib/htmx/v4-triggers.lykn` only parses trigger specs. The trigger engine’s `on-trigger` retains each actual spec/observer on the logical owner. Read scalar `observer.root`, `observer.rootMargin`, and `observer.thresholds` from that retained spec. Keep observer/spec/DOM references private; serialize IDs, scalar settings, flags and counts only.
- Upstream `test/tests/unit/__initializeTriggers.js:237–253` manually dispatches `intersect`; it tests event/listener semantics, not viewport delivery. `:272–322` tests native option/target wiring through constructor/observe wrappers, not geometry. `test/tests/attributes/hx-trigger.js:1252–1312` contains commented/conditional scroll examples. These bodies do not replace real IAB geometry evidence.
- `artifacts/source-owner-annex.md:35–37` assigns hx-on viewport stubs and initialization wiring to source provenance only. `S5-RF04` remains the primary viewport row. `S5-RF02` can be cross-observed for once/revealed listener semantics, and `S5-RF05` for real cleanup. None closes from this design.

## Native page topology and readiness

Proposed future-only file set (all new, disjoint `trigger-viewport-*` paths):

1. `fixture/trigger-viewport-server.lykn`
2. `fixture/trigger-viewport-host.lykn`
3. `fixture/trigger-viewport-prelude.lykn`
4. `fixture/trigger-viewport-index.html`
5. `fixture/trigger-viewport-upstream-esm-entry.lykn`
6. `fixture/trigger-viewport-candidate-esm-entry.lykn`
7. `fixture/trigger-viewport-classic-entry.lykn`
8. `fixture/trigger-viewport-protocol.lykn`

Render one selected profile per fresh page/run/mode. Put fixed-dimension, explicit
nested scroll roots and their targets in the page before core initialization.
Start with targets physically outside the observed root; no profile may issue a
business request during setup. A plain prelude installs the body `htmx@after@process`
listener and passive observers before core. It records only the real callback
where `event.target === document.body`; it never dispatches that event or calls
`process(body)`. Product setup may finish before ESM host activation, so preserve
prelude arrays and references through the join. Host installation plus the real
body-process witness enables Start exactly once; Start begins disabled. Route
application controls separately from observation and never mutate measured
observer targets to manufacture readiness.

Finite markup IDs can be fixed without another page family: threshold uses
`div#vp-threshold-root` → `div#vp-threshold-owner` and nested
`div#vp-threshold-target`; default uses `div#vp-default-root` →
`div#vp-default-owner` and `div#vp-default-target`; margins use
`div#vp-margin-zero-root`, `div#vp-margin-positive-root`,
`div#vp-margin-negative-root` with same-suffix owner and target IDs; delegation
uses `div#vp-delegated-owner` plus `div#vp-delegated-root` /
`div#vp-delegated-target`; first-entry uses `div#vp-batch-owner`,
`div#vp-batch-root`, and `div#vp-batch-a`/`div#vp-batch-b`; revealed,
repeat and once use their case-named owner/root/target triples. Cleanup uses
`div#vp-cleanup-root`, persistent `div#vp-cleanup-target`, `div#vp-cleanup-owner`
inside `div#vp-cleanup-region`, and a separate persistent `div#vp-result`.
Every request owner declares an explicit target. Ordinary rows use
`hx-target="#vp-result"`; cleanup uses `hx-target="#vp-cleanup-region"`, with
the observed target outside that region. Do not rely on implicit inheritance.
The three margin roots can be side-by-side only if the full root and target
rectangles are visible in the actual browser viewport; otherwise place them on
separate pages under the same profile sequence and retain distinct run IDs.

For each product observer, retain its actual spec and sample the real observer
properties while connected. For each passive observer, retain its own independent
ordered full callback batches and entries: target ID, `entry.time`, ratio,
`isIntersecting`, target/root/intersection rectangles, plus measured scrollTop.
These arrays are independent geometric witnesses; they do not expose or identify
the product observer’s callback batches. Attach direct listeners to each real
observed node because the product `intersect` CustomEvent is non-bubbling. Record
its actual type, target/currentTarget, `bubbles=false`, cancelable/composed flags,
and dispatch order. Keep that public event distinct from internal
`htmx@before@request`, `htmx@finally@request`, and cleanup lifecycle events.
For delegated cases, separately record logical request owner, actual observed
target, event target, and actual HTTP receiver/source.

Every request uses the accepted timed-backend shape as the wire template:

```text
GET /trigger-viewport/app/<case>?runId=<id>&mode=<mode>&nonce=<nonce>&case=<case>
body: empty
Accept: text/html
HX-Request: true
HX-Request-Type: partial
HX-Source: <exact logical request owner selector>
HX-Target: <exact result target selector>
X-S05-Event: intersect
HX-Current-URL: http://127.0.0.1:<port>/?mode=<mode>&runId=<id>&nonce=<nonce>&case=<case>
```

The app route is a proposed new viewport-scoped route modeled on the accepted
timed server, not an existing route. Query spelling/order, exact case IDs and
all expected sources/targets/events must be frozen in the eventual numbered
prompt. Every accepted positive is a complete actual attempt/arrival/source/
target/event/header match; quiet stages require paired per-run and global
non-static deltas. Keep static GETs outside the app-attempt domain. No generic
per-event ACK is needed; use paired authoritative views and named completion/
quiet cutoffs. Stop each mode at its first unexpected result.

For `revealed`, the request is still from the product’s rewritten public
`intersect` event: upstream sets `eventName = "intersect"` before registering
the listener, then calls `trigger(target, "intersect", {}, false)` on a positive
entry. Keep both the source declaration (`revealed`) and delivered public event
(`intersect`) as separate fields. At each actual config/before-request/after-
request/finally boundary, preserve the original context/request/source/event
references privately and publish scalar identity-equality rows, request method,
URL, selected source/target IDs, body size and actual headers. This binds each
browser event to the actual receiver and wire attempt without placing native
objects in trace JSON.

## Finite profiles and app ceilings per fresh mode

| Case | Native layout/action | Source-grounded product prediction and required evidence | App ceiling |
|---|---|---|---:|
| `threshold-crossing` | One 200px root/100px target; `threshold:0.5`; clipped → full → 25% → full. | Read actual retained root/rootMargin/thresholds. Keep passive quarter entry’s true, false, or absent outcome distinct. The product only acts on its own delivered positive `isIntersecting` entry; record direct event and HTTP independently, never equate its callback with passive batches. Initial full entry is one request. A real positive quarter entry may add one; a positive return-to-full crossing may add one. A false/absent quarter stage requires zero app delta there. | 3 maximum; branch-dependent 1–3 total |
| `default-threshold` | Same geometry with default threshold; clipped → full → positive quarter → full. | Retained native thresholds should show the default effective value. First real positive entry gives one direct event/request. Positive-to-positive geometry alone does not justify another; require actual entry/event/HTTP records and paired quiet counts. | 1 |
| `signed-root-margin` | Three equal 200px roots/40px targets, explicit zero, `0px 0px 60px 0px`, and `0px 0px -40px 0px`. Targets start below all. Relative top y=220, then 175, then 100. | At y220 only positive margin can first intersect; at y175 zero can first intersect; at y100 negative can first intersect. Record actual rectangles/rootBounds and actual native rootMargin/thresholds. One event/request per lane on its first actual positive delivery; already-positive zero-threshold lanes must not gain a request without a new observed product event. | 3 |
| `delegated-target` | Owner is outside its measured root; one stable target resolved by `from`. Move owner alone, then target into root. | Owner movement alone leaves the observed target out and has zero event/app delta. Target entry dispatches public non-bubbling `intersect` on the real target while owner remains logical request source/HTTP `HX-Source`. | 1 |
| `first-entry` | One owner with two real `from` peers moved in the same synchronous geometry stage. | Retain all independent passive batches, but never call them the product batch. Require actual direct product event target and full wire record. Source callback stops at its first positive entry in each actual product callback; the browser output cannot expose exact product batch identity, so make no batch-identity claim. If the observed result is two product events/apps where the intended co-delivery is not established, stop this profile rather than generalize. | 1 accepted; 2 hard stop ceiling |
| `revealed` | One real target, hidden → visible → hidden → visible. | Passive observer remains an independent witness. Actual product event/request occurs on first positive; source disconnects the product observer after that callback. Later passive re-entry is retained and must not produce another product event or request. | 1 |
| `intersect-repeat` | Same two positive cycles on a distinct real owner/target. | Actual product direct `intersect` and matching app on both positives. Retained native observer stays connected. | 2 |
| `intersect-once` | Two positive cycles on a distinct owner/target with `intersect once`. | Actual direct product `intersect` continues on re-entry because `once` removes trigger listeners, not the observer; the request handler runs once. Keep observer arrays and event/app counts separate. | 1 |
| `cleanup-connected-target` | Successful first request targets a result region; a distinct observed target and its real root are outside that innerHTML replacement and remain connected. Perform real core swap/cleanup, then move the same target out and back in. | Reconcile initial request and actual before/after cleanup lifecycle. Confirm exact old owner removal/disconnected node and retained target identity/connection. Independent passive observer may continue and record entries. After cleanup, require no owner product `intersect` and zero app/global-attempt delta for the re-entry. Use innerHTML only, not outerHTML. | 1 (cleanup-causing request only) |

The branch-independent per-mode accepted total is 11 apps across all cases
except `threshold-crossing`, whose actual delivery count ranges from 1 to 3,
so **12–14 accepted apps per mode**, at most **56 across four modes**. The
`first-entry` profile’s accepted ceiling is one; a two-app outcome is a stopped
profile, not an alternate accepted total. Quarter behavior is the only planned
branch-dependent accepted count. Preserve its actual native passive flags,
product event count, app count, and full arrays without selecting a branch in
advance. Candidate comparisons follow upstream calibration for each exact mode.

## Review and operator limits

- The ordinary cleanup target must remain connected and outside the real
  innerHTML region. Capture its original node/root IDs before request and prove
  the same node after cleanup. Keep replacement/result IDs separate.
- Native IO doesn’t expose its observed-target set; don’t claim that spec object
  contains it. Bind observed targets from actual `from` resolution/source
  evidence and passive entry targets.
- Browser layout may miss a planned threshold crossing or separate two entries
  into different callbacks. Preserve the complete arrays and actual geometry;
  do not add a synthetic callback, fake entry, custom observer, manual `intersect`,
  or fabricated product result to repair applicability.
- Current evidence is design and pinned source review only. No viewport fixture,
  native run, mode comparison, or RF acceptance has been performed here.
