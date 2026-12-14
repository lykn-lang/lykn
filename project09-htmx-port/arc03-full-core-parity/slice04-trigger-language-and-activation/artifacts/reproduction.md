# Slice04 intake and assertion map

Date: 2026-12-14
Assignment: Project09 Arc03 Slice04, ordinary trigger language and activation
Phase: read-only intake complete; implementation lease not transferred

## Source state and authority

Canonical planning worktree: /Users/oubiwann/lab/lykn/lang/.worktrees/planning, branch planning, HEAD 18eb6a2744e131f2c90aac1b437e64a9a881e93c. At intake the planning worktree had unrelated untracked S03/Arc08 artifacts; none were modified.

Assigned source worktree: /Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core, branch codex/project09-arc03-core-parity-verified. Prepared immutable production baseline: d257c9e0a4b12be56a62ee17397d560ed918018a. The source HEAD moved from 8fbb9b4e8217bed3c930ed03bc80e8aadc8c4d29 to 85e20574972e7f1bcb5101f1ec79b290cc6f2a1a during intake. CDC clarified that these commits contain S03 fixture changes only; the read-only diff from d257 to 85e lists five files, all under examples/htmx/arc03-config (driver-dual.lykn, driver-esm.lykn, driver-global.lykn, observer.lykn, server.lykn). Current source worktree is clean. This does not establish S03 independent acceptance or transfer the source lease; final accepted entry SHA and CDC dispatch are still required.

Pinned upstream checkout /private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core is at fa978b24e75fb03c137bf2cdae4fef0e711cf8a1. No source, fixture, build/dist output, server, process, or repository state was changed by this intake.

## Required reading and query record

All required text was loaded in full or in the bounded extents below. A combined early output was truncated; the omitted portions were recovered with separate contiguous reads. No required text extent remains unread.

- Issued cc-prompt.md: complete.
- slice-plan.md: lines 1–227, complete; ledger.md: all six TR-01–TR-06 rows, complete.
- arc-plan.md: lines 40–134, covering full denominator/evidence, ordered increments, trigger split/crosswalk, dependencies, closure.
- Assigned source AGENTS.md: lines 1–197, complete. Assigned source skills/lykn/SKILL.md: lines 1–868, loaded in contiguous ranges 1–220, 221–450, 451–700, 701–868.
- Source philosophy: docs/philosophy.md lines 29–88, principles 1–3.
- Source guide sections, from assigned source branch/worktree above: 01-core-idioms.md lines 14–99, 1037–1083, 1283–1357; 09-anti-patterns.md lines 19–156, 345–368, 564–584, 630–655, 662–872, 1006–1036; 04-values-references.md lines 14–65, 150–197, 469–532, 565–657; 06-functions-closures.md lines 504–580; 07-async-concurrency.md lines 15–71, 149–220, 318–334, 559–609; 16-testing.md lines 141–207; 02-api-design.md lines 799–826.
- Installed collaboration-framework skill metadata identifies version 3.2.0. Loaded its Autonomous Mode rules in engineering-methodology.md lines 330–435, prompt-authoring responsibility and intake contract in 07-implementation-prompt-authoring.md lines 17–60 and 305–406, and contributor packet rules in agent-coordination/guides/02-context-packets.md. Loaded work-verification ledger discipline lines 1–115, evidence-strength lines 1–66 and independent-verification lines 1–115, plus testing discipline and validation gates; validation-gates lines 1–102. These govern independent evidence and later gates, not permission to start implementation.
- Upstream runtime at the pinned commit: parseInterval lines 365–399; attribute/root/match helpers 405–525; extended selectors and target resolution 1131–1268; internal data/bodyContains/viewport geometry 729–787; deInitNode/cleanup 1647–1685; tokenizer, condition generation, selector consumption, parser/cache/defaults 2142–2410; native cancellation and trigger listener 2489–2665; processVerbs/addTriggerHandler/initNode/process ordering 2723–3079; button tracking 2870–2940; input value ordering 3656–3707; maybeEval 4019–4029; issueAjaxRequest 4319–4365; triggerEvent 3156–3195.
- Upstream test/attributes/hx-trigger.js: complete lines 1–1373, recovered as contiguous chunks 1–244, 245–262, 262–465, 466–481, 481–755, 755–1114, 1115–1373. No sinon fake server/clock test was executed.
- Shared bodies: test/core/parameters.js lines 127–199; test/core/regressions.js lines 274–295 and 324–end (lines 324–488); test/attributes/hx-disinherit.js lines 65–105.
- Immutable Lykn input at d257: runtime.lykn lines 1–180, 330–570, 700–935, 1000–1180; mod.lykn and browser.lykn complete; deno.json; README.md; project.json; test/htmx/cold-import_test.lykn complete. A source package.json does not exist; the actual manifest is deno.json. Current d257 source has no public trigger accessor.

### Required-data query

Arc01 case-index.tsv SHA-256 matched 1dc22c7a7e8592ee31443edcc953de62e50f1e152aea62b40a9d8e56b7db8e0a. Querying core/test/attributes/hx-trigger.js returned exactly 72 records. A separate query for the listed timed/viewport line set returned 23; the listed queue line set returned four; the complete inverse projection returned the remaining 45. The 45+15 allocations below are not 60 executed passes.

Additional required-data query returned five parameters records at lines 127, 144, 161, 173, 185; nine regression records at lines 274, 324, 345, 366, 388, 410, 432, 454, 475; and one hx-disinherit record at line 84. The complete record names were inspected along with each source body. A first path guess under test/attributes/parameters.js did not exist; the indexed and actual path is test/core/parameters.js. This lookup correction did not omit a body.

## Source-cited contract readback

The current d257 Lykn runtime has action-info/default-trigger and a single default listener in process-element (runtime.lykn around lines 335–566). Process state is held in a processed WeakMap; wildcard event handlers use a separate WeakMap, and deinitialize-node removes the one owner listener, tears down wildcard handlers, then deletes the WeakMap record (around 548–715). The request path selects a target before any disconnected-owner guard and reads event fields directly (around 794–927). This is the implementation surface to replace or extend; the S03 85e diff is fixture-only.

Upstream keeps one lazy plain record at the literal htmx-internal-data property on both owners and real Events. Trigger listener callbacks are stored with their actual listened-on targets. deInitNode removes listeners from those targets, deinitializes wildcard handlers, and deletes record keys in place except firstInitCompleted. Therefore cleanup must preserve record identity and that field while removing owned listener/state fields; a WeakMap delete or replacement record cannot satisfy the observable contract. Consolidating S03 wildcard onHandlers into this record must retain its removal behavior.

The parser is token-based, not whitespace splitting. Its scanner preserves quoted/regex spans, tracks nested brackets and consumes paired selector wrappers; parsing accepts source modifier fields, multiple comma-separated specs, trailing space/comma cases, and returns cached arrays by exact raw attribute key. Defaults are submit for forms, click for button/submit inputs, change for input/select/textarea, and click otherwise. Timed and queue fields may be recognized in this slice, but Slice11 owns effective delay/throttle/load/poll/reveal/intersection delivery and Slice06 owns queue policy.

Filter source is assembled and compiled at parse time through maybeEval. Relative identifiers intentionally choose event.name only when truthy, then fall back to window.name. The returned function is called with the trigger owner as this. A filter accepts only the primitive true; false and other truthy values reject. Syntax construction errors and runtime filter errors are distinct events with distinct source details. This compatibility Function is explicitly authorized by the full-core contract despite generic anti-eval guidance; authored helper/test logic remains Lykn.

For each ordinary spec, from lookup binds actual targets once using the source extended query helpers. The listener’s consequential order is composed-document connectedness and self-removal; boosted modifier guard; native cancellation using the listened-on target; filter; real Event record and per-owner handledFor dedup; consume; target match; node-level once; changed-value comparison from evt.target.value with per-spec/per-target history; timer handling owned by Slice11; then htmx:trigger and handler. Reusing the same real Event matters: a filtered attempt must not mark it handled. A naked trigger emits htmx:trigger without inventing a request. Disconnected owners must be rejected before target selection in request paths, including future deferred callers.

Submitter tracking belongs to form and external form-associated submit controls. Upstream uses click and focusin to set a related form’s lastButtonClicked and focusout to clear it; formmethod/formaction use the tracked source node and raw attribute rules. Input collection later clears detached tracked buttons and has a button-self fallback. Those roles are distinct from event.submitter; existing same-name GET/POST order remains an observable regression. This slice does not take over full include/values/validation/multipart policy.

The easiest plausible implementation to get wrong is treating event.foo=false as a present event value or accepting any truthy filter result. Upstream uses a truthy fallback to window.foo and strict-true acceptance, so those require separate discriminating controls. Another easy-to-miss order is native preventDefault on the actual listened-on target before filtering, while event dedup occurs after filtering and before consume/target/once/changed. Tests must observe native defaultPrevented at the library callback, not a later observer’s intervention.

## 45 current trigger records

Each row names source test line and the assertion obligation to preserve. Method-specific private/public API calls in a source body remain unexecuted where the current implementation does not expose them; they must not be described as passed. Their owning ledger rows stay open until real evidence exists.

| Line | Source assertion obligation / slice04 disposition |
|---:|---|
| 11 | Explicit click trigger on a form reaches a real request/swap. |
| 20 | changed tracks actual input target value; repeated unchanged dispatch does not request. |
| 43 | changed with from:input seeds listened-node value and requests only after its value changes. |
| 68 | changed from two inputs keeps each event target’s value history separate, preserving intermediate counts. |
| 111 | Two owners/spec identities maintain separate changed histories and both request on changed value. |
| 154 | Two changed specs with distinct from selectors maintain independent target histories. |
| 196 | once is node-level; later same trigger/value changes do not request. |
| 219 | once applies to click spec while a separate foo spec remains live. |
| 262 | data-hx-get and data-hx-trigger aliases activate the same ordinary behavior. |
| 286 | Parser shape: empty/whitespace/defaults, event aliases/case, every syntax, interval zeros/units, modifiers, commas, trailing comma. Timed effects are parser-only here; no private getTriggerSpecs call is a product pass. |
| 319 | Form default is submit; exact private API-array assertion remains S09 if not executed through real source behavior. |
| 325 | Input default is change; exact private API-array assertion remains S09 if not executed through real source behavior. |
| 331 | False filter does not request. |
| 342 | True filter requests. |
| 354 | Compound filter rejects until both terms pass; reused Event remains unhandled after rejection. |
| 368 | Conditional target class is looked up dynamically at event time. |
| 381 | Conditional target ID/equality remains live across reused Event dispatch. |
| 394 | Negated target condition rejects while disabled and accepts when enabled. |
| 408 | Live global function lookup works with an event argument. |
| 429 | Global property filter resolves a nested property at event time. |
| 449 | A variable may fall back to the live global; add event=false/window=true discriminator. |
| 481 | Runtime filter exceptions emit htmx:eventFilter:error with actual error and source detail. |
| 499 | Empty condition compiles as true; ordinary event requests. |
| 510 | Invalid condition syntax emits htmx:syntax:error with compiled source detail. |
| 528 | Nested square brackets survive conditional parsing and indexing. |
| 540 | from:#selector listens on the selected external node, not the owner. |
| 557 | from:body binds the body and routes its click. |
| 570 | from:document supports the actual document target/custom event. |
| 583 | from:window supports the actual window target/custom event. |
| 596 | from:closest uses actual closest element. |
| 610 | from:find uses actual descendant search and target request. |
| 624 | from:next uses actual next element sibling. |
| 638 | from:previous uses actual previous element sibling. |
| 652 | Real outerHTML replacement removes body listener so later body events cannot request from old owner. |
| 684 | Mixed owner-local and external from specs both fire once in their respective cases. |
| 701 | Multiple extended selectors in a paired wrapper bind both source targets. |
| 721 | Target filter rejects body, owner and wrong target; only matching actual event.target requests. |
| 755 | consume stops bubbling so nested trigger does not also invoke parent action. |
| 1115 | An action-bearing ordinary trigger synchronously emits htmx:trigger. |
| 1130 | Naked click trigger emits htmx:trigger without inventing a request. |
| 1183 | this in condition is the owning element; class mutation changes filter result. |
| 1196 | Paired from wrappers/descendant selectors support previous and ordinary CSS selection. |
| 1225 | target paired CSS selector rejects competitor and accepts matching descendant. |
| 1290 | Trigger cache contains exact parser examples/fields and expected entry count; direct private API assertions remain S09 unless actually executed. |
| 1322 | Exact raw-spec cache reuse preserves parsed array identity and externally mutated contents. |

## 15 shared activation records

These records are cross-slice evidence obligations, not additions to the 45 trigger denominator.

| Source record | Shared obligation / owner |
|---|---|
| parameters.js:127 | Focused button name/value is included in actual form values; source private getInputValues call is not public evidence. Slice04 focus tracking, Slice05 full values. |
| parameters.js:144 | Focused submit input contributes name/value. Slice04 focus tracking, Slice05 full values. |
| parameters.js:161 | Focusout to another control removes button contribution. Slice04 focusout, Slice05 full values. |
| parameters.js:173 | Focusout outside form removes button contribution. Slice04 focusout, Slice05 full values. |
| parameters.js:185 | Click on nested descendant of submit button preserves the button name/value. Slice04 click tracking, Slice05 full values. |
| regressions.js:274 | Trigger on a form must not prevent unrelated date-input click default behavior. Slice04 native cancellation order. |
| regressions.js:324 | Enabled link containing button prevents link navigation. Slice04 native cancel. |
| regressions.js:345 | Enabled button inside link prevents link navigation. Slice04 native cancel. |
| regressions.js:366 | Enabled button with nested span prevents form submit. Slice04 native cancel. |
| regressions.js:388 | Enabled descendant inside form button prevents form submit. Slice04 listened-target/native event relationship. |
| regressions.js:410 | External submit listener prevents default form submit. Slice04 listened-on target cancellation. |
| regressions.js:432 | External button click listener prevents default form submit. Slice04 listened-on target cancellation. |
| regressions.js:454 | External link click listener prevents default navigation. Slice04 listened-on target cancellation. |
| regressions.js:475 | Button removed during click does not throw while related form cannot be found. Slice04 listener lifecycle; preserve the actual miss, no fake button. |
| hx-disinherit.js:84 | Parent keyup and child click topology remains distinct; parent content isolates the two snowflake occurrences. Slice04 composition with S02 inheritance. |

## 23 timed/viewport trigger records owned by Slice11

Parser may recognize these fields now, but delivery and runtime assertions belong to Slice11.

| Line | Source assertion obligation |
|---:|---|
| 245 | Poll every interval and stop on real HTTP 286; no exact request-count claim under variable latency. |
| 271 | Multiple events includes initial load followed by click; load delivery is Slice11.
| 466 | Polling filter gates poll request. |
| 770 | Positive throttle: immediate first request, bounded quiet during lock, then request after real time. |
| 808 | Zero throttle is immediate. |
| 839 | Positive delay coalesces/replaces pending request as source does. |
| 874 | Zero delay is immediate. |
| 996 | Load filter true starts request. |
| 1004 | Load filter false suppresses request. |
| 1012 | Revealed on two owners routes separately. |
| 1026 | Real scroll reveals and requests. |
| 1042 | Upstream headless-only IntersectionObserver witness retains platform condition; actual supported browser witness, no UA spoofing. |
| 1059 | Uninitialized revealed owner waits until process/afterProcess path. |
| 1080 | Viewport-revealed behavior with actual geometry. |
| 1088 | Revealed and click coexist as distinct specs. |
| 1103 | revealedToTheWorld must not match revealed. |
| 1144 | Delayed naked trigger emits htmx:trigger after real time. |
| 1161 | Load with delay emits htmx:trigger on actual later lifecycle. |
| 1240 | Root paired CSS wrapper parses without syntax error; effective observer behavior remains Slice11. |
| 1256 | Intersection threshold numeric field parses and delivers in Slice11. |
| 1343 | Trailing whitespace and comma preserve load then click. This case remains Slice11 because it includes load delivery; parser-only subclaims are not a Slice04 pass.
| 1272 | Invalid intersection field emits syntax error. Source test expects non-null detail.source, while inspected unknown-token branch passes token only and triggerErrorEvent adds no source. This is an unresolved baseline discrepancy, not yet an executed failure or waiver; project actual event own/present/source and token in Slice11. |
| 1358 | Poll cleanup removes timeout and prevents later request after reprocess. |



## Four queue behavior records owned by Slice06

| Line | Source assertion obligation |
|---:|---|
| 904 | Default in-flight request queue is last-wins. |
| 927 | queue:all preserves all queued requests. |
| 950 | queue:first preserves only the first queued request. |
| 973 | queue:none drops later requests. |

## Readiness, limits, and next entry

Ordinary parser/state/native implementation can begin as soon as CDC records S03 independent acceptance, final accepted source SHA, and explicit source-lease transfer. There is no remaining intake prerequisite or identified need for a compiler change before a first vertical ordinary trigger path. The useful first path is canonical node/event state plus parsed defaults/multiple ordinary specs, real Event listeners and teardown, then filters/from/target/consume/once/changed, native cancellation, and submitter tracking. The full work remains in allowed runtime/README/example paths from the prompt.

The source’s set-symbol! computed string write and computed delete preflights in the slice plan were read as CDC-provided real compiler/Deno evidence, not independently rerun here. They establish language primitive behavior only; actual DOM state and cleanup still need real product browser evidence. The unrelated conditional fixture-reuse gate is not triggered during this read-only phase. No helper/test logic, mocks, test executions, Make gates, server actions, Git identity edits, source changes, integration, or external actions occurred in the intake phase.

No source conclusion was executed. All source-body rows remain open for real implementation evidence and independent review; root owns browser observations and exact Make gates.


## Bounded intake range reconciliation

After CDC review identified gaps in the required-source range inventory, I loaded these exact missing extents from immutable d257c9e0a4b12be56a62ee17397d560ed918018a and the assigned source guide:

- runtime.lykn lines 181–329: query roots, selector normalization, combined-selector splitting, forward/backward scans, special selectors and extended query selection.
- runtime.lykn lines 571–699: wildcard attribute recognition, traversal, registration, lazy handler evaluation and teardown, then attribute hashing.
- runtime.lykn lines 935–999: complete response handling through beforeOnLoad/beforeSwap mutation, response status fields, swapping and responseError, plus swap delay/spec parsing.
- runtime.lykn lines 1181–1219: meta-config read/merge, indicator styles, runtime object exports and initialize call.
- docs/guides/06-functions-closures.md lines 680–704: required ID-13, function declaration hoisting versus the source convention to define before use.

Together with the previously recorded runtime ranges 1–180, 330–570, 700–935 and 1000–1180, the required current runtime read now covers lines 1–1219, with line 935 intentionally present in both adjacent reads. The added source details confirm that from queries are resolved through the actual extended selector implementation and that S03 wildcard cleanup currently lives in a separate WeakMap; response mutation/swap order and bootstrap/meta/style initialization are existing runtime behavior to preserve. ID-13 confirms function declarations are hoisted by compilation while recommending definition before use for readability.

This was a bounded readback repair only. No implementation, build/dist, server, tests, Make gates, or additional files were touched; the source lease remains untransferred.
