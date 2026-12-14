# S02 implementation intake and reproduction record

## Entry and ownership

- Active source: `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core`, branch `codex/project09-arc03-core-parity-verified`.
- Exact clean entry: `1539449b40084f9973a742a71a456ed20d790a6a`; source status was clean. CDC explicitly accepted S01 before this S02 implementation intake completed.
- Planning open set: this slice's `cc-prompt.md`, `slice-plan.md`, and `ledger.md`, at planning opening `d67b9908`. No iteration prompt exists at intake; an initial lookup for `cc-prompt-iteration01.md` returned ENOENT.
- Source oracle: upstream htmx `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`; pinned package/browser input remains the audited upstream tree. No S02 source edit had been made at intake.
- Tool pins: Lykn `/private/tmp/lykn-p09-a03-tools.eZbgXx/lykn` SHA `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`; Deno 2.9.6 `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
- Role boundary: CC owns only S02 source allowlist and this slice's artifacts; root owns native CUA and exact repository gates; `/root/slice01_cdc/arc03_review` is the distinct independent reviewer; CDC owns plans, ledgers, and closure.

## Required reading completed

- Read the issued S02 prompt, slice plan, ledger, parent Arc03 execution/denominator/boundaries, source `AGENTS.md`, source philosophy principles, Lykn skill, collaboration-framework Autonomous Mode rules, project-management wayfinder, and testing discipline/validation guidance.
- Lykn guidance sections read: anti-pattern IDs 37–41; core idioms IDs 01–03; values/references ID 02; functions/closures IDs 06–08; testing guidance for actual tests, assertions, and repository validation. The implementation uses ordinary Lykn source and the real existing build/test/browser substrate; no mock or second query engine is acceptance evidence.
- At exact153, read the complete `attr-value`, `closest-attr`, owner helper, `select-target`, `action-info`, public process boundary, and actual request/select/swap consumers. Rechecked all caller sites with `rg` in `lib/htmx`.
- At upstream `fa978b24`, read the required raw/value attribute functions; parent/root/closest and inheritance/disinherit functions; selector normalization, extended query splitting and dispatch, forward/backward scans, attribute-target lookup, `this` owner and target resolution; swap-spec parsing; response select resolution and the truthy select branch. These are bounded to the named source functions and their direct dependencies, not unrelated response/history code.

## Frozen case population and readback

The assigned lexical population is 27 upstream declarations, not 27 passes: all 17 `test/attributes/hx-target.js` cases (lines 11, 20, 29, 38, 47, 56, 67, 78, 87, 96, 104, 113, 132, 151, 170, 189, 208), all 5 `hx-inherit.js` declarations (13, 25, 39, 53, 67), and the first 5 `hx-disinherit.js` declarations (11, 24, 38, 56, 72). Each assigned body and its assertion meaning was read. The later disinherit declaration at84 requires parent keyup/child click and belongs to current S04; declarations100/117/131 exercise boost and belong to S08. S01 CSS-parent `hx-target` case20 is specifically carried into this slice.

Contract readback:

1. Raw `hx-*`/`data-hx-*` value and raw presence remain distinct. Inherited lookup uses truthiness; `this` ownership uses a non-null value. Local own values bypass ancestor policies. `disableInheritance` defaults false and checks each ancestor's own `hx-inherit` list before considering its value; an ineligible ancestor is skipped. Otherwise `hx-disinherit` returns literal `unset` and stops higher lookup. Lists split on literal spaces.
2. Extended query helpers preserve source behavior: commas split only outside `<.../>`; wrapper selectors normalize as upstream; special results are accumulated before appended CSS results; CSS results retain native order; no additional sorting or deduplication is introduced. Closest/find/next/previous and aliases, local root, composed `global`, host, body/document/window, and native selector errors retain their source distinctions.
3. Query target selection and inherited configuration are separate. Shadow-local lookup stays within the local root, `global ` uses the composed document, `host` returns the host Element, and inherited attribute lookup stops at the ShadowRoot. No host attribute leaks into the shadow subtree.
4. Actual request/swap consumers must use the shared policy. Swap parsing intentionally chooses truthy override/inherited values before trimming; a shadow-boundary `false` must not reach `.trim()`. Response selection treats false/null/undefined/empty as no selector and preserves `selectOverride = "unset"`. Missing target selectors retain targetError and zero-request behavior.
5. Evidence is required through the public process/request/swap path: target CSS parent, wrappers and extended selectors, untouched competitors, all first-five disinherit and all-five inherit effects, two-level local precedence/unset, late ancestor mutation without reprocessing, and actual open-shadow local/global/host native targets. Generic root/document/window returns are source contracts, not permission to swap into non-Elements for private helper tests.

Remaining explicit owners are preserved: disinherit case84 S04; boost cases S08; complete configuration/meta/styles, trigger language, wildcard evaluation, full shadow event semantics and other unassigned Arc03 behavior remain with their named later slices. No public test-only exports or unrelated product feature scope is authorized.

## Evidence status at intake

No S02 runtime, fixture, package, browser, or gate result is claimed in this intake record. Root's S01 exact gates and native receipts remain attributed to S01/153 and do not prove S02 behavior. The S02 initial source worktree was clean before implementation. Future native actions, served bytes, counters, commands, warnings, and failures will be appended with their exact source SHA and reviewer applicability; generated output remains under ignored `target/` only.

## Preserved early compiler-output failure

During the first S02 build/bundle attempt, the Lykn source used a reset value containing an inline `if` while returning either the current Element or `undefined`. `lykn build` and `lykn dist` exited 0, but the real pinned Deno bundle of the generated package exited 1 (`deno bundle --no-config --no-remote --format iife --platform browser ...`). Deno reported `SyntaxError: Expression expected` at generated `runtime.js:112:22`:

```js
result.value = if (current.value instanceof Element) {
```

This was an observed generated-output failure, not accepted behavior and not a hand edit. The source was repaired as an ordinary Lykn `if` with branch-specific `reset!` statements. The compiler is the frozen assigned SHA above; this bounded compiler-output candidate is preserved for later Arc03 compiler triage if independent review confirms it is not a source misuse. No compiler or generated file was edited.

## Early native query group — fd1e256

Root ran the frozen bytes for fd1e256 on actual upstream and ESM pages (six case names, twelve native actions) and released the fixture afterward. Direct loopback preflight preceded browser use: health/page/mod/runtime/classic/upstream all HTTP 200; upstream served SHA was the pinned `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`; generated `mod.js` SHA `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, `runtime.js` SHA `adffe3ab13df638f32f5574d07961aee5c8b2399377b80607fb4e5824b659914`, genuine bundled classic SHA `09d60ff1bda1e6d4c13e2775ee2e7bc9e2c2442f86900767ff48e7e2b806a605`, observer SHA `97f4614fc4477e9436773be53d40deae438127dd64eaf0cc7c37e3d5b1465ca4`, server SHA `5b93c14ceb00761cb19ba07e8dc2dbbd15652133d7a532a3eeb2140cd5768003`. All were actual HTTP bytes and local-file hashes matched. Fixture PID7296 listened on loopback port8116 under the narrow read/net grant.

For upstream/ESM pairs, `query-order` selected `section-target` despite `#css-first` appearing earlier in the selector/document order, leaving the external CSS node unchanged. `query-closest` selected a DIV, `query-next` selected `swap-target`, and `query-previous` selected `previous-target`; actual request/DOM receipts matched. `window-target` correctly yielded targetError and no request. In this first fixture, `query-find` yielded targetError/no request in both implementations because the action was a button with no descendant matching the `find` selector. This is preserved only as a negative route result, not evidence for the upstream positive `find` declaration. Root's direct actual counts corroborate the positive and zero groups; the root receipt owns exact action-level values.

Root noted the fixture mismatch and CDC clarified to keep the no-descendant negative as `query-find-miss`, then add an upstream-shaped positive: the request source itself is a DIV with two matching descendant SPANs, so `find <span/>` selects the first while the second remains unchanged. The repaired candidate uses those distinct case keys and assertions. The fd1e256 native report is retained as historical evidence; query-find's assigned positive row remains open until the repaired case is clicked.

## Early parent-boundary source corrections

The initial inline-reset Lykn fragment (reconstructed from the reviewed pre-repair working diff) was:

```lykn
(reset! result
  (if (instanceof (express current) Element)
    (express current)
    (get globalThis "undefined")))
```

Its generated excerpt and Deno parser error are recorded above. The source correction uses separate `if` branches with one `reset!` each; no generated bytes were edited. The original bundle command exited 1 with Deno's `Expression expected` at `target/lykn/dist/htmx/runtime.js:112:22`; the branch-specific source form later bundled successfully with the pinned Deno, which warned that `deno bundle` is experimental.

A fresh fd1e source review raised the shadow-boundary termination condition: upstream `getClosestMatch` stops on any falsy node, whereas the initial Lykn loops tested strict non-null. CDC's subsequent source audit confirmed `parent-elt` returns the native `parentElement` when there is no ShadowRoot parent, and no crashing native ShadowRoot case was established. Both ancestor loops now stop on falsy nodes while retaining the last raw candidate value (including `false`), aligning with upstream's loop condition. This is a source-alignment correction, not a reproduced runtime failure; S02 ShadowRoot browser evidence is still required before claiming the boundary row.

## Iteration01 intake and repaired find proof

Read the complete issued `cc-prompt-iteration01.md` at planning commit `0785c53c`. It preserves the initial negative route, specifies the required request-element descendant shape, retracts the unproved ShadowRoot crash inference, and requests the exact or explicitly reconstructed old inline-if source form. The reconstruction and retraction are now recorded above.

Root ran the frozen `2ebc3d2142d8392e8185349dd968f19437907818` bytes after direct HTTP preflight, then released them. Four real native actions (upstream/ESM pairs for `query-find` and `query-find-miss`) and four independent count reads matched their scoped outcomes. Positive `query-find` used an actual DIV request source with two child spans: one bodyless GET, HX-Target `find-target`, afterSwap selected mutation, and `find-competitor` remained unchanged. `query-find-miss` remained a BUTTON with no descendant match: targetError selector `find <span/>`, no afterSwap, and count zero. This makes the wrapped positive and negative assertions separately attributable; plain selector and remaining target rows are still open.

## Inheritance/disinherit native group — 1c3aaea6

Root ran the frozen 1c3aaea63fd488da95505192a02602e43274a0b4 bytes on real upstream and ESM pages, then released the fixture. Twenty-two native clicks covered upstream/ESM pairs for `inherit-default`, `inherit-disabled`, `inherit-all`, `inherit-named`, `inherit-bad-name`, `inherit-multiple`, `disinherit-baseline`, `disinherit-single`, `disinherit-multiple`, `disinherit-all`, and `disinherit-own`; independent direct HTTP reads confirmed one GET for every action. Root reports all outcomes matched the fixture's expected source-derived target/select/swap effect. With inherited selection, only `#choice` survives and `#unselected` is absent. Where selection is disinherited, full response includes both. The `inherit-multiple` outer case removed the original `#swap-target`; root distinguished target identity from the outer `#fixture-main`. The `disinherit-own` local target/select/swap remained active despite own `hx-disinherit="*"`.

The candidate was built and staged through the pinned CLI; all five Lykn `check` commands for runtime, server, observer, ESM driver and global driver exited0. Genuine Deno IIFE bundling succeeded, with Deno's experimental-bundler warning retained. Direct HTTP preflight returned200 for health, inheritance pages, counts, upstream, runtime, mod and classic; the initial request count was0 and served hashes matched local bytes. Runtime SHA `bca9d9dfb1b34e3609916e7a50df83e10a78f8df7d71d1136182077913ecbf56`; mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`; classic `855226ff88779e610485648cd9a384ca8ba9974bdbeefd6d089adfedb0eb9b27`; observer `bdc916851d1fa057d29f61c87ae8887514ca96a61debec5193515b6a6a799fc2`; server `437b159d73d3c322a5aafa4ee0ef3d6140551a46816f26bedbcf7e2c6fad066a`; pinned upstream `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`. Root owns exact per-action receipts; the aggregate here is not a claim that all assigned query, shadow, or 27 declaration obligations are complete.

## Independent compiler-candidate scratch — reviewer attribution

The independent reviewer ran a bounded pure-Lykn scratch assessment in `/private/tmp/lykn-p09-a03-review-s02-fd1e`, not in the product source or generated package. The reconstructed `compiler-candidate.lykn` compiled with the exact pinned Lykn CLI (exit0), then pinned Deno `check` failed with `SyntaxError` at emitted `compiler-candidate.js:3:16` for the inline-`if` value context. The corresponding `compiler-if-value` control compiled and Deno-checked with exit0. This independently reproduces the compiler-output candidate under the precise pure expression form, but the original working expression remains labeled reconstructed; it is a narrow compiler follow-up, not an S02 source blocker or permission to edit compiler code. Reviewer owns scratch files and exact report; no scratch artifact is copied into this repository.

## Parent, next/previous competitors, and exact source-shaped inheritance — 0b02925c / 268508ba / ed5888b9

The frozen `0b02925c697febde04533ad1cc0bb45b56187764` fixture-only candidate added the actual direct-parent target and same-selector competitors before/after next/previous selections. Root ran upstream and ESM for all seven routes: 14 native clicks and 14 independent receiver reads. Every route produced one GET. The button's own `hx-target="#target-parent"` selected its actual containing DIV; unrelated `#swap-target` stayed unchanged. `next`, `next <div/>`, and `next div` chose only the selected next DIV, preserving both same-type neighbors. The corresponding previous forms chose only the immediate previous DIV while preserving both same-type competitors and the separate swap target. The browser-used observer hash was `a5f97c0303f54044ee69fff0e954faf5c36caa3ded06f918c91b0de7e8ef806c`; server `3b21815565884dbcc9f9fe17010fc69ac35e2bdb6de2300c2703c2a1378f3381`. The independently fetched observer HTTP hash `6733a26b03b0bf234c50a2438a94abeefa77f7f055ff45b57c86b64b43ea03a8` matched the compiled file.

The combined candidate `268508ba95b5eaaa7cbbd763fa9c14b125a63d4a` added separate upstream-shaped cases for the first five disinherit declarations, two-level inherited/local precedence, explicit unset, and an ancestor-target change after startup with no `process` call. It also used one actual classic IIFE case. Root preflighted fresh counters at zero and directly fetched product/upstream assets over loopback; runtime `bca9d9dfb1b34e3609916e7a50df83e10a78f8df7d71d1136182077913ecbf56`, mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, classic IIFE `855226ff88779e610485648cd9a384ca8ba9974bdbeefd6d089adfedb0eb9b27`, and upstream `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717` matched local files. The candidate's compiled server SHA was `57db0fd3da1f528223115ab33cf21d2ceef1c50e430b40ff8f2c8b38eef56090`; observer `4734662bbb298df3ee0352dd9ce164876a56ef279419ce4658764e03dd02849d`; ESM driver `6c412350f4d96f57aa0c91ae87af9d3e15d74632f66125b099e404522caa6e99`; global driver `9e7d8bcc06c485a8ce2481cadea856d987abdd22d54ec3e498738b6d0856ce03`. All four Lykn fixtures passed pinned `lykn check`; pinned source compilation succeeded with unused-binding warnings retained. Root's native packet produced the following actual outcomes:

| Route | Root observation in the frozen browser packet |
| --- | --- |
| `source-disinherit-baseline` | One GET targeting `cta`; selected `snowflake` replaced `cta`. |
| `source-disinherit-single` | One GET targeting `cta`; full `unique` response inserted before the surviving `cta`; `snowflake` is nested in `unique`. |
| `source-disinherit-multiple` | One GET targeting `cta`; `cta` survives and contains full `unique` response with nested `snowflake`. |
| `source-disinherit-all` | One GET targeting the action button; the full `unique`/`snowflake` response is nested there. |
| `two-level-inherited` | One GET selected `inner-target`; outer target remains initial. |
| `local-override` | One GET selected the button's own `local-target`; both ancestor targets remain initial. |
| `unset-target` | One GET used the action itself after inherited `hx-target` was disinherited; `swap-target` remains initial. |
| `late-target-mutation` | One GET after window load; the driver changed the ancestor's target attribute without reprocessing, and only `new-target` mutated. |
| `source-disinherit-multiple` in classic IIFE mode | The representative real classic bundle route executed the same native request and DOM behavior. |

The first `disinherit-own` observation on `268508ba` is retained as a fixture failure, not a product pass: the intended route received one GET with `HX-Target: container`, but an earlier duplicate `disinherit-own` response match returned the older generic `#choice` response. The browser consequently removed `#container` without inserting `#snowflake`. Root separately read both direct counters. The narrow Lykn fixture correction removed the stale duplicate response arm and was committed as `ed5888b95406f6746b9c88750b6f0f8221f7088b`. Corrected compiled server SHA is `188d6cc0b700c2d2604dcc65640dda4a72b27fcda41275cb3d0fc9a3614b19a`; observer and product/upstream bytes were unchanged. A fresh server/session with both mode counters at zero served matching runtime/mod/classic/upstream HTTP hashes. Root repeated only the affected upstream and ESM actions: both made one actual GET with `HX-Target: container`; pre-click button children were `container`; afterward the button remained and its only child was `snowflake` with `Hello world`, with neither `container` nor `unique` present. This closes the fixture discrepancy while preserving the failed attempt.

I stopped the owned loopback fixture after root's explicit release; port8116 had no listener afterward. At the time of this record, root's exact standalone and canonical gates on `ed5888b9` and independent source review were still in progress.

## Iteration02: exact disinherit topology and stop-vs-skip unset

Read the full issued `cc-prompt-iteration02.md` committed at planning `90a40bf5`. It preserved two specific evidence boundaries: the first five `hx-disinherit` source topologies had not all been observed, and action-self targeting from the earlier `unset-target` route did not distinguish literal `unset` from skipping the disinheriting ancestor. The earlier `268508ba` duplicate-response failure and `ed5888b9` successful own-target pair are retained above.

Root's `268508ba` batch observed the four source-shaped baseline/single/multiple/all routes in upstream and ESM, with one GET per action and the expected selected/full-response placement. The representative classic route also passed. The own route initially failed because a duplicate `disinherit-own` response match selected the stale generic response; this is corrected only in the fixture at `ed5888b9`, whose fresh pair passed. The first-five source-case denominator remains five, not a count of clicks.

The weak `unset-target` evidence on `ed5888b9` showed an action-self swap and unchanged `#swap-target`, but there was no higher target to distinguish stopping from skipping. The final fixture correction `388ce36794c6cf5127f8db61d6faa3ad1a717d96` adds a farther `<section hx-target="#outer-target">`, keeps the nearer `<main hx-target="#swap-target" hx-disinherit="hx-target">`, and exposes both target elements as separate unchanged competitors. On fresh upstream and ESM pages, both counters were zero before click. Root's two native clicks each produced one GET; pre-click source inspection confirmed the button had no own target, the main carried the nearer target plus disinherit, and the section carried the farther target. Both modes targeted `run-response`; the action received the response while `outer-target` and `swap-target` remained unchanged. This pair distinguishes unset-stop from skip-and-continue behavior.

For `388ce367`, focused Lykn checks for server/observer passed; pinned compilation succeeded with existing unused-binding warnings. Compiled server SHA is `2c9aa02a84c6fd24d08cc15abf4fb3f6da941b5de81d33a1358e0f105ab4515f`; observer remains `4734662bbb298df3ee0352dd9ce164876a56ef279419ce4658764e03dd02849d`. Fresh `/health` and both `/counts` routes were read through real loopback HTTP; all returned expected success/count zero before CUA. Served runtime, mod, upstream hashes matched local bytes. I stopped the owned fixture after root's explicit release and confirmed port8116 had no listener. Product/runtime/package sources did not change in this refinement; only the authorized Lykn server fixture changed.
