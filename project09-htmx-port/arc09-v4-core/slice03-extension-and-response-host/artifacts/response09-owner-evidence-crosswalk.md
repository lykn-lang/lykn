# Slice03 iteration10 owner/evidence crosswalk — OPEN

**Current disposition, 2026-12-18 (CDC):** all four B native modes are present
and independently reconciled; the exact final repository gate failed at source
lint before tests. Every RF remains OPEN. The author's earlier provisional
overlay and later factual updates below remain visible; older references to
pending native capture describe that draft stage, not a missing current run.
The complete final matrix and gate-failure sections govern the current state.
The original author draft SHA256 f25a09efdd0607f5cc004b7ee7836ad9c4996f2daaf92012e3890edfe9d934fd
is retained unchanged in the evidence archive. CRC identified two stale RF01/
RF04 cells; CDC normalized only those status cells below, keeping OPEN and
all source/case/owner/evidence statements unchanged. No source/test was changed.

Date: 2026-12-18. Scratch draft for CDC; not canonical planning, acceptance, or an S3 close. Governing prompt is planning commit `d9343e944fab17e9424fab2f4dbc7fc314ec42b5`, `cc-prompt-iteration10.md` SHA256 `dfa98e5c6036d37a5a0271f38d3e7c99ac92967553d480cf278253f3ef0db3ca`. Assigned source remains `codex/project09-arc09-core` at `b6d0111ccdcfc86c64564385552cc2e9f9bc8011`, tree `20585a4f4eb84f846f61036619938bc663c32f2e`.

## Frozen inventories and status rule

The selected 238 source declarations are retained losslessly in `selected-238-projection.txt`, SHA256 `721f4a3c6745dc2a9de90bff40b82af60c4900727a675ecb062e913b04d93e89`. Each `path:line:declaration` in that file is an independent locator; the mapping below applies to every exact declaration by its path and described behavior. Those upstream declarations are source provenance, not executed upstream tests. Root observed the named finite S03 controls pass in all four fixture modes; CRC and CDC acceptance remain pending. No 238-test pass is claimed. The source census is 1,846 lexical declarations; configured runner is 88 files; reference inventory is 128 paths. These are separate denominators. Two `it.skip` declaration sites and eight runtime `this.skip()` sites (six conditional, two unconditional) remain separate source-only exclusions.

The exact 128 release-root-relative reference paths are preserved in the Arc01 artifact `v4-reference-paths.txt` (canonical Arc01/S2 transport copy rooted at `/private/tmp/lykn-p09-s03-rf06-canonical-2f381227/project09-htmx-port/arc01-compatibility-baseline/slice01-upstream-contract/artifacts/`). Their prior S2/Arc01 primary owners remain unchanged; S03 updates only relevant response/extension rows after native evidence. No reference path is omitted or newly claimed as accepted by this draft.

## Selected 238 declaration locator disposition

This section is an index over the exact rows in `selected-238-projection.txt`; exact spelling and original line numbers remain there. For every row below the upstream test body is static provenance only, with no upstream runner execution claimed.

| Exact source-file rows | Per-row behavior disposition and owner | Current S03 evidence relation |
|---|---|---|
| `test/tests/unit/trigger.js` (8 declarations, lines 3–58) | Each public trigger declaration stays S03 for selected `htmx.trigger` behavior; full public API/type alignment stays S09. | Four-mode native trigger helper controls passed for assigned connected/detached/cancellation/detail behavior only; each upstream declaration remains unrun. |
| `test/tests/unit/__handleTriggerHeader.js` (16, lines 11–206) | Each declaration about response `HX-Trigger` parsing/dispatch is S03 response ownership with S05 event-dispatch cross-reference; full event grammar remains S05. | Four-mode raw/comma response-trigger and guard-trigger controls passed for named payload/target cases; all 16 upstream assertions remain unrun. |
| `test/tests/unit/process.js` (22, lines 11–212) | Per-row owner split: general powered-element trigger/process declarations S05; final assembled-document validation S10; the ShadowRoot-root declaration at87 is the focused S2 process seam; `initialize()` body and idempotence at204,212 remain S09/S10. | Four-mode readiness observed one genuine synchronous body processing pass. The source assertions for ShadowRoot, cancellation, load, reprocess, cleanup and idempotent initialization remain unrun. |
| `test/tests/unit/__extractHxHeaders.js` (6, lines 11–107) | All six extraction/normalization declarations remain S03 response-header responsibility. | Four-mode selected real response headers passed; no upstream mock declaration was executed and no exhaustive header form is claimed. |
| `test/tests/unit/__trigger.js` (14, lines 11–132) | Internal trigger/event-name adjustment is S03; complete trigger grammar/listener policy is S05; public/internal distinction is cross-checked by S09. | Four-mode named helper ordering and public bypass controls passed; all 14 upstream assertions remain unrun. |
| `test/tests/unit/parseInterval.js` (14, lines 3–73) | Selected public utility behavior is S03; signature/type/public-surface reconciliation is S09. | The real Lykn finite API surface fixture has seven inputs (17, `"17"`, `"17ms"`, `"2.5s"`, `"1m"`, nonsense, `"1 s"`); final `make check` remains owed. The other upstream variants are static/unrun. |
| `test/tests/unit/__handleHxHeadersAndMaybeReturnEarly.js` (12, lines 17–258) | Generic no-header / trigger-only cases are S03; location/refresh/redirect actions are S08; `HX-Trigger` is S03 response ownership with S05 event cross-reference. | Exact case split is in the locator annex. Upstream mocked declarations remain unrun. |
| `test/tests/unit/__handleStatusCodes.js` (10, lines 11–154) | Raw status/noSwap and `hx-status` response policy are S03; resulting swap consequences are S06. | Four-mode selected exact/pattern/noSwap/status and mutable/raw distinction controls passed; raw304 and unselected source variants remain unrun. |
| `test/tests/unit/swap.js` (102, lines 4–1005) | S06 owns swap/settle/focus/partial/OOB; line460's 204 no-swap declaration is an S03 status cross-reference; morph-specific declaration702 is S07; inserted activation/assembly declarations are S10. Skips at273 and383 remain source skip sites. | Current B has a real 204 case; 304 remains static/unrun. Selected B cases do not establish the other declarations. |
| `test/tests/unit/bootstrap.js` (27, lines 2–247) | Fragment handling is S06, attribute helpers S2, trigger grammar S05, API snapshot S09, CSS setup S06, loaded-document scheduling S09/S10; exact line mapping is in the locator annex. | The four-field extension host does not imply full bootstrap or public API coverage. |
| `test/tests/unit/__attributeValue.js` (7, lines 3–74) | All seven inheritance/append declarations remain S2 primary, including their config interaction; S03's response use of selected attributes is a consumer cross-reference only. | S03 response cases do not execute or close these upstream declarations. |

The declaration-level ownership above follows the immutable Arc01 case census, test-file behavior map, accepted S2 owner crosswalk and current S03 plan. Shared source files do not transfer their full population to S03. For navigation, trigger grammar, morphing, insertion/settle, queue/timers and public API/security, the exact later owners remain S08, S05, S07, S06, S04 and S09 respectively; assembled validation remains S10.

## 128 references / 23 config / 15+15 API reconciliation

**References (128).** Keep all exact path rows and original owner/status from Arc01 and accepted S2 crosswalk. S03-applicable primary references are `01-attributes/30-hx-status.md` plus `02-headers/10-HX-Trigger.md`, `14-HX-Retarget.md`, `15-HX-Reswap.md`, and `16-HX-Reselect.md`; update their evidence cells only from the actual captured response modes. `HX-Location`, `HX-Redirect`, `HX-Refresh`, history headers and navigation remain S08; `HX-Trigger` dispatch behavior cross-references S05. Swap/settle outcomes remain S06. Every other path retains its Arc01/S2 owner and unrun evidence gap. This is a disposition overlay, not a replacement/shortened 128-path census.

**Config fields (23).** Preserve the exact names and primary owners: S2 `prefix`, `implicitInheritance`, `mode`, `metaCharacter`; S03 `extensions`, `noSwap`; S04 `defaultTimeout`; S06 `transitions`, `defaultSwap`, `defaultFocusScroll`, `defaultSettleDelay`, `indicatorClass`, `requestClass`, `includeIndicatorCSS`, `inlineScriptNonce`, `allowEmptySwapAfterOOB`; S07 `morphIgnore`, `morphScanLimit`, `morphSkip`, `morphSkipChildren`; S08 `history`; S09 `logAll`, `live` contract (Arc10 implementation). S03 evidence for `extensions` and `noSwap` is pending the current root browser receipts; an owner table by itself is not field acceptance. Sum remains 23.

**Internal extension API fields (15).** Candidate currently implements exactly `HCON`, `attributeValue`, `htmxProp`, `triggerHtmxEvent` (S03). Remaining eleven are absent/deferred: S2 request primitives and S09 complete extension exposure `determineMethodAndAction`, `createRequestContext`, `collectFormData`, `getAttributeObject`; S05/S09 `parseTriggerSpecs`, `onTrigger`; S06/S09 `insertContent`; S07/S09 `morph`, `isSoftMatch`; S09 security/guest `initSecurity`, `executeJavaScript`. Keep absence explicit; no stubs are implied.

**Public `Htmx` API (separate 15).** Preserve distinct upstream declaration members `version`, `config`, `live?`, `ajax`, `find`, `findAll`, `on`, `onLoad`, `initialize`, `process`, `registerExtension`, `trigger`, `timeout`, `parseInterval`, `swap`. Selected public methods do not close the complete public API or S09/Arc05 type/reference handoff. Local registration returns false on denied/duplicate and undefined on success; upstream declaration says void and author guide gives no boolean result.

The 356 S2 owner union (312 + 31 + 13) is not the 1,846 corpus or an execution count. Its `__findAllExt` partition remains five planned overlaps, 28 unrun shared variants including request-relevant case234, with remaining 27 assembled S10 and two API cases S09; all five hostile HCON pollution guards remain source-only. No B row changes these assignments.

## Eight proposed RF evidence rows (all OPEN)

| RF | Required proof and evidence class | Current disposition |
|---|---|---|
| S3-RF01 | Real registry startup allowlist snapshot, false rejection, undefined success, once-only init, API identity and order. Author source/build evidence is not root primary IAB. | Root-observed complete four-mode outcome is present; independent whole-RF/canonical disposition and successful final repository gate remain pending; OPEN. |
| S3-RF02 | Ordered internal hooks, actual references/detail/cancellation, public-trigger bypass, powered process/cleanup behavior. | Pending CDC's complete actual four-mode outcome and CRC; OPEN. |
| S3-RF03 | Real response normalization, retarget/reselect/reswap, raw-status/noSwap/hx-status, mutable error status, named `HX-Trigger`. | Pending CDC's complete actual four-mode outcome and CRC; OPEN. |
| S3-RF04 | Actual Response ownership before text read, awaited finite consumer promise/rejection, one finally/restoration and timer cleanup. | Root-observed complete four-mode outcome is present; independent whole-RF/canonical disposition and successful final repository gate remain pending; OPEN. |
| S3-RF05 | Exact original same-tree finite SSE consumer, held first/second messages, early release, empty-frame preservation and cleanup. | Original vendor proof and current native final status must remain separately attributed; persistent Lykn SSE is unimplemented. OPEN. |
| S3-RF06 | Lossless 1,846/128/23/internal15/public15 reconciliation, exact owner/evidence per row and persistent prerequisites. | This provisional static map is not final until each source row and exact 128-reference input is independently reconciled; OPEN. |
| S3-RF07 | Final exact-tree `make check`, source/build/dist/consumer and actual classic/ESM delivery; preserved S2 behavior. | Await docs freeze and CDC-owned full check plus root's actual native outcomes; OPEN. |
| S3-RF08 | Independent CRC of exact source/emission/native inputs, positive/negative predicates, applicability and limitations; CDC canonical close. | CRC/CDC review and canonical close remain outstanding; OPEN. |

Evidence classes are kept separate: author attestation, direct tool records, root's primary IAB observation, CRC independent reproduction, immutable source/type/declaration, and unrun/deferred owner work. A successful source check or normal emitted JS is not browser acceptance. No protocol/IAB rerun was made for this crosswalk draft.

## CDC-supplied mode-specific native update (not full-matrix acceptance)

CDC supplied the following direct root IAB facts for upstream ESM on source
`b6d0111` with served `root02`: tab `261`, nonce
`03-response-b02-001`. All 17 assigned controls passed in that mode: registry
and helper API 15, zero extension-hook calls where public bypass was expected;
all 15 HTTP app arrivals had three correlated accepted ACKs each, totaling 45
restored ACKs; completed and detached controls observed their no-swap guards
and independent triggers; custom callback A=false selected B's actual array
result and not C; returned inert node settled/powered, then its one later native
click produced the expected second actual response. Raw terminal receipts:
15 app attempts, 15 arrivals, 45 control attempts and 45 accepted ACKs, no
server errors. Exact root receipt:
`/private/tmp/lykn-p09-s03-cdc.caBBlG/native-response09-upstream-esm/final-receipts.json`,
SHA256 `78b4989048e7214e6d9b5ce919b3c99fa6220ce11e99d3d8b4a7e985cae6f260`.
Root operator note:
`/private/tmp/lykn-p09-s03-cdc.caBBlG/response09-iab-upstream-esm-operator.md`,
SHA256 `23deafd2647ed1ad228e2c572756e81a5a26e14cc11d924187675eaefa061684`.
This updates only the upstream-ESM witnessed subset; classic, candidate ESM,
and candidate classic remain pending. Root owns the primary observation and
CDC receipt; this author did not operate the browser. All RF rows remain OPEN
until CRC/CDC reconciliation of every applicable criterion and remaining
mode.

## Exact 128 reference roster (verbatim input)

The following file is an unchanged byte-for-byte copy of the authoritative
Arc01 roster, retaining each exact release-root-relative row. Its owner and
status is assigned by the non-overlapping path-group rules copied in the
preceding reference section; the only S03 evidence overlay applies to the
status/response/extension rows explicitly named there. Every mapped behavior
remains source/declaration provenance unless an exact owner receipt is linked.

```text
www/src/content/reference/01-attributes/01-hx-get.md
www/src/content/reference/01-attributes/02-hx-post.md
www/src/content/reference/01-attributes/03-hx-put.md
www/src/content/reference/01-attributes/04-hx-patch.md
www/src/content/reference/01-attributes/05-hx-delete.md
www/src/content/reference/01-attributes/06-hx-query.md
www/src/content/reference/01-attributes/07-hx-trigger.md
www/src/content/reference/01-attributes/08-hx-swap.md
www/src/content/reference/01-attributes/09-hx-target.md
www/src/content/reference/01-attributes/10-hx-select.md
www/src/content/reference/01-attributes/11-hx-on.md
www/src/content/reference/01-attributes/12-hx-vals.md
www/src/content/reference/01-attributes/13-hx-include.md
www/src/content/reference/01-attributes/14-hx-swap-oob.md
www/src/content/reference/01-attributes/15-hx-select-oob.md
www/src/content/reference/01-attributes/16-hx-push-url.md
www/src/content/reference/01-attributes/17-hx-replace-url.md
www/src/content/reference/01-attributes/18-hx-headers.md
www/src/content/reference/01-attributes/19-hx-encoding.md
www/src/content/reference/01-attributes/20-hx-indicator.md
www/src/content/reference/01-attributes/21-hx-boost.md
www/src/content/reference/01-attributes/22-hx-sync.md
www/src/content/reference/01-attributes/23-hx-confirm.md
www/src/content/reference/01-attributes/24-hx-validate.md
www/src/content/reference/01-attributes/25-hx-disable.md
www/src/content/reference/01-attributes/26-hx-ignore.md
www/src/content/reference/01-attributes/27-hx-preserve.md
www/src/content/reference/01-attributes/28-hx-preload.md
www/src/content/reference/01-attributes/29-hx-pending.md
www/src/content/reference/01-attributes/30-hx-status.md
www/src/content/reference/01-attributes/31-hx-action.md
www/src/content/reference/01-attributes/32-hx-method.md
www/src/content/reference/01-attributes/33-hx-config.md
www/src/content/reference/01-attributes/34-hx-history-elt.md
www/src/content/reference/01-attributes/35-hx-morph-skip.md
www/src/content/reference/01-attributes/36-hx-morph-skip-children.md
www/src/content/reference/01-attributes/index.md
www/src/content/reference/02-headers/01-HX-Request.md
www/src/content/reference/02-headers/02-HX-Request-Type.md
www/src/content/reference/02-headers/03-HX-Current-URL.md
www/src/content/reference/02-headers/04-HX-Source.md
www/src/content/reference/02-headers/05-HX-Target.md
www/src/content/reference/02-headers/06-HX-Boosted.md
www/src/content/reference/02-headers/07-HX-History-Restore-Request.md
www/src/content/reference/02-headers/10-HX-Trigger.md
www/src/content/reference/02-headers/11-HX-Location.md
www/src/content/reference/02-headers/12-HX-Redirect.md
www/src/content/reference/02-headers/13-HX-Refresh.md
www/src/content/reference/02-headers/14-HX-Retarget.md
www/src/content/reference/02-headers/15-HX-Reswap.md
www/src/content/reference/02-headers/16-HX-Reselect.md
www/src/content/reference/02-headers/17-HX-Replace-Url.md
www/src/content/reference/02-headers/18-HX-Push.md
www/src/content/reference/02-headers/19-HX-Push-Url.md
www/src/content/reference/02-headers/index.md
www/src/content/reference/03-events/01-htmx-config-request.md
www/src/content/reference/03-events/02-htmx-before-request.md
www/src/content/reference/03-events/03-htmx-after-request.md
www/src/content/reference/03-events/04-htmx-finally-request.md
www/src/content/reference/03-events/05-htmx-before-swap.md
www/src/content/reference/03-events/06-htmx-after-swap.md
www/src/content/reference/03-events/07-htmx-finally-swap.md
www/src/content/reference/03-events/08-htmx-before-cleanup.md
www/src/content/reference/03-events/09-htmx-after-cleanup.md
www/src/content/reference/03-events/10-htmx-confirm.md
www/src/content/reference/03-events/11-htmx-error.md
www/src/content/reference/03-events/12-htmx-abort.md
www/src/content/reference/03-events/13-htmx-before-init.md
www/src/content/reference/03-events/14-htmx-after-init.md
www/src/content/reference/03-events/15-htmx-before-process.md
www/src/content/reference/03-events/16-htmx-after-process.md
www/src/content/reference/03-events/17-htmx-before-on-init.md
www/src/content/reference/03-events/19-htmx-before-history-update.md
www/src/content/reference/03-events/20-htmx-after-history-update.md
www/src/content/reference/03-events/21-htmx-after-push-into-history.md
www/src/content/reference/03-events/22-htmx-after-replace-into-history.md
www/src/content/reference/03-events/23-htmx-before-restore-history.md
www/src/content/reference/03-events/25-htmx-before-viewTransition.md
www/src/content/reference/03-events/26-htmx-after-viewTransition.md
www/src/content/reference/03-events/32-load.md
www/src/content/reference/03-events/33-intersect.md
www/src/content/reference/03-events/34-every.md
www/src/content/reference/03-events/35-htmx-before-response.md
www/src/content/reference/03-events/36-htmx-before-settle.md
www/src/content/reference/03-events/37-htmx-after-settle.md
www/src/content/reference/03-events/38-htmx-response-error.md
www/src/content/reference/03-events/index.md
www/src/content/reference/04-config/01-htmx-config.md
www/src/content/reference/04-config/02-htmx-config-defaultSwap.md
www/src/content/reference/04-config/03-htmx-config-defaultTimeout.md
www/src/content/reference/04-config/04-htmx-config-extensions.md
www/src/content/reference/04-config/05-htmx-config-history.md
www/src/content/reference/04-config/06-htmx-config-implicitInheritance.md
www/src/content/reference/04-config/07-htmx-config-includeIndicatorCSS.md
www/src/content/reference/04-config/08-htmx-config-indicatorClass.md
www/src/content/reference/04-config/09-htmx-config-logAll.md
www/src/content/reference/04-config/10-htmx-config-mode.md
www/src/content/reference/04-config/11-htmx-config-morphIgnore.md
www/src/content/reference/04-config/12-htmx-config-morphSkip.md
www/src/content/reference/04-config/13-htmx-config-morphSkipChildren.md
www/src/content/reference/04-config/14-htmx-config-noSwap.md
www/src/content/reference/04-config/15-htmx-config-prefix.md
www/src/content/reference/04-config/16-htmx-config-requestClass.md
www/src/content/reference/04-config/18-htmx-config-transitions.md
www/src/content/reference/04-config/19-htmx-config-version.md
www/src/content/reference/04-config/20-htmx-config-defaultFocusScroll.md
www/src/content/reference/04-config/21-htmx-config-defaultSettleDelay.md
www/src/content/reference/04-config/22-htmx-config-inlineScriptNonce.md
www/src/content/reference/04-config/24-htmx-config-morphScanLimit.md
www/src/content/reference/04-config/25-htmx-config-metaCharacter.md
www/src/content/reference/04-config/26-htmx-config-allowEmptySwapAfterOOB.md
www/src/content/reference/04-config/index.md
www/src/content/reference/05-methods/01-htmx-ajax.md
www/src/content/reference/05-methods/02-htmx-find.md
www/src/content/reference/05-methods/03-htmx-findAll.md
www/src/content/reference/05-methods/05-htmx-on.md
www/src/content/reference/05-methods/06-htmx-onLoad.md
www/src/content/reference/05-methods/07-htmx-parseInterval.md
www/src/content/reference/05-methods/08-htmx-process.md
www/src/content/reference/05-methods/09-htmx-registerExtension.md
www/src/content/reference/05-methods/10-htmx-initialize.md
www/src/content/reference/05-methods/11-htmx-timeout.md
www/src/content/reference/05-methods/12-htmx-trigger.md
www/src/content/reference/05-methods/13-htmx-swap.md
www/src/content/reference/05-methods/index.md
www/src/content/reference/06-tags/01-hx-partial.md
www/src/content/reference/06-tags/index.md
www/src/content/reference/index.mdx
```

## Declaration locator to owner overlay (exact path:line keys)

The keys below join one-to-one to the full original `path:line:declaration`
rows in `selected-238-projection.txt`; line locators are unique within their
source path. Every joined upstream declaration remains **unrun source
provenance**. The separate current native witness named in the third column is
a Lykn host case, not execution of the upstream declaration.

| Exact path:line set from the frozen 238-row projection | Primary owner / per-row unrun status | Separate native evidence or gap |
|---|---|---|
| `trigger.js:3,11,19,28,37,43,50,58` | S03 selected public trigger; full public API alignment S09. All eight upstream assertions unrun. | Four-mode native public-trigger helper is an independent S03 witness for the assigned finite connected/detached/cancel/detail behavior. |
| `__handleTriggerHeader.js:11,21,38,48,60,71,85,97,108,122,134,144,159,174,190,206` | S03 response-header dispatch; S05 event target/detail/grammar cross-owner. All sixteen assertions unrun. | Native response trigger cases pending exact per-mode root capture. |
| `process.js:11,17,24,30,37,44,51,57,65,73,81,96,105,115,137,149,160,170,179` | S05 powered-element process/trigger/cleanup with S10 assembled-document validation; all nineteen upstream declarations unrun. | The actual initial body-process observation is separate and does not establish these source assertions. |
| `process.js:87` | S2 focused ShadowRoot root-input process seam; upstream declaration unrun. | No ShadowRoot native witness in this S03 host. |
| `process.js:204,212` | S09 public initialize/process API with S10 assembled validation; both upstream declarations unrun. | One initial synchronous body-process observation does not establish `initialize()` behavior or idempotence. |
| `__extractHxHeaders.js:11,31,51,65,87,107` | S03 response header normalization; all six unrun. | Native actual response header normalization pending. |
| `__trigger.js:11,19,27,36,45,51,58,66,74,85,93,101,116,132` | S03 internal dispatcher/name adjustment; S05 full trigger/listener API; all fourteen unrun. | Native hooks-before-DOM and public bypass are distinct exact host controls; pending candidate mode capture. |
| `parseInterval.js:3,9,15,21,27,33,38,44,48,52,57,62,68,73` | S03 selected utility; S09 full public surface/signature; all fourteen unrun. | Native simple interval utility witness, if recorded, does not imply full API/type acceptance. |
| `__handleHxHeadersAndMaybeReturnEarly.js:17,28` | Generic no-header and trigger-only helper behavior; S03 response handling; both upstream declarations unrun. | No native claim for empty/trigger-only response-header maps. |
| `__handleHxHeadersAndMaybeReturnEarly.js:43,60,77,126,141,157,176,203,231,258` | S08 navigation response actions; all ten upstream declarations unrun. | No selected S03 control proves `HX-Location`, `HX-Redirect`, `HX-Refresh`, or history/ajax dispatch. |
| `__handleStatusCodes.js:11,26,41,56,71,86,101,116,135,154` | S03 raw-status/noSwap/status policy; S06 resulting swap; all ten unrun. | Four-mode native exact/pattern/noSwap/status and mutable/raw controls cover only their named finite values; raw 304 and other declaration variants remain unrun. |
| `swap.js:4,8,12,16,20,28,33,40,48,54,62,71,80,87,95,101,109,116,125,132,139,147,155,163,171,179,186,192,199,204,210,216,224,231,238,245,253,273,285,294,303,312,326,337,348,360,372,383,403,420,432,443,449,460,471,478,484,491,497,504,510,518,526,532,539,547,554,561,567,573,583,593,602,612,622,632,645,669,682,692,702,714,722,740,759,787,817,827,833,840,847,854,861,874,887,900,913,927,951,970,987,1005` | S06 swap/settle/focus/partial/OOB; S03 status/response override for `460`; S07 morph-specific `702`; S10 inserted processing/assembly `40,740,759,787,927`; S03/S06 extension callback return `1005`. All 102 declarations remain unrun. | Native selected response guards/custom/returned adoption are only a subset; upstream skips at `273` (unconditional) and `383` (conditional) remain skips. No 102-test or complete swap claim. |
| `bootstrap.js:2,15,27,34,41,49,55,61,67,74,80,87,95,104,113,123,131,141,148,155,163,169,179,189,232,237,247` | Fragment handling `2,15,27,34,41` S06; attribute inheritance `49,55,61,67,74` S2; trigger grammar `80,87,95,104,113,123,131,141,148,155,163,169,179` S05; full public API snapshot `189` S09; CSS setup `232,237` S06; loaded-document initialization scheduling `247` S09/S10. All 27 declarations remain unrun. | Extension API registry witness is distinct from full bootstrap/process/scheduling coverage. |
| `__attributeValue.js:3,14,20,33,44,55,68` | S2 explicit inheritance/append owner; all seven assertions unrun. | S03 response use of selected attributes is not these tests. |

This table uses exact unique path/line keys into the immutable exact-declaration
projection rather than repeating the long declaration text; for every key the
projection retains the exact declaration verbatim. Mixed files are split at
case level above. No row is assigned solely because it shares a file with an
S03 witness.

## Second supplied mode update

CDC also supplied the root's upstream-classic result: full 17/17 controls and
45/45 correlated stage ACKs passed, all 15 app arrivals restored, completed /
detached / custom / returned-node cases passed, and console was clear. Root
IAB tab `262`, nonce `b03`; exact primary note
`/private/tmp/lykn-p09-s03-cdc.caBBlG/response09-iab-upstream-classic-operator.md`.
Native raw paths are `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-response09-upstream-classic/final-health.json`
and `final-receipts.json`; 15 attempts, 15 arrivals, 45 control attempts,
45 accepted ACKs, 45 restored acknowledgements, no errors. The root also
preserved 13,026 bytes of stopped raw output with its inventory. Candidate ESM
and candidate classic remain pending; this is not a four-mode acceptance and
all eight RF rows stay OPEN.

## Third supplied mode update

CDC supplied candidate ESM full17/17 and 45/45 correlated stage ACK result from
root IAB tab `263`, nonce `b04`, using the actual `mod` to runtime to v4 runtime
and v4 HCON import graph. Registry/internal API four and helper outcomes
passed; each of the 15 actual HTTP arrivals had three ordered accepted ACKs,
including restored. Reserved candidate `outerHTML` produced the exact
controlled meta-adjusted `htmx@error`, with `ctx` and raw status200, zero
`response:error`, zero custom callback and retained target. Completed/detached
guards, custom result selection and returned-node later native click passed;
there was no unexpected console output. Exact raw files are under
`/private/tmp/lykn-p09-s03-cdc.caBBlG/native-response09-candidate-esm/`
(`final-health.json`, `final-receipts.json`): 15 attempts, 15 arrivals, 45
accepted control ACKs, no server errors. Primary operator record is
`/private/tmp/lykn-p09-s03-cdc.caBBlG/response09-iab-candidate-esm-operator.md`.
Candidate classic remains pending; therefore no four-mode docs assertion,
commit or RF closure is authorized yet.

## Exact reference rows with S03 evidence overlay

These exact roster names retain their original ownership/cross-owner relationship;
“native observed” refers only to the finite response-host controls identified
here and the four root mode records above. It does not close an RF or promote
other claims on the same page.

| Exact reference path | Owner and exact current evidence status |
|---|---|
| `www/src/content/reference/01-attributes/30-hx-status.md` | S03 raw status / `hx-status`, with S06 swap consequence. Four-mode response-host `status-exact`, `status-pattern`, `status-noswap`, `status-exact-noswap`, `status-203`, `status-204`, `status-reserved`, `completed`, and `detached` actions observed by root; CRC row review remains pending. 304 behavior and unselected values remain unrun. |
| `www/src/content/reference/02-headers/10-HX-Trigger.md` | S03 response header extraction, S05 event-dispatch cross-owner. Four-mode raw and comma trigger actions plus independent completed/detached trigger observations passed; exact receipt is in each root mode record. This is selected payload/target coverage only. |
| `www/src/content/reference/02-headers/14-HX-Retarget.md` | S03 header processing / S06 target-swap consequence. The completed guard retained conflicting response headers while fixture-defined `ctx.status="completed"` prevented overrides; detached guard had no retarget header and preserved the detached target. Four-mode root observation passed. It is not full retarget syntax coverage. |
| `www/src/content/reference/02-headers/15-HX-Reswap.md` | S03 header processing / S06 swap consequence; same completed and detached guard limits as the adjacent retarget row. No broader reswap parser/mode coverage claimed. |
| `www/src/content/reference/02-headers/16-HX-Reselect.md` | S03 header processing / S06 selection consequence; same completed and detached guard limits. No broader selector syntax coverage claimed. |
| `www/src/content/reference/04-config/04-htmx-config-extensions.md` | S03 startup allowlist snapshot, exact duplicate/unapproved false results, success undefined, same API identity and real extension helper behavior; all four mode controls passed. Upstream type and guide return-description mismatch remains. |
| `www/src/content/reference/04-config/14-htmx-config-noSwap.md` | S03 raw-status/noSwap, with S06 swap consequence. Four-mode named noSwap and status actions observed; 304 remains unrun. |
| `www/src/content/reference/05-methods/07-htmx-parseInterval.md` | S03 selected utility and S09 full API/type owner. Native headless surface fixture has seven inputs; exact-tree final `make check` is still pending CDC. The 14 upstream declarations remain unrun. |
| `www/src/content/reference/05-methods/09-htmx-registerExtension.md` | S03 finite registry with S09 public API/type reconciliation. All four browser-mode registry controls passed; upstream declaration remains `void`, while both upstream and candidate runtime results are false for denial/duplicate and undefined on success. |
| `www/src/content/reference/05-methods/12-htmx-trigger.md` | S03 selected public trigger behavior with S05 full trigger grammar. Four-mode native public trigger helper passed; remaining API options and event grammar stay unrun/later-owned. |
| `www/src/content/reference/05-methods/13-htmx-swap.md` | S03 selected `innerHTML`/`none`/registered `handle_swap` seam with S06 full swap API. Four-mode response-host controls observed; remaining styles/tasks/settle contracts remain S06. |
| `www/src/content/reference/03-events/38-htmx-response-error.md` | S03 candidate unsupported-style error/finally path with S06 response/swap owner. Both candidate modes observed exact `htmx@error` with ctx/raw200 and zero `response:error`; upstream modes observed original outerHTML behavior. This is the fixture's reserved style only. |
| `www/src/content/reference/03-events/35-htmx-before-response.md` | S2 request-context lifecycle primary. S03 response takeover is a cross-reference only; no transfer of the broader event contract. Existing S2/native evidence remains governed by the accepted S2 close. |
| `www/src/content/reference/03-events/01-htmx-config-request.md`, `02-htmx-before-request.md`, `03-htmx-after-request.md`, `04-htmx-finally-request.md` | S2 request-context primary; S03 host ACKs establish only the finite response-request cases enumerated in the native mode receipts. No broad event family or request API handoff closed. |

Every other exact row in `selected-128-reference-roster.txt` keeps its original
Arc01/S2 path-group owner and status, or its exact later S04/S05/S06/S07/S08/
S09/S10 owner as recorded by the immutable accepted crosswalk. Their unrun gaps
remain unrun. The roster SHA above and its exact 128 names make the full row
population lossless; the table above is only the S03 evidence delta.

## Fourth and final mode update

CDC reports candidate classic full17/17 and 45/45 ordered correlated ACKs passed
on root IAB tab `264`, nonce `b05`; actual prelude → plain IIFE → module harness
and loaded graph were used. Registry/helper API four passed. All 15 HTTP requests
had all three matched stage acknowledgements including restoration. The
reserved `outerHTML` case produced the exact controlled error with ctx/raw200
and zero `response:error`; completed and detached guards, custom A→B return,
and returned-node activation followed by one native click all passed, with
empty console. Raw `native-response09-candidate-classic/final-health.json` and
`final-receipts.json` report 15 app attempts/arrivals, 45 accepted ACKs and no
server errors. Root primary record:
`/private/tmp/lykn-p09-s03-cdc.caBBlG/response09-iab-candidate-classic-operator.md`.
All four root mode notes and full mode raw folders are now retained; root
reports 68 actions, 60 application cases and 180 ordered acknowledgements.
This completes the four-mode factual matrix only. CRC's independent review,
CDC's final exact-tree `make check`, canonical RF dispositions and close remain
outstanding; all eight RFs are still OPEN.

## Exact-tree final gate failure

CDC ran the one authorized full `make check` at source HEAD `d0fc91e2` in the
assigned source cwd using the retained compiler/tool/cache and explicit PATH.
Actual argv was `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir ESBUILD_BINARY_PATH=/private/tmp/lykn-p09-s03-cc/deno-dir/dl/esbuild-0.25.5-1/esbuild-darwin-arm64 make check`; foreground session29164 exited2. Raw stdout `/private/tmp/lykn-p09-s03-cdc.caBBlG/final-make-check/stdout.log` SHA256 `a2786ff6650e5880160889554c42360c8254c746c36667dfc4a740f728159f72`; stderr `/private/tmp/lykn-p09-s03-cdc.caBBlG/final-make-check/stderr.log` SHA256 `3ac0c78befc6ffe674c154aee49f3bba1acb46a55d28c7b42338032714eb4049`. The failure is Lykn shadow warnings at `examples/htmx-v4-host/fixture/response-server.lykn:360–361`, for `page-url` and `nonce`. The test stages did not run. No warning suppression, source edit, or retry is authorized by this assignment; CRC is independently checking the two redundant bindings prospectively. Record this as a real final-gate failure, not a clean `make check`.
