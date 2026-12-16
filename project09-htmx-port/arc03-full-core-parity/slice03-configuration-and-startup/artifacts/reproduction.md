# S03 configuration and startup intake

## Entry, authority and exact source state

- Source home: `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core`, branch `codex/project09-arc03-core-parity-verified`, exact clean entry `388ce36794c6cf5127f8db61d6faa3ad1a717d96`. S02 was independently accepted at ad052137; CDC dispatched this slice from planning opening `0cc2b55a`.
- Role boundary: CC owns only S03 prompt paths and this slice's reproduction/closing artifacts. Root owns native CUA and exact Make gates. `/root/slice01_cdc/arc03_review` is independent reviewer. CDC owns plan/ledger/close. Whole-Arc03 Autonomous authority continues; no separate Operator pause.
- Tool/source pins: Lykn `/private/tmp/lykn-p09-a03-tools.eZbgXx/lykn`, SHA `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`; Deno 2.9.6 `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`; immutable upstream htmx commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`.
- S02 final accepted native/browser/package/gate history is retained in `../slice02-dom-queries-and-inheritance/artifacts/reproduction.md`, `artifacts/reviewer-report.md`, and `artifacts/root-ui-receipts.md`; the canonical accepted S02 close is `../slice02-dom-queries-and-inheritance/closing-report.md`. Only unchanged input/behavior may be retained and only with reviewer applicability.
- No S03 product source edit was made during this intake. All new authored observer/control/receipt logic remains Lykn. No Python execution is permitted; no temporary parity exception exists. No mocks/fake substrate, handwritten JavaScript/Node, generated edits, identity changes, or out-of-scope source work.

## Required reading completed

Read the complete S03 `cc-prompt.md`, `slice-plan.md`, and `ledger.md`; actual source `AGENTS.md`; the complete source `skills/lykn/SKILL.md`; Arc03 current execution/denominator/dependencies/closure sections; and source `docs/philosophy.md` principles 1–3 plus contributor implications. CDC clarified that prompt shorthand `guides/...` resolves to actual source `docs/guides/...`; this exact path was used.

Read guide sections: `docs/guides/09-anti-patterns.md` ID-31 and IDs-37–41; `docs/guides/04-values-references.md` IDs-01/02/07/08; `docs/guides/06-functions-closures.md` IDs-06/07/08/19; and `docs/guides/00-lykn-surface-forms.md` JS Interop and Kernel form passthrough. The upstream wildcard handler body contract explicitly requires narrowly guarded native `Function` construction; this authorized compatibility behavior is not permission for general authored JS helpers or evaluation elsewhere. Plain mutable object identity, exact shallow merge, cell/live-reference distinction, `bind`/`kernel:let` boundaries, and the explicit source-only/generated-output workflow govern the design.

At source388, read the complete 36-key config declaration; runtime `attr-value-with-policy`, `is-disabled`, `process-element`, `process`, `deinitialize-node`, `maybe-deinitialize-and-hash`, `cleanup-element`, `insert-nodes-before`, `trigger-event`, `request`, `get-swap-specification`, swap functions and initialization/bootstrap definitions; every `config` read in runtime; actual `mod.lykn`, `browser.lykn`, `cold-import_test.lykn`, package README and `lib/htmx/deno.json` plus workspace import manifest. The initial module uses ESM-only re-exports, cold import calls `process null`, and ordinary runtime sites currently close over a top-level `config` object.

At upstream `fa978b24`, read config defaults lines77–289, `mergeObjects`/`parseJSON` 803–821, deinitialization/cleanup 1647–1685, wildcard discovery 2798–2842, handler setup/normalization 2943–2999, process ordering 3041–3079, `maybeEval` 4019–4029, and ready/style/meta/bootstrap 5125–5212, including complete function boundaries. Read the full17 `test/attributes/hx-on-wildcard.js` declarations and the four `test/core/security.js` cases at173–213 plus `test/core/internals.js` metadata-absence case at212.

From Arc01 `case-index.tsv`, inspected exactly the22 relevant records: all17 wildcard rows at11,18,25,36,47,58,69,79,90,102,116,136,143,150,176,194,222; security rows173,180,188,201; internals row212. Read API contract catalog Config section lines68–89, which lists exact36 defaults. This is a frozen behavioral population, not22 successes.

## Source-grounded contract readback

The36 defaults are a plain mutable `htmx.config`; current upstream meta handling queries the first `meta[name=htmx-config]`, parses JSON with logging/null on malformed input, and truthy parsed values produce `Object.assign({}, old, parsed)` into a new shallow object. Missing/falsy/invalid values retain identity; untouched nested references are shared; unknown keys survive. Runtime policy reads the canonical current `htmx.config` so external whole-object replacement changes policy. Internal meta replacement must update the public field and the named Lykn export together; a later external replacement need not synchronize the named alias. No Proxy/accessor or deep copy is introduced.

Startup order is ready → metadata merge → indicator stylesheet policy/CSS with current classes and optional nonce → initial BODY process → BODY `htmx:load` on timer. ESM can begin at `interactive` before DCL, so the normal initial import still waits for DCL unless complete/DCL-started source evidence says initialization is late. A true late import at complete processes immediately. Initialization is idempotent. The current Lykn cold import cannot construct browser objects at module top level.

Wildcard work belongs in the actual process pipeline: hash/deinitialize discovery first, find/rebuild wildcard handlers on every process next, changed node initialization after. Upstream discovery tests only the four `hx-on:`/`data-hx-on:`/`hx-on-`/`data-hx-on-` prefixes, supports root itself plus descendants and DocumentFragment child roots, and does not count bare `hx-once` as an event-handler prefix. A discovered node is reset/rebuilt even when its init hash did not change. Request listener/hash ownership must remain distinct from wildcard listener ownership because current `process-element` replaces the processed record. Handler suffix normalization includes colon, dash, `htmx-`, `::`, and `--` forms. Each actual event listener lazily constructs/caches `Function('event', code)`, invokes it with `this` equal to its element and actual event, checks live `allowEval` before the inner disabled guard, and emits `htmx:evalDisallowedError` on denial. Deinit/cleanup removes owned wildcard listeners.

No S03 acceptance is inferred from config field presence or handler registration source alone. Real metadata/style/request policies, same-runtime exports, dynamic replacement, actual native/body behavior, and generated package consumers require their own witnesses. Full load/revealed trigger integration stays S04; public dispatch methods stay S09; responseHandling consumers S07; request indicator concurrency S06; history startup S08; actual SSE remains Arc04.

## Frozen config catalog and 22 assigned source records

The source catalog freezes36 values: history keys (3); swap defaults (3); indicator/request/added/settling/swapping classes and inclusion switch (6); eval/script/nonce controls (4); attributesToSettle/credentials/timeout (3); WebSocket defaults (2); disabled selector/scroll/focus (3); cache-buster/transitions/methods (3); self-request/title/boost-scroll (3); trigger cache and disableInheritance (2); responseHandling (1 array); OOB/history-restore/validation (3). Total36. Only fields whose consumers S03 actually implements are claimed as effective; other consumer policies remain named owners.

| Source record | S03 disposition/owner |
| --- | --- |
| hx-on-wildcard.js:11 basic click-only | Current S03 ordinary handler route. |
| :18 dashed name | Current shorthand normalization. |
| :25 configRequest parameter change | Current request integration; real POST body/response. |
| :36 dashed configRequest | Current shorthand route. |
| :47 `::` shorthand | Current shorthand route. |
| :58 `--` shorthand | Current shorthand route. |
| :69 event cancellation | Current handler / actual configRequest cancellation. |
| :79 data prefix | Current event discovery case. |
| :90 `this` element | Current function-call binding case. |
| :102 multiline object | Current event body data case; scalar receipt. |
| :116 multiple handlers + multiline | Current handler multiplicity case. |
| :136 `load` trigger | Registration source is current; trigger delivery is S04. |
| :143 `revealed` trigger | Registration source is current; trigger delivery is S04. |
| :150 deinitialize/replaced content | Current cleanup/rebuild path. |
| :176 allowEval false | Current denial/error/no-body case. |
| :194 innerHTML swapped handler | Current inserted content activation case. |
| :222 event-handler cleanup | Current explicit cleanup/reprocess case, without claiming public `htmx.trigger` API. |
| security.js:173 own static disable | Current own static guard. |
| security.js:180 ancestor static disable | Current ancestor guard. |
| security.js:188 own dynamic disable | Current native second-click guard after success. |
| security.js:201 ancestor dynamic disable | Current ancestor second-click guard after success. |
| internals.js:212 absent getMetaConfig result | Underlying absent-meta behavior is observed here; private method assertion remains S09. |

All22 records were inspected; this table allocates claims and owners, not results. The11 `config.js` responseHandling assertions remain S07. Full Arc03 denominator remains862 ordinary declarations plus one upstream skip across50 files; SSE28 stays separate.

## CDC-proven live-binding escape and starting point

CDC independently compiled/executed a bounded live-config-export scratch under `/private/tmp/lykn-p09-a03-config-bindings.ViVZJLqp`: `kernel:let` owner binding, `kernel:=` replacement, facade re-export and consumer old/new identity markers all passed with the pinned compiler/Deno. It emitted one retained unused-before warning. This proves only the narrow binding syntax/module route, not S03 metadata behavior or browser identity. Product must still inspect generated export and prove actual package/runtime use.

The exact388 source status was clean immediately before this intake and remains unmodified. The initial focused source reads show current runtime captures `config` at module initialization, meta merge/bootstrap and indicator stylesheet are absent, and wildcard handler discovery/body execution/ownership is absent. `mod.lykn` exports current runtime bindings; `browser.lykn` assigns `globalThis.htmx` only through its browser entry; no root ESM auto-global is intended. This is the implementation baseline, not a claim of successful S03 behavior.

## Implementation and native evidence (interim; not slice acceptance)

Iteration01 (`cc-prompt-iteration01.md`, planning commit73c72b9d) was read in full. It confirms the exact metadata-return correction, records that the source388 config declaration had11 keys (the36-key contract comes from upstream/catalog), and recommends an ordinary one-time `bind htmx` with only named `config` live-rebound. No iteration02 is issued in the canonical slice root.

The initial working candidate `1c6fd5e8a9b86c9b2eb4c81cea4a3aa63b5c7bdb` added all36 literal config defaults, runtime reads from canonical `htmx.config`, a cold-import serialized-default/mutable-object check, and metadata/style helpers. Pinned `lykn check`, `lykn build`, and focused cold-import test passed1/1, but the first build's generated `getMetaConfig()` did not return JSON: it compiled the tail `try` branch to `JSON.parse(...)`, catch logging, then a bare `return;`. Consequently present metadata was skipped. Reviewer/root identified this by inspecting actual generated output; this was not detected by the cold-import test or preliminary Make gate. The failed candidate and the retained green-but-insufficient result remain distinct.

A second early source expression `(kernel:= htmx (obj ...))` compiled to the emitted strict comparison `htmx === {...}`; cold import observed `htmx` as null and failed reading `.version`. Replacing it with a single ordinary `(bind htmx ...)` compiled to an initialized `const htmx` and restored focused cold import. Only named `config` uses sanctioned live binding assignment. During wildcard implementation, an attempted bare-binding `set! event-name` failed the pinned compiler (`set! requires a property path`); the source now computes normalized names immutably. Generated-code inspection also caught `root.querySelectorAll()` called with no selector in a guard; it is now a property read via `(get root "querySelectorAll")`. No generated JS was edited.

Scoped provisional source commit `da7f4c32306a099b8d60d873067401e994f98015` includes the captured-JSON return fix, all36 defaults, exact cold check, runtime config/style/meta logic, separate WeakMap wildcard ownership/teardown, Lykn native fixture and README. The generated runtime now returns its captured parse result; the actual `htmx` binding is initialized at module evaluation. Pinned Lykn `check`, real `build` and `dist`, and cold-import test1/1 passed. The fixture compiles emitted warnings about bindings used only through nested callbacks; no warning was suppressed. A real Deno IIFE from staged browser.js completed with the pinned `deno bundle --no-config --no-remote --platform browser --format iife` recipe (experimental warning preserved). Exact upstream input hash was d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717.

Root's first paired real-browser batch on `/case?mode=upstream&case=meta-truthy` and `/case?mode=esm&case=meta-truthy` completed two native clicks and independently read one real GET each. Both used `HX-Target: swap-target`; the original target node was replaced. Both receipts showed the first meta element's truthy config won over the second, a new plain config object, old config still `innerHTML`, new config `outerHTML`, retained nested defaults, unknown key17, and exactly one stylesheet with the custom classes and nonce `arc03-nonce`. ESM's named config matched the public config before and after internal meta merge; upstream has no named-module result. This is bounded CS01/CS03 behavior evidence, not the full acceptance population. Served runtime `d849eb581378f7d4f1c7e77d9ba10f143c72ae2d76db0e83372116a587ac806d`, mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, classic IIFE `ec9a666318c67f135f1be73d68307849ad43e40156f441c670529607f5d003c7`, observer `fca57eb344bedc1d99d33000bebe3cc7f445ab1b5613aa91e168de8d3bead984`, and driver ESM `fb248c3e8275063d053b042b0abd6906a12e31bf5fdcf093e5ca936ac61d2817` matched the frozen server bytes. Counts were freshly zero before the batch.

The follow-up source/fixture commit is `4460a978b7eb1d472d041ef0f451706410ddbcaa`. Its actual paired native external-config route performed four real clicks across upstream/ESM, with direct one-request reads for every request key. In each mode, first GET updated the existing target by innerHTML and preserved its identity; after its completion the Lykn driver replaced the public `htmx.config` object with `defaultSwapStyle: outerHTML`, exposed a second native control, and second GET replaced the target node and showed `updated-external-second`. The ESM named binding became stale only after the external whole-object assignment; upstream module-binding status is not applicable. The same frozen batch's late import route imported the actual package after `window.load` at readyState complete, then a native click made one bodyless GET to target `run-response`; event receipt ordered DCL, `window.load`, BODY `htmx:load`, then response processing. Root released the frozen server after capturing exact HTTP counts/asset identities. This establishes the explicit external-replacement and S01 late-import rows only for those exercised routes.

Current runtime/test source had not changed after `da7f`; `4460` changes only the Lykn fixture. External replacement, late route, falsy/malformed meta, style-off, the separate wildcard alias/eval/disable/cleanup cases, dual ESM identity, and the broader config consumer policies remain pending their own native receipts and review. No CS criterion or full-core denominator is accepted by this interim record.

## Additional frozen configuration and wildcard batches (interim)

Source candidate `5866839126135d470eb7da63a608130cbf332055` adds explicit `meta-zero`, `meta-empty`, `styles-non-false`, and absent-meta routes to the existing Lykn fixture. Its source compile emitted the retained nested-callback unused-binding warnings and exited0; a fresh owned loopback server on127.0.0.1:8116 preflighted `/health`, page, `/upstream.js`, `/pkg/htmx/{runtime,mod,classic}.js` at200, with a fresh `/counts?mode=upstream&case=meta-zero` value of0. Product bytes were unchanged from da7 (runtime d849eb58…, mod89b8ed50…, true IIFE ec9a6663…, upstream d6fdc75f…). Root stopped/released the exact fixture after the browser batch.

Root’s frozen586 batch paired upstream/ESM for16 fresh route keys. It recorded16 initial zero counts and16 one-GET results, each with `HX-Target: swap-target`: zero/false/null/malformed metadata retained config identity and one stylesheet; `{}` made a new plain config while default CSS remained; explicit `includeIndicatorStyles:false` omitted the stylesheet; numeric0 still inserted the default stylesheet; custom configuration inserted one stylesheet with the custom class and nonce. Malformed JSON logged one runtime `SyntaxError` per mode, did not emit eval denial, and normal request/swap continued. This is native evidence only for the listed routes.

Source candidate `d257c9e0a4b12be56a62ee17397d560ed918018a` added the first dual-entry identity page, inserted-content routes, absent metadata, and scalar receipt fields. Its source fixture compile succeeded. A fresh server session63030 on8116 served actual mod/browser/upstream/observer/drivers and root directly preflighted the dual driver/page and zero dual counter. Root’s frozen batch contained31 native clicks across27 route keys; fresh key counts were0, final25 keys had one request and two cancellation keys remained0. All five config-request parameter encodings delivered `foo=bar`; both cancellation controls had no swap/request; `this` identity, multi-line object booleans, multiple event handlers, eval denial exactly once with no handler body, and ordinary GET success matched. Root reported dual API/config identity comparisons true and startup captures at interactive, one BODY load, metadata replacement and a real GET. The dual style projection was missing because of an observer key mismatch, and the root-only ESM no-global assertion was not yet projected on those bytes.

The d257 inserted-content witnesses were partial: `wildcard-innerHTML` did a real request and a native click on inserted `#bar`, but `bar` was not yet projected as strict true and the pre-swap `#foo` click was absent. `wildcard-cleanup` inserted a real `#foo` and one native click produced tempCount1 after one request; two replacements were not yet covered. `wildcard-dash` was not clicked because that no-request case did not reach Complete. These are retained as partial attempts, not passes for the stronger criteria.

## Frozen 74ab fixture candidate (browser verification pending)

Source candidate `74ab0828c58e6b0feb7678bb743fc5941559c501` is a scoped Lykn fixture/observer commit only; runtime/product source is unchanged. It fixes the dual style projection and separates ESM root-only global absence from dual API/config identity. It adds explicit strict `bar-is-true`, a pre-swap native `#foo` on the innerHTML route, a two-request/two-replacement cleanup route with a native click on each inserted `#foo`, static own/ancestor disable routes, success→disable→second-click dynamic own/ancestor routes, and a real open-ShadowRoot route that calls the actual package `process(root)` and observes events on the root. The pinned Lykn compiler successfully compiled server, observer, ESM/global/dual drivers to separate ignored `target/` paths; existing unused-callback warnings were retained. Root owns the fresh native run; no browser result is attributed to74ab yet.

## Iteration02: observer completion-arm repair (current native batch pending)

Read `cc-prompt-iteration02.md` in full at planning `9f10b041`. It preserves the exact failed fixture input `74ab0828c58e6b0feb7678bb743fc5941559c501`, records that no product defect is inferred, and requires the static/dynamic guard click arms to emit separate completion paths and project actual markers/counters. It also keeps unrun fragment discovery, stable reprocess/custom ownership, representative classic, and affected regressions open.

Root's 74ab packet was35 native clicks over21 keys. Thirteen fixture runs completed; eight own/ancestor static/dynamic guard actions reached the expected receiver count outcomes but did not show Complete or body markers. Root inspected the exact compiled observer and found the cleanup condition swallowed following `if` forms as extra conditional operands; the compiler omitted the security completion arms. Therefore the receiver counts alone do not establish handler suppression or the required dynamic state sequence. This failed receipt is separate from the source correction below.

Candidate `8fbb9b4e8217bed3c930ed03bc80e8aadc8c4d29` fixes the observer forms and adds the remaining native discriminators: stable reprocess twice; separate two-handler custom DOM events; two real innerHTML cleanup/replacement cycles with actual beforeCleanup traces; and static/dynamic own/ancestor disable routes. The pinned Lykn compiler completed server, observer, ESM, global and dual driver compilation to ignored outputs with unused nested-callback warnings retained. The generated observer inspection confirms independent cleanup, innerHTML, static own/ancestor, and dynamic own/ancestor branches and corresponding completion calls. Generated drivers contain the two explicit `htmx.process(button)` calls and two real `CustomEvent` dispatches for the custom-event route. No generated JS was edited.

The cleanup observer retains the actual old `#foo` Element across replacement and calls its native `HTMLElement.click()` method after it is detached. This is a programmatic DOM method call, explicitly not a root/CUA native click; its scalar receipt checks `oldWasConnected:false` and an unchanged `tempCount`. The guard cases remain real native clicks. The custom event route is likewise a disclosed programmatic `CustomEvent` control corresponding to upstream's `htmx.trigger` behavioral input; it does not claim the separate public trigger API.

Fresh owned server session61096 preflighted `/health`, upstream/ESM static/dynamic pages, stable-reprocess, custom-event, and classic-shadow at HTTP200. Eight own/ancestor guard counters (upstream and ESM) were each0 before browser actions. Frozen served fixture hashes: observer `2caf17f52b6dfc603c499721b17fff1768fa4ccd818cdf896a782f74171f8ddc`; ESM driver `4efebf7f3bff3c659f231b3523283f4666a0e9f5ad422449aeab43be97a8e8d5`; global driver `ac517773612328afedce7e80df1b6de2c3f8901599978fa5e5eabea60107577a`; compiled server `e94b6837a72e8877ec156dace03d3b6be5fa5ec43761ece03c3c3d27877cc487`. Unchanged product hashes: runtime `d849eb581378f7d4f1c7e77d9ba10f143c72ae2d76db0e83372116a587ac806d`; mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`; genuine browser IIFE `ec9a666318c67f135f1be73d68307849ad43e40156f441c670529607f5d003c7`; immutable upstream `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`. Root owns the pending browser matrix and must attribute the actual event, direct HTTP and body receipts separately.

## Final fragment and dynamic-count receipt

The attempted `85e` top-level fragment helper and `b2e` duplicate-binding run
remain distinct failed fixture attempts; neither is product evidence. Current
source candidate `57b91ad06525380c4a8bb2a841a5bc4360663f16` fixes only the
two dynamic fixture bindings and retains the normal BODY-load fragment order.
Root's fresh final batch contained six route/mode cases, ten actual native
clicks, and six independent direct receiver reads of count1:

- Upstream and ESM `wildcard-fragment`: each began with a real nodeType11
  `DocumentFragment` containing the action. Actual `beforeProcessNode` was
  observed once before append; the processed button was disconnected then and
  connected after append. No later process call rescued the case. The native
  click ran `window.foo = true`, made one real GET with `HX-Target:
  run-response`, and mutated the selected response.
- Upstream and ESM `security-dynamic-own` and `security-dynamic-ancestor`:
  each ran two native clicks. For every mode/case, first handler count was1
  immediately before adding `hx-disable` to the actual button or parent; the
  expected owner had `hx-disable` before the second click. Final handler count
  remained1, with exactly one GET targeting `swap-target` per case. The second
  click produced no extra request or handler increment.

The owned server used pinned Deno2.9.6 on127.0.0.1:8118 with scoped read and
loopback grants and fresh zero counts before root acted. It was stopped after
root released the bytes. The direct-served source/product hashes and preflight
are recorded above; exact UI event/body receipts are in the root-owned
`artifacts/root-ui-receipts.md`. Root's exact no-dist and canonical gates on
57b91 both passed: standalone `make test-suite` from absent dist (1,662 tests,
76 steps) and `make check` (same suite plus482 documentation tests and build/
lint), exit0, clean exact checkout. Logs are recorded in the root receipt.

## Iteration03: validate emitted browser-driver syntax

Read the complete preserved `cc-prompt-iteration03.md` at planning
`7591da3d`. It records the b2e duplicate-binding failure and narrow57b91 source
repair, requires real browser-target Deno bundling of both corrected driver
outputs, and preserves the denominator and future owners. No product/compiler
scope changed. CDC compiled the exact broken b2e global output in
`/private/tmp/lykn-p09-a03-driver-parse.VAcz8TzL` with the pinned CLI: Lykn
compile exited0 with its unused-search warning; bare Deno
`check --no-config --no-remote` exited0, while the actual browser-platform
bundle exited1 with `error: The symbol "driver" has already been declared` at
`failed-global.js:83:10`, corresponding to the source binding at75:10. Root's
separate in-app browser reported `SyntaxError: Identifier 'driver' has already
been declared` in both real driver modules. This shows the bare check did not
exercise the bundler/browser failure.

For corrected exact57b91 ESM and global fixture outputs, actual Deno browser
bundles exited0. ESM used
`deno bundle --no-config --no-remote --platform browser --format esm
--external=/pkg/htmx/mod.js --output <ignored-syntax-output> <actual-driver.js>`;
the global bundle used the same command and external flag (inert because it
has no imports). The external is the real browser-served package URL; no dependency or
generated input was substituted. This establishes emitted syntax and symbol
validity, while root's actual native clicks remain the behavior evidence.
