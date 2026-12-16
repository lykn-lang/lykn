# CC iteration03 — complete the native interop and consumer handoff

Issued **2026-12-16** after independent rejection of correction candidate
`a85b7e97bb1bd5e23c8c4794c1ad5fea765d3d24`. Execute this second v4 corrective
pass; preserve iteration01/02, both frozen returns, all failed/completion/review
sections and v2 close/review/prompt/retrospective. Same Operator-approved
Autonomous scope, requested OpenAI GPT-6.1 Sol/high CDC and GPT-6 Luna/high CC
and independent CRC; no substitution or budget reset. Stop after static S01
contract and prepared/unexecuted S02 handoff. No push or S02 execution.

CDC owns canonical/index. CC owns a new iteration03 scratch; do not modify the
first two frozen scratch directories, source homes or canonical files. You are
not alone in the repository; preserve unrelated files. Five completion HC rows
remain open and HC-03 retains its no-op; do not call all six rows open.

## Intake and evidence retention

Required-full: this prompt, current S01 plan/ledger, directive02, all sections
of the latest a85b7e97 CRC correction review including the December 16 intake
clarification, current handoff, matrix/source-seam row, manifest query provenance,
and all current S02 plan/ledger/unissued prompt. Required-section: iteration02's
unchanged authority/restrictions; source c12e0da `docs/guides/06-functions-closures.md`
fn/receiver guidance and `test/surface/js-interop_test.lykn` actual js:bind cases;
`docs/guides/07-async-concurrency.md` abort/promises/async-generator/stream guidance;
the old S02 fixture's actual consumer/deno.json workspace configuration pattern.
Read whole applicable sections, recover truncation and record actual coverage and
source-cited readback before edits. Apply collaboration-framework, engineering
prompt readiness, work-verification and testing as before. All proposals below
are source-grounded designs, not compiled or executed specimens.

Required-data: affected same-release source/header/test symbols and skip query;
unchanged upstream b3ad39a947fe6ee48dd5e9958959e24964dac430 and registry tar
4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae, clean local
compiler source c12e0da7373079be16b7f06a6cf45687a486242c on release/0.6.x.
Retain prior independent unchanged identity/corpus/v2 proofs only with original
review/pins and CRC applicability decision; do not repeat unrelated checks or
relabel old runs fresh. No runtime/compiler/browser/build/dist/install work.

## C1: four concrete real-native HF-02 specimens, not marker substitutes

Add these small surface-Lykn specimen specifications to the handoff and S02
prompt, with named source modules/routes, ordered actions, exact expected
observations, wrong behavior rejected, cleanup, evidence and owner. Share the
existing real loopback server/native browser; never build a fake htmx/SSE host.
Keep the marker-package proof separate from actual native interop.

1. **Live host references:** pass actual Headers and FormData through typed
   Lykn functions (:any at host boundaries is intentional), retain original
   references, mutate a named header and form field through the function, and
   prove returned references are identical to originals. A real POST using
   those objects must reach the server with the changed header/body values.
   Observe identity plus server receipt; a cloned/serialized ADT or stale copy
   must fail. No custom Headers/FormData implementation or mock fetch.
2. **Callback identity/receiver:** use a real wrapper EventTarget and distinct
   visible child button. Bind the native registration method using the actual
   supported `(js:bind el:addEventListener el)` shape (repository compilation
   fixture proves that source form, not this runtime). Register one Lykn handler,
   click the child, assert event.currentTarget is the wrapper, event.target is
   the child, and exactly one callback occurs. Remove that same handler reference
   and click again: count must remain unchanged. Wrong receiver, lost identity
   and duplicate registration fail. `fn` is an arrow with no own dynamic this;
   do not invent a this-based assertion or silently change language semantics.
3. **Abort and Promise/finalization:** the server acknowledges a genuine held
   request before a Lykn-held AbortController aborts it with no custom reason.
   Capture actual signal.aborted and a source-Lykn promise trace: rejection
   name AbortError, then finally, then the after-await observation, with finally
   exactly once. Keep server transport held until the abort observation, so a
   normal EOF cannot substitute. Record browser trace and real server request/
   disconnect receipts separately. Lost abort binding, successful completion,
   skipped/double finally or wrong order must fail; use real promises and HTTP.
4. **Async generator/decoder/lock:** serve the two UTF-8 bytes C3 A9 for one
   “é” on a real response. Withhold A9 until the browser acknowledges its first
   actual reader.read through a second real endpoint. Thus coalescing cannot
   hide the boundary. A Lykn async generator/for-await consumer uses native
   TextDecoder with stream:true: first C3 decodes to empty text, second A9 yields
   exactly U+00E9, final flush empty, no replacement character. Record actual
   chunk bytes/ack order. In finally release the real reader lock and prove
   response.body.locked becomes false. A non-streaming decoder, swallowed byte,
   early EOF, lost generator yield or leaked lock fails. If the host cannot
   expose the first read, retain an inconclusive real outcome with exact owner/
   re-entry; never simulate it. Keep this native interop route distinct from
   unmodified upstream SSE parser/full Arc04 acceptance.

These routes satisfy the already-planned HF-02 boundaries; no new probe family,
port implementation or external dependency is added. Give concrete receipt
fields/signals and bounded stop conditions so an implementer need not choose
new semantics. Real specimen failures later return to compiler/host owners;
this slice only prepares their falsifiable recipe.

Use source `fixture/native-interop.lykn` and the real `fixture/server.lykn`
within the existing @fixture/htmx-fixture member. Proposed routes are
/interop/references, /interop/held, /interop/held-seen, /interop/utf8,
/interop/ack-first and /interop/receipts. For the reference check use
X-Interop=changed and FormData probe=changed, retaining initial value before
mutation; the server receipt must match changed. Name actual event target IDs,
trace fields, byte/lock fields and failure timeouts in the handoff. All paths
are proposed and none has been served or compiled in S01.

## C2: one exact source/consumer tree and cwd

Use an assigned disposable root represented consistently as `/absolute/probe`:

- compiler-source/: exact archived c12e0da source; compiler output only in
  /absolute/probe/target/lykn/compiler-c12e0da/, binary debug/lykn.
- source-workspace/: project.json workspace members ./lib/htmx and ./fixture;
  lib/htmx is @fixture/htmx-feasibility with mod.lykn/sse.lykn/helper.lykn and
  exports . -> ./mod.js, ./sse -> ./sse.js; fixture is @fixture/htmx-fixture
  using the established metadata shape and real server/native-interop sources.
  Run actual later build/dist from source-workspace; outputs live in that
  root's target/lykn/build and target/lykn/dist.
- consumer-good/: sibling of source-workspace, never nested within it. Authored
  deno.json has workspace ["./target/packages/htmx-feasibility"]. Sources are
  none.lykn, root.lykn, root-sse.lykn at this consumer root. Copy the one actual
  generated package from source-workspace/target/lykn/dist/htmx-feasibility to
  consumer-good/target/packages/htmx-feasibility, unchanged for all three cases.
- source-broken/: independent source workspace for the already specified
  missing-sibling control package @fixture/htmx-broken-sibling-control.
- consumer-broken/: separate sibling root, with deno.json workspace
  ["./target/packages/htmx-broken-sibling-control"], source main.lykn and the
  independently generated broken package staged there. Do not damage the good
  package or handwrite a generated descriptor. Record actual rejection phase.

From **consumer-good cwd**, the same absolute owned compiler invokes:

    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn compile none.lykn -o target/lykn/none.js
    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn compile root.lykn -o target/lykn/root.js
    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn compile root-sse.lykn -o target/lykn/root-sse.js

Every Deno graph/run/bundle command uses --config ./deno.json from this exact
cwd and targets target/lykn/{none,root,root-sse}.js individually; IIFE outputs
also stay under target/lykn/. Mirror that rule in consumer-broken for main.js.
Show all exact final commands once in the handoff and reference that bounded
section from S02. Remove conflicting fixture/consumer or consumer/*.lykn bases.
Inspect actual generated exports and graphs, not sources in a sibling workspace.
Record each real command's output/exit later; no loop or invented success.

Keep owned compiler source/target isolation, configured/actual toolchain identity
and locked Cargo dependency route. Offline is a cached first route; normal
locked retrieval after S02 authorization is distinct from forbidden npm install
or new research dependencies. Do not make empty caches a permanent artificial
blocker or silently install/switch missing toolchains. The metadata must make
this distinction consistently in plan, prompt and handoff.

## C3, query provenance, current authority and close

Add __buildIdentifier explicitly to the request/header private-seam map, with
src/htmx.js:420,432–439 and complete unit/headers.js:111–131 witnesses;
public native oracle is actual HX-Source/HX-Target identifier values, not exposing
private API. Reconcile the promised semantic name set against all 45 names;
grouped exact maps remain allowed, but no queried member may remain unassigned.

Use an explicitly recorded deterministic native query for the eight skip rows,
e.g. `rg --no-heading -n '\bthis\.skip\s*\(' test/tests | sort` from the exact
upstream root, and store that normalized output. State sorted/normalized output,
not byte identity to unspecified traversal order. Check full records losslessly;
source membership/conditions are unchanged, not newly executed skips.

The prepared S02 reading manifest must point to the **latest accepted S01 close
and current independent CRC verdict for the accepted candidate**. Rejected
first/correction reviews are provenance, not current binding verdicts. Use
required-section boundaries for historical/current review portions; do not call
selected sections required-full. Keep active prompt, current S02 plan/ledger and
binding handoff required-full. The draft remains unissued; no S02 dispatch.

Clarify source provenance: release/0.6.x is clean at c12e0da. The four preserved
candidate-build/dist stdout/stderr files are in the unrelated desktop
codex/lykn-9-exported-adt-bindings checkout, not that candidate. Their contents
were not used; do not edit or clean them. Preserve earlier close sections and
append a December 16 iteration03 correction with C1–C3/query/authority dispositions,
actual intake/native checks, exact files, six HC walk and honest bubble-up.
Use five completion rows open pending CRC and retained HC-03 no-op correctly.

No runtime/browser/compiler/build/dist/install/benchmark/CI or source test.
No fake CLI/host/service/harness or mock acceptance. All new helper/script/
orchestration/validator/evidence-processing/JSON/command-construction logic is
surface Lykn; native shell/CLI is direct invocation/simple lifecycle only.
No awk/shell programs, handwritten JS/Node, Ruby or other substitute helper.
**No Python execution is permitted and no parity exception exists.** No identity
changes, safety bypasses, source edits, publication or push. No new verifier
framework or command-by-command archive is needed. Directly check changed
links/paths, query and semantic mappings; retain unaffected independently
reproduced inputs with explicit original references and reviewer applicability.

Return a new exact frozen file set and correction close, with actual commands,
exits, counts/digests/failures and every remaining owner/re-entry. CDC imports
explicit paths and sends this exact candidate to the same independent CRC.
