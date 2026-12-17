# Project09 Arc09 Slice02 — refinement04 composed static freeze

This is the immutable composed source/output checkpoint for the fourth of five
review-return refinements. It is submitted for independent CRC source and
fixture review only. It is not an S2 acceptance, a browser-ready served freeze,
or permission to commit, run the fixture server, run full `make check`, stage a
package, or operate the IAB.

## Identity and exact contents

- Source home: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`
- Branch/HEAD: `codex/project09-arc09-core`, `d3d4be70f3fdd580e265da0b0dfcd9c53f118c91`.
- Canonical assignment: planning commit
  `b5698a49c8741b5228a98564b62e5a2fdca01afe` (Slice02 plan v1.9 and ledger).
  Refinement04 prefreeze calibration is recorded in the committed planning
  artifacts; the exact source/private-seam boundary and selector-owner
  clarification are retained at planning commits `e0ca5382` and `0dff06a5`.
- Tree is deliberately dirty on exactly the eight authorized paths. No source
  commit has been made; no unrelated files are staged.
- Source hashes: `source.sha256`. The eight paths are the runtime Lykn module,
  two owned READMEs, fixture HTML, fixture server and observer Lykn, protocol
  checker Lykn, and receipt-reader Lykn.
- Product outputs: five exact files under `emitted/product/htmx/`: `mod.js`,
  `runtime.js`, `v4-runtime.js`, `v4-hcon.js`, and `browser.js`.
- Fixture outputs: current `main.js` and `observer.js`, plus byte-identical
  current-source `protocol-check.js` and `receipt-reader.js` under
  `emitted/fixture/`.
- The final attempt20 native parser output is kept separately under
  `emitted/parser-esbuild-attempt20/`; it is never a served asset. The earlier
  attempt19 parser output under `emitted/parser-esbuild-0.25.5/` remains
  historical input and is superseded for the final observer bytes.
- Previous static freezes 01 and 02 remain unchanged at
  `/private/tmp/lykn-p09-s02-static-review-01` and
  `/private/tmp/lykn-p09-s02-refinement04-static-review-02`.
  Provisional composed freeze03 is also preserved unchanged and superseded by
  this freeze04.

Pins reverified from bytes: compiler `target/release/lykn` SHA-256
`ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`; Deno
2.9.6 at `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`; native
esbuild 0.25.5 at
`/private/tmp/lykn-htmx-baseline.nAtBUK1S/bundler-preflight/deno-cache/dl/esbuild-0.25.5-1/esbuild-darwin-arm64`,
SHA-256 `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.
Pinned upstream is `htmx@4.0.2` commit
`b3ad39a947fe6ee48dd5e9958959e24964dac430` from the verified upstream tree.

## Refinement04 source and oracle changes

The runtime now stores the raw event value in `ctx.request.submitter`; the
local inferred submitter remains local to successful-control collection. The
fixture distinguishes raw undefined from a derived named button by retaining
native event type, `typeof`, and submitter ID fields. It checks request form
identity and ID plus `credentials === "same-origin"` on actual form-backed
requests.

GET keeps the `#s2-anchor` on the request context while the actual request URL
has no fragment; the fixture contains no matching anchor element. Existing POST
form markup now has native multipart `enctype` conflicting with explicit
URL-encoded `hx-encoding`, and keeps its exact existing changed/repeated body
oracle. PUT remains `type=button` in a real form and sends `put=inside`. PATCH
is a named submit button in a real form; the click is prevented, raw event and
request submitter stay undefined, and body is exactly
`patch=inside&submitter=source`.

One additional multipart fallback form has native multipart enctype and no
`hx-encoding`. The existing native `DataTransfer` preparation assigns the
same two real files to both multipart inputs. Both requests use the existing
bounded reader, native `Request.formData()` over the exact received bytes, and
the same file name/type/size/byte and boundary oracle. The fallback is a
separate actual route and case ID.

Guest request keys preserve the raw `js:` or `javascript:` action instead of
colliding on a pathname. A real document capture-phase click listener removes
the prior global before the runtime target handler. The actual action result is
sampled after the guest promise path, then deleted and asserted absent. Each
guest action expects one config event, no before/finally/HTTP ingress, and one
actual `/ack`.

Upstream-interface calibration, as recorded by Slice02 plan v1.9, preserves the exact published upstream dist.
The published dist does not expose source-private `__HCON`,
`__createRequestContext`, or `__handleTriggerEvent`. In upstream modes the
fixture registers one actual extension whose real `init(api)` callback captures
`api.HCON`, then checks that exact object. In candidate modes it checks the
actual `htmx.__HCON` seam. For `ctx.values`, the same native launcher click,
values source form, frozen `hx-vals`/`hx-headers` markup, `ctx.values` values,
server route, and body/header/event oracles are used in both distributions.
Upstream uses its actual `runtime.ajax("POST", path, {source, event, values})`
entry path because the published dist keeps the two handler functions private;
candidate uses its actual two-function request seam. No target or headers are
overridden in the upstream call. This is a fixture setup difference, not a
claim of public API parity, upstream private-seam access, or candidate API
completion.

The exact dist bytes are retained under `context/upstream-dist/`:
`htmx.esm.js` SHA-256
`de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`,
`htmx.js` SHA-256
`2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3`. In the
ESM dist, `#internalAPI` begins at line 137 and its object carries `HCON` at
155–156; `registerExtension` passes that actual object to extension `init` at
230–234; `#handleTriggerEvent` is private at 471; public `ajax` is at 1599 and
calls that handler at 1624. `__HCON`, `__createRequestContext`, and
`__handleTriggerEvent` do not occur in the published dist bytes. The parallel
unminified upstream source keeps source-level seams, but is not substituted
for the real browser distribution.

The fixture server now has an explicit `/candidate/v4-hcon.js` route and exact
static GET allowlist entry. The actual candidate ESM dependency chain is
`/candidate/mod.js` → `/candidate/runtime.js` → `/candidate/v4-runtime.js` →
`/candidate/v4-hcon.js`. The existing `/candidate/browser.js` and
`/candidate/classic.js` entries remain explicit routes; the classic bundle is
built from the actual staged `browser.js`. No wildcard module route was added.
No server was started: response status/type/hash and zero-ingress route
preflight remain unrun and are mandatory before the native browser packet.

## Actual native checks and provenance

The final source check for the final route/calibration bytes is `lykn check`
and `lykn lint` on `main.lykn` and `observer.lykn`, both exit 0; logs are under
`logs/refinement04-final-04/` (route main logs remain in
`logs/refinement04-final-03/`). Both fixture modules compile with the pinned
compiler; warning output is preserved. The latest generated fixture hashes
are in `logs/refinement04-final-04/attempt20/generated-inputs.sha256`.

An actual `lykn build` completed exit 0 with explicit `PATH` containing the
pinned Deno tool directory and `DENO_DIR=target/lykn/arc09-s02/attempt17/cache`.
The actual `lykn test --out-dir target/lykn/arc09-s02/attempt17/test
test/htmx/cold-import_test.lykn` completed exit 0: 1 passed, 0 failed. It used
Deno 2.9.6, the built package, the exact `project.json` import map, and a fresh
owned cache; real dependencies downloaded successfully. No cache seed,
permission expansion, fake runner, or global cache write was used. The final
fixture-only route/observer/README edits do not alter any built package bytes;
all five final built package hashes match the successful build inputs. The
cold-import result applies to those exact byte-identical package outputs; it
does not test fixture UI behavior.

The actual current runtime kernel JSON is
`emitted/product/htmx/v4-runtime.kernel.json`. Source and kernel inspection
confirmed request creation, request body/form/submitter assignments, guest
branch, query/body branch, the two-argument create seam, one handle function,
and the normal listener calling create then awaited handle under its catch
that dispatches `htmx:error`. The generated runtime references native `fetch`,
`FormData`, `URLSearchParams`, `Headers`, `AbortController`, and native DOM
event methods through their actual receivers. The final built five-file
product chain and four current fixture outputs were parsed together with the
prescribed exact nonbundle command:

```text
esbuild --format=esm --outbase=. --outdir=/private/tmp/lykn-p09-s02-attempt19-parser-01 <9 explicit inputs>
```

Actual argv, input hashes, output logs, and parser outputs are retained in the
`attempt20` log bundle. Exit 0; all nine inputs parsed. Parser success proves
syntax only, not reachability or browser behavior.

The fixture source and observer changed after immutable attempts 17 and 18;
those attempts and their exact logs remain preserved. The earlier real native
protocol receipt is applicable only to the unchanged protocol-check/reader
bytes and shared bounded reader/MIME parser behavior. It does not exercise the
new PUT/PATCH body expectations, fallback route, current comparison-map
branches, upstream HCON registration, or upstream `ajax` fixture setup. Those
case-specific native/browser outcomes remain unrun. No server/browser/full
`make check` was run for this freeze.

Recorded nonzero/tool failures, retained without reconstruction: the first
attempt13 snapshot mkdir was rejected by the default sandbox (`Operation not
permitted`); the first attempt13 compile output path had no `product/`
directory and returned `No such file or directory`; attempt18's first Lykn
check caught the added route's missing close parenthesis (`unterminated list`)
before its correction. These occurred on earlier inputs and are not passes.
Each command's exact returned diagnostic is in the contemporaneous tool
transcript; no synthetic logfile was created. Successful corrected logs are
separate and unique.

## Complete ordered native operator table

There are four primary runtime/mode runs, each on a fresh page and fresh
runId/process state, in the authorized order after CRC and served-asset
preflight: upstream ESM, upstream classic, candidate ESM, candidate classic.
Do not continue a contaminated process or repeat an action to manufacture a
pass. For each row, click once, wait for its actual ACK, preserve the actual
`/receipts?runId=...` response, then proceed only if ACK is 200 and the terminal
state has no error/rejection/missing receipt. “ACK, no app ingress” means one
successful `/ack` with `expectedHttp=false` and unchanged global application
entry count; it is not “no ACK.”

| Order in each default page | Native action / case ID | Expected request and observer result |
|---:|---|---|
| Auto | Runtime entry, HCON assertion, observer baseline, actual ShadowRoot construction and `process(shadowRoot)` | No application ingress and no action ACK. Readiness only after runtime version, observer listener installation, HCON corpus and baseline pass. Shadow source exists and becomes enabled after setup. |
| 1 | GET `get-form` | One GET `/request/get`, query `runId=R&tag=a&tag=b&tag=c`, empty body; anchor `s2-anchor`, no fragment on actual request action. ACK 200. |
| 2 | POST `post-form` | One POST `/request/post`, body `field=changed&repeat=one&repeat=two`, URL-encoded despite native multipart `enctype`; explicit `hx-encoding` and probe header asserted. Raw submit event submitter is `post-button`. ACK 200. |
| 3 | PUT `put-button` | One PUT `/request/put`, body `put=inside`, URL-encoded, actual `put-form`, no raw submitter. ACK 200. |
| 4 | PATCH `patch-button` | One PATCH `/request/patch`, body `patch=inside&submitter=source`, URL-encoded; actual `patch-form`, raw values undefined, click default prevented. ACK 200; exactly one ingress. |
| 5 | DELETE `delete-button` | One DELETE `/request/delete`, exact `tag=delete-query` query and no body. ACK 200. |
| 6 | `prepare-files-button` | Real native DataTransfer/File assignment to both file inputs. No ACK or request. Enables the two multipart send buttons. |
| 7 | `multipart-form` | One POST `/request/multipart`, explicit `hx-encoding=multipart/form-data`; two files with exact existing metadata/bytes and received boundary. ACK 200. |
| 8 | `multipart-fallback-form` | One POST `/request/multipart-fallback`, native multipart enctype and absent `hx-encoding`; same actual two-file oracle. ACK 200. |
| 9 | `truthy-action-button` | DELETE `/request/truthy-action`; truthy action keeps hx-method. ACK 200. |
| 10 | `empty-action-button` | GET `/request/empty-action`; falsey action falls through fixed verb scan. ACK 200. |
| 11 | `query-body-form` | Literal QUERY `/request/query-body`; enclosing form body `enclosing=query-value`. ACK 200. |
| 12 | `early-config-form` | hx-config selects initial GET channel; `/request/early-config?runId=R&early=configured`, empty body. ACK 200. |
| 13 | `late-config-button` | Starts GET/query channel, config event changes method to POST; `/request/late-config?runId=R&tag=early`, no body. ACK 200. |
| 14 | `dialog-button` | One config event, DIALOG stops; no before/finally/fetch/app ingress. ACK 200 with no ingress. |
| 15 | `invalid-form` | Native invalid form; no config/before/finally/fetch/app ingress. ACK 200 with no ingress. |
| 16 | `validate-form` | Explicit `hx-validate=true` rejects invalid form; no config/before/finally/fetch/app ingress. ACK 200 with no ingress. |
| 17 | `novalidate-form` | POST `/request/novalidate`, actual submitter `formNoValidate`; body `required=&submitter=bypass`. ACK 200. |
| 18 | `controls-form` | POST `/request/controls`; successful controls, repeated values, real submitter, include-once/dedupe literal body. ACK 200. |
| 19 | `nonform-get-button` | GET `/request/nonform-get`, only source button query `btn=included`; enclosing form field omitted. ACK 200. |
| 20 | `nonform-delete-button` | DELETE `/request/nonform-delete`, same source-only query and omitted enclosing form. ACK 200. |
| 21 | `get-include-button` | GET `/request/get-include`; actual selector ordering gives `first=first&second=second&late=last`. ACK 200. |
| 22 | `native-fallback-form` | Truthy form action plus native submitter `formmethod=DELETE`; query includes form/source submitter values, no body. ACK 200. |
| 23 | `values-launch-button` | One actual launcher click/source form request. Upstream HCON setup uses registered real extension API and values path uses real `ajax`; candidate uses its actual HCON and create/handle seams. Exact body `first=one&v1=test&v2=42&field=override&contextOnly=ctx`, `i1=test` before config, `X-Probe=event-stage` after event. ACK 200; exactly one ingress. |
| 24 | `mode-button` | GET `/request/mode`; element's no-cors value is reset to global mode, config event chooses same-origin cors, actual `Sec-Fetch-Mode=cors`. ACK 200. |
| 25 | `malformed-button` | Malformed leading JSON must report `SyntaxError` before config/finally and produce no app ingress. ACK 200 with no ingress. |
| 26 | `guest-js-action-button` | Exact frozen `js:window.testExecuted = true`; actual result observed then deleted; config only, no fetch/finally/app ingress. ACK 200 with no ingress. |
| 27 | `guest-javascript-action-button` | Exact frozen `javascript:window.testExecuted = true`; separately keyed same global proof; config only and no ingress. ACK 200 with no ingress. |
| 28 | `shadow-include-button` | One POST `/request/shadow-include` from a real ShadowRoot button/input using native root `process`; body `shadow=inside`. ACK 200. |
| 29 | `bare-parent-button` | One real GET `/request/bare-parent`; bare parent target is not inherited; decoy and target assertions. ACK 200. |
| 30 | `explicit-inherited-button` | One real GET `/request/inherited`; explicit inherited target/select, actual selected content and outside sibling identity. ACK 200. |
| 31 | `direct-override-button` | One real GET `/request/direct`; direct child target wins. ACK 200. |
| 32 | `alias-button` | One real GET `/request/alias`; data-hx alias and actual target. ACK 200. |
| 33 | `config-cancel-button` | One config event cancels before fetch/finally; no HTTP ingress. ACK 200 with no ingress. |
| 34 | `before-cancel-button` | Config and before-request, cancellation, finally cleanup; no response/app ingress. ACK 200 with no ingress. |
| 35 | `status-418-button` | One real HTTP 418; response-error and actual body swap. ACK 200. Browser may show its resource diagnostic; continue only if actual fulfilled response and receipt pass. |
| 36 | `status-204-button` | One real HTTP 204; no target swap and standard phase/cleanup oracle. ACK 200. |
| 37 | `process-twice-button` | Calls actual process twice on supported subtree; no ACK/request. |
| 38 | `once-button` | One click after process-twice; exactly one actual request and ACK 200. |
| 39 | `insert-button` | One request swaps a native inserted button/result into target; ACK 200. |
| 40 | `inserted-button` | Click actual inserted control once; one request and ACK 200. |
| 41 | `detached-check-button` | Labeled programmatic click on actual retained detached node, followed by exact receipt comparison; no application request. One direct `/ack` may confirm unchanged count. |

The rows are one-shot. All request rows except explicitly marked no-ingress rows
expect exactly one application entry and one completion before their ACK. Every
ACK itself must be 200. Expected HTTP 418/204 are valid application outcomes,
not ACK failures. On any failed ACK, wrong delta, missing event or cleanup
failure, stop that process/mode, preserve all receipts and logs, and do not
retry or reload it. Automatic steps are not ACKs or action counts.

After the four default-mode packets, run all three startup profiles in each of
the same four modes (upstream ESM, upstream classic, candidate ESM, candidate
classic), for 12 additional fresh URL/page/runId packets. Keep one verified
server process per mode and use fresh tabs/runIds plus a fresh observer baseline
for each profile. Before each profile control, capture the actual current global
application-entry cutoff and settled state of the prior page; require no
background ingress before proceeding. The profile then expects exactly one
application request/completion and its case ACK, correlated by runId and raw
receipt prefix. A successful profile ACK is 200. Do not reset the ledger to
zero between profiles; retain each actual cutoff and delta. Each profile page
enables only its named control, runs automatic startup HCON/readiness checks,
and does not repeat the default operator table or alter metas after runtime
construction:

| Fresh profile URL | Enabled action | Exact expected evidence |
|---|---|---|
| `/?mode=<upstream-esm|upstream-classic|candidate-esm|candidate-classic>&profile=prefix-meta` | `prefix-meta-button` | Startup meta `prefix=x-hx-`, `metaCharacter=@`; actual inherited `this` target, actual source detached by swap, outside sibling same node/text; exactly one GET/application completion and one ACK 200 after the recorded cutoff. Assert detached-source state as part of this action's terminal DOM oracle. |
| `/?mode=<upstream-esm|upstream-classic|candidate-esm|candidate-classic>&profile=no-inheritance` | `no-inheritance-button` | Startup `implicitInheritance=false`; GET query `runId=R&child=second`, `X-Append: child`, no `X-Parent`; exactly one application completion and one ACK 200 after the recorded cutoff. |
| `/?mode=<upstream-esm|upstream-classic|candidate-esm|candidate-classic>&profile=append-order` | `append-order-button` | Startup `implicitInheritance=true`; GET query `runId=R&parent=first&child=second`, `X-Append: child`, `X-Parent: present`; exactly one application completion and one ACK 200 after the recorded cutoff. |

Public HCON assertion and listener/baseline readiness happen automatically on
each page, before enabling the page's control; they do not add application
ingress or fabricated action ACKs. A successful profile page has one action
ACK total; preflight/readiness has no ACK. Preserve raw receipt prefixes and
the global cutoff/delta per profile. Archive the mode after its third profile;
on contamination, stop the mode without resetting or retrying it. Profile
pages do not repeat the default controls. Apply the same first-failure/no-retry
stop to each fresh profile/mode pair.

## Case, reference, and config disposition

The static authority is the exact `v4-static-case-census.txt` (1,846 lines) and
the exact 128-path reference roster. The finite 356-ID subpopulation is exactly
312 declarations from the 25 working paths plus 31 from
`unit/__handleTriggerEvent.js` and 13 from `end2end/events.js`. Exact locator
files and hashes are retained in the immutable proposal02 archive
`disposition-proposal02.tar.gz` SHA-256
`ce1b3083dc3ef3c223533bcd37cf396492610d8c3e402edca24ff3e9a5bfa448`; the
proposal itself SHA-256
`d5e68e509bf37d3693d65f2bf2ffa93cfa638d32eae2374f8b8b1e0dd9304267`. This
count is static declarations, not executed tests and not an all-S2 population.
All 1,846 remain the matrix's authority.

Corrected owner/source boundary for all 35 `unit/__findAllExt.js` declarations
is in CRC note `/private/tmp/lykn-p09-s02-crc-review/selector-owner-review02.md`
SHA-256 `f5209d840d068023805c93b787a4b58d089db618c2d7f61d03c60c9110170878`
and planning checkpoint02 SHA-256
`3f91ce8c5e6dfccecf40bae5e3857cd4c16654ee3b7925b51c38c085473e7d03`. Precisely:

| Exact `__findAllExt.js` lines | Owner/evidence status |
|---|---|
| `3,10,16,105,128` | Five S2 shared-selector planned native overlaps. They are not observed. |
| `234` | S2 request-relevant `hx-include="this"` gap. Current `hx-target="this"` takes a distinct `thisAttr` branch and is not evidence. Retain for assembled S10 validation. |
| `23,31,39,47,55,63,71,78,85,92,99,114,122,142,148,157,164,175,182,192,198,206,213,220,226,242,250` | 27 additional shared variants remain unrun for assembled S10 validation, with S05/S06 consumer cross-references. |
| `135,262` | Two S09 public/overload API cases, not exposed by S2 fixture. |

That partition is 5 planned overlaps +28 unrun (27 plus `234`) +2 S09 API =35.
Case `242` disconnected helper-root fallback is not covered by the detached
source click, which returns before selector resolution. No S2 behavior is
relabelled source-only; that category remains only the five hostile-prototype
HCON source guards.

For all other static rows, retain proposal02 exact locator roster and its
owner/evidence table. In particular: HCON 72 ordinary declarations map to 12
Lykn pure tests plus the actual runtime HCON corpus; five pollution guards are
source-only; 8 `end2end/core.js` validity cases and 27
`__handleTriggerEvent.js` request/context cases remain native pending; the
remaining 1,490 master declarations stay with the Arc matrix owners. The nine
iteration04 overlaps (`__handleTriggerEvent.js:88,95,183,191,217,225,234,242,251`)
have the exact updated body/context witnesses described above but are still
unrun in browser.

Other corrected ownership notes: `__handleTriggerEvent.js:11` is S05 primary,
with the historical S1 no-ingress baseline separately qualified;
`end2end/events.js:136,148` and HX-Trigger use S03 response-header handling as
primary, S05 event delivery/detail as cross-reference. Matrix rows that share
selector/runtime implementation do not make every variant S2-owned or passed.

Reference denominator is 128 exact paths. Retain proposal01's grouped mapping
and proposal02's owner boundaries, corrected by checkpoint02. The exact direct
attribute page paths are under `01-attributes/`, including
`19-hx-encoding.md`, `24-hx-validate.md`, and `32-hx-method.md` (not the
nonexistent `04-attributes/` prefix). S2 direct request subset includes
`01-attributes/01-hx-get.md` through `06-hx-query.md`, pages 12,13,18,19,24,31,
32,33; `02-headers/02-HX-Request-Type.md` and `05-HX-Target.md`;
`03-events/01–04` and `35` with malformed-json-only `11`; `04-config/06,10,15,25`;
`05-methods/08-htmx-process.md` only for the actual ShadowRoot root seam; and
`06-tags/01-hx-partial.md` only for the actual wire value. Remaining paths
retain the exact S03/S04/S05/S06/S07/S08/S09 owners in proposal01/matrix; no
reference path is reassigned because a nearby fixture happens to use it.

All 23 named HtmxConfig members retain proposal02's owner table. S2's four
members are `prefix`, `mode`, `implicitInheritance`, and `metaCharacter`; they
are startup/request-path proposals and remain native pending. S04 timeout,
including preseeded timeout vs absent `ctx.requestTimeout`, remains explicitly
deferred to S04; S03 response/extension, S05 trigger, S06 swap/indicator, S07
morph, S08 history, and S09 general API/security/logging/live remain distinct.

| HtmxConfig member | Primary owner |
|---|---|
| `logAll` | S09 |
| `prefix` | S2; native startup profile pending |
| `transitions` | S06 |
| `history` | S08 |
| `mode` | S2; same-origin mode profile pending |
| `defaultSwap` | S06 |
| `defaultFocusScroll` | S06 |
| `defaultSettleDelay` | S06 |
| `indicatorClass` | S06 |
| `requestClass` | S06 |
| `includeIndicatorCSS` | S06 |
| `defaultTimeout` | S04 |
| `inlineScriptNonce` | S06; S09 security cross-reference |
| `extensions` | S03 |
| `morphIgnore` | S07 |
| `morphScanLimit` | S07 |
| `morphSkip` | S07 |
| `morphSkipChildren` | S07 |
| `noSwap` | S03; S06 for swap consequence |
| `implicitInheritance` | S2; fresh native profiles pending |
| `metaCharacter` | S2; startup profile pending |
| `allowEmptySwapAfterOOB` | S06 |
| `live` | S09 contract; Arc10 implementation |

## RF status and remaining gates

All eight S2 RFs remain open; this freeze closes none. The candidate now has
source-level/compiled oracles for the refinement04 defects, but they are
pending independent CRC and root-operated native observation. The complete
server/origin guard, final build/dist/staged ESM and Deno classic assets,
full `make check`, served response status/type/hash, zero-ingress preflight,
browser modes/profiles, actual receipt archive, exact RF-by-RF acceptance, and
source commit remain unrun. No result is claimed from the source maps or parser
alone.
