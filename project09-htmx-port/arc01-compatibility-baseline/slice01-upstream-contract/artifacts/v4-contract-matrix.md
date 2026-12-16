# v4.0.2 contract matrix (CC candidate)

Evidence strength: attested static source, declaration, documentation and case-index inspection. The upstream runner and tests were not run. Stable requirement IDs use V4-*. A case ID is test/tests/<path>:<line>, as indexed in the sibling v4-static-case-census.txt; the row retains the literal declaration line/title.

## Authority and denominator

The authority is the frozen Git tree b3ad39a947fe6ee48dd5e9958959e24964dac430. Use dist assets for later delivered-browser comparisons, src for implementation/test provenance, src/htmx.d.ts and dist/htmx.d.ts for declared APIs, and versioned www/src/content documentation as explanatory evidence. Disagreements stay explicit.

The runner config selects exactly 88 paths from test/tests/**/*.js. A static lexical query found 1,846 it/test declaration starts: 1,844 non-skipped declarations and two explicit it.skip declarations at test/tests/attributes/hx-get.js:19 and test/tests/end2end/basic-history.js:149. No only/todo declarations were detected. hx-trigger.js lines 76 and 140 each wrap a declaration in a loop over two alternatives; those two potential extra registrations are separately recorded and do not change the lexical count. Assertions, nested observations, execution results and dynamic outcomes are not counted. The index is a declaration inventory, not evidence that any case passed.

Public reference denominator: 128 exact files under www/src/content/reference, enumerated repository-relatively in v4-reference-paths.txt. Attribute files map to V4-ATTR-VERBS, V4-FORM-VALUES, V4-TRIGGERS, V4-ATTR-INHERIT, V4-DOM-SWAP, V4-HISTORY, V4-SECURITY and V4-CONFIG; header files map to V4-HTTP-HEADERS-STATUS and V4-HISTORY; event files map to V4-EVENTS, V4-REQUEST-CONTEXT, V4-TRIGGERS and V4-SSE-TAKEOVER; config files map to V4-CONFIG; method files map to V4-API and V4-EXT-HOST; tags map to V4-ATTR-VERBS and V4-FORM-VALUES. Each individual declaration/reference remains identified by the exact versioned filename and its semantic item in the path list; index files and reference/index.mdx are retained as navigation records, not extra API declarations. All requirement groups are finite and row IDs are stable. The separate versioned www/src/content/docs.md and docs-nav.html are navigation/overview inputs, classified with the docs/extensions group in v4-versioned-doc-paths.txt. The complete source extension population is 17 src/ext files; hx-sse and hx-live are directly scoped, while the remaining 15 are inventoried as extension consumers/exclusions by V4-OTHER-EXT and the release-tree index. Other www/src/content files are release-site material (posts, examples, media and presentation content), excluded from the package contract because they do not declare the public core/SSE compatibility surface.

v4-runner-paths.txt lists the 88 configured paths; v4-case-file-counts.txt gives their query-derived lexical counts; v4-static-case-census.txt lists the declarations; v4-all-test-paths.txt inventories the tracked test tree. There are 27 manual paths, three test/lib support files, and out-of-glob test/test.html, test/debug.html and four test/scratch HTML files. All are classified below. No case was executed.

## Requirements

Every cited declaration below is enumerated by repository-relative path and line in the case census. The current target is Arc09 core, Arc04 SSE, Arc05 package, Arc10 live; historical Arc03 numbers in retained records are not current ownership.

| ID | Observable contract; source/type/doc witnesses | Static case population | Needed proof / owner / status |
|---|---|---|---|
| V4-HCON | HCON supports JSON fallback, flags, scalar values, quoting, dotted paths, empty input, splitting/merge. src/htmx.js:3-93; HtmxConfig and HxLive config in src/htmx.d.ts:1-145; www/src/content/docs/hcon-guide.md. | unit/HCON.js; attributes/hx-config.js; ext/hx-sse.js and ext/hx-live.js. | Real parser/config controls; hostile proto behavior remains source-only. Arc09, open. |
| V4-ATTR-VERBS | hx-action/get/post/put/patch/delete choose method/action, with v4 form inclusion policy. src/htmx.js:333-352; HtmxRequestOptions; whats-new-in-htmx-4.md. | attribute verb files, end2end/core.js, unit/__determineMethodAndAction.js. | Native controls and server receipt. Arc09, open. |
| V4-FORM-VALUES | FormData, successful controls, submitters, validation, include/query/vals, GET/DELETE URL and body encoding preserve v4 semantics. src/htmx.js:333-442; HtmxRequestOptions/HtmxRequestCtx. | attributes/hx-include.js, hx-query.js, hx-vals.js; unit/__collectFormData.js and __issueRequest.js; end2end/core.js. | Real requests for method/body and shadow-root collection; old parameter-filter row remains. Arc09, open. |
| V4-REQUEST-CONTEXT | A live mutable ctx/request/response reference; config event mutation precedes encoding; raw Response is unconsumed before response hooks; cancellation/finalization order is stable. src/htmx.js:386-431,575-639; HtmxRequestOptions, HtmxResponse, HtmxRequestCtx and HtmxEventMap; htmx-events-guide.md. | end2end/events.js; unit/__issueRequest.js and __handleHxHeadersAndMaybeReturnEarly.js. test/tests/ext/hx-prompt.js:52 and unit/__issueRequest.js replace ctx.fetch: inspectable mock cases only. | Real HTTP receipt, live references, cancellation and body-consumption boundary. Arc09, open. |
| V4-TRIGGERS | HCON trigger grammar, filters/selectors/options, once/changed/delay/polling/intersection and queue separation from hx-sync. src/htmx.js:322-332,734 onward; HtmxEventMap; HCON and migration docs. | attributes/hx-trigger.js; unit/__parseTriggerSpecs.js, __initializeTriggers.js, __handleTriggerEvent.js, __shouldCancel.js; end2end/cancel-behavior.js. | Native activation and real timer/race proof; parser declarations are not delivery. Arc09, open. |
| V4-CONFIG | Exact HtmxConfig members: logAll, prefix, transitions, history, mode, defaultSwap, defaultFocusScroll, defaultSettleDelay, indicatorClass, requestClass, includeIndicatorCSS, defaultTimeout, inlineScriptNonce, extensions, morphIgnore, morphScanLimit, morphSkip, morphSkipChildren, noSwap, implicitInheritance, metaCharacter, allowEmptySwapAfterOOB, live. src/htmx.d.ts:23-145 and runtime config; config and migration docs. | hx-config/status/headers/disable, unit htmx.config.* and __handleStatusCodes.js, extension config tests. | Reconcile every member/default with source and real public observation. Arc09, open. |
| V4-ATTR-INHERIT | Explicit :inherited and :append, disabled-by-default inheritance, aliases/prefix and precedence across target/select/swap/headers/trigger/config. src/htmx.js:245-321; HtmxConfig; migration/HCON docs. | hx-config, hx-headers, hx-include, hx-query, hx-trigger, hx-vals; unit htmx.config.* and attribute-value/object cases. | Native parent/child requests plus shadow-root control. Arc09, open. |
| V4-EVENTS | Runtime lifecycle includes config:request, before:request, before:response, after:request, before:swap, after:swap, after:settle, finally:request, error/history/extension events; typed details and cancellation. HtmxEventMap src/htmx.d.ts:450-638; source dispatch sites; htmx-events-guide.md. | end2end/events.js; unit/on.js, trigger.js, __handleTriggerEvent.js and __handleTriggerHeader.js. | Reconcile complete typed map with source/docs and native event order/details. Arc09, open. |
| V4-HTTP-HEADERS-STATUS | Request identifiers include HX-Request-Type full/partial; response retarget/reswap/reselect/location/push/redirect/trigger; default no-swap 204/304 and other status behavior. src/htmx.js:432-454,575-678; declarations and release/migration docs. | hx-headers/status; end2end/basic-history.js:517-562; unit headers and status/header helpers. | Real 204/304/4xx/5xx receipts plus DOM/events. Arc09, open. |
| V4-DOM-SWAP | Fragment selection, ordinary swaps, OOB/partial order, morph/preservation/focus/scroll, cleanup, empty-OOB and inserted processing. src/htmx.js swap/process path; HtmxSwapContext; morphing-swaps and migration docs. | hx-select, hx-select-oob, hx-swap, hx-swap-oob, hx-preserve; end2end/oob.js and strip.js; unit swap/morph/fragment tests. | Real DOM, sibling/node identity and order. Arc09, open. |
| V4-HISTORY | No v2 localStorage page cache; navigation restore refetches and swaps body/history element; full/partial headers differ; superseded restore abort and reload mode differ. src/htmx.js history path; HtmxHistoryDetail; release docs. | end2end/basic-history.js; unit history update/action; hx-history*, push-url cases. | Native browser back/forward and server log. Arc09, open. |
| V4-SECURITY | Request mode/origin policy, hx-disable/ignore, eval/script and validation controls. Source config/request path; config/type and migration docs. | unit execute-JS; attributes/hx-disable; manual hx-csp files and ext/hx-csp.js are excluded extension inputs. | Harmless native controls; no exploit proof. Arc09, open. |
| V4-API | Htmx members: version, config, live?, ajax, find, findAll, on, onLoad, initialize, process, registerExtension, trigger, timeout, parseInterval, swap. Htmx interface src/htmx.d.ts:664-747 and runtime object. | unit API-shaped bootstrap/package/on/process/trigger/timeout/parseInterval/logger/swap/ajax; end2end/events.js. | Exact member/type/docs crosswalk and public consumer proof. Arc09/Arc05, open. |
| V4-EXT-HOST | Hook registration/approval/duplicate behavior, event hooks, callbacks and internal API. src/htmx.js:230-238; extension-authoring guide. Source returns false for denied or duplicate and falls through with undefined for successful registration; declaration src/htmx.d.ts:733 says void. | unit/bootstrap.js, __findAllExt.js, package.js and listed ext consumers. | Preserve source/type difference; native registration/load/repeat and instance checks. Arc09/Arc05, open. |
| V4-SOURCE-SEAMS | Runner source-only __ members are rewritten to private # in release build. src/htmx.js and package.json build:iife/build:esm recipe; full usages in v4-hidden-source-seams.txt. | many unit, history, SSE, live and extension tests; raw references indexed separately. | Map seam assertions to public/native observation or irreducible owned gap; never promise hidden dist API. Arc09, open. |
| V4-SSE-TAKEOVER | SSE takes text/event-stream before core reads response.text(); ctx.extensionPromise holds request; releaseOn/hx:release settles ownership; core finally awaits completion. SSE src/ext/hx-sse.js:118-135,382-398; core src/htmx.js:596-597,626-638; SSE docs. | ext/hx-sse.js lines 319+, 1608-1765; static only. | Real finite POST stream and persistent GET; observe release via indicator/queue, continued stream and terminal cleanup. Do not assume ordinary after:request. Arc04, open. |
| V4-SSE-PARSER | Incremental decoder/line fields, BOM/comments/data/event/retry and ID handling. src/ext/hx-sse.js:38-115,267-316; SSE docs. | ext/hx-sse.js parser cases. | Real byte-chunk boundary cases. Arc04, open. |
| V4-SSE-CURSOR | Last event ID retained/inherited; empty ID clears stale reconnect header; NULL-containing ID ignored; server owns replay. src/ext/hx-sse.js:58-110,270-277; SSE docs. | ext/hx-sse.js:96-123 reconnect; 129-147 inherited; 149-197 reset/header; 199-256 id-only/reset; 258-279 NULL; 1440-1504 mocked replay. | Real server observes stable ID, inherited ID, empty data/id-only, NULL ID and absence of stale header. No client deduplication inference. Arc04, open. |
| V4-SSE-ASYNC-CLEANUP | waitUntil settlement, named event vs unnamed swap, removal/close/abort cleanup. src/ext/hx-sse.js:276-327 and cleanup path; SSE docs. | ext/hx-sse.js:319+,1173-1415. | Real listener order, close reason and DOM removal cleanup. Arc04, open. |
| V4-LIVE-INVENTORY | Same-tree hx-live types/source/dist/tests/docs and required core scope/morph/lifecycle hooks. src/ext/hx-live.js, HxLive declarations, hx-live docs. | ext/hx-live.js (209 lexical); manual/hx-live/index.html. | Runtime/effects in Arc10; preserve hooks in Arc09. Open. |
| V4-OTHER-EXT | Other extensions are host consumers or explicit exclusions, never silently included in core/SSE translation. | htmx-2-compat, hx-alpine-compat*, hx-csp, hx-download, hx-head, hx-history-cache, hx-multipart, hx-pending, hx-preload, hx-prompt, hx-upsert, hx-ws; tree index retains source/dist/assets. | No translation claim. Use unmodified consumer only for host proof. Arc09 interface, Arc05 package. Open. |
| V4-PACKAGE-FORMS | Registry main is classic, module is ESM with default/global adapter, types path set, no exports map; core/SSE separately selectable, live later. package.json, tarball and type source. | unit/package.js and ext setup; all 73 package files indexed. | Real lykn build/dist, staged fresh consumer no-import/root/root+SSE, broken sibling, cold ESM, classic global, order/repeat/instance and type consumer. Arc05, open. |

### Declaration and documentation alignment

Top-level declaration types/interfaces are HxLive namespace, HtmxConfig, HtmxSwapContext, HxLive namespace/interfaces, HtmxRequestOptions, HtmxResponse, HtmxRequestCtx, HtmxHistoryDetail, HtmxEventMap, HtmxEvent, HtmxAjaxOptions and Htmx. The event guide describes several ctx fields as writable at stages while type nullability/requiredness is narrower; compare source/type/docs rather than silently selecting one. HxLive is Arc10 except core hooks.

### Reverse map: all configured runner paths

The 88 exact paths and declaration counts are in the sibling query outputs. Every case line in a file below maps to the named requirement group.

| Exact path set | Requirement IDs |
|---|---|
| attributes/hx-action.js, hx-delete.js, hx-get.js, hx-patch.js, hx-post.js, hx-put.js | V4-ATTR-VERBS, V4-FORM-VALUES, V4-HTTP-HEADERS-STATUS |
| attributes/hx-config.js, hx-status.js, hx-headers.js, hx-disable.js | V4-HCON, V4-CONFIG, V4-HTTP-HEADERS-STATUS, V4-SECURITY |
| attributes/hx-include.js, hx-query.js, hx-vals.js | V4-FORM-VALUES, V4-ATTR-INHERIT |
| attributes/hx-indicator.js | V4-CONFIG, V4-SSE-TAKEOVER (release signal) |
| attributes/hx-on.js, hx-confirm.js, hx-trigger.js | V4-TRIGGERS, V4-EVENTS, V4-ATTR-INHERIT |
| attributes/hx-boost.js, hx-preserve.js, hx-select.js, hx-select-oob.js, hx-swap.js, hx-swap-oob.js | V4-DOM-SWAP, V4-HISTORY, V4-ATTR-INHERIT |
| end2end/basic-history.js | V4-HISTORY, V4-HTTP-HEADERS-STATUS, V4-SOURCE-SEAMS; skip at line 149 retained |
| end2end/cancel-behavior.js | V4-TRIGGERS, V4-REQUEST-CONTEXT, V4-SECURITY |
| end2end/core.js | V4-ATTR-VERBS, V4-FORM-VALUES, V4-DOM-SWAP |
| end2end/events.js | V4-REQUEST-CONTEXT, V4-EVENTS, V4-HTTP-HEADERS-STATUS |
| end2end/oob.js, end2end/strip.js | V4-DOM-SWAP |
| ext/hx-sse.js | V4-SSE-TAKEOVER, V4-SSE-PARSER, V4-SSE-CURSOR, V4-SSE-ASYNC-CLEANUP |
| ext/hx-live.js | V4-LIVE-INVENTORY |
| ext/htmx-2-compat.js, hx-alpine-compat-history.js, hx-alpine-compat.js, hx-csp.js, hx-download.js, hx-head.js, hx-history-cache.js, hx-multipart.js, hx-pending.js, hx-preload.js, hx-prompt.js, hx-upsert.js, hx-ws.js | V4-OTHER-EXT; selected registration observations may support V4-EXT-HOST, but no translation |
| unit/HCON.js, htmx.config.implicitInheritance.js, htmx.config.metaCharacter.js, htmx.config.prefix.js | V4-HCON, V4-CONFIG, V4-ATTR-INHERIT |
| unit/__attributeValue.js, __getAttributeObject.js, __queryEltAndDescendants.js, __resolveTarget.js, __findAllExt.js | V4-ATTR-INHERIT, V4-DOM-SWAP, V4-SOURCE-SEAMS |
| unit/__collectFormData.js, __determineMethodAndAction.js | V4-ATTR-VERBS, V4-FORM-VALUES, V4-SOURCE-SEAMS |
| unit/__issueRequest.js, __extractHxHeaders.js, __extractFilter.js, __handleHxHeadersAndMaybeReturnEarly.js, __handleStatusCodes.js, headers.js, ajax.js | V4-REQUEST-CONTEXT, V4-HTTP-HEADERS-STATUS, V4-SOURCE-SEAMS |
| unit/__getRequestQueue.js, __shouldCancel.js, __shouldBoost.js, __handleTriggerEvent.js, __handleTriggerHeader.js, __initializeTriggers.js, __parseTriggerSpecs.js, __trigger.js, trigger.js | V4-TRIGGERS, V4-EVENTS, V4-SOURCE-SEAMS |
| unit/__parseSwapSpec.js, __normalizeSwapStyle.js, __makeFragment.js, swap.js, morph.js, process.js | V4-DOM-SWAP, V4-SOURCE-SEAMS |
| unit/__handleHistoryUpdate.js, __resolveHistoryAction.js | V4-HISTORY, V4-SOURCE-SEAMS |
| unit/__disableEnableElements.js, __showHideIndicators.js, __executeJavaScript.js | V4-SECURITY, V4-REQUEST-CONTEXT, V4-SOURCE-SEAMS |
| unit/bootstrap.js, __findAllExt.js, package.js | V4-API, V4-EXT-HOST, V4-PACKAGE-FORMS |
| unit/on.js, timeout.js, parseInterval.js, logger.js | V4-API, V4-EVENTS |

The exact source paths are prefixed by test/tests/ in v4-runner-paths.txt and v4-case-file-counts.txt. No unit/extensions.js exists; extension host population is the actual listed files and extension consumers.

### Manual, support and out-of-glob reverse dispositions

All 27 manual paths are in v4-manual-paths.txt. Exact path groups:

| Path group | Requirement or exclusion |
|---|---|
| test/manual/server.js, cors.html | V4-REQUEST-CONTEXT/V4-SECURITY native server fixture inputs, unrun. |
| download-example.js; htmax.html | Download extension excluded; htmax inventory only. |
| history-autotest.js; hx-redirect-indicator.html | V4-HISTORY / V4-HTTP-HEADERS-STATUS manual inputs, unrun. |
| hx-csp/index.html, hx-csp/alpine.html, hx-csp/csp-server.js | V4-SECURITY / V4-OTHER-EXT CSP exclusion. |
| hx-custom-tag-extension.html | V4-EXT-HOST consumer; no extension translation. |
| hx-head/index.html, hx-head/page2.html | V4-OTHER-EXT head exclusion. |
| hx-live/index.html | V4-LIVE-INVENTORY Arc10 only. |
| hx-preload/index.html, hx-preload/page2.html, hx-preload/fragment.html | V4-OTHER-EXT preload exclusion. |
| sse.html | V4-SSE-* manual input, unrun. |
| WS_README.md, ws-server.js, ws.html | V4-OTHER-EXT websocket exclusion. |
| upgrade/index.html, upgrade/app/static/js/app.js, upgrade/app/static/js/extensions.js, upgrade/app/templates/base.html, upgrade/app/templates/django/contact.html, upgrade/app/templates/partials/item-list.html, upgrade/app/templates/partials/sse-feed.html | Generic versioned upgrade inputs to V4-ATTR-VERBS/V4-HISTORY/V4-SSE-CURSOR; no external consumer identity/adoption. |

test/lib/fetch-mock.js and helpers.js support mocked runner cases; alpine.js serves excluded Alpine tests. These are inspectable, not acceptance services. test/test.html, debug.html and scratch/{demo,fragment,browser-indicator,transition}.html are outside the runner glob and add zero declarations. The complete tracked test path list remains in v4-all-test-paths.txt.

### Source/distribution disagreements and static seams

- Runner loads src, not shipped dist or registry package. It does not establish real network/browser behavior.
- Package recipe rewrites __ into private #, shielding __proto__. Source-only htmx.__ cases require a public/native oracle or named gap.
- Registry ESM appends default export and window.htmx when window exists; upstream cold initialization uses document and is not a cold-import success claim.
- Source registerExtension returns false on denied/duplicate and undefined on success; declaration says void. Preserve exact difference.
- Events guide and declarations differ in some mutability/nullability; source is static control-flow witness, native browser remains behavioral proof.
- SSE mock replay constructs server-side replay logic from Last-Event-ID; it cannot prove client de-duplication or actual server replay.

### Retained v2 crosswalk

Every v2 receipt stays pinned to its original 2.0.11/source/compiler inputs. No v2 result is v4 acceptance.

| Retained work | v4 disposition/new oracle | Owner and re-entry |
|---|---|---|
| Arc02 S01 GET/selected response/swap/package route | Changed, reusable with new oracle: Fetch, hx-action, ctx and v4 status handling | Arc09 native request sentinel |
| Arc02 S02 form/basic verbs/ordered body/header/mutation | Changed: v4 FormData, submitter, GET/DELETE policy, headers and errors | Arc09 |
| Arc02 S03 ordinary styles/timing/classes/inserted control | Changed: v4 morph/OOB/partial/order/settle contracts | Arc09 |
| Arc02 follow-up initial BODY htmx:load | Unresolved, new v4 startup oracle; retain actual old gap | Arc09 lifecycle |
| Arc02 matching-ID attributesToSettle class/style/width/height | Reusable with new oracle; do not confuse with distinct-ID lifecycle classes | Arc09 swap/settle |
| Arc02 full values/filter/include/validation/multipart/triggers | Changed; use v4 type/source and retain shadow-root question | Arc09; multipart extension itself excluded |
| Arc02 sync/abort/errors/events/API/history/OOB/partials/extensions | Changed; map to V4-TRIGGERS/REQUEST-CONTEXT/EVENTS/HISTORY/DOM-SWAP/API | Arc09 |
| Arc02 SSE absent product entry/stub | Changed, separately owned; same-tree v4 SSE replaces old package target | Arc04 after takeover/release proof |
| Arc02 delivery/types/license/reproduction | Changed; metadata is not useful-types or Lykn package proof | Arc05 build/dist/notice gate |
| Arc02 ADT and consl outcomes | Separately owned; no dependency without a concrete v4 caller | Arc07 / Arc08 if caller appears |
| Arc02 downstream/project acceptance | Outside this matrix; no private IDs or paths imported | Application maintainers / Operator |
| Arc03 S01 process lifecycle and S02 queries/inheritance | Reusable with new v4 oracle; old evidence remains historical | Arc09 |
| Arc03 S03 config/startup | Changed: old defaults do not equal v4 HtmxConfig; BODY load stays explicit | Arc09 |
| Arc03 S04 ordinary trigger and S11 timed/viewport accepted work | Changed: v4 syntax/delivery and two loop sites need v4 mapping | Arc09 |
| Arc03 S05 B08 request-values/cache subset | Changed/reusable where caller aligns; retain unsupported in-app prompt observation. No prompt behavior is inferred as core unless release source does so. | Arc09 values; prompt extension excluded |
| Arc03 S05 remainder and S06-S10 open work | Still open; no v4 row waived. Map to request scheduling/security, swaps/history, API/host and full census requirements above. | Arc09 |
| Arc03 retained BODY, matching-ID, source-only helper, values, API and event follow-ups | Retained/rebased to V4-API/EVENTS/DOM-SWAP/REQUEST-CONTEXT; private # helpers are not shipped API. | Arc09 |
| Arc03 historical Arc07/Arc08 cross-links | Separately owned; forward only a concrete v4 caller. | Arc07 / Arc08 |

Arc03's historical ledger denominator was 862 ordinary core declarations plus one skip; it is not this v4 lexical corpus of 1,846 declarations. Arc03 completed v2 S01, S02, S03, S04, S11 and a bounded S05 B08 set; its remaining S05 and S06-S10 work remains open in historical v2 records. Full-core composition stayed open. The original prompts, failures, reviews, indexes and close bytes are preserved.
