# Independent Slice01 review

## Review identity and state

- Reviewer: `/root/slice01_cdc/arc02_review`, explicitly dispatched Luna 6/high, independent of the Luna 6/high implementer and Sol 6.1/high CDC.
- Scope: `slice01-native-get-response`, source worktree `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc02-core`, branch `codex/project09-arc02-core-request-swap`, exact candidate commit `98c32e61800b6ae33f75bafeeebb48b41201bc9f`.
- Source worktree status at handoff: clean at that exact commit. I made no source, source-index, ledger, or other planning edits. The independent package build was performed from a `git archive` snapshot of the exact commit under `/private/tmp/lykn-p09-s01-review-98c32e6`; all generated output stayed there.
- Contract: owning Arc02 `arc-plan.md`, Slice01 `slice-plan.md` and `ledger.md`, initial `cc-prompt.md`, `iteration-01-prompt.md`, and `artifacts/reproduction.md` were read in full. The designated upstream is `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`; the initial browser attempt failure and second replay pass are retained as separate records.
- Verdict: **acceptance pending**. Exact-commit build/package evidence below is reproduced. The source contains one confirmed blocker against the promised automatic browser initialization. CDC commissioned repair of that defect and response-detail gaps and requested a rerun after refreeze. Native anchor/form cancellation, default settlement/classes, and changed/removed activation still need the requested real-browser receipts before their rows can close. The canonical `make check` belongs to the root and was not rerun by this reviewer.

## Blocking finding on 98c32e6

**High / blocking — a browser import after parsing never activates the document.** In source commit `98c32e6`, `lib/htmx/runtime.lykn:246–258`, `initialize` sets `initialized` and only calls `process(document.body)` inside the `document.readyState === "loading"` branch. There is no `else` branch for `interactive` or `complete`. Consequently importing `@lykn/htmx` after `DOMContentLoaded` leaves existing `hx-get` elements inactive until a caller manually calls `process`.

This conflicts with the Slice01 promise that ESM/browser import automatically initializes, and the normal-use documentation in `lib/htmx/README.md`. The compiled counterpart was inspected at `target/lykn/build/htmx/runtime.js:240–253` and has the same omission. The root-owned browser receipt does not cover this condition: committed `test/fixtures/htmx-browser/candidate-esm.lykn:1–4` explicitly calls `htmx:process(document:body)` twice, which masks whether import performed activation. CDC accepted this finding and commissioned an explicit non-loading-ready-state branch plus a real Lykn late-import fixture.

## Additional source-contract deltas being corrected

CDC confirmed these are in-scope details for the selected response event path and commissioned a narrow repair:

- `lib/htmx/runtime.lykn:175–180` stores absolute `xhr.responseURL` in `pathInfo.responsePath`; pinned upstream `getPathFromResponse` returns `URL.pathname + URL.search` (`fa978…:4081–4090`).
- Pinned `responseInfo` contains `etc`, `boosted`, `select` and `pathInfo.anchor` in addition to `xhr`, `target`, `requestConfig`, and path fields (`fa978…:4604–4618`). Candidate `beforeOnLoad` details omit `etc` and `boosted`; candidate `beforeSwap` constructs a separate object at `runtime.lykn:192–204` and omits top-level `select`, `etc`, `boosted`, and `pathInfo.anchor`. Pinned `beforeSwap` details merge the response info into the mutable detail (`fa978…:4921–4930`). Correction: the initial report inferred `boosted=false` for an ordinary click, but that was incorrect. Upstream leaves the `boosted` field present with value `undefined` for this route; see the exact-source and final-candidate evidence below.
- The candidate `requestConfig` is currently only `{withCredentials:false, timeout:0}` (`runtime.lykn:158–161`). Pinned request config carries the real request path/verb/headers/target/trigger/FormData and related values (`fa978…:4522–4539`). CDC accepted this as an explicit Slice01 partial; Slice02 owns request construction and full `requestConfig`/`configRequest` behavior under RQ03. Do not mark Arc07 HC-03–05 complete from this Slice01 pass.

No other source behavior mismatch was confirmed in the selected click→GET→200→selected innerHTML route. This statement is limited to the files and behavior actually reviewed; it is not a full-core parity claim.

## Reproduced checks at 98c32e6

The exact pinned tool identities matched the intake record:

- `lykn --version`: `lykn 0.6.0`; executable SHA-256 `a925ff8b51e11e9d25a47af216f7f082d2941c9d16d6e84a0541cef8dfd749eb`.
- Deno executable SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71` (2.9.6).

Executed in `/private/tmp/lykn-p09-s01-review-98c32e6`:

- `lykn build` — exit 0; `@lykn/lang`, `@lykn/browser`, `@lykn/testing`, and `@lykn/htmx` built.
- `lykn dist` — exit 0; the same four workspace packages staged.
- `lykn lint lib/htmx test/htmx test/fixtures/htmx-browser` — exit 0, no findings across 7 files.
- `PATH="/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH" lykn test test/htmx/cold-import_test.lykn` — exit 0, 1 passed / 0 failed. The real staged `mod.js` loads safely without `document`, default/named runtime identity matches, `defaultSettleDelay` is 20, and `process(null)` is safe.
- Lykn compilation of `test/fixtures/htmx-browser/candidate-esm.lykn` and `observer.lykn` — both exit 0. Their output hashes match the root receipt exactly: candidate ESM driver `ecc5ebffef86af8566e635dfb520675fb9d1e50426fef8d0b9607540e5716938`; observer `d5aea2a583c42b4cdebf5ce29cf23d295a0110ac92aaf004010cf7399960ffb1`.
- `deno bundle --no-config --no-remote --format iife --platform browser -o target/lykn/dist/htmx/classic.js target/lykn/dist/htmx/browser.js` — exit 0, bundled 2 modules; Deno emitted its experimental-bundler warning. Generated classic IIFE hash is `48b0a92f3ac4566bb4c3626311e6abfb72c1f45d79d423704198a9a1f0ca48cb`, matching the root browser receipt. Inspection found an IIFE, `globalThis.htmx = htmx`, and no ESM imports/exports.
- `deno info --json --no-config target/lykn/dist/htmx/mod.js` — two actual staged modules, `mod.js` and `runtime.js`; redirects and npm packages empty.
- A fresh consumer copied the actual staged package into a Deno workspace member, then compiled and ran Lykn source importing the package by `@lykn/htmx` through its generated package-name export. Exit 0; default/named identity, `defaultSettleDelay=20`, and `process(null)` passed without browser globals. `deno info --json` on this compiled consumer resolved its own entry plus staged `mod.js`/`runtime.js`; redirects and npm packages were empty.
- A separate no-import Lykn consumer compiled and inspected with `deno info --json` resolved only its own single module. It introduced no stdlib or npm modules.

The staged package file listing was `.build-stamp`, `LICENSE`, `README.md`, `browser.d.ts`, `browser.js`, `deno.json`, `mod.d.ts`, `mod.js`, `package.json`, `runtime.d.ts`, and `runtime.js`. The generated Deno export is `./mod.js`; generated npm exports `.` to `./mod.js`. `mod.d.ts`, `runtime.d.ts`, and `browser.d.ts` are forwarding shims (`export * from "./*.js"`), not evidence of useful typed API signatures. The README does not claim published types, and no such claim is accepted here. The generated `package.json` file list also does not include `.d.ts` files; publication/typing acceptance remains outside Slice01.

The htmx Zero-Clause BSD notice in the source package `UPSTREAM.md` and root `README.md` matches the pinned upstream `LICENSE` text verbatim. The staged root README retains the notice because staging copies the repository README. The stage's Apache-2.0 `LICENSE` and package metadata are inherited repository defaults; this review makes no new licensing determination. There is no `./sse` export or SSE runtime in the staged manifest or core graph.

Independently reproduced product bytes match the root's served hashes: staged `mod.js` `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`; `runtime.js` `df02c09738a811c459f78d9825cf85769611672730b61213173bdeb5bd8b8193`; `browser.js` `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`; generated `classic.js` `48b0a92f3ac4566bb4c3626311e6abfb72c1f45d79d423704198a9a1f0ca48cb`. The root receipt's candidate ESM driver and observer hashes were independently recompiled as above.

## Browser evidence and remaining limits

The in-app browser was operated by the root as assigned; I did not claim independent CUA execution. I reconciled its retained records and consumed asset hashes against my independently produced bytes:

- Root attempt 01 is a retained **failed parity** attempt: lifecycle events were dispatched from `fragment-selected` rather than `swap-target`.
- Root attempt 02 is a fresh **passing six-case receipt** for upstream, staged ESM/data alias plus duplicate `process`, and generated classic, each with positive mutation and canceled `beforeSwap`. The record reports one real GET per case, real XHR identity, selected/sibling/decoy projection, mutable/canceled detail outcomes, target/event identity, and exact consumed hashes. I did not re-run this UI matrix because the root owns CUA interaction.
- Neither retained batch witnesses automatic initialization after DOMContentLoaded; ESM driver explicitly calls `process` twice. The root is arranging a parsed-markup, post-DOMContentLoaded import case with no explicit `process`.
- Neither batch witnesses the default 20 ms settle/class interval; both use `swap:0ms settle:0ms`. They also only witness a bare non-form button, not the promised navigable-anchor and form-submitter cancellations, and duplicate unchanged processing rather than changed/removed `hx-get`. CDC requested these real-browser observations in the repaired fixture/browser pass.

The scoped package/browser build, bundle, consumer and graph checks above do not establish the root-owned canonical `make check`; it was not executed by this reviewer. Root reported that exact committed-candidate gate separately, and that evidence must be read back for the final repaired commit. This 98c32e6 report therefore remains pending and must not be carried forward as acceptance of a different SHA. Re-review the repaired candidate at its exact freeze, reproduce affected package/build/consumer/browser gates, retain this original finding history, and rerun the relevant checks for any changed behavior.

## Row walk for 98c32e6

| Row | Reviewer disposition | Evidence and remaining condition |
| --- | --- | --- |
| NG-01 | **Open / blocked on S01 initialization defect** | Exact package root, default/named exports, cold no-DOM import, generated manifest and classic IIFE were independently exercised. Automatic activation after DOMContentLoaded is absent at `runtime.lykn:246–258`; the ESM fixture's manual `process` calls mask it. Re-run repaired late-import case. |
| NG-02 | **Open / partially evidenced** | Root observed exactly one real bare-button GET in each six-case route, including data alias and duplicate unchanged processing; fixture/observer bytes independently recompiled to recorded hashes. The root owns UI so these receipts are attributed to root, not claimed as my CUA reproduction. Navigable anchor and form-submitter cancellation and changed/removed activation have no retained browser proof yet. The static click predicate looks source-consistent for tested conditions. |
| NG-03 | **Open / partially evidenced** | Root's second batch records positive response mutation and fresh `beforeSwap` cancellation with correct DOM/event projections for zero-delay cases; original first mismatch remains separately retained. My code review confirmed the selected 200 path. The responsePath normalization and merged response-detail field deltas are commissioned corrections. Default 20 ms settlement/classes are not evidenced by 98c's zero-delay matrix. |
| NG-04 | **Reproduced for the selected stage/consumer scope** | Independent build/dist, export-map workspace consumer, cold API, no-import/core graphs, staged files, notice, declaration limitations, ESM/fixture/classic output hashes all passed at 98c32e6. This does not prove publication, release, useful TS signatures or the later Arc05 package claims. |
| NG-05 | **Open** | Candidate is a scoped commit with both required contiguous coauthor trailers. My exact-state focused gates passed. Root-owned canonical `make check` result was not available in this review record, and the changed source requires a new freeze plus affected-check reruns and independent review before acceptance. |

This row walk is specific to `98c32e61800b6ae33f75bafeeebb48b41201bc9f`; it is not transferable to a repair commit.

## Independent final review: 2be042c5

- Exact source reviewed: `2be042c59ba734c06871f02f0596a1f307762fb7` on `codex/project09-arc02-core-request-swap`; the dedicated source worktree was clean at freeze. Pinned upstream comparisons use `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. This review is scoped to Slice01 native activation, request initiation on its supported click-GET route, response selection and swap/settlement; it does not claim full htmx parity.
- The substantive 98c initialization defect is repaired. The final code handles both document-ready branches: it registers a one-shot `DOMContentLoaded` listener while loading and immediately processes the body once already ready. Root's retained native browser receipt imports the actual staged module after `DOMContentLoaded`, makes no explicit `process` call, and observes one real GET. The separate changed/removed activation cases report one GET to the changed path and zero GETs after removing activation and reprocessing.
- Correction to response-info interpretation: upstream `getInternalData` creates the element data without a default `boosted` value (`src/htmx.js:729–735`); the boosting path alone assigns `true` (`2451–2453`); response details read this field directly (`4518`, `4604–4611`). Thus ordinary unboosted `hx-get` has an own `boosted` field whose value is `undefined`, not `false`. The final candidate matches that shape. The old 98c candidate lacked the field; the initial `false` inference above is superseded.
- Root-owned real browser evidence on the expanded matrix records upstream/ESM agreement for the default 20 ms settle interval and class/event order (22.7/21.6 ms), navigable-anchor and form-submit-button native cancellation (prevented, URL unchanged, one GET), changed and removed activation (one and zero GET respectively), and late automatic initialization. Earlier UI attempts that failed to generate valid receipts and the first lifecycle-target mismatch remain preserved as failures in `reproduction.md`; they are not counted as passes.
- On final exact-candidate tabs 44–46, root compared pinned upstream, staged ESM data-alias, and generated classic-global behavior. All made exactly one real GET and matched the selected-fragment mutation, sibling retention, lifecycle targets/order, `successful=true`, `failed=false`, and final response fields. The final candidate has own `ignoreTitle`, `selectOverride`, `swapOverride`, and `boosted` properties with `undefined` values; `select=null`; normalized `pathInfo.responsePath`; and no direct `status` field (status is `xhr.status=200`). These CUA observations are attributed to root, not represented as my independent UI run. The prior six-case positive/cancellation browser receipt also remains root-owned evidence.
- The full `requestConfig`/FormData/config-event contract remains explicitly partial in Slice01: the candidate exposes only `withCredentials:false` and `timeout:0`, and the final browser receipt records absent `requestConfig.verb`. CDC scoped full request construction and `configRequest` to Slice02 RQ03; this is a documented boundary, not a Slice01 pass for Arc07 HC-03–05.

### Independent package and consumer reproduction

I archived exact commit `2be042c59ba734c06871f02f0596a1f307762fb7` to `/private/tmp/lykn-p09-s01-review-2be042c` and reproduced the package checks there, without modifying the source worktree:

- `lykn build` and `lykn dist` both exited 0 and produced/staged all four workspace packages.
- `lykn lint lib/htmx test/htmx test/fixtures/htmx-browser` exited 0 with no findings across 10 Lykn files. The final cold-import test against the build alias passed 1/1.
- Deno 2.9.6 generated the browser classic IIFE from staged output with the recorded command; it exited 0 and emitted the experimental bundler warning (2 modules). The independently generated hashes match root's consumed assets: `mod.js` `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, `runtime.js` `2caa5b6161c7eb266adbdbd27764926ce9b4f0335efb226dd274b0539391f3c6`, `browser.js` `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`, and `classic.js` `8d0b89d82423b95c4b11bde2fbecacf9fd0bdc395cdc52c2bae958424fe90e26`.
- A fresh Deno workspace consumer imported the staged `@lykn/htmx` package's default and named exports, checked their shared identity and `defaultSettleDelay=20`, and safely called `process(null)` without a DOM; it passed. `deno info` showed the expected core graph (consumer, staged `mod.js`, `runtime.js`) with no redirects/npm packages, and the no-import graph had one module and no redirects/npm packages. This independently verifies the generated package surface, not publication or useful TypeScript signatures.
- The final Lykn-authored browser observer compiled to the same hash root reports, `3d39bc593770b976294c1e313354f42802359b2c699a3491ab9302f785b7fa3e`. Compiling two process fixtures emitted unused-binding warnings (three each); compilation succeeded. The fixture/observer hashes are receipts, not independent proof of the root-owned browser interactions.

### Final NG disposition

| Row | Final reviewer disposition | Evidence / boundary |
| --- | --- | --- |
| NG-01 | **Pass for Slice01** | Independent final build/dist, cold import 1/1, fresh consumer and graph checks; root-owned actual late-import browser case proves activation without manual `process`. The original 98c branch bug remains historical and is repaired in 2be. |
| NG-02 | **Pass for the Slice01 supported native route** | Root-owned native browser matrix verifies ordinary GET, anchor/form-submit default cancellation, changed and removed activation, and exactly one or zero requests as expected. Full form/request construction, trigger grammar, inheritance, synchronization and validation remain Arc03/Slice02 scope as assigned. |
| NG-03 | **Pass for the selected GET/200 response and swap contract** | Root-owned final upstream/ESM/classic replay verifies mutable/cancelable response behavior, selected fragment and retained sibling, response field values/presence, event targets/order, and default settlement/classes. No full status-code matrix or full-core response parity is claimed. |
| NG-04 | **Pass for Slice01 package and delivery scope** | Independent exact-commit build/dist, classic bundle, fresh package consumer, module graphs and asset hashes all passed. No publication, release or broad declaration-parity claim. |
| NG-05 | **Pass for the exact candidate gate** | Root ran clean isolated exact-commit `make test-suite` (1,662 tests / 76 steps) and `make check` (Rust plus the same 1,662 tests / 76 steps and 482 documentation examples), both exit 0; logs are recorded in `reproduction.md`. I did not duplicate the canonical gate. |

No remaining Slice01 blocker was found in the final candidate. This is independent package/source review plus root-attributed native browser and canonical-gate evidence; final CDC/arc acceptance and any project-level human acceptance remain with their owners. Slice02's full request configuration and form semantics remain open and must not be inferred complete from this Slice01 disposition.
