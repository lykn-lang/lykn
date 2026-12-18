# Project09 Arc09 Slice03 — residual host controls and close evidence

2026-12-18. Proposed canonical path: `project09-htmx-port/arc09-v4-core/slice03-extension-and-response-host/cc-prompt-iteration03.md`. Predecessor is `cc-prompt-iteration02.md`; preserve all three prior prompts. **This is a continuation of the original S03 assignment, not a corrective review return.** The actual returned-refinement count remains 2 of 5; this batch does not reset or add a charge. It completes the initial assignment's still-open evidence obligations after the accepted finite calibrations. All S3-RF01–RF08 remain formally OPEN until independent CRC review and CDC's canonical close.

## Authority, roles and working state

Continue under the recorded whole-Arc09 Autonomous authority, same explicit CC/CRC profiles, same source worktree `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`, and root-only IAB ownership. No source integration, push, rebase, remote CI, other arc or Arc04.

The committed base remains `9145caeaf64fe6dde479f4fb329412ad6a8ed92f` / tree `9906f4ab453c1df5c7052a265d0208d4ea38edac`; the live source worktree is expected to contain the existing uncommitted S03 candidate. Inspect and record its actual status, exact source hashes and current candidate/emission inputs before any edits. Do not reset, overwrite, or assume a clean tree. The implemented runtime reviewed at freeze02 is Lykn SHA `a445de4b05c0b2f6d7b36970592b76fe9bf00ee8276dd7154a06803568b2ac69` and emitted JS SHA `4777917fadba289862dfe693e1b70c9467cd2830acde552508a9211167fbb7ad`. Keep this runtime frozen in this batch. If a new real control exposes a runtime mismatch, stop, preserve the exact failure and send the no-fix evidence to CRC/CDC; do not repair the runtime under this continuation prompt.

## Required reading and changed-input intake

Read required-full this prompt, the original `cc-prompt.md`, iterations01/02,
current `slice-plan.md`, and all8-row `ledger.md`. Read S2 `closing-report.md`,
`crc-verification.md`, `cdc-retrospective.md`, and
`artifacts/s04-timeout-shape-handoff01.md`. Required-full current-slice artifacts:
`runtime-freeze02-crc-review.md`, `finite-backend01-crc-review.md`,
`finite-observer-freeze03-crc-review.md`,
`finite-upstream-esm-crc-reconciliation.md`,
`finite-upstream-classic-crc-reconciliation.md`,
`candidate04-esm-crc-reconciliation.md`,
`candidate04-classic-crc-reconciliation.md`,
`candidate-live02-crc-guard.md`, `candidate-classic02-crc-guard.md`,
`candidate-package04-crc-review.md`,
`candidate-package04-workspace-resolution-crc-addendum.md`, and
`candidate-live02-manifest.md`, all under this slice's `artifacts/`.
Treat their identities and finite applicability as history; do not infer all
remaining controls passed. Reuse only unchanged required source/skill intake
from the current CC-owned `/private/tmp/lykn-p09-s03-cc/intake.md`; add changed-input
coverage and a concise source/owner contract readback there before edits.

The pinned original remains `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream` at `b3ad39a947fe6ee48dd5e9958959e24964dac430`. Read complete applicable upstream definitions/callees for registration and API creation, `__attributeValue` and implicit inheritance, `process`/`__cleanup`, hook/DOM trigger dispatch, `__issueRequest` through `finally`, `__handleTriggerHeader`, `__handleStatusCodes`, public swap and complete main-swap/insert callees, and the exact original `src/ext/hx-sse.js` cleanup/response-takeover path. Reuse the original prompt's required matrix, census, 23-config/15-API query scope and cited Lykn/source/domain guides; record read extent and query denominators, not just filenames or hashes.

## Preserve accepted finite evidence

Keep freeze04 runtime, server, protocol, HTML, observer, ESM/classic entries, actual staged package and generated IIFE byte-identical. Preserve the four one-click finite runs and their literal primary/raw records separately:

- Upstream ESM and classic: actual `hx:release` DOM detail, numeric timeout500, real handle and >750ms held/no-abort window, restored state, second/empty/EOF one close.
- Candidate ESM and classic: same finite contract on the staged candidate, with the candidate ESM entry explicitly checking imported default/named identity and mounting that exact object on `globalThis.htmx`.

Their exact trace/receipt hashes and separate CRC reconciliations live in the existing recorded reports. Browser event-trace order and server ACK acceptance order are distinct observations. Do not claim natural candidate ESM global installation, pre-mount state, engine, or visibility from these old traces; the next fixture entry must capture those separately. Preserve the first candidate-live01 ancestor-config/lock-rewrite partial guard and its browser.js 404 as history. The clean candidate-live02 ESM and classic guards supersede it for valid zero-state readiness. Do not re-request `/candidate/browser.js`; it is the IIFE build input, not an ESM route.

## This batch: new native controls, unchanged runtime

Add a **separate Lykn-authored residual control page/server/observer/entry/protocol** under the already approved `examples/htmx-v4-host/fixture/` tree so accepted finite fixture/server bytes remain untouched. Use a fresh route namespace, fresh `runId`/nonce per process, a new isolated serve root outside ancestor Deno workspace configs, explicit server-only Deno config and an owned lock path. Native server, observer, protocol, state, assertions and command-construction logic are surface Lykn. HTML is inert with external generated scripts only; no handwritten inline JavaScript. Preserve full raw archives plus bounded count/control views.

Recommended file spine: `controls.html`, `controls-server.lykn`,
`controls-observer.lykn`, `controls-prelude.lykn`, separate upstream/candidate
ESM/classic `controls-*-entry.lykn`, and `controls-protocol.lykn`. Private names
are local discretion; the isolation, real paths and proof obligations are binding.
Do not edit the accepted finite `index.html`, `main.lykn`, `activate-host.lykn`,
`protocol-check.lykn`, or its existing entry modules. Existing project/fixture
descriptors need no change when these new sources are compiled by the same
workspace build. Keep the first release small: cancellation/abort/rejection and
cleanup share one safe observer and real server state; registry/header/status/
custom controls may be a separately frozen page/batch while the first is tested.

Do not add mocks, fake Fetch/services/callbacks, fake browser globals, a second implementation of htmx behavior, synthetic clocks, or shell/Node/Python/Ruby/Fennel helper logic. Original upstream htmx/SSE assets remain pinned read-only controls. A fixture-created Promise is allowed only as a real native promise whose actual resolve/reject is controlled by the assigned real browser action; it must not stand in for Fetch or the extension lifecycle.

### A. Safe cleanup, cancellation and rejection controls

1. Use a new observer that is safe when `ctx.response`/`ctx.hx` is absent. Retain the actual original source node and request/context identity independently of its later connectivity. For ordinary innerHTML cleanup, assert the actual old node is detached, `data-htmx-powered` is removed and its listener no longer reacts; the original node's `_htmx` object is retained. Do not demand the upstream cleanup force-path's deletion of `_htmx`. With the original SSE connection, separately observe the real `htmxProp.sse` connection reference, one vendor `htmx:sse:close`, and its deletion during actual cleanup. Internal finally hook evidence must retain the original detached source; public DOM event dispatch on a disconnected source must be observed at its actual document fallback. Do not infer TCP disconnect or reader-lock release from an abort signal.
2. Add a per-process **attempted application-route** counter at the server's earliest application route boundary, including invalid/cancel endpoint attempts; exclude known page/static/state/gate-control routes and label that exclusion. Preserve the existing accepted-stream ingress/arrival records separately. Verify wrong-method, wrong-header, wrong-stage/order, repeat ACK and unknown-run predicates against the same native protocol checker; each must be rejected/retired as specified and retained with actual request fields. A zero accepted-stream delta alone cannot prove a cancelled action never fetched.
3. Exercise both before-request cancellation mechanisms through real configured hooks: one extension method returns `false`; a separate one sets the same actual detail's `cancelled=true`. For each, record actual method order/detail identity, require no later hook/DOM request event, no attempted application arrival, no response/after-request, exactly one finally, timer cleanup and settled restoration. Internal event listener names must use actual `metaCharacter:"@"` configuration. Public written custom event names keep their source spelling.
4. Exercise a genuine **Fetch rejection before headers** on a real held loopback request. The server records the application arrival and holds the actual response before headers. Only after that actual held receipt is visible may the fixture expose a control that calls the saved real `ctx.request.abort(...)`; the native Fetch promise must reject with its actual AbortError and no Response. Record no before-response/after-request, no raw-response access, one finally and restored controls. Match upstream error classification: ordinary AbortError is suppressed unless the source's timeout reason applies; do not force an `htmx:error` parity expectation. Retain the actual held request and terminal server state; don't call it clean EOF.
5. Keep **after-header extensionPromise rejection** as a separate real discriminator. Capture actual raw response/context at before-response, set the real extension ownership promise, withhold completion until a fixture control rejects it, then require swallowed ownership rejection per upstream, one finally/restoration, no ordinary after-request or DOM response event on takeover and no second DOM write. Do not merge this result with pre-header Fetch rejection or the accepted finite response.

Recommended executable lifecycle recipe: use distinct `/controls/abort`,
`/controls/reject`, and `/controls/cleanup-stream` application routes plus exact
namespaced state/ACK routes. The abort route records entry before awaiting a
bounded headers gate; the browser first obtains that matching held-state receipt,
then enables Abort. Retain original ctx/request/signal, actual rejection name and
one finally; retire the server gate after the terminal ACK or its deadline.
The reject route can return a genuine finite HTTP200 HTML body immediately:
the before-response hook captures its unread raw Response, installs a native
Promise with the saved reject function, and returns false. Only then enable the
Reject ownership control; invoke the saved reject function there, without a
replacement Fetch. Require no finally before rejection and exactly one afterward,
the target's original node/text unchanged, and settled control/indicator state.
This proves ownership waiting/rejection; it does not prove transport cancellation
or body reader cleanup.

For cleanup, use the original SSE file on a distinct real finite POST source
inside a replaceable container, targeting a surviving node outside that container.
After its first actual fragment and held-state receipt, a fixture action calls
the real public `swap` with innerHTML on the container, which invokes the real
core cleanup on its old child source. Save the source, its `_htmx` object and
actual SSE connection before that action. Observe close reason `cleanup` once,
deletion of its `sse` field and listener/power removal without deleting `_htmx`.
Await the actual one-finally/settled receipt from the original request; observe
the adjusted DOM finally at document fallback separately from the internal hook
node. A subsequent server control may attempt one correlated late frame after
the observed cleanup; record actual write/cancel outcome and unchanged surviving
target, then retire the held stream under the deadline. An ACK that merely asks
for a late write is not evidence that the server attempted it: preserve a distinct
late-attempt record/readback before the terminal assertion. The detached retained
node click must produce zero authoritative attempted-application delta.

### B. Registry, helper, event, response/status and custom-swap controls

On actual staged host objects and real DOM/HTTP paths, exercise remaining initial RF01–RF05 cases:

- Registry: successful result `undefined`, duplicate/disallowed result `false`, `init` once with the strict actual 4-field internal API object, startup `config.extensions` snapshot after meta merge, unchanged approval after later config mutation, and extension method callback order. No test-only reset or success-shaped stubs.
- The four live internal fields are exactly HCON, `attributeValue`, `htmxProp`, `triggerHtmxEvent`; exercise actual behavior. For `attributeValue(elt,name,defaultVal,collector,allowInheritance)`, distinguish absent fallback from a matched collector returning `undefined` or `null`, default inheritance from explicit false, actual collector owner/value, and the ordinary implicit-inheritance hook's actual `{elt,name,parent}` references. The implicit hook runs through the extension dispatcher only and does not synthesize a second DOM event. The other eleven fields remain precisely inventoried and unavailable unless already implemented; no stubs or full-API claim.
- Process/power/cleanup: actual before/after process and cleanup hook order, actual powered marker and node listener, cleanup from a real swap, and no stale listener firing after detach. Distinguish live `_htmx` identity, listener removal, power-marker removal and SSE connection deletion/close as separate readbacks.
- Hook/public trigger: show ordered internal callbacks before DOM, exact shared detail/context references, actual request-header mutation reaching the native server, and hook false/cancelled short-circuit. Keep public `trigger` separate: written event name, actual bubbling/cancelable/composed CustomEvent, connected target/document fallback, no extension-hook call and no automatic meta rewrite. Already-cancelled public detail returns false without DOM dispatch. Do not add a selector API.
- Header/status: use actual server responses and raw response statuses. Prove exact HX-header name extraction; retarget/reselect/reswap only while `ctx.status` remains issuing; skip detached targets. Separate mutable `ctx.response.status` error classification from `ctx.response.raw.status` swap policy. Include raw200 with mutable418 and `config.noSwap` containing418: `response:error` follows mutable status while raw200 still swaps. Test exact-vs-wildcard `hx-status`/noSwap precedence at each source pattern; no broad “all noSwap first” implementation. Exercise JSON `HX-Trigger` with its real target/detail and comma-form names in finally order. Include a bodyless204 without asserting `bodyUsed===true` after empty text. Navigation/history headers stay S08.
- Custom swap: a real unknown style reaches ordered `handle_swap` callbacks with actual style/target/fragment/spec, inserts actual fragment nodes, returns their actual node array, then demonstrates processing/activation by using a newly inserted real control. A reserved built-in style such as `outerHTML` must not reach custom callbacks; the finite host may report its explicit unsupported-style error until S06. Do not claim S06 full style/task/settle parity.

Concrete response cases, using ordinary HTTP plus real hooks rather than direct
calls to private status selection: (1) a raw200 response has mixed-case HX header
names for retarget to `#header-panel`, reselect `.chosen`, and reswap
`innerHTML swapEmpty:false`; give the request conflicting original target/select/
swap values, then require actual chosen content, decoy exclusion and outside-node
identity. (2) raw200 + mutable response.status418 + noSwap418 must emit the actual
response:error and still swap under raw200. (3) with broad noSwap `2xx`, exact
`hx-status:200` containing HCON/JSON `{"target":"#exact-panel","swap":"innerHTML"}`
wins; for raw202, `hx-status:20x` similarly wins before broad2xx. (4) exact noSwap201
beats an exact `hx-status:201` override; a raw203 with only broad2xx must skip.
(5) bodyless204 keeps prior target text with its actual lifecycle, without an
incorrect bodyUsed requirement. Reset config between independent cases and record
actual pre/post values. Two separate after-request controls set ctx.status away
from `issuing` or detach its target before issue's guarded response work; require
no header override/swap in the former and no detached-target write in the latter,
with one finally/restoration in both. Configure a JSON HX-Trigger response with
actual target `#header-event-target` and detail marker, and a comma-form response
with two distinct written names; observe dispatch before finally and no internal
meta-name rewrite. Preserve original task/settle limitations instead of comparing
unassigned timing or all built-in styles.

### C. New entry metadata without rewriting finite entrypoints

The old finite entrypoints remain byte-identical. Add new residual entry/prelude
sources for the new page. Use one external compiler-generated CLASSIC prelude
script before any actual core script/module in all four new pages. It reads the
actual preexisting `globalThis.htmx` type/absence, actual `navigator.userAgent`
and `document.visibilityState`, storing those diagnostic observations in an
owned DOM node for the later observer. When identity matters, retain the actual
reference in a clearly fixture-owned cell; do not invent a browser/runtime global.
Inspect its emitted classic goal (no module statements), real HTML order and
native startup. This simple synchronous prelude runs before deferred ESM imports
and before the following classic core; do not rely on a deferred module to beat
a plain script. Then check default/named candidate root identity and explicitly
mount that same object as documented consumer setup; classic uses the actual
IIFE-installed global. Surface pre-state, actual ready state, engine/visibility
and request identities in the new page and trace. Never claim candidate root
naturally installs a global. Controls stay disabled until actual core, observer,
registration, metadata and handlers are installed.

## Ordered real-native protocol and browser gates

Author each protocol predicate before browser use. The real Lykn server must validate exact method, route, query, body and relevant headers; ACK gates are per-run, ordered, deadline-bounded, single-use, and retire held bodies on rejection/timeout. Negative checks must consume the actual field that distinguishes their claimed opposite. Start one fresh isolated process per mode/batch and require pre- and post-guard health zero/receipts empty. CRC reviews exact source and emitted reachable functions, module graph, command/config/lock, known-asset responses and no-ingress guard before root acts. Root alone uses IAB. Stop on first unexpected result and preserve all raw bytes/logs; no retries without CDC direction.

Run upstream ESM/classic controls first for each new lifecycle/status/custom oracle; then the candidate ESM and actual pinned Deno IIFE classic forms on unchanged staged runtime. Finite acceptance does not automatically cover these new cells. Each result gets literal browser primary trace plus separately captured raw server receipts; reconcile source event order, local browser gate-response order and server accepted-ACK order separately. Candidate package modes use the actual workspace package descriptor/cold consumer already reviewed, exact staged files, and the generated IIFE; do not return to a direct-file import alias for the package-name gate.

Keep all four upstream/candidate finite records and bytes immutable. The required
S2 **candidate-only 44-action regression matrix in ESM and classic (44×2)** may run
concurrently with this fixture-only authoring: CDC owns its new scratch root and
server, root alone acts in IAB, CRC guards/reconciles. Use exact final staged
runtime bytes, approved unchanged S2 source/IDs/literal oracles, fresh zero mode
processes and all default/prefix/no-inheritance/append obligations. If product
bytes later change, independently assess affected applicability before claiming
retention. S2 upstream ESM/classic receipts remain reusable only with exact
unchanged fixture/upstream bytes; 44 actions are not 356 IDs or1846 census.

## Required gates and close packet

- Lykn check/compile and focused surface tests for new Lykn controls; actual example build/dist; fresh cold root consumer resolved through an isolated Deno workspace that includes the **actual staged package descriptor/name/exports** (no imports alias); original pinned Deno2.9.6 IIFE recipe from staged `browser.js`, actual generated wrapper/global/no-import-export inspection and actual classic startup. Keep initial failed attempts/logs; exact command/CWD/config/owned lock and normal declared locked retrieval are recorded. A local-only lock that does not materialize is reported absent, never fabricated. Do not use `--no-lock` as acceptance.
- One complete `make check` at the exact final source tree; it already includes docs, so do not run `make test-docs` separately. Keep pinned compiler/locks and accepted snapshots unchanged. No silent generated snapshot update.
- S2 candidate 44×2 and all new control proofs use exact final candidate build/dist bytes. CRC independently reconciles every gate and native positive/negative field; successful registration/source presence or a green protocol checker is not runtime acceptance.
- CC returns an eight-row RF01–RF08 proposed close with exact evidence and limits, all15 internal API field owners, full applicable matrix/reference/config owner dispositions, durable input/output/trace/raw/HTTP/argv/stop inventory, S2 regression applicability, and the required delivered/not-delivered Bubble-up. List remaining persistent `hx-sse:connect`, `onTrigger`/ajax/S05/S09 and parser/reconnect/cursor dependencies explicitly; finite SSE never clears the Arc04 entrance. CRC writes no fixes and independently verifies exact candidate, all rows/gates, cutoffs and owner handoff. CDC owns canonical artifacts, ledger/closing report, cdc-retrospective, arc carry-forward and local planning commit. No row closes from this prompt alone.

All authored fixture/helper/server/protocol/validator/trace/command logic is Lykn. No Python execution or parity exception, handwritten JS/Node/Ruby/Fennel/shell program logic, fake CLI/service/harness, mock, second implementation, broadened permission, generated-output hand edit, source-lock edit, publication, integration, or remote action. Direct native CLI/filesystem/Git inspection and compiler-generated output are allowed.

CDC issues this assignment only from its canonical committed path. Report its
exact commit in intake; a scratch draft alone grants no execution authority.
