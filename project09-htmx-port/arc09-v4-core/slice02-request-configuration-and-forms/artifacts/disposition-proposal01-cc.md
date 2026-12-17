# Project09 Arc09 Slice02: case, reference, and config dispositions

Static reconciliation companion to the immutable source freeze at
`/private/tmp/lykn-p09-s02-static-review-01` (archive SHA-256
`6b88d18a915a07f5e128ad208ba7093c25342ff33b76968d419e3beda2f5d16c`). This
report does not change the freeze, prove execution, close an RF, or claim
acceptance.

## Authorities and denominator distinctions

- Upstream commit: `b3ad39a947fe6ee48dd5e9958959e24964dac430`.
- Arc01 matrix: `project09-htmx-port/arc01-compatibility-baseline/slice01-upstream-contract/artifacts/v4-contract-matrix.md`.
- Exact static census: `v4-static-case-census.txt`, 1,846 declarations,
  SHA-256 `3b3fd7da9a0c1e8e050ce970b77e364d7ac07858c2dadfa362d4466b7e79af43`.
- Exact reference denominator: `v4-reference-paths.txt`, 128 paths,
  SHA-256 `a801b7124418e634346f22f1774202c200108dd70ebe511d017643b1907f3092`.
- Independent CRC receipt: `artifacts/denominator-review01-crc.md`, SHA-256
  `cd8b46fad14b4a632b33f2f127c0ffd265d22c91a2f67b928457098aeb1c7643`.

The identified 356 declaration union is exactly the initial 312-path working
population plus the 31 `unit/__handleTriggerEvent.js` declarations and 13
`end2end/events.js` declarations omitted from that list. It is neither an S2
ownership total nor an executed-test count. The 1,846-line master census
remains the full static population. Case IDs below are upstream source line
locators, not runtime counts. The full census and matrix reverse map retain
paths outside this identified subset, including manual, dynamic, package,
extension and cross-slice populations.

## Case ownership and evidence status

### Explicit S2 case cohorts

| Exact upstream locator | Declarations | S2 disposition | Candidate evidence mapping / limit |
| --- | ---: | --- | --- |
| `test/tests/unit/HCON.js` | 77 | S2 owns pure `parse`, `split`, `merge`. | CRC maps 72 ordinary cases to 12 Lykn test forms and 5 prototype-pollution cases to source-only guards. The 72/5 split is static; it does not mean this upstream JS file ran against the candidate. The malformed leading-JSON request is a distinct native fixture negative and expects SyntaxError/no ingress. |
| `test/tests/unit/__handleTriggerEvent.js:46,54,62,70,79,88,95,102,110,118,127,134,142,151,160,167,175,183,191,199,209,217,225,234,242,251,258` | 27 | S2 request/context/form/config cohort. | Mapped respectively to target, form values, hx-vals, `ctx.values`, override order, action-anchor retention, config cancellation, both request-local action prefixes, form-source GET/DELETE, non-form GET/DELETE, query/body nulling, body and multipart encoding, form/submitter identity, and same-origin credentials. `:70` and `:79` are explicit S2 plan witnesses. Runtime coverage is the native fixture's corresponding named actions; exact end-to-end execution remains pending. |
| `test/tests/end2end/events.js:11,21,90` | 3 | S2 request-context cohort. | before-request and after-request source/context refs plus before-response with ctx map to native phase snapshots. These do not assert the remaining swap/error/HX-Trigger event families. |
| `test/tests/end2end/core.js:20,38,52,66,80,90,104,114` | 8 | S2 validation/form-collection cohort. | Native invalid, explicit `hx-validate`, included invalid values, noValidate/default, explicit override, submitter formNoValidate, and normal validity cases map to current invalid/validate/novalidate controls. No synthetic htmx:error is expected on a failed `reportValidity()`. |

### Explicit named-owner dispositions inside omitted files

`unit/__handleTriggerEvent.js:11,19,28,37` (four declarations) stay with
Arc09 S05 trigger/cancel semantics: disconnected source, modifier-click link,
modifier-click non-link, and `shouldCancel` prevention. They are excluded from
the 27 S2 cohort above.

`end2end/events.js:31,41,51,61,76` stay with the response/swap lifecycle owner
(S03/S06 per matrix row): before-swap, after-swap, removal during swap,
replacement source, and event bubbling. `:103,114,126` stay with S03 response
cancellation/error-status handling. `:136,148` stay with the event/response
header owner (S03, with S09 security boundary) for HX-Trigger null/object detail
behavior. These ten declarations are not S2 request-context completion.

`end2end/core.js:7` is the S1 request/swap regression sentinel, retained as an
unchanged regression action. The other eight cases above are S2 validation/form
scope. The `hx-disable` attribute file has seven declarations and maps to S09
security/request cleanup; the `hx-status` file has ten and maps to S03 status
handling. They are not counted as direct S2 references merely because the
fixture also checks request cleanup or status receipts.

The 312 initial working population remains a working path set, not “312 owned
S2 cases.” Its path-anchored census count is preserved by CRC, while the current
authoritative per-path ownership remains the Arc01 matrix's exact reverse map.
Mixed paths such as `hx-config.js`, `__issueRequest.js`, and the config/event
families must be split by case meaning; no entire mixed file is silently
assigned to S2. The finite native action and owner boundary are listed below.

### Full native action matrix and operator order

Run every sequence with a fresh run ID in each of these four modes:

1. `upstream-classic`
2. `candidate-classic`
3. `upstream-esm`
4. `candidate-esm`

The page is fresh for each mode, enables controls only after runtime/observer
installation and the startup turn, and never fires an action automatically.
The operator stops that mode at the first bad ACK, wrong receipt, unexpected
ingress, window error, unhandled rejection, timeout, or cleanup failure.
Restarting means a new page/run ID; do not continue a failed page's sequence.

| Order | Native action/control | Expected ACK or automatic check |
| ---: | --- | --- |
| 1 | Initial page/observer startup | Automatic baseline/asset requests only; no application ingress or action ACK. Runtime status reports mode/version, observer ready, process-twice hook installed. |
| 2 | GET form, POST form, PUT, PATCH, DELETE, each once | One `/ack` after each actual finally phase; actual method, ordered query/body, media type, and headers match server literal maps. GET includes `tag=a,b,c`; POST includes the config-mutated field and repeated values. |
| 3 | Prepare files, then multipart submit | Prepare control has no request ACK. Multipart submit has one actual request ACK; server records native multipart boundary and two repeated files `s2-binary.bin` (`application/octet-stream`, bytes `00 C3 A9 FF`) and `s2-repeat.txt` (`text/plain`, bytes `6F 6B`). |
| 4 | Truthy action, empty action, QUERY form, early-config form, late-config button | One HTTP ACK each. Truthy action chooses DELETE; empty action with hx-get/hx-action empty/hx-method POST falls through to GET; QUERY is literal method with enclosing form body; early hx-config GET uses query channel; late config-event GET→POST retains pre-event query channel and has no body. |
| 5 | DIALOG, invalid native form, invalid explicit hx-validate | Each has a separate no-ingress ACK. DIALOG has one config event and no before/finally; invalid native validity/noValidate and explicit hxValidate facts are recorded, with no invented error event. |
| 6 | formNoValidate submitter and successful controls/include dedupe | One HTTP ACK each; exact successful controls and actual submitter values are checked; disabled controls omitted and duplicated included control appears once. |
| 7 | Non-form GET and DELETE inside an enclosing form; explicit GET include | One HTTP ACK per request. Non-form source button is included but enclosing form omitted. Explicit GET include query is exactly `runId=R&first=first&second=second&late=last`, testing extended-first result then one joined CSS query in DOM order. |
| 8 | Native formmethod fallback | One HTTP ACK; truthy hx-action with native submitter formmethod DELETE and source-form/submitter values serialized as the fixed query. |
| 9 | Values form through the actual create/seed/handle seam | One HTTP ACK; body `first=one&v1=test&v2=42&field=override&contextOnly=ctx`; `i1=test` is observed from exact frozen `javascript:i1:'test'` hx-headers before config event; X-Probe is observed as dynamic-stage, then event-stage in final receipt. `window.foo` is removed after the seam. |
| 10 | Request mode and malformed HCON | Mode has one HTTP ACK with actual same-origin `Sec-Fetch-Mode: cors` after global mode reset and trusted event mutation. Malformed leading JSON has one `htmx:error` no-ingress ACK with `SyntaxError`; config/before/finally counts are zero. |
| 11 | PUT/DELETE etc covered above; click remaining verbs only once | No duplicate click: one action per route. Stop immediately on any out-of-order ACK/route. |
| 12 | Bare-parent, explicit-inherited/selected response, direct-child target, data-hx alias | One HTTP ACK each. Assert actual target and decoy/outside-sibling effects: bare inheritance disabled; explicit inherited target works; direct child overrides; alias invokes configured route. |
| 13 | Config-cancel, then before-request-cancel | One no-ingress ACK each. Config cancellation stops before before/finally; before cancellation records config+before+finally and eventual control/indicator release. |
| 14 | HTTP 418 then 204 | One HTTP ACK each; 418 response-error and actual body swap; 204 leaves target unchanged with correct lifecycle. Browser console resource diagnostic for intentional 418 is permitted only when page receipt passes. |
| 15 | Process supported subtree twice, then once control | Process-twice has no request ACK and does not generate application ingress. Once control then has exactly one HTTP ACK. |
| 16 | Insert request; click inserted control after it appears | One HTTP ACK for insertion and one for the inserted route. Check inserted element/target identity and exact URL. |
| 17 | Labeled programmatic detached-source click | One no-ingress ACK; saved detached source does not dispatch; actual global server count unchanged. |

For each fresh `profile=prefix-meta`, `profile=no-inheritance`, and
`profile=append-order` startup page, retain the selected four-mode context and
perform only its enabled profile action after readiness:

| Profile | Startup and one native action | ACK expectation |
| --- | --- | --- |
| `prefix-meta` | Before runtime loading, inject `prefix=x-hx-`, `metaCharacter=@`; click `prefix-meta-button` with inherited `this` target. | One HTTP ACK with actual ctx.target equal to the live target; source is detached after swap; the original outside sibling is the same node with unchanged text. Then detached-source check may run as the separately labeled no-ingress ACK. |
| `no-inheritance` | Before runtime loading, inject `implicitInheritance:false`; click `no-inheritance-button`. | One HTTP ACK; X-Append is `child`, X-Parent absent, query includes child only. |
| `append-order` | Before runtime loading, inject `implicitInheritance:true`; click `append-order-button`. | One HTTP ACK; X-Append is `child`, inherited X-Parent is `present`, query preserves specified parent/child ordering. |

On every page the observer executes the real public `runtime.__HCON` object
against the frozen parse/split/merge examples and falsey/empty input corpus.
Mismatch fails startup before controls are enabled. The HCON check itself has no
request ACK. The malformed hx-vals action above is a separate real runtime
error/zero-ingress ACK, not a synthetic event.

No-request ACK roster: DIALOG, both invalid-form paths, malformed HCON, both
guest action controls, config-cancel, before-request-cancel, detached-source
check. Every ordinary request produces one ACK only after its matching actual
finally phase and one matching server receipt. Automatic baseline/asset checks,
file preparation, subtree processing and startup HCON assertions do not produce
application request ACKs. The live `/receipts?runId=...` endpoint is a separate
read-only server record; the protocol checker is a separate actual Fetch run
covering four positive receipts, five intentional rejects, held partial body,
and unknown route. CRC's frozen-backend receipts transfer only to exact matching
bytes; changed include oracle remains candidate-pending.

### Additional configured test paths and exact owner boundary

Every line in the Arc01 88-path runner reverse map follows the mapped matrix
requirement IDs at `v4-contract-matrix.md` table “Exact path set”. The 25-path
S2 working list is a selected subset of that runner set. The named S2 cases
above are the explicit request/config/form subset. For the remaining census
rows, assign their exact case IDs to these matrix owners rather than expanding
S2:

- S05: `attributes/hx-trigger.js`, `hx-on.js`, `hx-confirm.js`, trigger parser,
  initializer, cancel, queue, header-trigger, and trigger delivery test rows;
  plus `__handleTriggerEvent.js:11,19,28,37`.
- S03/S06: swap/status/response/extension host rows; `hx-status.js` all ten;
  `end2end/events.js` rows listed above outside 11,21,90.
- S06/S07/S08: swap/morph/history rows, with exact files and line declarations
  from the Arc01 reverse-map group table.
- S09: `hx-disable.js` seven cases, security, public API/default/logging and
  broad guest/CSP rows. The two exact guest action literals in this S2 fixture
  cover request-local guest behavior only.
- S03/S04/S07/S08/S09 retain their named config fields below and all their
  mapped case rows. S03 status and S09 disable are not S2 case-count additions.
- Arc04: SSE parser/takeover/cursor/async cleanup; Arc10: live runtime and
  benchmark. Other extensions are explicit host consumers/exclusions per
  `V4-OTHER-EXT`; no translation is claimed.
- Manual paths in `v4-manual-paths.txt` stay manual, unrun or excluded exactly
  as specified by the matrix's “Manual, support and out-of-glob reverse
  dispositions”; package-form census stays Arc05; historical V2 `case-index.tsv`
  is excluded.

The master census has 1,846 declarations; this report does not claim all were
individually replayed or all 356 union declarations are S2 owned. The exact
line-level inclusions and exclusions above are the operative S2 owner set;
all remaining entries retain the matrix owner, source-only status, manual
status, or explicit exclusion and remain unexecuted unless a separately linked
real log says otherwise.

## All 128 public reference paths: disposition rule

The exact 128 names remain in `v4-reference-paths.txt`; every name is assigned
by the following non-overlapping path-group rules, which match the matrix's
field/test reverse map. Page existence or a browser fixture does not transfer
the page's full contract to S2.

| Exact reference path group | Single primary owner / S2 treatment |
| --- | --- |
| `01-attributes/01-hx-get.md` through `06-hx-query.md` | S2 method/action/channel/body contract; six verbs including literal QUERY. |
| `01-attributes/12-hx-vals.md`, `13-hx-include.md`, `18-hx-headers.md`, `19-hx-encoding.md`, `24-hx-validate.md` | S2 request data/headers/encoding/validation. Page 19 and 24 were explicitly restored into the direct reference set. |
| `01-attributes/25-hx-disable.md` | S09 security/cleanup; S2 fixture's control release is only a request-lifecycle observation. |
| `01-attributes/30-hx-status.md` | S03 status/response handling. |
| `01-attributes/31-hx-action.md`, `32-hx-method.md`, `33-hx-config.md` | S2 method precedence and request/config merge. `32-hx-method.md` is the independently identified missing direct reference. Config beyond four S2 fields follows its named config owner below. |
| Remaining `01-attributes` pages: 07–11, 14–17, 20–23, 26–29, 34–36, and index | Matrix owners: S05 triggers/events; S06 swap/indicator/preserve; S08 history; S09 API/security; no broad S2 ownership. |
| `02-headers/01-HX-Request.md` through `05-HX-Target.md` | S2 observes actual request context/HTTP headers, including explicit HX-Request-Type page 02 and HX-Target page 05. The remaining source/current/source-target headers are exact receipt observations, not a promise to port all header behavior. |
| `02-headers/06-HX-Boosted.md` | S03/S05 boost contract. |
| `02-headers/07-HX-History-Restore-Request.md`, `19-HX-Push-Url.md`, and header pages 11–13,17–18 | S08 history/navigation. |
| `02-headers/10-HX-Trigger.md` | S05 trigger/event header behavior. |
| `02-headers/14-HX-Retarget.md`, `15-HX-Reswap.md`, `16-HX-Reselect.md` | S06 response/swap. Header index is navigation only. |
| `03-events/01-htmx-config-request.md` through `04-htmx-finally-request.md`, plus `35-htmx-before-response.md` | S2 request-context lifecycle/observable ordering. `11-htmx-error.md` is directly relevant only to the malformed leading-JSON negative; generic error semantics remain S03/S09. |
| `03-events/05`–`09`, `25`, `36`–`37` swap/settle/cleanup pages | S06 lifecycle. |
| `03-events/10`, `32`–`34` | S05 confirmation/trigger delivery. |
| `03-events/12` | S04 timeout/abort. |
| `03-events/13`–`17` | S09 initialization/process/public API. |
| `03-events/19`–`23` | S08 history. |
| `03-events/26`, `38` | S03/S06 view-transition/response-error. Event index is navigation only. |
| `04-config/06-htmx-config-implicitInheritance.md`, `10-htmx-config-mode.md`, `15-htmx-config-prefix.md`, `25-htmx-config-metaCharacter.md` | S2 fields, with exact startup/native actions in the profile table. |
| `04-config/02 defaultSwap`, `07 includeIndicatorCSS`, `08 indicatorClass`, `16 requestClass`, `18 transitions`, `20 defaultFocusScroll`, `21 defaultSettleDelay`, `22 inlineScriptNonce`, `26 allowEmptySwapAfterOOB` | S06. |
| `04-config/03 defaultTimeout` | S04. |
| `04-config/04 extensions`, `14 noSwap` | S03. |
| `04-config/05 history` | S08. |
| `04-config/11 morphIgnore`, `12 morphSkip`, `13 morphSkipChildren`, `24 morphScanLimit` | S07. |
| `04-config/01 general htmx-config`, `09 logAll`, `19 version` and index | S09 general configuration/API boundary; named member assignments override only where listed above. |
| `05-methods/08-htmx-process.md` | S2's actual ShadowRoot root input is a focused process seam; general process API is S09. |
| Other `05-methods` files 01–07, 09–13, and index | S09 public API, except extension registration/host interaction in S03. |
| `06-tags/01-hx-partial.md` | S2 verifies actual HX-Request-Type `partial` wire value only. |
| `06-tags/index.md`, `reference/index.mdx` | Navigation/inventory only, S09 general docs. |

The direct S2 reference correction set is explicit: hx-encoding page 19,
hx-validate page 24, hx-method page 32, HX-Request-Type page 02 and HX-Target
page 05, plus request/action/verb/query/vals/include/header/config/event items
identified in the table. The prior “21 direct refs” label is not used as a
complete denominator. S2 does not absorb `hx-disable` or `hx-status` by
proximity.

## All 23 exact HtmxConfig member dispositions

Names are from `src/htmx.d.ts` and Arc01 matrix; each receives one implementation
owner. Static source/default readback is not behavior acceptance.

| Member | Owner | S2 evidence/disposition |
| --- | --- | --- |
| `logAll` | S09 | Not S2; general logging/default/API contract. |
| `prefix` | S2 | Profile starts with startup meta `prefix=x-hx-`; x-hx control and @ meta selector. |
| `transitions` | S06 | Not S2; swap transition behavior. |
| `history` | S08 | Not S2; navigation/history behavior. |
| `mode` | S2 | Config mode restored to global value; trusted config event selects same-origin cors and server checks Sec-Fetch-Mode. |
| `defaultSwap` | S06 | Not S2; swap behavior. |
| `defaultFocusScroll` | S06 | Not S2; swap/focus/scroll. |
| `defaultSettleDelay` | S06 | Not S2; settle behavior. |
| `indicatorClass` | S06 | Not S2; indicator lifecycle. |
| `requestClass` | S06 | Not S2; request indicator lifecycle. |
| `includeIndicatorCSS` | S06 | Not S2; indicator asset/default. |
| `defaultTimeout` | S04 | Not S2; timeout/abort. |
| `inlineScriptNonce` | S06 | Not S2; script/swap processing, S09 security cross-reference. |
| `extensions` | S03 | Not S2; extension host/response registration. |
| `morphIgnore` | S07 | Not S2; morph. |
| `morphScanLimit` | S07 | Not S2; morph. |
| `morphSkip` | S07 | Not S2; morph. |
| `morphSkipChildren` | S07 | Not S2; morph. |
| `noSwap` | S03 | Not S2; status/response decision; S06 resulting swap. |
| `implicitInheritance` | S2 | Fresh false/true startup profiles compare parent bare vs append behavior; actual native headers/query are the discriminator. |
| `metaCharacter` | S2 | Startup meta uses `@` before selector snapshots with `x-hx-` prefix. |
| `allowEmptySwapAfterOOB` | S06 | Not S2; swap/OOB. |
| `live` | S09 config/core-hook contract; implementation Arc10 | Not S2 implementation; preserve cross-owner lifecycle hooks only. |

## Limits and current status

The above is static disposition only. It is not 356 executed tests, 1,846
completed tests, 128 validated public-page claims, or 23 accepted config
behaviors. S2 direct static set is the three explicit cohorts (77 HCON, 27
request handler, 3 request events, 8 validation/form end-to-end declarations)
plus the exact request/form/config cases in the initial 312 working paths after
case-specific split from cross-owner families. The initial 312 path set is not
relabelled wholesale as S2-owned. Five HCON pollution cases remain source-only.
Native fixture actions are expected evidence, but none of these action rows is
browser-executed in this record. The independent CRC review of the frozen
candidate and all final native/build gates remain open.
