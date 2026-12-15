# Slice04 intake and assertion map

Date: 2026-12-14
Assignment: Project09 Arc03 Slice04, ordinary trigger language and activation
Phase: intake complete; implementation in progress, corrected browser candidate pending root-owned CUA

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


## Implementation and browser-preflight record

The read-only statements above describe the completed intake phase. CDC later accepted S03 and transferred the source/output/server lease. This section records subsequent implementation snapshots and does not close any TR row.

### Immutable source snapshots

- `c0c16b972f6974e1f0d617e5871e9f9f500f9d15` is an early runtime-only engineering snapshot. The runtime compiled, bundled, and passed a preliminary isolated canonical `make check` (1662 tests/76 steps, 482 docs/build/lint, exit 0; `/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-c0c16b97-preliminary-make-check.log`). This is not behavioral acceptance.
- `20bd42045ddb818c33349a7d6105b607eaa2e154` was a fixture preview withdrawn before browser actions because it contained handwritten inline JavaScript/query reflection. Root performed zero CUA actions on it; do not use its page as behavior evidence.
- `185c7f2dbf1ca8ff3ff7bc8d6471560209a66f92` is the corrected preview. Root reported a qualified smoke across upstream, packaged ESM and genuine classic: one native Run click plus eight programmatic DOM actions per mode; direct receiver counts default=1, once=1, multi=2, changed=2; GET, `HX-Request`, `HX-Trigger`, empty body, and all four result regions were observed. This is engineering smoke only, not the 45+15 matrix. Runtime source later changed in `0c97a385` to restore a parser-error payload field, so this earlier browser smoke is not behavior evidence for current runtime bytes. Preliminary isolated `make check` passed at 1662 tests/76 steps, 482 docs/build/lint, exit 0 (`/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-185c7f2d-preliminary-make-check.log`).
- `0c97a38506b4f13337dbb1a7680a9bf9aeb4aa87` added the bounded parser/cache/filter fixture group and restored the source token-error payload (`error: "htmx:syntax:error"` alongside the parser's shifted `token`). It compiled and browser-bundled, but root's emitted-code review found the `workArea` binding after its first use. This candidate never received CUA actions and is preserved as failed pre-browser readiness, not as a browser/product behavior failure.
- `2597874f6401cedc2cf0915abe13f07e0470ce22` moves the sole `work-area` binding before its first use in `runner.lykn`; it is the current immutable candidate. Generated `runner.js` and its browser ESM bundle show the declaration before both `appendChild(emptyTrigger)` and `appendChild(cacheSeed)`. Root owns its first browser run; no browser action has yet been attributed to this exact candidate.

### Current source, generated and served bytes

Current source SHA-256 values:

| Input | SHA-256 |
|---|---|
| `lib/htmx/runtime.lykn` | `d81c74e3841f58ac42ec278631d1a40a00c069e4b90994db5ce3396c0fb8e3f1` |
| `examples/htmx/arc03-trigger/cases.lykn` | `492acdeae2ad99577dce5b3e4b46f121000e76b79e1ff043feb7be845814376d` |
| `examples/htmx/arc03-trigger/runner.lykn` | `975a2e9595fe9396f8e2f2503aaa6208c49ac54331f261dd690a9531bfc460fa` |
| `examples/htmx/arc03-trigger/server.lykn` | `c92dbbc9fb47294027f882ae7b8be169f2d331a10978daff6202714f0cc697b8` |

The current source `runtime.lykn`, cases, runner, and server compiled with the frozen Lykn CLI `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`; `lykn build` and `lykn dist` both exited 0. Deno `2.9.6` (`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`) ran browser bundles with `--no-config --no-remote --platform browser --format esm` for runtime, cases and runner (`--external=/cases.js`), an ESM syntax bundle for the actual staged `mod.js` (`--external=./runtime.js`), and `--format iife` for the actual staged `dist/htmx/browser.js`. `deno check --no-config --no-remote target/arc03-trigger/server.js` and `git diff --check` exited 0. Lykn compile emitted existing unused-binding warnings; Deno reported that `deno bundle` is experimental. These checks prove emitted syntax and command/stage integrity only.

Standalone syntax bundles are distinct from server-served raw modules. The server serves compiled raw `cases.js` and `runner.js`, raw staged `runtime.js` and `mod.js`, and only the classic `/pkg/htmx/browser.js` route serves a separate IIFE. The upstream mode serves the immutable audited original `htmx.min.js` (`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`). The actual staged package file inventory is `.build-stamp`, `LICENSE`, `README.md`, `browser.d.ts`, `browser.js`, `deno.json`, `mod.d.ts`, `mod.js`, `package.json`, `runtime.d.ts`, and `runtime.js`; fixture files remain outside the package.

For candidate `2597874f`, live HTTP SHA-256 matches between local bytes and served routes were checked on loopback:

| Route | Local/served SHA-256 |
|---|---|
| `/cases.js` | `32bf990a5e2896a5ae9875e6a1dda85d799fa125270665a07f1d7a790491f1c0` |
| `/runner.js` | `7c07a3c5734a9aaec7653f9639a5c3e1573bcabf92adf844941a6a87da1b151b` |
| `/driver-esm.js` | `78903918c15d17f50197a81392ff3d160291eb4c6ce9be5278a5d937d35994bd` |
| `/driver-global.js` | `4161b7bdac0a44beb27e11ea17d94fe6ac57e5f2f3dd1e9d6a564e7d27b9bc25` |
| `/pkg/htmx/runtime.js` | `f875cffbe2083306c539850808ad0dc616e0251ed00484f9dc3837af3574c7f5` |
| `/pkg/htmx/mod.js` | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| `/pkg/htmx/browser.js` (IIFE from staged browser entry) | `ad5c614eb20282c323df55041ef84664f4cd6c16547dd036ba1a7972f5bbadc8` |
| `/upstream.js` | `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717` |

The separately generated ESM syntax bundle hashes are runtime `f0bd09553bf3af140495f78d8acbefa542a5d3ad9ba7c63c3f9afecb295da8db`, cases `b92503241d14537ea11c159d7bc696c75dd930d6ad15b959dbc3bfacabc93a72`, final runner `0ff6997b220e5c6a067d00ed16295307e34eb16e2304bd9d8823ed817cc629f3`, and mod with runtime external `91a5d2a283e5cbe3d55ed31ac5f29d2567dd6934c7293484015964246bfd75d0`. These are syntax-check outputs, not the raw files above. I initially omitted this distinction in a milestone message; the current table and explicit routes correct that ambiguity.

### Live fixture preflight and expected receipt

Port 8118 was confirmed free before each owned start; unknown port 8116 was left untouched. The server was stopped before the `2597874f` runner reorder and restarted afterward. The currently live server is the real compiled Lykn server, with scoped read access to `target/arc03-trigger`, `target/lykn/dist/htmx`, and the audited upstream minified file. A sandboxed curl initially could not reach loopback; the same real HTTP checks passed with the standard escalated loopback invocation. An initial background `nohup` launch exited immediately; the direct Deno foreground tool session successfully served on 8118. No source or output was changed after the corrected server started.

All three pages returned HTTP 200. Every one of the 17 `/counts` keys for each distinct run key returned `count: 0, request: null` before browser action. Current URLs are:

- `http://127.0.0.1:8118/?mode=esm&run=s04-tr02-20261214-esm-01`
- `http://127.0.0.1:8118/?mode=global&run=s04-tr02-20261214-global-01`
- `http://127.0.0.1:8118/?mode=upstream&run=s04-tr02-20261214-upstream-01`

Each page is expected to serialize 40 checks: 23 parser/cache/filter/error-detail assertions plus 17 real HTTP count rows. The count keys are `default`, `once`, `multi`, `changed`, `cache-mutation`, `filter-false`, `filter-true`, `filter-compound`, `filter-this`, `filter-global-function`, `filter-global-property`, `filter-strict-nonboolean`, `filter-empty`, `filter-eval-denied`, `filter-runtime-error`, `trigger-option-error`, and `filter-syntax-error`. Expected counts in that order are `1, 1, 2, 2, 1, 0, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 1`, for 15 requests per mode. The final syntax-error count is a hypothesis until the real page receipt confirms it; the fixture dispatches the actual event after construction failure, as upstream source case 510 does. Each run uses one native CUA click on Run followed by 24 programmatic DOM click/dispatch actions; those categories remain separate in the receipt. The runner waits 500 ms before checking counts and rendering `Complete` only if every row passes. No browser/CUA action has yet been executed on candidate 2597874f.

The full 45 ordinary trigger assertions and 15 shared activation obligations remain open, as do later independent review and root-owned canonical gates. The present group makes no claim about private `getTriggerSpecs` array calls, timed/queue delivery, full native submitter behavior, or Slice11/Slice06 contracts. Parent CDC specifically called out the separate event-falsy/window-truthy fallback discriminator for a later group; the current strict-nonboolean filter is not evidence for that fallback.

### 619 parser/cache/fallback browser packet

Root's exact CUA run on frozen candidate `61940541b9570174d9f0628af09dcdf2ef1e2e3f` passed 50/50 scoped observations in each of upstream, packaged ESM and genuine classic modes (150/150 total). It covered 57 per-run count keys with 16 expected GET requests per mode. The five unchanged-hash/cache controls passed, including actual shared-array/spec mutation identity and the later changed dispatch outcome. The parser payload controls passed with shifted token U+0020 recorded separately; the event-false/global-true request count was 1 and the both-false control was 0. Root's durable receipt is its separately owned `artifacts/root-ui-receipts.md`; this record does not duplicate or modify that file. This is bounded parser/cache/filter evidence only, not full TR acceptance.

### Runtime-only TR05 source correction

Commit `4e5dee9c4c78dfa5f0a6136670dc9a52b289adc5` changed only `lib/htmx/runtime.lykn` for the source-confirmed route/value order: retain the actual tracked button long enough to read raw form action/method overrides, then clear a disconnected tracked button during value collection and exclude its value. Owner BUTTON fallback is independent of event type. This snapshot compiled, built, and staged through the audited Lykn CLI. Root's isolated canonical `make check` passed at 1662 tests/76 steps and 482 docs/build/lint, exit 0, in `/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-4e5dee9c-preliminary-make-check.log`. Distinct Luna's source review found no touched-path source regression. These are source/gate results; actual native route/value behavior remains pending the new real-browser packet below.

### 439 native route/value candidate and preflight

Commit `439bf01510ad81639da4c3f5bd686d3c4121a33f` changes only `examples/htmx/arc03-trigger/{cases,runner,server}.lykn`. It adds real HTTP controls for owner BUTTON fallback under a custom event, a DIV owner listening on an independent named button, and a native-click tracked button removed before the form request. The detached case uses default POST plus a raw `formmethod=patch` / `formaction` override so the wire route is distinguishable; it records the real tracked identity before and after detachment, the actual post-values cleanup state, actual method/path/body/headers, and a separate zero-count default route. Root owns the native browser actions; none has yet been performed on this candidate.

The frozen Lykn CLI compiled cases, runner and server successfully (exit 0; unused-binding warnings only). Deno 2.9.6 bundled cases, runner (`--external=/cases.js`) and the actual staged module entry (`--external=./runtime.js`) for browser ESM successfully; `deno check --no-config --no-remote target/arc03-trigger/server.js` exited 0; `git diff --check` passed. The prior runtime-only build/dist output remains byte-identical because `runtime.lykn` has not changed since `4e5dee9c`. This proves emitted syntax/stage identity, not runtime behavior.

Server PID 64714 / tool session 21629 serves only on verified-free `127.0.0.1:8118`. All three candidate pages returned HTTP 200:

- `http://127.0.0.1:8118/?mode=esm&run=s04-tr05nat-20261214-esm-01`
- `http://127.0.0.1:8118/?mode=global&run=s04-tr05nat-20261214-global-01`
- `http://127.0.0.1:8118/?mode=upstream&run=s04-tr05nat-20261214-upstream-01`

Before any browser action, all 23 case keys in each mode returned `count: 0, request: null` over real `/counts` HTTP requests (69/69). Keys are `default`, `once`, `multi`, `changed`, `cache-mutation`, `filter-false`, `filter-true`, `filter-compound`, `filter-this`, `filter-global-function`, `filter-global-property`, `filter-strict-nonboolean`, `filter-event-false-global-true`, `filter-event-false-global-false`, `filter-empty`, `filter-eval-denied`, `filter-runtime-error`, `owner-button-custom`, `from-button-owner-div`, `detached-route-override`, `detached-default-route`, `trigger-option-error`, and `filter-syntax-error`. Expected totals are 19 actual requests per mode: 16 GET, two POST and one PATCH. The page receipt has 51 scalar assertion IDs plus 23 case-count rows (74 per mode; 222 total). Per page, the human performs one native Run click followed by two requested native clicks: `#arc03-native-source-button`, then `#arc03-detached-submitter`. The Lykn runner dispatches 28 programmatic DOM actions per mode. It waits for both native controls; if either is missing, it writes visible `Native controls timed out` status after 60 seconds and marks affected assertions `executed: false`.

Local raw and served SHA-256 values agree for the current fixture modules and package routes:

| Served route / local input | SHA-256 |
|---|---|
| `/cases.js` | `e52589aa1085255dc4229c776cc34bb257966dff1ffb29c88396995ea178b63b` |
| `/runner.js` | `f1fe0c7636ff5ab9d60cdbb28ef8d5a5de6cad9c771e01ce7d274e53fd8b1982` |
| `/driver-esm.js` | `78903918c15d17f50197a81392ff3d160291eb4c6ce9be5278a5d937d35994bd` |
| `/driver-global.js` | `4161b7bdac0a44beb27e11ea17d94fe6ac57e5f2f3dd1e9d6a564e7d27b9bc25` |
| staged `/pkg/htmx/mod.js` | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| staged `/pkg/htmx/runtime.js` | `4aade131a8e0ea95fbf310abf88f21ceebb569ca02e36ff746767187306f668c` |
| `/pkg/htmx/browser.js` (IIFE built from staged browser entry) | `34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f` |
| audited `/upstream.js` | `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717` |

No behavior result for `439bf015` is claimed until root's three-mode native/page run has been observed and its frozen receipt identifies actual status, count, method, path, headers, body and state observations. The full 45 ordinary and 15 shared activation rows remain open.

Root has now released the `439bf015` native route/value packet: upstream, packaged ESM and genuine classic each finished `Complete`; all 74/74 checks per mode passed (222/222). It used 9 native UI clicks and 84 programmatic DOM actions total. Independent counts showed 19 requests per mode (16 GET, two POST, one PATCH). Root confirmed the owner BUTTON custom event posted `ownerButton=ownerValue`; the independently listened button triggered the DIV owner with an empty body; the detached tracked submitter retained its raw PATCH/action route, was removed before the request, contributed no body value, and its form record cleared `lastButtonClicked` after value collection. The default route count stayed zero. Root's `artifacts/root-ui-receipts.md` remains separately owned. Root also reports its isolated exact Arc02 replay on the same runtime snapshot passed the prior POST/GET duplicate-name and PATCH-override real wire cases in upstream/ESM/IIFE; those results remain in the root receipt, not this artifact.

### 5d79 native focus and intermediate state candidate

The current immutable fixture source candidate is `5d79f03fb7ab2c39c95e9e864eb2f0028eed7fac`, following `b584d99c` and the runtime-only correction `4e5dee9c`. It adds real intermediate changed counts 0→1→2→2, node-level once across two specs with a second-owner control, and a source-shaped `this.classList.contains('bar')` form-click case from upstream `hx-trigger.js:1183–1192`. It also adds an actual keyboard focus path adapted from upstream `test/core/parameters.js:127` (focused BUTTON) and `:173` (focusout outside the form). The page records the real active element after native Run, then requests a native Tab to the submitter, an actual `form.requestSubmit()` without an argument, a native Tab to a neutral outside control, and a second requestSubmit. It retains a standalone response target outside the form, records actual null SubmitEvent.submitter values and the request body before/after focusout, and keeps every unrelated fixture control out of the tab order so the first Tab reaches the intended submitter.

Before freezing, source review corrections were applied: the focus result target is outside the form so response swap cannot detach the focused button; the node-once second-spec assertion reads the actual shared owner route count rather than a nonexistent second route; the submit-event observer calls the real expressed array's `push` method; and the separately created eval-denial button is also `tabIndex=-1`. These were pre-browser fixture corrections, not observed product failures. Filter `this` now matches the exact source1183 form/click/class `bar` shape. Earlier receipts with a `doIt` custom-event adaptation are retained as equivalent `this` observations only, not attributed as execution of the source1183 body. This packet still does not cover the distinct target-class case at source368 or the INPUT submit, inside-form focusout, and nested-click cases at parameters.js144/161/185; exact private `getInputValues` calls remain Slice09. The other native cancellation/link and full TR03/04 selector/cleanup rows remain open.

The final focus candidate compiled all three changed Lykn fixtures with exit0 (existing unused-binding warnings retained). Browser-platform Deno ESM bundles for cases, runner (`--external=/cases.js`) and the actual staged module (`--external=./runtime.js`) passed; Deno server check and `git diff --check` passed. Runtime/package files are unchanged since `4e5dee9c`, so actual staged mod/runtime and the browser IIFE retain their build/dist attribution from that commit. No CUA action has yet been performed on `5d79f03`.

Server PID29239 / tool session20769 is the owned real Lykn fixture server on verified-free `127.0.0.1:8118`. All three final pages returned HTTP200:

- `http://127.0.0.1:8118/?mode=esm&run=s04-focus2-20261214-esm-01`
- `http://127.0.0.1:8118/?mode=global&run=s04-focus2-20261214-global-01`
- `http://127.0.0.1:8118/?mode=upstream&run=s04-focus2-20261214-upstream-01`

All 26 business counter keys for each mode returned `count:0, request:null` before browser actions (78/78). The keys are `default`, `once`, `multi`, `changed`, `cache-mutation`, `filter-false`, `filter-true`, `filter-compound`, `filter-this`, `filter-global-function`, `filter-global-property`, `filter-strict-nonboolean`, `filter-event-false-global-true`, `filter-event-false-global-false`, `filter-empty`, `filter-eval-denied`, `filter-runtime-error`, `once-node-first`, `once-other-owner`, `native-focus-submit`, `owner-button-custom`, `from-button-owner-div`, `detached-route-override`, `detached-default-route`, `trigger-option-error`, and `filter-syntax-error`. Expected requests total23/mode (18 GET, four POST, one PATCH). The receipt carries 76 scalar assertions and 26 count rows (102/mode; 306 total). Root's native actions are Run click, Tab to `#arc03-native-focus-button`, wait for the positive request cue, Tab to `#arc03-native-focus-neutral`, wait for the focusout cue, then click `#arc03-native-source-button` and `#arc03-detached-submitter` (five native UI actions per mode). The runner performs 33 programmatic DOM event/click stimuli and two actual `requestSubmit()` API calls per mode; keep these separate from native CUA. Completion waits for all focus and click actions with a visible 60-second timeout receipt.

Current local/served bytes were checked independently. Raw `/cases.js` is `a53a2f54bed1f01722e14ade55106c3dee6ce2cb4cfe4fb34db57528e64cdfaa`; raw `/runner.js` is `22df9e9c9b8361385f1895dafe010a01f1f84c23ef6d34b6e3449ab93bbf28c1`; raw `/driver-esm.js` is `78903918c15d17f50197a81392ff3d160291eb4c6ce9be5278a5d937d35994bd`; raw `/driver-global.js` is `4161b7bdac0a44beb27e11ea17d94fe6ac57e5f2f3dd1e9d6a564e7d27b9bc25`; staged `/pkg/htmx/mod.js` is `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`; staged `/pkg/htmx/runtime.js` is `4aade131a8e0ea95fbf310abf88f21ceebb569ca02e36ff746767187306f668c`; `/pkg/htmx/browser.js` is the dedicated IIFE from the staged entry, `34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f`; audited `/upstream.js` is `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`. These hashes are served/raw file hashes; standalone syntax bundles are distinct artifacts.

No behavioral conclusion is yet claimed for the final focus packet. The 45 ordinary trigger rows and 15 shared activation obligations remain open beyond the bounded 439 route/value correction; root must compare actual upstream/local focus paths and retain failures/unrun checks before any TR closure.

Root has now completed and released the exact `5d79f03` CUA batch. Upstream, packaged ESM and genuine classic each finished `Complete`, with 102/102 executed/pass assertions per mode (306/306 total). Root performed 9 native clicks plus 6 native Tab presses; no extra focus-anchor action was needed. The actual focus sequence reached Run → focus submitter button → neutral outside control. Both focus events were trusted, both real SubmitEvents had `submitter === null`, the first real request was POST with `focusSubmit=focusValue`, and the second real request after focusout was POST with an empty body. The positive request record was read through the in-page real `/counts` query before the second Tab; the final endpoint record therefore holds only the later request. Preserve this phase attribution when reviewing the two bodies. Changed counts were observed at 0→1→2→2. The shared node-level once route stayed at one after the second spec and at final postflight; the independent owner sent once. All 78 direct `/counts` keys agreed with the 26 case outcomes per mode, totaling 69 requests. These are bounded focus/once/changed observations; they do not close full TR05 or the other 45+15 row obligations.

### 259162ea source-shaped ordinary/from/target/consume and nested-submit packet

Fixture-only commit `259162ea4e6d977915a9115b6a95d676244ba047` follows the exact `5d79f03` packet without changing `lib/htmx/runtime.lykn` (still SHA-256 `2b013a90f87481528c3413e5026548ce05613133282e156c29cc8cca31fa9641`). It adds the source-shaped `click changed` sequence from `hx-trigger.js:20` (unchanged click count `0`, second unchanged `0`, changed-value click `1`, repeated unchanged `1`), and the original `click once, foo` order from `hx-trigger.js:219` (four clicks remain `1`, then one native `foo` CustomEvent adaptation reaches the ordinary spec for `2`; direct `htmx.trigger` stays with its Slice09 API owner). It adds real listeners and events for body/document/window/closest/find/next/previous, mixed extended selectors, a local shadow root, target plus consume, and a nested native submit adapted from `parameters.js:185`. The body-swap assertion checks `Object.hasOwn(oldData, "listenerInfos") === false` after cleanup. The mixed selector case waits for the first real response before dispatching the second event; consume propagation is recorded on the owner during dispatch, checked at an ancestor, and paired with a bubbling positive control. This is bounded ordinary behavior evidence, not full TR acceptance.

The frozen CLI compiled cases, runner and server with exit 0. Lykn emitted the unused-binding warnings retained in the command output. Deno 2.9.6 browser bundles for cases and runner (`--external=/cases.js`) exited 0; `deno check --no-config --no-remote target/arc03-trigger/server.js` and `git diff --check` exited 0. Standalone syntax bundles are not the served raw modules. The actual staged package remained unchanged: mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, runtime `4aade131a8e0ea95fbf310abf88f21ceebb569ca02e36ff746767187306f668c`, staged browser ESM `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`; `/pkg/htmx/browser.js` is served as the dedicated actual IIFE `34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f`. The audited upstream asset remains `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.

Root first attempted exact-259 CUA on p01 after the all-zero preflight, but navigation returned `ERR_CONNECTION_REFUSED`; no browser action ran. The foreground server process had exited and its tool session later returned “Unknown process id,” so no exit/stderr cause was recoverable. I verified 8118 free, restarted the same immutable bytes in foreground PTY session 44603 (PID 3973), and sent a fresh p02 URL. No source/output bytes changed between p01 and p02. Root's p02 in-app-browser run was a new tab after the stale refused page.

Root released exact-259 p02 with all three modes Complete and 151/151 executed/pass scalar checks per mode (453 total), 117 direct count keys agreeing, and 114 real HTTP requests (38 per mode). The changed sequence was `0/0/1/1`; the once-plus-ordinary event path passed; the old canonical listener record no longer owned `listenerInfos` after swap; target/consume propagation was stopped during dispatch and did not reach the ancestor; nested submit produced the expected native `nestedSubmit=nestedValue` POST with `HX-Trigger: arc03-native-nested-submit-form`, actual submitter and default-prevention observations. Root used 7 native Tabs plus 4 native clicks per mode (33 total across modes); one ambiguous focus press was rejected before action. The source runner contains 15 programmatic click calls and 41 `dispatchEvent` calls (38 CustomEvent, 3 Event("input")) per mode; its single `requestSubmit()` call site executes twice, once per focus phase. These programmatic actions are separate from root's native CUA actions. Root owns the primary receipt and its actual observation denominator; this reproduction record attributes that report without editing the primary artifact.

All six TR rows and the complete 45 ordinary plus 15 shared activation contract remain open. Exact parser vectors, remaining native default/form/focus cases, the current source-shaped from mixed/local and nested parent/child consume bodies, and final row accounting remain pending.

### 61ace767 p02 nested body-swap correction evidence

Root released the exact `61ace767a6bdf2b79318edec2ccfdcd2684afa35` browser batch after observing 158/161 scalar checks pass in each of the three modes, with the same three checks failing. This is a fixture-level failure, not evidence of a product discrepancy. The source-shaped `from-body` child request inherited its parent element's `hx-target="this"` and `hx-swap="outerHTML"`, so the first child request replaced the parent before the intended parent swap. Root observed the child count at one, the canonical listener-info deletion, the mixed local/from count at two, and the nested consume child at one with parent still zero until the parent's later own click. The shared failing checks were the child first-settled/cleanup observations and `from-body-swap-parent` (actual count zero instead of one). The fixture repair is to give the child its own `hx-target="this"` with `hx-swap="innerHTML"` or an equivalent persistent response target before the first request; then prove child update/connectedness before the parent swap and repeat the listener deletion/no-wire checks. No runtime edit follows from this result.

The p02 exact source and output bytes remain attributed to commit `61ace767`; runtime source SHA-256 remains `2b013a90f87481528c3413e5026548ce05613133282e156c29cc8cca31fa9641`. Root's primary receipt remains separately owned. My owned server PTY was stopped after release. The packet does not close any TR row; its retained failures are part of the next fixture-only correction and must not be rewritten as passes.

### 6dc7bc75 correction05 source snapshot and real hold warm-ups

Fixture-only commit `6dc7bc7529ea6cf53a2b9dd888c8b7b1e9084630` repairs the `from:body` topology toward the exact upstream `test/attributes/hx-trigger.js:652–683` sequence: the real child request settles once, the parent click causes its own request and child request two, the parent response is held until child2 settles, then its real `innerHTML` response removes the child while preserving the parent. The runner separately records the child's real afterSettle target, both owners' connectedness before release, same old child record identity after cleanup, deletion of `listenerInfos`, and no further child request after a later body click. Parent and child have explicit stable IDs, `hx-target="this"` and `hx-swap="innerHTML"`. The runner records separate five-second bounded observations for parent HTTP arrival and child2 lifecycle; browser outcomes remain pending.

The Lykn server uses an actual pending HTTP response, keyed by validated mode/run/case, with an explicit `/release-parent` endpoint and a 15-second timeout that updates the real request record to `holdRelease="timeout"` before returning the HTML response. Two distinct real HTTP warm-ups were completed outside browser keys: `s04-warm-manual-final` showed pending count 1, `/release-parent` returned `released`, the held GET received the HTML fragment, and `/counts` recorded `holdRelease="manual"`; `s04-warm-timeout-final` was intentionally left unreleased until the 15-second fallback returned the HTML fragment and `/counts` recorded `holdRelease="timeout"`. Earlier manual attempts that waited for held curl headers before requesting release returned 409 and later timed out; these are preserved as failed orchestration attempts, not server or product failures. There are no browser results for commit `6dc7bc75` yet.

The exact changed Lykn sources hash to cases `ac96ba410089fb415abdc4766e4009aeb6fea8a99ec49dcfb4206d278af2e6e8`, runner `70dae8dbda2adda8fb1a479ecb69df3d8de61bf140a7dab96cee1281e80adaf3`, server `b4ae0b12a795d5dac4b5fb430cf9feda695629fc5d3a7e41e784ad0d2c2de8a7`. `lykn compile` succeeded for each fixture (exit 0; unused-binding warnings retained); the standalone Deno browser IIFE bundle and `deno check --no-config --no-remote target/arc03-trigger/server.js` succeeded; `git diff --check` passed. Generated `target/arc03-trigger` bytes are cases `613488e6a20bd09b2b1ca7cb2cfd7b415851a3cd4d6b7cc5411285fed23f11d7`, runner `780b866942cfcabc083686f8a8f1da08c33b235a658f3610f358c9b3137baf69`, server `3fbb6f7fb708212fe2286e1fef1bc496524cca95dd57b4ecd7d6916d2d70639e`, and standalone runner IIFE `f6b8e53dcf8804cdab37e1055c1c05f3012da835a8f60a982753524daf5d737e`. That last IIFE is a separate runner syntax artifact and is not served by the page. The package adapter IIFE served at `/pkg/htmx/browser.js` remains the earlier `34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f`; it was not forced to match the standalone runner bundle. Staged mod/runtime/browser ESM hashes remain `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, `4aade131a8e0ea95fbf310abf88f21ceebb569ca02e36ff746767187306f668c`, and `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`; `lib/htmx/runtime.lykn` remains unchanged at SHA-256 `2b013a90f87481528c3413e5026548ce05613133282e156c29cc8cca31fa9641`.

The owned foreground Lykn fixture server on verified-free `127.0.0.1:8118` is session `99586` / PID `18426`, serving the exact compiled commit `6dc7bc75` fixture bytes. The next browser preflight and all CUA actions remain root-owned. All 45 ordinary trigger assertions and 15 shared activation obligations remain open; no TR row is claimed complete by this source snapshot or its warm-up.

### Correctly trailed source successor

The original fixture proposal `6dc7bc7529ea6cf53a2b9dd888c8b7b1e9084630` is preserved on its original branch. Its three source paths were restored unchanged on successor commit `7ae800331952983f2668ae471eb51f2e146f33f3`, whose parent is `61ace767a6bdf2b79318edec2ccfdcd2684afa35`. Independent verification found identical full-tree SHA-256 `576f4b5cfa2d133330e2df5828da52f1887ffa29`, empty whole-tree diff, clean worktree, and contiguous required coauthor trailers. This successor corrects ancestry and commit metadata only: no source bytes, generated outputs, warm-up results, or running server were changed. Root's active canonical source lease now names `7ae80033`; root owns the remaining CUA and gates.

### 7ae80033 correction05 browser recovery

Root released the byte-identical successor `7ae800331952983f2668ae471eb51f2e146f33f3` after all three modes completed 173/173 scoped assertions (519 total), with 132 real HTTP requests (44 per mode) and 129 independently read receiver keys. Root performed 36 native actions: 8 Tabs plus 4 clicks per mode; actual focus destinations were checked. The exact-652 child settled twice while the parent response was held; after manual release, the parent remained connected, child detached, the same canonical child data object remained readable with `listenerInfos` deleted, and the later body click left final counts at child2/parent1. Both HX-Target IDs and `holdRelease="manual"` matched. Root's primary receipt is separately owned at working SHA-256 `7fd04ed1...`; this record attributes the release and does not edit that receipt. This closes only the corrected bounded recovery observation, not a TR row.

### beeb8a6a native default-trigger candidate

Commit `beeb8a6ae7f3dbefefee8c2d9ed1a2450afb9288` adds a new bounded native packet for upstream `hx-trigger.js:262-270` and `319-327`: a form with no `hx-trigger` and a native submit button; an input with `hx-post` and no `hx-trigger`, driven by a real click, keyboard select/type of `changedValue`, and Tab blur; and a FORM using the original `data-hx-get` plus `data-hx-trigger="click"` shape with no submit button. The runner records the trusted input/focus/change events, makes a real receiver-count observation while the input remains focused (expected zero), records actual POST bodies and trusted/default-prevented submit behavior, and reports visible 60-second native-control timeout states. The original focus controls retain their DOM tab destinations: the new neutral focus button is moved after the prior focus, source-button and detached-button controls before the native prompt begins. Programmatic change dispatch is not used for this witness.

The source hashes are cases `b9e88fea2f9232bf26ae1b1c4a4c0e9ba4a3cd706562b53a3418001c74f5c113`, runner `bb2826a560ff7d624dced570c32ab17f4e019ec95f06fb18f9da1d7b3b679e50`, server `3de3b4cd15458a4bfc92878b89ab373a16fe137d6259f866e8ac22bcc30b6180`. Compiled served fixture modules hash to cases `744063c575f3f8b4126589c84d680b5ff04d6ef6090c5934139456146877ac9d`, runner `37c303cb9a0addfdebfc2325da8df4dc073bb4f7d27cd7b0fe2e6a0b006e90c2`, server `ce0c15bb1ce5d7c82329aba0d47faf3a3b8e9f775633685f0c0d741af4a03847`, and standalone runner IIFE `5d33a5c31eed03f9c424c0e806513c949247d3e740cc2777e8f09a5576f93d19`. The standalone runner IIFE is syntax-only, not served. All three pages returned HTTP200 at fresh `s04-default2-20261214-{esm,global,upstream}-01` URLs. Root owns the complete 46-key/mode zero preflight and CUA. This candidate adds 3 count keys, expected 47 actual HTTP requests and 185 scalar observations per mode; no browser behavior is yet claimed. The existing staged package hashes and runtime source are unchanged. All45 ordinary and15 shared activation obligations, the remaining native-default matrix, final exact gates and independent row acceptance remain open.
### 98d2bfd7 changed-history fixture and module-link failure

Fixture-only commit `98d2bfd7e5faa1e69c1b6c8920942260f83a88c7` adds the source-shaped changed-trigger histories for upstream `test/attributes/hx-trigger.js:20,43,68,111,154`. It records synchronous real `htmx:configRequest` attempts, actual receiver counts, and target text after each source action. For declaration111, one input click reaches both owners; the runner captures synchronous dispatch order separately from unordered HTTP arrival order, stores each real `HX-Trigger` arrival, and uses the actual server's held responses with manual ordinal releases and text/lifecycle checkpoints. The case-selected URLs use `group=changed-dom` and one of `assertion-changed-{20,43,68,111,154}`; no product runtime source changed.

The five Lykn fixture sources compiled with exit 0 (existing unused-binding warnings retained). Pinned Deno 2.9.6 browser ESM bundles for cases, runner (`--external=/cases.js`), ESM driver (`--external=/pkg/htmx/mod.js --external=/runner.js`) and global driver (`--external=/runner.js`) all exited 0; `deno check --no-config --no-remote target/arc03-trigger/server.js` exited 0; `git diff --check` passed. The first attempt to invoke `deno bundle` by PATH exited 127 (`deno: command not found`); the successful invocations used `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`. Manual inspection caught and corrected emitted cell-property expressions before this frozen compile: an expressed array's `:length` had emitted as subtraction/comparison against the literal string `"length"`; the final source binds the expressed arrays before their `length` and `slice` operations.

Frozen local raw SHA-256 values are cases `9130a257e262398e6e0174f4915aff26e031e256baaa1098e9c9ec55ce5179cd`, runner `9b7089c9fad642708059d1ef4cff1aba8a464ab0d054cc095dc6fb4ba67ac025`, server `00cf793f54bd7308937841c5668b760927f609c09f2686987dbfdc6845aed8d8`, ESM driver `daa0f871c42e6b0d65f1136d31249f7f403855c3a7aebe9df1c0a18cb0df5cbc`, and global driver `6669e22d78bb34a02a7b137da1f93910bb8542cb0a05f2ae66fd4fd913bcfbab`. Local and served bytes matched for runner, cases, ESM driver, packaged mod and runtime. The staged package mod/runtime remain `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` and `4aade131a8e0ea95fbf310abf88f21ceebb569ca02e36ff746767187306f668c`; actual packaged browser IIFE remains `34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f`; paired upstream asset remains `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`. These are served raw files, distinct from the standalone syntax bundles.

On verified-free loopback `127.0.0.1:8118`, the owned server was session `75575` / PID `57463`. All five case pages were prepared for upstream, ESM and global with fresh run IDs `s04-changed-p04-{upstream,esm,global}`; root independently read all 15 receiver keys and confirmed `count:0, request:null`. Root's one upstream page attempt for `assertion-changed-20` received one native Run click, stayed Ready with no receipt through the 11-second UI deadline, and ran no programmatic action. The in-app browser diagnostic reported `/driver-global.js` could not import `runChangedDom` from `/runner.js`. Direct source inspection confirms both drivers import `run-changed-dom` (`driver-esm.lykn:2`, `driver-global.lykn:1`) while `runner.lykn:2116` exports only `run`, `run-native-regressions`, `run-native-cancellations`, and `run-parser-cache-vectors`; generated `runner.js` defines but does not export `runChangedDom`. The zero-action boundary is 1 native click, 0 programmatic click/dispatch/requestSubmit calls, 0 receiver requests, and all 15 mode-qualified receiver keys still zero/null. This is a module-link fixture failure, not a product behavior result; the changed-history assertions remain unrun. The owned server was stopped after root released it (Ctrl-C session exit 1, no listener remained). The branch is held for the recorded iteration-budget decision; this entry does not authorize an export repair or another implementation pass.

Two real server hold-control warm-ups used separate keys from browser runs. For `changed-hold-manual-01`, a delayed manual release arrived after the server's 15-second bound: the held GET returned `Requests: 1`, final record `holdRelease="timeout"`, and the late `/release-changed` returned HTTP 409. For `changed-hold-manual-02`, `/counts` first showed count1 and `holdRelease="pending"`; `/release-changed?...sequence=1` returned `released` with HTTP 200; the held curl exited 0/HTTP 200 with body `Requests: 1`; final record was `holdRelease="manual"`. These verify the actual server control/timeout paths only, not browser or trigger behavior.

### 5eb2677a iteration06 export repair and real HTTP graph preflight

Operator approval and the exact bounded return are recorded in
`cc-prompt-iteration06.md` and `artifacts/iteration-budget-decision.md`:
iteration06 extends the total correction limit to six for one fixture-only
export repair, both real HTTP driver links and the 15 changed-case browser
replay. It does not reset the five prior passes or close a TR row. Source intake
confirmed the clean required branch/worktree at `98d2bfd7e5faa1e69c1b6c8920942260f83a88c7`.
The source change is exactly the approved final export addition in
`examples/htmx/arc03-trigger/runner.lykn:2116`; the function already existed at
line876 and the two drivers import it at `driver-esm.lykn:2` and
`driver-global.lykn:1`. No product source changed; `lib/htmx/runtime.lykn`
remains SHA-256 `2b013a90f87481528c3413e5026548ce05613133282e156c29cc8cca31fa9641`.

Commit `5eb2677ad25af4976ba4fd84e96dccc7bdd65e75` contains only that one-line
footer edit, with the required contiguous coauthor trailers. Audited native
CLI hash `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`
compiled the changed runner to ignored `target/arc03-trigger/runner.js` with
exit0; pre-existing unused-binding warnings were retained. The generated
definition at line1192 is now exported as `runChangedDom` (generated export
line2443). Local browser ESM syntax bundles for cases, runner
(`--external=/cases.js`), ESM driver (`--external=/pkg/htmx/mod.js
--external=/runner.js`) and global driver (`--external=/runner.js`) each exited0;
the unchanged server passed pinned `deno check --no-config --no-remote` exit0.
These syntax checks retain their external boundaries and do not stand in for
the complete graph gate below.

Pinned Deno2.9.6 hash `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`
used the approved shared `DENO_DIR` cache and a reload limited to the owned
loopback prefix. The actual HTTP global command
`deno bundle --no-config --allow-import=127.0.0.1:8118
--reload=http://127.0.0.1:8118/ --platform browser --format esm
http://127.0.0.1:8118/driver-global.js` exited0 and fetched/bundled all3
modules: driver-global, runner and cases. The corresponding actual HTTP ESM
command ending in `/driver-esm.js` also exited0 and fetched/bundled all5
modules: driver-esm, package mod, package runtime, runner and cases. Neither
command externalized runner or cases. The generated graph outputs are ignored
`target/arc03-trigger/link-global.bundle.js` and `link-esm.bundle.js`. This
real import resolution directly covers the missing-name boundary that the
previous syntax-only commands did not check.

The local and served raw SHA-256 values match: runner
`a83789b45ab476f17df180a86c68364dadd84942a659ece2dc9d9713cf04a6b4`, cases
`9130a257e262398e6e0174f4915aff26e031e256baaa1098e9c9ec55ce5179cd`, server
`00cf793f54bd7308937841c5668b760927f609c09f2686987dbfdc6845aed8d8`, ESM
driver `daa0f871c42e6b0d65f1136d31249f7f403855c3a7aebe9df1c0a18cb0df5cbc`,
global driver `6669e22d78bb34a02a7b137da1f93910bb8542cb0a05f2ae66fd4fd913bcfbab`,
mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`,
runtime `4aade131a8e0ea95fbf310abf88f21ceebb569ca02e36ff746767187306f668c`,
classic package IIFE `34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f`,
and paired upstream `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.
Standalone graph output hashes are global
`15757b90cb1485221a251d9424760b9a1f6f091aba3a8de4a59a01d9a1442ce4` and
ESM `d9adae7bffa1e92c1fed2dcb004cc0cc20fd7521b8de04364261f251aac6b8ef`.

The owned Lykn server was session12353/PID2017 on verified-free
`127.0.0.1:8118`; `8116` was not used. Before browser actions, all15 pages for
the five case-selected URLs in upstream, ESM and global modes returned HTTP200,
and all15 matching `/counts` reads returned `count:0, request:null`. Root then
ran the approved15 pages, one native Run click per page. Twelve pages completed
all their declared checks. Each of the three `assertion-changed-111` pages
reported34/37 passing checks. The actual receipt denominator is339 executed,
330 passed and9 failed out of the342 predicted; all five independent receiver
totals per mode matched1/1/2/4/2, for30 actual GET requests. The111 synchronous
owner-dispatch order, real response text checkpoints `Requests: 1/2/3/4`, final
history's four owner identities, and all four manual response releases matched.
The first raw arrival snapshot and a composite release receipt nevertheless
contain the three exact failures below, so these observations do not turn the
111 page into a pass. The source case action labels remain4/4/8/8/8
programmatic input clicks per page; one native Run click per page is separate.
The prior exact98d2 failed page, single native attempt, zero programmatic
actions and all prior evidence remain preserved above. All six TR rows and the
remaining45+15 source obligations remain open pending independent
reconciliation.

Root reports the same three failed rows in each111 receipt: first
`TR01-changed-111-wire-owner-pair-first` recorded actual
`["arc03-changed-owner-111-a"]` against “one request from each owner; arrival
order unrestricted”; final `TR01-changed-111-wire-owner-pair-final` recorded
actual `["arc03-changed-owner-111-a","arc03-changed-owner-111-b","arc03-changed-owner-111-a"]`
against “two requests from each owner; arrival order unrestricted”; and
`TR01-changed-111-final-pair-released` recorded `false` against `true`. That
composite includes the pre-release `fourthCount === 4` check, so its false value
does not establish a failed manual release. The independent final history did
contain owners a,b,a,b and each real response record had manual release. A
response-header/cache explanation for the truncated intermediate history is
untested and is not recorded as a cause. No repeat, oracle edit or additional
source repair was authorized after this exact replay.

### 64fad265 iteration07 native headers-first stream trial

Operator approval, the one-variant boundary and the stop condition are recorded
in `cc-prompt-iteration07.md` and `artifacts/iteration-budget-decision.md`.
The trial changes only case111's fixture transport and adds read-only scalar
XHR header/body observations. It does not change product/runtime bytes, the
case table, any prior assertion ID/predicate/expected value, the request URLs,
the eight authored input clicks, response body bytes, manual ordinal release
order or the existing waits. The source remains on the assigned branch and the
clean candidate is `64fad26585cd05e5af600196081708890e6c62ef`, parent
`5eb2677ad25af4976ba4fd84e96dccc7bdd65e75`. Its only paths are
`examples/htmx/arc03-trigger/server.lykn` and
`examples/htmx/arc03-trigger/runner.lykn`; the commit has contiguous required
coauthor trailers. Source SHA-256 values are server
`d88b4c59899dfeba53b6b5d8434812976468edd01d066acb1f54aa3a6f102c7b` and runner
`0518a135530d7a986b4c5de1310452042a01c1187775b31cebb240316688050d`.
`lib/htmx/runtime.lykn` remains unchanged at SHA-256
`2b013a90f87481528c3413e5026548ce05613133282e156c29cc8cca31fa9641`.

The actual native Deno `ReadableStream` now returns the case111 `Response`
immediately with `Content-Type: text/html; charset=utf-8` and
`Cache-Control: no-store`. Its native `start` callback stores the provided
controller; the existing ordinal release function or the existing 15-second
timeout enqueues exactly the encoded original `Requests: N` body bytes and closes
once. Actual stream cancellation clears the timer/removes the pending record and
sets `holdRelease="cancelled"`; it does not fake a successful response. The
runner attaches `readystatechange` to the real `event.detail.xhr` from
`htmx:beforeRequest`, retaining only owner, readyState, status, response-header
values, raw header text and performance timestamps. The observer is registered
only for case111. The five added assertions are two pre-release header/hold
snapshots, two unchanged-target checks at those same boundaries, and one final
four-response header/body timing record; the intended denominator is 42, with
the original37 preserved unchanged.

Pinned Lykn CLI `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`
compiled server and runner (exit0; the existing unused-binding warnings were
retained). Pinned Deno2.9.6 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`
passed `deno check --no-config --no-remote` on the generated server and the
browser ESM syntax bundle. The genuine package adapter IIFE was rebuilt with
`--platform browser` from the actual staged `browser.js`; its bytes match the
previously frozen output exactly, SHA-256
`34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f`. Actual
compiled/served scratch server and runner hashes are respectively
`475f91b6286c1252ff5700b5fdadfc1229c543fc76872c818fd71efd32f9773a` and
`edeed1cd53958970eafa7960b1f279228b6c0ccb8649b1d7a70f74ff33986166`.
Source editing also preserved the real compile diagnostics: an initial output
write into the source worktree's ignored `target/` was denied, the first scratch
runner compile found an unterminated observer form, and the next found an
untyped callback argument. Those source forms were corrected before the frozen
commit; the final two fixture compiles exited0. An initial IIFE command omitted
the browser platform and externalized `runtime.js`, producing a non-browser
shim; it was inspected and discarded before using the actual browser-platform
bundle.

The first HTTP-link attempt used prefix reload and returned cached p06 graph
hashes without the new header assertion IDs; root marked those outputs stale and
non-applicable. Root then ran the required concrete-URL reload for every module
in both complete HTTP graphs, without runner/cases externalization. Global
fetched/bundled all3 modules and ESM all5, with the current header assertion ID
present in both; outputs SHA-256 were global
`ff08ee35d4ed3a76e579f83d3241de86f8b171c1eede52cde18b21607585c658` and ESM
`addb6159058651c89570e5e09bcfb4bb5b039a9c456e062bc2e8ff5d58b88f07`. Root owns
the canonical exact-gate record. A local Deno server initially could not bind
under the default sandbox; the authorized real loopback server then ran as
session69658/PID17117 on verified-free8118. The first default-sandbox curl
exited7/HTTP000 although lsof showed that listener. No response was received
from that attempt.

Three separate warm-up keys preserve the real stream-control outcomes. Key
`s04-iter07-warm-manual-3` showed `/counts` count1 with
`holdRelease="pending"` while the held GET had already written this header
block to `/private/tmp/lykn-p09-s04-iteration07/manual3.headers`:
HTTP200, `cache-control: no-store`, `content-type: text/html; charset=utf-8`,
and `transfer-encoding: chunked`. At that checkpoint
`manual3.body` did not yet exist. The existing `/release-changed` sequence1
endpoint returned `released`/HTTP200; the held curl exited0 with HTTP200 and
exact body `Requests: 1` (11bytes); final `/counts` recorded
`holdRelease="manual"`. This is actual curl/HTTP evidence that the native
streaming response delivered headers while its origin record was pending and
before the body arrived. It is not browser XHR evidence. Keys
`s04-iter07-warm-manual` and `s04-iter07-warm-manual-2` both reached the real
15-second fallback, returning HTTP200/body `Requests: 1` with
`holdRelease="timeout"`; the delayed sequence1 release for the second key
returned409. These are timeout/late-release outcomes, not manual releases.
The timeout fallback was therefore exercised on two distinct non-browser
keys. The owned server was stopped with its exact PTY Ctrl-C (exit130); lsof
confirmed8118 free. Root owns the frozen in-app result and its independent
receiver/history reads.

Root navigated only the fresh upstream URL
`http://127.0.0.1:8118/?mode=upstream&run=s04-iter07-upstream-01&group=changed-dom&case=assertion-changed-111`
and clicked native Run once. The actual result was40/42, with the denominator
42 as proposed. All prior37 checks passed: the first pair's real arrivals
contained a and b while both holds were pending; the second pair's arrivals
contained a,b,a,b with the earlier pair manual and second pair pending; and all
four real releases produced `Requests: 1/2/3/4`. Both new pre-release native
XHR header snapshot arrays were empty, so the first-pair and second-pair header
assertions failed. The two body-held target checks passed, as did the final
four-response raw-header/timing completion assertion. The final observations
do not retroactively populate the earlier snapshots: the real curl warm-up
proved early headers at the transport/file boundary, while the upstream
browser's pre-release XHR snapshots did not show them. This does not establish
why those measurements differ. ESM and classic were not attempted after the
upstream prerequisite failed. No additional source/fixture/oracle edits or
transport variant are authorized; all six TR rows and the original S04
reconciliation remain open, and S11 remains gated on independent full S04
acceptance.

### Same-byte ESM and classic acceptance replays

The later same-byte diagnostic approval is recorded before these actions in
`artifacts/iteration-budget-decision.md` at planning commit `66e65915`. This
section supersedes the immediately preceding statement that candidate modes had
not yet been attempted; that statement accurately describes the initial
upstream-only handoff. No source or generated output was changed or rebuilt.

At the second handoff the assigned source worktree was clean at
`64fad26585cd05e5af600196081708890e6c62ef`. The existing scratch server,
runner, cases, both drivers, staged package modules, package IIFE and upstream
asset still matched the frozen hashes recorded above. I restarted only that
same server/output tree on verified-free8118 as session96090/PID65877. Before
the CUA lease, all eight actual asset routes returned HTTP200 and their fetched
body hashes exactly matched the corresponding local bytes. Both page routes
returned HTTP200 with the requested mode, run ID and actual driver path. Fresh
`/counts` records were read as `count:0, request:null` for
`esm:s04-iter07-esm-01:assertion-changed-111` and
`global:s04-iter07-global-01:assertion-changed-111`.

Root ran one native Run on the frozen ESM page and one on the frozen classic
page. Classic reported40/42: all original37 checks and both held-body checks
passed; the two early-XHR header snapshot diagnostics remained failed. Its
final four-response header/body completion timing check passed. ESM reported
39/42: all original37 and both held-body checks passed, while both early-XHR
header snapshots remained failed and the final header-framing/timing composite
also failed. The ESM receipt contained four literal state2/status200/header
rows and four state4 completions; one first-response `headersAt` and `bodyAt`
were both `12430.39999961853` from `performance.now()`, so the source's strict
positive-interval predicate was false. Preserve that raw failed composite; do
not recast it as a pass or revise the predicate. The distinct reviewer is to
assess actual completion evidence under the approved scope, which requires all
original37 and both held-body checks while retaining the two early-XHR timing
failures as diagnostics. No source fix, replay, or timing workaround was
authorized by this result.

The exact mode URLs were
`http://127.0.0.1:8118/?mode=esm&run=s04-iter07-esm-01&group=changed-dom&case=assertion-changed-111`
and
`http://127.0.0.1:8118/?mode=global&run=s04-iter07-global-01&group=changed-dom&case=assertion-changed-111`.
After root released the frozen lease, only the owned session96090 was stopped
with PTY Ctrl-C (exit130); lsof confirmed8118 free. Source remains clean at
64fad265 and the generated tree remains frozen. Root's two mode receipts and
the independent bounded verdict determine whether this approval's required
checks are satisfied; this record does not close a TR row. No next source lease
has been issued, and timed S11 remains gated on independent full S04 acceptance.

### Original groups C and D on corrected fixture pin 8015ca73

The first C/D fixture pin `8c2f557a01ec3eea1130afedd3440a1e08627427` was
linked and gated but was not used in the browser. Pre-CUA review found that the
CSS selector case1196 had `other` before `outer`, unlike the pinned source. I
stopped only the owned server, preserved that commit, moved the fixture bind,
and committed the one-line follow-up `8015ca734ecbdfa50f33d17c2c05186b6cf95a9b`.
The generated runner visibly emits `outer.appendChild(...)` before appending
`other`; no runtime, cases, server, driver, package or README bytes changed in
the follow-up. It has the required contiguous trailers and is clean at the
browser pin.

For `8015ca73`, the actual generated runner is
`40ff253ffc12eaabd136ca651de443d2855890ab3ddbd94125f42300b11f25cf` and cases
are `b14719c9b2470375c143849aa11cafefa10cfce14e80812a582d03104febf07c`. The
full HTTP graphs reloaded and fetched all actual modules without externalizing
runner or cases: global fetched3 modules, SHA-256
`2271ca68b1e51359fd44c007bf6d25c9dd901cf1af8870dafae035a92019cc1f`; ESM
fetched5, SHA-256 `b6ba6e341631a4e6e37b8605bd5a741aafaf7eea8f6cc42dd6efa3103b99ac7e`.
Other fixture files were server `d72f6c775203d04b87a006cd943a9a06cc0db5b0d661dbeed072c7dd631b8fb9`,
driver ESM `413bae6380be7f5011735cf68c7aea56cdbbd58b375419f5ae5cd7c684d20ecb`,
and global `097d49cbfbb20dd49033452d6b1085e7c0310b68de5486b6ba3c810918728a3d`.
Runtime/mod/browser package and genuine classic IIFE remained the previously
verified bytes. Six fresh mode/group page URLs returned HTTP200. Root's own
preflight verified all51 mode-qualified receiver keys zero/null before CUA.

Root executed one native Run on each of the six pages. The C runner added20
programmatic clicks and two actual DOM Event dispatches per mode; D added one
programmatic child click per mode. For C, the raw denominator was126 per mode;
the page reported122/126 in all three modes. Exactly four assertions per mode
failed: the pre-action DOM checks for declaration721 used expected
`Not Called`, while the actual target starts at and the pinned source explicitly
asserts `Requests: 0`. The exact IDs are `TR04-source-assertion-target-721-`
followed by `body-target-negative-initial-dom`, `owner-target-negative-initial-dom`,
`wrong-child-target-negative-initial-dom`, and `accepted-target-initial-dom`.
All actual source actions still showed the correct sequence: body, owner and
wrong-child stages had zero request attempts, zero receiver count and retained
`Requests: 0`; the matching child reached one request and `Requests: 1`. The
other122 checks per mode passed. Keep the twelve failed fixture-oracle rows in
the actual denominator; do not call the page Complete or silently change its
expected values. Root's raw receipt and direct reads confirm the product/source
behavior agrees on the initial value and target selection.

The separate D84 page passed12/12 in every mode. It exercised only the original
child click, kept the parent's `keyup` attribute and zero parent route, retained
the child target id `target`, rendered `unique-snowflake`, and counted exactly
two lowercase `snowflake` occurrences inside the isolated source wrapper. The
receipt UI and helper elements were excluded. Across C and D there were51
terminal keys,57 actual GETs, and matched paths/`HX-Request`; C's three1196
histories each recorded both owner identities on one shared URL. The raw
receipt also preserves two target updates and the child-parent/text state for
755 before its separately labeled parent control.

Exact `8015ca73` no-dist test suite and canonical `make check` both exited0:
1,662 tests/76 steps, with482 documentation tests plus build/lint for Make.
The real final package/manifest consumer, no-import control and genuine IIFE
were also independently verified. The exact C/D raw page receipts remain
`Failed 122/126` and `Complete 12/12`; successful stock/package gates do not
erase the C oracle mismatch. Root owns `artifacts/root-ui-receipts.md`, and the
assigned reviewer still owns the full source/ledger verdict. The only currently
identified minimum fixture correction is to change those four pre-action721
expected literals to `Requests: 0`. This is recorded as a proposed patch, not
applied or authorized; no source write, repeat, new iteration or cap reset
follows this result. All six TR rows remain open until CDC's disposition and
the assigned independent full-scope acceptance. Timed S11 remains gated.

### Source-to-receipt crosswalk for the literal 45 + 15 denominator

This is a per-source-record map, not a pass rollup. Named bounded receipts are
reproduced evidence for their exact observations. `partial` means that an
adaptation, raw failed assertion, missing source-body checkpoint or
method-specific API obligation remains; every TR row is still open. The durable
root receipt is `root-ui-receipts.md`; the distinct review disposition is in
`reviewer-report.md`.

| Trigger line | Receipt mapping and present limit |
| ---: | --- |
| 11 | Original group A: exact plain form click and response text; bounded pass. |
| 20 | Changed-click history in the 5d79/259 receipts: actual `0,0,1,1`; preserve the distinct source DOM/text checkpoint in reviewer crosswalk. |
| 43 | Changed-history receipts record the value/from behavior; source-body DOM-history completeness remains a TR01 row-walk item. |
| 68 | Changed-history receipts record independent target values; final source-body DOM checkpoints remain a row-walk item. |
| 111 | Iteration06/07 same-byte receipts: all37 original semantics plus held-body/origin/release/completion accepted under recorded scope; two early-XHR diagnostics failed; ESM also retains its raw equal-timestamp predicate failure. |
| 154 | Changed-spec receipt is bounded; preserve source-body target text and the original distinct-spec history in the assigned row review. |
| 196 | Original group A: four actual click checkpoints remain at `Requests: 1`; bounded pass. |
| 219 | Original group A: four click checkpoints plus real bubbling `foo` Event reaches `Requests: 2`; literal `htmx.trigger` remains S09. |
| 262 | Original group A and beeb8 native data-alias receipt: actual `data-hx-*` form activation; bounded pass. |
| 286 | Full raw parser-vector receipt5b116:22 public-cache vectors and ordinary listener arrays; exact private getter remains S09, timed delivery S11. |
| 319 | beeb8 default form action plus parser default-shape evidence; source default behavior observed; private getter remains S09. |
| 325 | beeb8 default input/change action plus parser default-shape evidence; source behavior observed; private getter remains S09. |
| 331 | Original group B: false filter and initial unmatched FORM click remain `Not Called`, no request; bounded pass. |
| 342 | Original group B: true event filter accepts after the original negative click; bounded pass. |
| 354 | Original group B: same-Event compound rejection then acceptance; bounded pass. |
| 368 | Original group B: live target class mutation; bounded pass. |
| 381 | Original group B: actual target Element id becomes `foo`; matching wire headers; bounded pass. |
| 394 | Original group B: negated disabled-class transition; bounded pass. |
| 408 | Original group B: live global function; bounded pass. |
| 429 | Original group B: nested global property changes false→true; bounded pass. |
| 449 | Original group B: absent→truthy global path; false-event/global fallback controls are also separately recorded; bounded pass. |
| 481 | Earlier filter-error receipt: actual runtime error event detail/source remains distinct from parser SyntaxError; method-specific reporting still under TR02 review. |
| 499 | Original group B: empty filter and initial unmatched FORM click; bounded pass. |
| 510 | Earlier syntax-error receipt: constructor syntax event plus the real subsequent Event dispatch; distinct from runtime error, bounded evidence. |
| 528 | Original group B: nested square-bracket lookup and initial unmatched FORM click; bounded pass. |
| 540 | Corrected C receipt: owner click negative then selected external node positive; actual response DOM reaches `Requests: 1`. |
| 557 | Corrected C receipt: real BODY click and response text; literal `htmx.trigger` remains S09. |
| 570 | Corrected C receipt: real document Event and response text; literal `htmx.trigger` remains S09. |
| 583 | Corrected C receipt: real window Event and response text; literal `htmx.trigger` remains S09. |
| 596 | Corrected C receipt: actual closest ancestor activation updates owner DOM. |
| 610 | Corrected C receipt: actual `from:find` descendant becomes response target and updates. |
| 624 | Corrected C receipt: selector-less next sibling anchor is the listening target and updates. |
| 638 | Corrected C receipt: selector-less previous sibling anchor is the listening target and updates. |
| 652 | 7ae80033 receipt: child request, parent request, actual parent innerHTML response, child detach/record cleanup and postflight no-wire; bounded pass. |
| 684 | Corrected C receipt: local and external event specs both update `Requests: 0→1→2`. |
| 701 | Corrected C receipt: previous button then adjacent A#a1 update the same target `0→1→2`. |
| 721 | On `8015`, C had four raw initial-DOM oracle failures per mode (`Not Called` expected versus actual/source `Requests: 0`). Iteration08 changes only those four expectations; corrected C08 passed all126 checks per mode with actual/expected `Requests: 0` at all four stage starts. Preserve both pins. |
| 755 | Corrected C receipt: child remains under original parent with text `bar`, parent route0 before separate live-parent control; bounded pass. |
| 1115 | Original group A: BODY-observed synchronous `htmx:trigger` and one request before wait; bounded pass. |
| 1130 | Original group A: BODY-observed naked trigger and no request; bounded pass. |
| 1183 | Original group B: original FORM `this.classList.contains('bar')` transition; bounded pass. |
| 1196 | Corrected C receipt on corrected outer→other fixture: one inner click reaches both owners on same URL, both actual targets render `Clicked!`; bounded pass. |
| 1225 | Corrected C receipt: competing anchor stays `Not Called`, matching descendant renders `Called`; bounded pass. |
| 1290 | Full raw public-cache receipt5b116: all13 literal cache entries and exact key count; private getter remains S09. |
| 1322 | Cache mutation receipt619: actual shared-array/proxy identity, mutation reuse and later dispatch; bounded pass. |

| Shared source record | Receipt mapping and present limit |
| --- | --- |
| parameters.js:127 | 5d79 actual trusted focused BUTTON and value on first wire; bounded click/focus adaptation. |
| parameters.js:144 | ab096 actual focused submit INPUT and `s1=bar` in first POST; bounded pass. |
| parameters.js:161 | ab096 focusout to same-form ordinary input removes submitter value in later POST; bounded pass. |
| parameters.js:173 | 5d79 focusout outside the form clears the tracked button value; bounded pass. |
| parameters.js:185 | 259 actual nested native submit click, trusted submitter and `nestedSubmit=nestedValue`; bounded pass. |
| regressions.js:274 | 620b real date click remains trusted, `defaultPrevented=false`, receiver0; bounded pass. |
| regressions.js:324 | 620b nested button in link: native default prevented, actual GET; bounded pass. |
| regressions.js:345 | 620b button in link: native default prevented, actual GET; bounded pass. |
| regressions.js:366 | 620b exact nested SPAN click in submit button: default prevented, no submit, actual GET; bounded pass. |
| regressions.js:388 | 620b nested child click: default prevented, no native submit, actual GET; bounded pass. |
| regressions.js:410 | 620b actual trusted SubmitEvent, default prevented, actual POST; bounded pass. |
| regressions.js:432 | 620b external button listener, default prevented, actual POST; bounded pass. |
| regressions.js:454 | 620b external link listener, default prevented, actual GET; bounded pass. |
| regressions.js:475 | ab096 actual click-time synchronous button removal, connected form, no error or submit; bounded pass. |
| hx-disinherit.js:84 | Corrected D84 receipt: original child click only, parent keyup unused, selected child target/text and isolated two-occurrence count;12/12 per mode. |

This crosswalk names each of the60 source records once. It does not upgrade
these bounded observations into ledger closure, and does not erase any raw
failed check or unexecuted S09 method call.

### Iteration08 corrected selector-only replay on `b9f0b718`

The Operator-approved iteration08 changed only the four initial expected-text
arguments for source721 in `examples/htmx/arc03-trigger/runner.lykn`. The exact
diff from `8015ca734ecbdfa50f33d17c2c05186b6cf95a9b` is four substitutions of
`Not Called` to `Requests: 0`; IDs, controls, event actions, request predicates,
count expectations and remaining outputs did not change. The source commit is
`b9f0b7187d812823d6b4158810633f4ebb7a9851`, with the required contiguous
trailers. Its worktree was clean after commit. An initial compile write was
denied by the sandbox; the same audited CLI command succeeded under standard
managed escalation. `lykn compile examples/htmx/arc03-trigger/runner.lykn -o
target/arc03-trigger/runner.js` exited0 with the existing unused-binding
warnings retained. Emitted JavaScript showed all four initial comparisons as
`Requests: 0`, with the unchanged control flow and exports. Exact standalone
`make test-suite` and canonical `make check` on `b9f0` both exited0; see the
root-owned receipt for detached-checkout logs and denominators.

I preserved the actual `8015` case, driver and IIFE served bodies from
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-original-cd-final-*` after comparing
their exact hashes. The old ignored `target/` runner, cases, drivers and server
outputs were from an older packet; the first preflight's real page request
returned HTTP400 because its server output did not include the already-authored
`original-c` group. I retained that failed preflight, stopped only my owned
server, compiled the unchanged current `server.lykn` into ignored target, and
restarted it on verified-free8118. The current generated server SHA-256 is
`d72f6c775203d04b87a006cd943a9a06cc0db5b0d661dbeed072c7dd631b8fb9`. The
corrected runner compiled to `3ee1a22a7b496c4dc40a46182d7d2a840edef5cbbd3231d6bd0717ff23374e31`.
Current HTTP200 bodies were runner `3ee1a22a…`, cases `b14719c9…`, server
`d72f6c77…`, ESM driver `413bae63…`, global driver `097d49cb…`, package mod
`89b8ed50…`, runtime `4aade131…`, classic IIFE `34450eeb…`, and upstream
`d6fdc75f…`. Root independently linked the actual full HTTP graphs with all
concrete module URLs reloaded and no runner/cases externalization: global
`f59389d3b933a0d97d95664f09efe6ccd6b1757153b23f0c95c7eff20583cdc5`, ESM
`d27e4bc6b174e4a13d9c6e8dc1328b7a75df8f7a5326ef508416ca46dee01ffd`.

Root's three fresh C-only pages used run IDs `s04-c08-upstream`,
`s04-c08-esm`, and `s04-c08-global`, each with `group=original-c`. Root read
all45 mode-qualified receiver keys at count0/null before browser actions.
One native Run per mode then executed the unchanged20 programmatic clicks and
two actual DOM Event dispatches. All three pages displayed Complete and passed
126/126, for378 passing observations with identical vectors. The four
source721 stage-start values now each record actual/expected `Requests: 0`;
the three original negative controls remain at zero requests/count and the
matching target produces count1 and `Requests: 1`. Independent postflight
reads recorded18 GETs per mode,54 total, with correct owners, paths, empty
bodies and `HX-Request: true`.

The raw `8015` failures remain in the historical receipt:122/126 per mode,
four failed initial-text checks per mode. C08 corrects those four fixture
expectations and passes the same behavioral sequence; it does not erase the
earlier observations. The independent reviewer and CDC still own final
45+15/TR-row disposition. D was not replayed: its exact unchanged-input
12/12 evidence, package proofs, final gates and prior full-map evidence remain
subject to the reviewer's applicability check. No timed S11 work ran. After
root's explicit release I stopped only PTY session51874/PID45695 (exit130) and
confirmed8118 free; source remains clean at `b9f0`.
