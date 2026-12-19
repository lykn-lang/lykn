# Arc09 S05 opening proposal (scratch; not issued)

**State:** planning proposal only. No canonical plan/ledger/prompt edit, source edit, dispatch, acceptance, return-budget reset, or RF closure. Prepare this only after S04’s independent close and clean source lease are recorded. S04’s current source is `82edfaa62f83ed2628c7acfd32b8ab8ba98d2bdc` (source worktree `codex/project09-arc09-core`, production core `8edc648f`); pinned upstream is htmx 4.0.2 commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`.

## Useful increment

Deliver the first complete, reusable trigger lifecycle in the v4 core: a single parsed trigger-spec engine powers request activation **and** `hx-on`; ordinary event guards, per-declaration timing, listener ownership, process/reprocess/force behavior, and timer/viewport delivery are exercised by the real browser fixture. This gives Arc09 a usable page that can activate requests from native events, cancel and filter them according to parsed specs, and reveal/scroll/timer-trigger them with actual platform APIs. It does not claim the rest of the core or the Arc03 S05/S11 historical rows complete.

Keep one production trigger engine. Reuse current request/action/context/queue owners and shared selectors; do not add a parallel request path or a second htmx implementation. Candidate already exposes `lib/htmx/v4-hcon.lykn` (`hcon-split`, `hcon-parse`) and a processed-element WeakMap. S05 should compose with these and S04’s accepted queue/abort ownership rather than replacing them.

## Bounded deliverable and evidence

1. Parse the frozen grammar: whitespace/stringish and regex/filter token boundaries, comma-separated specs, selector wrapper parsing, event/global lookup, event-name case, empty/default event selection, modifiers/options and malformed results. Verify exact option presence/value, not just successful names. Do not invent a parsed-spec cache identity requirement: the current candidate stores `triggerSpecs`, but this proposal has not established an independent cache contract in pinned source.
2. Route actual event processing through one spec lifecycle: cancellation/guard order (`from:self`, `from:outside`, target, filter), consume, changed-values keyed by `event.target`, once only after winning checks, independent specs, native listener options and removal. Non-applicable/filter-rejected/every ticks must preserve pending timers; applicable events reset delay/trailing throttle as pinned.
3. Implement and test delay, leading-plus-last-trailing throttle, load/poll, reveal/intersection, root/from/threshold/rootMargin and scroll behavior with real timers, IntersectionObserver and DOM geometry. Keep observer records (target, ratio, isIntersecting, rects and measured root/scroll offsets) independent of Fetch counters.
4. Reprocess powered elements without duplicate default load or handler installation. Force rewire reads changed trigger and hx-on attributes, removes obsolete routing, and works while an actual S04 request is held; assert request/queue and residual indicator ownership. The pinned cleanup(force) path removes the current abort listener and deletes `_htmx` while retaining `_htmx_state.rq`; do not assume the removed A listener remains callable in the gap. Verify the live held queue/resource identity across force, then separately verify that later issuance lazily installs an actual abort listener that works. Cover detached roots and connected ShadowRoot. This tranche follows the S04 ordinary reprocess carveout; S04 did not own force.
5. Wire `hx-on` through the same parsed spec/modifier machinery while preserving per-declaration state. Cover actual handler routing and timing plus separate specs; leave full public API/type alignment to S09 and full assembled page validation to S10.
6. Run an upstream-first native matrix and candidate matrix in ESM and classic, with root as sole IAB operator. Browser observations, fixture HTTP arrivals/ACKs, timers, observers and source assertions remain separately reported. No fake clocks, DOM, observers, Fetch, dialog, service, or synthetic second behavior implementation.

Minimum discriminators should include: changed raw trigger/hx-on attributes rewire actual routing; malformed filter/global resolution; cancellation before later guards; from/target/filter positive and negative controls; consume affecting later listeners; changed input with stable value vs radio/checkbox repeated click; once rejected then accepted; separate declaration timers; applicable event resets delay; filter/every leave pending state; delay reset and leading/trailing throttle including latest event; load and bounded polling; actual intersection out-of-view then in-view with entry details and root/from movement; ordinary process no duplicate then forced changed trigger/hx-on routing; force while A is genuinely held by S04 and a later issuance reinstalling the abort listener; detachment and connected ShadowRoot; handler `event.detail`/target/source semantics. Keep actions/ACKs per row explicit and finite.

## Denominator and owner crosswalk (do not conflate)

Pinned Arc01 inventories remain distinct: 1,846 lexical test declarations; 88 configured runner files; 128 reference paths; selected 238 Arc01/S03 declarations; 23 configuration fields; 15 internal API fields and a separate 15 public API members. These are provenance/ownership populations, not executions or S05 test counts. Preserve source-only and mocked upstream declarations as unrun. Exact existing authorities and hashes:

- Arc01 exact 128 reference path roster: `arc01-compatibility-baseline/slice01-upstream-contract/artifacts/v4-reference-paths.txt`, SHA-256 `a801b7124418e634346f22f1774202c200108dd70ebe511d017643b1907f3092`.
- Arc01 static declaration census: `.../artifacts/v4-static-case-census.txt`, SHA-256 `3b3fd7da9a0c1e8e050ce970b77e364d7ac07858c2dadfa362d4466b7e79af43`.
- Arc01 behavior matrix: `.../artifacts/v4-contract-matrix.md`, SHA-256 `e608cd816190d03d6efcf47f3d9b996f973b3bfc8e86164909618d5fccdbee46`.
- Arc01 hidden source seams: `.../artifacts/v4-hidden-source-seams.txt`, SHA-256 `a5a93e5fc4f21fc2f29cf2275db443c2c95656e262ae42c6d539286e50f5c06c`; private-symbol frequency companion SHA-256 `19ee21127fe6323cd9d37146f291b35cd431cb9e4ade491582f20fe468c6d921`.
- S02 complete owner correction and config/API split: `arc09-v4-core/slice02-request-configuration-and-forms/artifacts/denominator-review01-crc.md`, SHA-256 `cd8b46fad14b4a632b33f2f127c0ffd265d22c91a2f67b928457098aeb1c7643`.
- S03 exact selected 128 roster disposition and delta: `arc09-v4-core/slice03-extension-and-response-host/artifacts/response09-owner-evidence-crosswalk.md`, SHA-256 `51d5f7c6715c1b0e9d745d9d8a9f4f47d88731b5d4a379e9a48fefde68bd1036`; companion review `response09-crosswalk-crc-disposition.md` keeps denominator separation and open status.

The S05 trigger source declaration projection from the pinned handoff is 275 lexical declarations across these files (every locator must retain exact upstream line and disposition):

| Pinned upstream file | Lexical declarations | Owner baseline |
|---|---:|---|
| `test/tests/attributes/hx-trigger.js` | 26 | S05 grammar, activation, event/timing, including timer/viewport cases under the current Arc09 ownership |
| `test/tests/attributes/hx-on.js` | 57 | S05 shared trigger semantics and handler lifecycle; S09 public API boundary; S10 assembled validation |
| `test/tests/unit/__parseTriggerSpecs.js` | 44 | S05 parser; no execution claim from declaration count |
| `test/tests/unit/__initializeTriggers.js` | 29 | S05 listener/init semantics; S09/S10 only where public initialization or assembled document behavior is the actual assertion |
| `test/tests/unit/__shouldCancel.js` | 25 | S05 guards/filters; S02 HCON and common selector behavior stay cross-owned by their prior owners |
| `test/tests/unit/__handleTriggerEvent.js` | 31 | S05 trigger dispatch; preserve S02’s exact 27 request/form/config cases and the four trigger/cancel cases dispositioned by S02 review |
| `test/tests/unit/process.js` | 22 | S05 process/reprocess; the ShadowRoot root seam stays S02, initialize/public API stays S09, assembled validation S10 |
| `test/tests/unit/__trigger.js` | 14 | S05 internal trigger event routing; S03 owns response HX-Trigger dispatch (cross-reference only); S09 tracks internal/public distinction |
| `test/tests/unit/trigger.js` | 8 | S03 selected public `htmx.trigger` stays S03; full public API/type matrix S09; trigger-grammar cross-ref S05 |
| `test/tests/end2end/cancel-behavior.js` | 19 | S05 native cancel/guard behavior; preserve exact source rows as native rows only when the actual browser driver runs them |

Instantiation delta: pinned `hx-trigger.js` has two separate two-way loops at lines 76–77 and 140–141; together they produce 28 instantiated cases. The 275 count is the lexical declaration projection, not the instantiated count. Also retain the unit parser row with two syntax assertions inside one declaration. Keep the 28 as a separate instantiated population; do not add it to 275 as though it were 28 additional lexical declarations. Freeze the exact locator annex before claiming the complete exercised denominator.

Owner slices retained without reassignment:

| Owner | Keep primary |
|---|---|
| S02 request configuration/forms | HCON splitting/selector inheritance and request/form/config cases; existing S02 crosswalk controls exact 27/4 trigger-event split and 23 config owner list. |
| S03 extension/response host | Response `HX-Trigger` header/event dispatch and selected public `htmx.trigger` rows; S05 only supplies event grammar/lifecycle as a cross-reference. |
| S04 synchronization/abort | queue admission/replacement, request confirmation/timeout, literal abort listener and same-owner teardown; S05 force-while-request-held composes with S04 identity, without rewriting S04 ownership. |
| S05 trigger language/activation (proposed) | grammar, ordinary event delivery, hx-on, process/reprocess/force, trigger timers and native observer delivery assigned by this new slice plan. |
| S06 swap/styles | scroll/show-trigger consequences and swap/style/focus/settle semantics; handoff rows at `__issueRequest.js:374,391,408` and `:222,239` must keep exact primary owner distinction (scroll/show are S06; HX-Trigger remains S03). No blanket selector-engine transfer. |
| S07 morph | morph-specific behavior and reinitialization interactions only. |
| S08 navigation/history | boost/history/navigation and keepIndicators/scroll restoration actions; no general event parser transfer. |
| S09 API/default/security | public and internal API/type surfaces, initialization/API default and security behavior; 15 public and 15 internal inventories stay distinct. |
| S10 assembled validation | final assembled document/runtime validation and cross-family integration; not a substitute for each subsystem owner. |
| Arc03 trigger/timed/viewport historical records | They are prior-version provenance and carry no current Arc09 ownership or acceptance authority. S05’s current Arc09 plan owns the trigger/timer/viewport behavior and must define its own rows and evidence. |

The 23 configuration fields, 15 internal API fields and separate 15 public API list are named in the cited S02 review and S03 crosswalk; do not rederive or merge them into the 275 source-test denominator. Existing 128-path roster is lossless by the cited path roster and owner crosswalk; S05 should add only a precise evidence delta and preserve all non-S05 path owners/statuses.

## Handoff / gates / limits

Predecessor: S04 independent full acceptance and source lease release. Inputs: current S04 production component, exact pinned upstream, accepted S02/S03 owner crosswalks, Arc03 trigger plan/remaining original witness records, and root-controlled native fixture. First deliverable: one production trigger engine with parser/activation/ordinary process plus a native row set proving its core contract; keep timers/viewport and force tests in the same tranche because they exercise lifecycle state that the parser alone cannot validate. Gate source-focused Lykn checks and exact normal build before any live assets; native matrix is upstream ESM/classic then candidate ESM/classic with guarded real routes and retained raw/full records; final full repository gate once at exact frozen source/docs tree.

S05 starts with its own five-actual-return cap only after a separately authorized S05 slice opening; this does not change S04's used-return count or grant a reset within either slice. No reset within a slice on tranche, handoff, prompt, context or acceptance milestone. Root alone operates IAB. Evidence helpers/orchestration/fixtures remain Surface Lykn; no Python/JS/jq or mock/fake substrate. This draft does not authorize edits, server/browser activity, dispatch, scope expansion or status changes.
