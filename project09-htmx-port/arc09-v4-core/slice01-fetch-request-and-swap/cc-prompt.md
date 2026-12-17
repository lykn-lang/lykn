# CC implementation: Arc09 Slice01 — native v4 Fetch request and swap

Issue: 2026-12-17. Initial assignment, RF01–07. Read this exact file and confirm
it is current in slice-plan.md. Execute implementation and real checks, then
return proposed-done evidence to the distinct CRC/CDC. This is not research-only.
Operator selected Autonomous Mode for Arc09; approved requested CDC Sol6.1/high,
CC and independent CRC each explicitly GPT-6 Luna/high. No substitution.

## A. Authority, source and file ownership

Canonical plans live on planning under `project09-htmx-port/arc09-v4-core/`.
CDC `/root/htmx_v4_cdc` owns those files and index. You are not alone in the
repository: preserve others' work, never revert/reset/stash their changes.
Your sole source-write home is the app-managed worktree
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`,
branch `codex/project09-arc09-core`, base
`c1b83f6447b218b747432f16ab1e0fb44c5e91d0` (clean at issue).
Use explicit cwd on EVERY command, including build, dist and redirected logs.

Allowed tracked paths: `lib/htmx/`, `test/htmx/`, new
`examples/htmx-v4/`, and only narrowly required htmx example/test wiring in
`project.json`/`Makefile` if existing CLI recipes cannot select the example
without it (explain first). Prefer its own example project configuration.
Do not modify Rust/compiler/other packages, source AGENTS/skills/guides, historical
v2 fixture bytes or unrelated source. All generated output/logs/cache under
owned ignored target or owned /private/tmp; no cleanup of unknown-owner output.
No merge/cherry-pick/rebase/push/PR/remote CI/integration/publication.

All authored runtime, research helper, script, orchestration, validator,
evidence-processing, JSON and command-construction logic MUST be surface Lykn.
Native shell/CLI is only direct invocation/simple filesystem lifecycle. No
Python execution is permitted; there is no parity exception. No handwritten
JavaScript/Node/Ruby/Fennel shell-program substitute, npm installs, generated
file edits, mocks, fake CLIs/services/DOM/Fetch or second upstream implementation
as acceptance. Actual upstream dist is the control, actual Lykn product is the
candidate. No browser automation except root's exclusive IAB operation.

## B. Required reading and intake, before edits

Use complete bounded reads; recover truncation. Record source states, loaded
ranges and conditional decisions in `target/lykn/arc09-s01/implementation-record.md`
(or your owned scratch equivalent). Keep a concise source-cited contract
readback covering mutable boundaries, phase cancellation, inheritance, product
subset and exact acceptance. Reading receipts do not replace comprehension or
checks. When coherent, proceed without asking routine permission.

Required-full, in order:
1. This prompt, sibling slice-plan.md and ledger.md; current source AGENTS.md.
2. Installed collaboration-framework SKILL.md and its routed PM wayfinder;
   apply its Autonomous/assignment/iteration contract. Read installed testing
   SKILL.md plus testing discipline/validation-gates, and work-verification
   ledger/evidence/independent-verification guides. Use installed catalog paths,
   not presumed external symlinks.
3. Source `lib/htmx/{mod,browser,runtime}.lykn`, README.md, UPSTREAM.md,
   deno.json; `test/htmx/cold-import_test.lykn`; root project.json and Makefile.

Required-section:
- Parent arc-plan.md: authority/preflight, inputs, capability slices and endpoint;
  project-plan.md: compatibility baseline, engineering direction and usable
  increment definition. Arc01 close: v4 iteration07 bounded close and limits.
- Source `skills/lykn/SKILL.md`: Before You Do Anything, document selection,
  surface syntax/interop/cell/async/module/CLI sections relevant to these files;
  `docs/philosophy.md` Principles1–3 and contributor exception.
- Source `docs/guides/09-anti-patterns.md` (full); 01 core idioms IDs01/03/04/07/09/31/41;
  04 values/references IDs07/20/24; 06 functions ID01 and host callback discussion;
  07 async IDs11/12/23–27; 02 API IDs01–05; 10 project structure IDs01–03;
  16 testing for new test DSL forms. Resolve actual native receivers explicitly
  despite generic guide shorthand. Preserve native mutable objects despite
  generic immutable/defensive-copy advice: the pinned v4 public contract governs.
- Installed javascript-deno-guidelines ESM/module and async/error sections for
  generated-output review; it does not authorize JS authoring, Biome additions,
  blanket permissions or different project tooling.
- Exact upstream b3ad39a `src/htmx.js`: 184–244 config/registration, 245–321
  attributes, 333–454 context, 476–650 pipeline/headers, 679–687 timeout,
  935–1027 process/cleanup, 1270–1510 swap/tasks/insertion/settle,
  1581–1603 trigger, 1758–1865 controls/forms, 1901–2003 selectors,
  2272–2290 status. `src/htmx.d.ts`: HtmxRequestOptions/HtmxRequestCtx,
  core request/swap/process event map and public Htmx signatures used here.
  Source prevails over type nullability/doc shorthand; report disagreement.

Required-data: Arc01 `artifacts/v4-contract-matrix.md` requirement rows
V4-ATTR-VERBS, FORM-VALUES, REQUEST-CONTEXT, ATTR-INHERIT, EVENTS,
HTTP-HEADERS-STATUS, DOM-SWAP, CONFIG, PACKAGE-FORMS and retained v2 crosswalk.
Inspect relevant exact runner case declarations from its case census and actual
upstream `attributes/hx-{get,post,put,patch,delete,action,select}.js`,
`end2end/events.js`, `unit/__issueRequest.js` source witnesses for this subset.
Those mocked runner bodies are static provenance, NEVER acceptance. Record which
cases are exercised/replaced/deferred to their existing family owner; no claim
of full family closure. Do not build a new general registry/validator.

Reference-only: historical v2 Arc02/03 close reports and old fixture outputs;
Arc01 native fixture source can be reused with explicit adaptation and v4 control,
not historical-result inheritance. Available exact upstream input checkout:
`/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`; verify HEAD/clean and dist
hashes before use. Required version remains b3ad39a, not live docs.

## C. Binding outcome and recommended implementation

Deliver the scope in slice-plan.md. Consequential behavior below is binding;
private module split is recommended, local names are discretion. A discovery
that requires changing public semantics/scope/gates returns to CDC before use.

1. Establish actual toolchain first. Build native CLI from c1b83f6 with locked
Cargo dependencies in this owned source worktree/target. Record rust/CLI/Deno
versions and binary SHA; use explicit Deno2.9.6 binary if absent on PATH.
Arc01's compiler c12 proof is historical and cannot establish this new build.
No compiler repair or dependency upgrade. Preserve any actual build failure.

2. Replace the v2 XHR route with a modular source-Lykn v4 route. Recommended
modules: attributes/config, request/form pipeline, basic swap/lifecycle, runtime
facade. Keep named `version,config,process,htmx` and default htmx export. Guard
all browser initialization for cold ESM; classic `browser` entry assigns same
object to globalThis.htmx. Target runtime version4.0.2 and defaultSettleDelay1;
package stays dev and clearly documents bounded support. Do not keep old
configRequest/beforeSwap event aliases or implicit ancestor policy as v4 behavior.

3. Resolve hx-action/hx-method and the five basic verb attributes in upstream
order. Native submit/change/click listeners are registered once per owned node;
process twice must not double-listen. Honor hx-ignore on supported roots, aliases
and default prefix `data-hx-`. For current target/select subset, direct bare or
`:inherited` wins; absent direct, only an explicit inherited ancestor participates
with implicitInheritance=false. A bare ancestor is a negative control. Child
override wins. `this` target resolves the attribute-owning ancestor exactly per
upstream attribute collector, not automatically the child. Full append/extended
selector/HCON/config surfaces remain later owners, not invented approximations.

4. Build one mutable ctx with sourceElement/sourceEvent/status `created`,
target/select/swap and request `{validate,action,anchor,method,headers,abort,
credentials:'same-origin',signal,mode:'same-origin'}`. Keep live references;
no `assoc` snapshot replacing public ctx/request. Use real AbortController with
bound abort/native Fetch. Collect native FormData and submitter with upstream
GET/DELETE exclusion of enclosing form unless source itself form. Config event
is `htmx:config:request` with `{ctx}` before URL/body encoding. Method is uppercase;
GET/DELETE delete original query values for keys supplied by FormData, append
all repeated values, then body=null; others URLSearchParams unless native form
multipart applies. Keep plain request.headers, add exact core HX/Accept fields
and final HX-Request-Type after mutation/target resolution. No HX-Select header.

5. Issue with status `issuing`, actual abortable Fetch and owned timeout;
show request indicators and hx-disable-selected controls before before:request.
Cancellation at config returns before issue/no finally; before:request cancellation
returns through finally/no HTTP. Before:response exposes ctx.response
`{raw,status,headers}` and normalized hx fields with bodyUsed=false. If accepted,
consume raw.text once then after:request (true). Emit response:error for status
>=400, but default v4 still swaps 418 body; 204/304 use none. Honor basic response
retarget/reselect/reswap for supported styles if used; no redirect/history claim.
Catch genuine errors into htmx:error/status, suppress ordinary AbortError as
upstream. Finally clears timeout, emits finally:request once BEFORE hide/enable.
Observers need separate post-event check for released controls/classes. Full
queue/sync/takeover extension behavior remains its planned slices; do not claim it.

6. Basic swap derives real DocumentFragment/selection and mutable main task,
emits before:swap `{ctx,tasks}` and supports current innerHTML/none. Clean removed
owned listeners, insert actual nodes, emit applicable settle details (not `{ctx}`),
remove transient classes and process inserted nodes. Await actual supported swap
before after:swap/finally:swap and request finally. If source was detached,
trigger on document fallback and apply upstream source retarget when main target
survives. Unsupported full styles are explicit, not silently innerHTML fallback.

7. Deliver standalone source example `examples/htmx-v4/` with its own small
project/workspace metadata and source-Lykn real Deno HTTP server and browser
observer/entries. Adapt the accepted Arc01 simple request fixture patterns;
DO NOT copy its entire streams/delivery machinery. It serves exact staged library
ESM/classic candidate and unmodified upstream dist for paired modes, real response
routes, bounded JSON receipt reader (reuse proven source reader if needed),
append-only actual method/body/header/ack logs, explicit actual runtime-ready
marker and run ID. Controls start disabled until real handlers+runtime installed.
All source/URL import warnings are recorded, not hidden. Prefer native direct
checks over new helper machinery. Documentation uses normal Lykn commands; raw
contributor build/bundle commands are labelled contributor recipes.

## D. Exact discriminating checks

Four fresh mode pages: upstream-classic, candidate-classic, upstream-esm,
candidate-esm. Same observer and HTML except runtime asset selector. Root owns
all IAB clicks; no automatic browser launch. Before release, CRC checks exact
source/emitted bindings and handler registration, native async result types,
cell dereferences, no Promise-result guard on resolved values, all asset routes
actual200/type/hash, actual listener/timeout/receipt cleanup. Freeze source commit
and served hashes for each released batch. Native readiness is not runtime pass.

Provide direct named controls/actions, visible ACK/terminal states and /receipts
with exact run correlation. Observer captures references synchronously at each
phase before any awaited receipt, uses strict `=` (inspect ===), propagates every
timeout/error and never paints success after a missing witness. Native DOM error
and unhandled rejection cause failed terminal outcome. Bound waits and HTTP
readers; actual cancel settlement and reader lock release for owned readers.
No blanket replay/negative-suite beyond actual acceptance needs.

Required observations per four modes (one click/submit per listed control):
- GET with existing `tag=old` and repeated FormData `tag=a,tag=b`, config listener
  appends `tag=c`, header X-Probe=changed; server sees exactly a,b,c, GET/no body,
  exact HX fields/Accept. Native POST form mutates FormData before encoding and
  server sees changed field/repeated order, proper URLencoded body. PUT/PATCH/
  DELETE basic controls send those actual methods (DELETE query, no body).
- At config retain ctx/request/FormData references; at before-request and all
  subsequent applicable ctx stages compare same ctx/request. Prove same FormData
  object during config mutation; don't falsely require encoded body to remain
  FormData. Exact stage names/shapes, final target/type and raw Response
  bodyUsed false→true; server values plus phase IDs alone cannot prove identity.
- Inherited selected response has `#chosen`, a decoy and outside sibling;
  only chosen content lands, decoy absent and sibling same node. Parent bare
  hx-target must not inherit; explicit hx-target:inherited must. Separate direct
  child override and data-hx alias must land at their own intended targets.
- Config-cancel: no HTTP and no before/finally request. Before-request-cancel:
  native event defaultPrevented, no HTTP/response/swap, exactly one finally,
  controls/request class held during before+finally then released afterward.
- Actual HTTP418: response:error status418 then actual body swap and terminal
  cleanup; actual204 leaves target unchanged. Check all corresponding server
  statuses, not hardcoded UI labels. No unexpected console error/warning.
- Process the supported subtree twice, one native trigger→one HTTP. Swapped-in
  native request control works once on next click; old removed control has no
  retained product listener. Sibling/node identity and terminal cleanup actual.

Package/static/native gates: focused tests (surface Lykn) for real pure helpers
where needed, cold staged consumer without window/document, same default/named
object, exact default1, actual source-built CLI `lykn build`/`lykn dist`, actual
ESM generated descriptor/declarations, real classic bundle from staged browser
entry (existing Deno2.9.6 bundler/esbuild recipe, no npm install). App import-neither
acquires no core dependency; core imports no SSE/live. Check generated bytes,
not metadata alone. Final exact source candidate must run full `make check`;
do not chain make test-docs or weaken/skip failing gates. Full parity and public
type/format matrix remain later-owned, not inferred from this increment.

## E. Return, source commit and stop

After intake, implement, self-review generated code and run real non-browser
gates. Commit only actual allowed paths with explicit lists using
`git commit --only`; never blanket stage, change identity or bypass hooks.
Both contiguous trailers required:

Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>

Return exact commit, changed paths, actual tools/commands/results/denominators,
failures/warnings and unrun checks, row-by-row proposed disposition and precise
native browser packet (URL, start marker, control order, expected ACKs and stop).
Do not operate IAB or claim browser pass. Freeze candidate before CRC/root run;
no later asset mutation without new identity/affected re-review. Doer does not
write an independent verdict. CDC transports minimal durable evidence to the
slice artifacts; close records wait for actual closure. Report a genuine blocker
promptly; no product source workaround outside scope. Stop at returned candidate
pending independent review, preserving all outputs and failures.
