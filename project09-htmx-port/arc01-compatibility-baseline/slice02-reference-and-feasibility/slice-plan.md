---
project: project09-htmx-port
arc: arc01-compatibility-baseline
status: closed
version: "1.16"
depends-on: [slice01-upstream-contract]
---

# Reference and feasibility proof — closed v4 amendment

The Operator issued this Slice02 on 2026-12-16 within the rest-of-Arc01
Autonomous assignment, including independent composition review and closure.
The historical v2 assignment and evidence remain in the original S02 planning
tree at immutable commit de2887e21e4e5aac691347bd1ec2e509fea11df4. The accepted
v2 HF-01–04 results are historical;
this amendment reuses the four HF IDs for v4 rows in the accompanying
ledger.

The exact v4 reference matrix, assets and static source constraints are in
[Slice01 artifacts](../slice01-upstream-contract/artifacts/v4-release-manifest.md),
[contract matrix](../slice01-upstream-contract/artifacts/v4-contract-matrix.md)
and
[corrected feasibility handoff](../slice01-upstream-contract/artifacts/v4-feasibility-handoff.md).
That handoff is the source for the four sentinel routes. Slice01's issued
iteration01 and corrective iteration02, first rejected candidate and CRC
findings remain preserved history.

## Scope and ownership

The pinned upstream behavior control is the unmodified htmx 4.0.2 core/SSE
distribution. The actual htmx behavior work is a real same-origin HTTP and
in-app-browser control. A separate bounded Lykn source fixture uses markers to
test CLI/module/package feasibility only. It must not implement a fake htmx
host or fake SSE extension and must not be reported as the v4 port. The current
release/0.6.x lib/htmx package remains root-only and v2-bounded.

The compiler proof source is the exact release/0.6.x archive at
c12e0da7373079be16b7f06a6cf45687a486242c, clean in the assigned home at intake.
Both author and independent actual native compiler identities are established
in the final HF03 record. A later live check found that home clean at
d168061974993091fbe3a6ed19a96a2b2da74eac, containing c12e; no re-pin follows.
Resolve source guidance at the immutable proof pin. Keep generated
files and fixture inputs in their owned scratch/workspace homes. No product
source edit, package install, publication, push, release, external consumer
identity or private application data is in scope.

## Four bounded sentinel families

HF-01 — upstream native reference controls. Exercise real ordinary request
context, request headers, cancellation, status/error, selected fragment and
sibling control (Sentinel A); v4 hx-sync replace abort race and native history
back/forward refetch (Sentinel B); finite POST and persistent GET Fetch/
ReadableStream dispatch, cursor/reconnect and cleanup (Sentinel C). Use the
exact release assets and one real Lykn-authored loopback server. Capture actual
server receipts and browser DOM/event state.

HF-02 — bounded Lykn interop feasibility. In the `@fixture/htmx-fixture`
member, use `fixture/native-interop.lykn` and the real `fixture/server.lykn`
for four native specimens: mutable Headers/FormData reference identity plus a
real POST receipt; wrapper/child currentTarget and callback removal identity;
pending-fetch AbortController rejection/finally order while response headers
remain withheld; and an ack-gated C3/A9 ReadableStream boundary consumed by a
Lykn async generator/decoder with reader-lock release. The handoff specifies
routes, receipt fields, actions, timeouts, cleanup and wrong outcomes. Keep
these separate from root/SSE/helper marker exports. Both prove only current
compiler/host feasibility, never an htmx runtime or SSE host implementation.

HF-03 — real build/dist and fresh package consumer. Build the CLI from the
exact source pin with locked Cargo and actual configured toolchain. In a
separate fixture workspace containing lib/htmx, run actual lykn build and
lykn dist. Stage that generated package in a third fresh consumer and exercise
root and SSE-shaped marker exports, a real sibling helper, and a broken-sibling
control. Keep package staged for all import comparisons.

HF-04 — retained contribution and delivery forms. Compare no-import, root and
root-plus-SSE marker outputs with actual resolver graph, runtime markers and
bundled bodies. Test broken wiring, cold ESM, actual browser ESM/classic
activation, upstream SSE registration/load order, duplicate/repeat/instance
boundaries and generated declaration/notice contents. These remain bounded
fixture feasibility cells; Arc05 repeats the gate for the assembled product.

The four precise actions, sequences, exact upstream hashes, wrong behaviors
rejected, source witnesses and Arc05 minimum cells are in the corrected Slice01
handoff. The table in the current ledger maps these families to HF-01–04.
Do not weaken those criteria if a tool, browser behavior, compiler or fixture
fails.

## Concrete homes and commands proposed for later issuance

Use one disposable root `/absolute/probe`. `compiler-source/` is the exact
c12e0da source archive. `source-workspace/` has `project.json` workspace
members `./lib/htmx` and `./fixture`; sibling `source-broken/` has the isolated
missing-sibling package; siblings `consumer-good/` and `consumer-broken/` each
own their `deno.json`, Lykn consumer sources, staged `target/packages/` copy
and `target/lykn/` outputs. Do not nest either consumer in a source workspace.
Use exactly the same package names, metadata, cwd and config paths in the
handoff tree. `consumer-good/deno.json` workspace is
`./target/packages/htmx-feasibility`; `consumer-broken/deno.json` workspace is
`./target/packages/htmx-broken-sibling-control`. Compile, graph, run and bundle
from the corresponding consumer root using that root's config.

The handoff gives the owned Cargo command, source-workspace `lykn build` and
`lykn dist`, narrow loopback server command, each good and broken consumer
invocation, expected output paths and failure route. The source README guidance
for cold ESM, browser.js global and Deno IIFE is local
`lib/htmx/README.md` in `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x` at
commit `c12e0da7373079be16b7f06a6cf45687a486242c`, not upstream documentation.
At Slice01 close no GitHub tracking ref contained c12e0da. An external maintainer needs
an accessible immutable source artifact/ref or a CDC/Operator-approved re-pin
and source comparison before compiler proof; this plan authorizes neither push
nor implicit re-pin. Upstream behavior controls use only the frozen dist files
listed in the Slice01 handoff.

## Stop and return rules

Keep failed and incomplete attempts, command exits, actual tool/browser identity,
exact asset hashes, server receipts and generated paths. Stop the affected HF
row when a required tool/host/API or supported output is unavailable. Record
owner and concrete re-entry; do not substitute mocks, hand-written JavaScript,
copied binaries or a simpler success criterion. No install or permission
broadening is authorized. Normal locked Cargo dependency retrieval after a
preserved offline attempt is specifically authorized; no npm install or
toolchain replacement. Full core/SSE parity, useful declaration quality,
all package formats, full browser matrix, docs/book, maintainer and Operator
acceptance remain open for their owning arcs/gates.

Planning has no Makefile. The source check-cited-paths target only scans source
docs/AGENTS at committed source HEAD and does not validate planning. CRC must
inspect changed relative planning links and anchors directly.

## Autonomous execution preflight

Current disposition: all four HF rows are independently accepted for the
bounded iteration07 candidate (128 files,32 inputs/28 Lykn,33 build,63 dist).
The [v4 close](closing-report.md#v4-iteration07-accepted-close) and
[exact durable packet](artifacts/v4-feasibility/iteration07/README.md) preserve
all native/independent evidence and applicable older proof. The final committed
close candidate receives fresh Arc CRC link/preservation review before handback.
The original five-refinement cap remains history; exactly one explicit07 pass
was authorized and completed. No08 or next arc is authorized by this close.
The Operator requested continuation “for the rest of the arc in the same
Autonomous Mode with Sol 6.1/high and Luna 6/high.” Endpoint: independently
reviewed Slice02 and Arc01 composition/closure/retrospectives; stop before
Arc09. Local planning commits only; Slice01 publication was separately
completed at c00cb84a99b5d433c4bb2d08bf6265320c67737e. No new source
integration, push or publication. The five-refinement cap remains recorded;
only the single explicitly approved iteration07 is added, with no reset.

| Role | Actual context | Approved model/settings and ownership |
| --- | --- | --- |
| CDC | `/root/htmx_v4_cdc` | Requested GPT-6.1 Sol/high; canonical Project09 mutation/index owner |
| CC, iterations01–02 | `/root/htmx_v4_cdc/v4_feasibility_cc` | Explicit GPT-6 Luna/high dispatch; now quiescent, prior roots preserved |
| CC, B/D and original full workspace | `/root/htmx_v4_cdc/v4_feasibility_cc_fresh` | Explicit GPT-6 Luna/high dispatch; B/D06 and separate final-workspace roots frozen; now quiescent, no source repair/server/browser authority |
| CC, finite/persistent streams | `/root/htmx_v4_cdc/v4_streams_cc` | Explicit GPT-6 Luna/high fork-none dispatch; C06 frozen with open findings, now quiescent; prior roots preserved |
| CC, original delivery cells | `/root/htmx_v4_cdc/v4_delivery_cc` | Explicit GPT-6 Luna/high fork-none dispatch; original delivery freeze preserved, now quiescent; corrections assigned to B/D author |
| CRC, source/native/package | `/root/htmx_v4_cdc/v4_feasibility_crc` | Explicit GPT-6 Luna/high dispatch; independently reproduced HF03 in separate fresh root; findings/reproduction only, no fixes |
| CRC, fresh Arc01 composition | `/root/htmx_v4_cdc/v4_arc01_crc` | Explicit GPT-6 Luna/high fork-none dispatch; independent forward/reverse/HB and open-handoff review; distinct scratch, no fixes |
| Browser operator | `/root` | Exclusive fresh in-app-browser tabs, native observations and receipts |

CDC browser preflight returned no browsers and `Browser is not available: iab`;
no final run was opened. Root confirmed available IAB and will use only exact
fixture URLs supplied by CC. The unrelated localhost user tab stays untouched.
Canonical planning was clean at e33412c797a80830f272e918cade0e40f590a868.
Source remains clean c12e0da as above. Immutable compiler archive, owned Cargo
target and sibling consumers avoid shared-source/output mutation. Preserve all
other-project commits/changes. The prepared handoff's exact routes, controls,
oracles and complete required intake remain binding; issuance changes authority,
not the acceptance criteria. No Python execution or parity exception.

Durable supporting evidence goes under this slice's existing `artifacts/`
home: surface fixture sources, exact reproduction instructions and actual
command/browser receipts needed to review and repeat this proof. The scratch
root remains CC-owned through freeze. Compiler snapshots and generated
JS/packages/bundles remain under owned ignored `target/` paths; do not import
bulk generated outputs into planning as authored source. Existing v2 artifacts
remain unchanged and retain their original pins. The current fixture and native
receipts serve HF-01–04 and the later distinct HB composition check.

Author readiness carries the independently reviewed S01 iteration03 handoff's
exact source/config/cwd design and its source-cited native oracles. Issuance
refreshes ownership/authority and tool availability without changing that recipe.
CDC reproduced clean upstream identity, three selected dist hashes, 973 release
paths, 128 reference paths and eight sorted runtime-skip source sites on
2026-12-16. CRC independently checked issue/handoff compatibility and source/
hash/seam facts before runtime review. These are static checks, not execution
or package acceptance. Actual compiler/browser proof requires fresh evidence.

## Design handoff history

| Date | Exchange | Status |
| --- | --- | --- |
| 2026-12-16 | [CDC directive01](cdc-directive01.md), initiating Operator rest-of-Arc01 authority | Superseded for current review by directive02 after the native failure; original intake and scope retained. |
| 2026-12-16 | [CDC directive02](cdc-directive02.md), independent failed-native review and actual IAB failure | Superseded for current review by directive03 after candidate02 partial observations; original scope retained. |
| 2026-12-16 | [CDC directive03](cdc-directive03.md), confirmed candidate02 stream and caller-boundary findings | Current; fresh same-model CC, same CRC, preserve partial browser observations and all earlier evidence. |

## Assignment history

| Issue | Prompt | Predecessor / reason | Disposition |
| --- | --- | --- | --- |
| Historical v2 | `cc-prompt.md` | Original v2 feasibility | Preserved historical acceptance only |
| 2026-12-16 | `cc-prompt-iteration01.md` | V4 handoff independently accepted in Slice01; new Operator rest-of-Arc01 authority | Returned; native candidate failed startup; package/tool evidence retained only with explicit applicability |
| 2026-12-16 | `cc-prompt-iteration02.md` | First v4 correction: source registration, bounded waits/cleanup/receipts, remaining original upstream work | Returned with partial native observations; emitted stream transition missing and distinct caller boundary unproved |
| 2026-12-16 | `cc-prompt-iteration03.md` | Second v4 correction and fresh context: exact native repairs plus remaining original HF-01/HF-04 work | Returned: Stage B rejected before runtime after freeze overwrite; HF-02 independently accepted for frozen candidate03, HF-01/03/04 open; no scope, model-setting or budget reset |
| 2026-12-16 | `cc-prompt-iteration04.md` | Third v4 correction: immutable roots, pure Lykn startup and complete native request/race/history/stream witnesses | Active; independent guard before server start; no scope/model/budget reset |
| 2026-12-16 | `cc-prompt-iteration04-streams.md` | Planned parallel remaining stream batch under iteration04; independent writer/root and same approved model | Active; same refinement budget and CRC; first CC retains request/activation and race/history |
| 2026-12-16 | `cc-prompt-iteration05.md` | Fourth correction/fifth pass: consolidated independent stream findings, original distinct control and UTF-8 write/render obligations | Active in new stream root; planned race/history remains iteration04; no budget/scope reset |
| 2026-12-16 | `cc-prompt-delivery-batch.md` | Original still-unimplemented HF-04 order/repeat/instance cells; fresh same-model writer/root | Initial batch active; no refinement/budget reset; first freeze reviewed before final correction |

Iteration01 native evidence is preserved under `artifacts/v4-feasibility/iteration01/`:
source/config inputs reproduce the actual malformed registration; frozen manifest,
real server-command record and root-authored IAB receipt identify the failed
input/output. These files meet the failure-reproduction and independent-review
need; generated JS remains in owned target paths. CRC's failed-native addendum
is appended to the unchanged original v2 verification record. The separate
package 121-path manifest has one later-mutated internal `.build-stamp`, with
the other 120 entries independently matched; do not call that entire freeze intact.
Correct direct native IIFEs and consumer proofs remain bounded evidence pending
final full-workspace/source/package applicability review.

Candidate02's source/config and actual source/build/server records, 35-path
manifest, root primary receipt and read-only user-click qualification are under
`artifacts/v4-feasibility/iteration02/`. This preserves the actual partial
proof and reproduces the emitted stream defect without editing generated JS.
Root captured references/callback positive observations and abort ordering at
sequence21; the exact awaited-child/caller requirement remained open at that
review, before candidate03 acceptance below. The stream
was not invoked by root or present through that receipt cutoff; later user
actions are not inferred. Subsequent read-only inspection found tab107's same
three rows and no stream row, with only focus on the old inert tab105.

CDC found the missing emitted increment and caller-boundary gap after CRC's
initial source-readiness pass; CRC independently confirmed both before any
stream handoff or HF acceptance. Fresh CC is used after repeated prohibited
shell-loop disclosure and the long context, with the same approved settings.
The old server stopped on root release; its legacy request.signal warning is
retained and no transport-disconnect inference is made. These findings were
not excused by successful quality checks; native repair is now independently
accepted below, while upstream controls remain due.

### Candidate03 source-readiness clarification

On 2026-12-16 CRC independently verified candidate03's 38-path manifest
`3dc132a761722f76e38c4c1c731f9a3b2820b582a2776951e65af98262f2163d`,
actual checks, emitted loop advance and distinct helper/caller await. Browser
proof was pending at that review and is now reconciled below. CRC raised timeout-label clarity: a bounded Error
stage is not literally named inconclusive, and a cleanup-attempt event is
named `cleanup:pending-fetch-settled`. CDC accepts source readiness with this
explicit interpretation of the existing criterion: any timeout/Error or
nonmatching abort trace is a failed/inconclusive specimen and cannot close
HF-02; cleanup labels alone do not prove the raw fetch settled. Actual error
message/stage governs that outcome. Only cleanup and evidence capture follow
such a failure. This is no acceptance amendment or source-fix assignment.

The minimal actual single-do final-effect probe emits its write, so no general
compiler limitation is established by an earlier candidate-edit observation.
Correct source nesting, direct compile and clean real workspace generation now
agree on the emitted transition. Preserve that negative investigation result
with its warnings and exact tested inputs; do not create a compiler claim from
the unresolved earlier cause.

### Candidate03 native acceptance and active Stage B

HF-02 is independently accepted for candidate03 on 2026-12-16. Root's fresh
visible IAB run exercised all four native controls once against the exact
38-path source/output freeze; CRC reconciled source/served hashes, actual
reference mutation and HTTP values, callback removal, distinct awaited child/
caller finalization, and the acknowledged C3/A9 reads/decoder/reader-lock
observations. The [current review](crc-verification.md#v4-iteration03-native-acceptance)
and [primary receipt](artifacts/v4-feasibility/iteration03/hf02-iteration03-candidate03-iab-receipt.md)
identify exact evidence and limits. The accepted source/config/manifest and
command/control-probe records are in `artifacts/v4-feasibility/iteration03/`.
Generated JS remains in owned target paths. The owned server stopped on root
release with exit130; the legacy Deno signal warning is retained, not used as
transport-disconnect proof.

One of four HF rows is done; HF-01/03/04 and all three HB rows remain open.
Current iteration03 Stage B owns separate
`/private/tmp/lykn-p09-v4-s02-cc.iteration03-stageB.20261216/source-workspace`
for original unmodified-upstream controls and browser delivery observations.
The same fresh CC alone mutates that root; Stage A stays frozen. Final full
workspace generation, retained package applicability and affected native
composition checks remain required; this child acceptance is not an arc close.

## Version history

- 2026-12-16 v1.8 — Record independent four-specimen HF-02 acceptance and
  preserve exact native source/receipts, then continue original Stage B in a
  separate root. Three HF and all higher-scale gates remain open.

- 2026-12-16 v1.7 — Record independent candidate03 source readiness, bounded
  failure-label interpretation and disconfirmed broad compiler hypothesis.
  Actual browser and all higher-scale gates remain open.

- 2026-12-16 v1.6 — Preserve candidate02 partial observations, emitted-loop and
  distinct-caller findings and user-click capture limits. Issue iteration03 to
  fresh approved Luna/high CC; maintain scope, reviewer and iteration budget.

- 2026-12-16 v1.5 — Preserve the first real IAB startup failure and CRC findings,
  issue iteration02 in separate scratch, and retain package/method deviations
  with explicit applicability. All four HF and three higher-scale HB gates stay open.

- 2026-12-16 v1.4 — Record directive acknowledgment, inherited author readiness,
  fresh static cross-checks and explicit durable artifact home; no prompt or
  acceptance change.

- 2026-12-16 v1.3 — Issue reviewed iteration01, record actual approved roles,
  exclusive IAB operator, isolated outputs, locked Cargo retrieval and Arc01
  endpoint. Preserve original v2 prompt/close/review and all four obligations.

### Iteration04: Stage B rejected before runtime

The current assignment is [iteration04](cc-prompt-iteration04.md), under
[directive04](cdc-directive04.md), issued 2026-12-16. It supersedes the active
Stage B phase described above. This third correction/fourth execution pass
retains all original criteria, approved role contexts and the existing
five-refinement cap. HF-02 candidate03 remains independently done; HF-01/03/04
and all HB rows remain open.

CRC found actual unbound emitted startup calls, handwritten inline ESM logic,
unacknowledged receipt posts and incomplete body/selection/race/history
witnesses. CC edited observer/output and overwrote the manifest after freeze;
CDC stopped before any Stage B server or browser run. The first complete
manifest/source/output bytes were not separately retained. The
[deviation record](artifacts/v4-feasibility/iteration04/freeze-deviation-record.md)
records known first/revised hashes and that loss. The current rejected snapshot,
manifest and readiness prose are preserved under
`artifacts/v4-feasibility/iteration04/`; neither manifest is an acceptance input.
The [independent findings](artifacts/v4-feasibility/iteration04/stageb-candidate01-crc-findings.md)
remain unchanged. Accepted Stage A is separate and untouched.

Same CC owns a fresh iteration04 root, same CRC reviews without fixes, and root
alone operates IAB. All source-Lykn startup and route bindings need independent
emission review before a server starts. Each proof batch freezes in a distinct
root; further generation requires another candidate directory. Later full
workspace/applicability and separate Arc01 composition gates remain due.

- 2026-12-16 v1.9 — Reject overwritten Stage B before runtime, preserve current
  bytes plus explicit first-byte loss, and issue immutable-batch iteration04.

- 2026-12-16 v1.10 — Dispatch the planned finite/persistent stream batch to
  distinct approved Luna/high CC in [its explicit prompt](cc-prompt-iteration04-streams.md).
  Existing CC retains request/activation and race/history; sole CRC remains
  independent, root alone operates IAB, and no server starts before guard/release.
  Parallel planned scope does not reset refinement count or reduce acceptance.

### Iteration05 stream correction

The first 54-entry stream freeze was independently blocked before any server or
browser run. [Consolidated CRC findings](artifacts/v4-feasibility/iteration04/streams-candidate01/streams-candidate-static-review.md)
and exact failed surface/config inputs are preserved. Named close was counted
as unnamed; removal preceded actual message close; finite request-finally
cardinality and actual Accept receipts were missing. The original handoff's
distinct held control and café write/render requirement remain binding; actual
split-read decoder evidence can be inconclusive and waitUntil remains future.
[Directive05](cdc-directive05.md) issues one consolidated correction in a new
owned root with the same roles, criteria and refinement limit. Valid dotted
HCON is preserved; CDC's stale draft brace-JSON claim was retracted.

The request/activation first freeze has completed root-owned classic/ESM runs,
with three controls once per mode and raw receipts retained. This is partial
HF-01 behavior, not its full closure; explicit cross-event context/request
identity and native after:settle were not observed there. Planned B retains
actual references for independent comparison. HF-02 stays accepted separately;
HF-01/03/04 and HB rows remain open pending complete reconciliation/composition.

- 2026-12-16 v1.11 — Preserve failed first stream freeze and issue consolidated
  iteration05; retain partial native request/activation and unchanged HF-02.

- 2026-12-16 v1.12 — Dispatch original delivery cells to fresh approved Luna/high
  context. CRC blocked B's helper/late-attempt/body-read paths and C05's named
  dispatch/close validation before runtime. Final fifth correction is held for
  consolidation after the remaining delivery first freeze. Framework iterations
  are refinement passes, not planned batches: 02–05 consumed four after initial
  v4 issue01. No cap expansion. CRC separately released immutable C05 finite-only
  observation, never persistent/Drain or full-C acceptance; root owns IAB.

- 2026-12-16 v1.13 — Issue final fifth refinement06 in separate B/D and C roots.
  Preserve initial D native mixed disposition and all B/C source findings;
  require exact native cleanup before terminal receipt/label and complete
  before/after inventories with external metadata. No HF/HB status changes.

### Final v4 execution disposition

HF03 is independently reproduced for all 25 Lykn sources, 29 source/config
inputs, 29 build and 57 dist files, plus fresh good/broken consumers and narrow
typing controls. Build bytes match; two dist stamps differ. HF02 remains at
exact candidate03 strength. HF01/HF04 are open. Fresh Arc01 review accepts HB01
only at static composition strength; HB02/HB03 and the arc stay open.

The five refinements (02–06 after initial issue01) are exhausted. Original
full-workspace composition added no source fix and did not reset that cap.
[Independent evidence](crc-verification.md#v4-final-workspace-and-package-reproduction)
and the [four-condition handoff](../artifacts/v4-open-arc-handoff.md) distinguish
current blockers from Arc05-owned product limitations. A narrow remedial pass
or a pause requires the Operator's explicit choice; neither is enacted here.

An external Project12 sync replayed prior commits onto published planning
ace823c7 without changing the committed Project09 tree. Original issued/review
IDs remain historical in the retained recovery history; current source hashes
still verify. This task performs no push/rebase/reset or unrelated mutation.
Final evidence/handoff commits after that verified sync are local.

- 2026-12-16 v1.14 — Record independently accepted HF03, fresh Arc01 reviewer,
  exact final cap and open re-entry handoff. No v4 slice or arc close is issued.

## Explicit post-cap remediation authority — iteration07

On 2026-12-16 the Operator approved: “Go ahead with the four fixture fixes in
the same Autonomous Mode with Sol 6.1/high and Luna 6/high. Rerun only the
affected checks in-app, then close Arc01 if independent review passes.”
[Iteration07](cc-prompt-iteration07.md) is ONE post-cap pass under the original
HF/HB IDs and preserved five-refinement history, not a reset or automatic08.
It supersedes dated no-remediation authority statements above. HF02/HF03/HB01
retain their accepted strengths subject to CRC byte/dependency applicability;
remaining gates stay open until independent review. The four handoff conditions
and only dependent real native/reproduction checks are in scope. Root exclusively
operates IAB; CDC owns canonical Project09; new disjoint C and B/D Luna/high
implementation contexts precede separate Luna/high independent review. Role IDs
will be recorded on dispatch. Local planning commits; no push/source/next arc.

Author readiness: CDC reloaded exact handoff, live clean planning cad7f322,
actual final compiler/source union, serve-file Promise guard, current reader,
C entrypoint/body processing and D terminal branches; applied Lykn cell/return/
receiver and async lifecycle rules. Prompt fixes concrete B document fallback,
C genuine fixed-length held upload and one initial native connection gate, and
D real timer-thrown ErrorEvent controls. These are testable source-grounded
recipes with actual wire/DOM negative oracles; no acceptance criterion is waived.

Iteration07 dispatch: `/root/htmx_v4_cdc/v4_bd07_cc` owns the new B/D root;
`/root/htmx_v4_cdc/v4_c07_cc` owns the new C root. Both were explicitly spawned
GPT-6 Luna/high with fork-none; CDC stays in its originally requested Sol6.1/high
role. Two writers use disjoint roots/files to preserve review independence and
parallelize the four authorized fixes. A distinct explicitly selected Luna/high
CRC will review after an implementation slot frees; reviewer never authors fixes.

- 2026-12-16 v1.15 — Record the Operator's explicit four-condition post-cap
  authority, numbered iteration07 and actual disjoint Luna/high implementation
  roles. Preserve prior refinement history, evidence and all unchanged criteria.

| Issue date | Current assignment | Predecessor/reason | Disposition |
| --- | --- | --- | --- |
| 2026-12-16 | `cc-prompt-iteration07.md` | `cc-prompt-iteration06.md`; explicit Operator decision after reviewed four-condition cap handoff | Active one post-cap implementation pass; C and B/D disjoint writers, independent review pending |

Iteration07 review dispatch: `/root/htmx_v4_cdc/v4_iteration07_crc` was explicitly
spawned GPT-6 Luna/high, fork-none, independent of both CCs. Its owned scratch
is `/private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216`; it may inspect/reproduce
and report, never author fixes. B/D CC returned frozen 120-entry manifest
8cfb494a758011cc5d575e2b6798ce8ea550b8b6c72857b376409efa3eb067b2 and became
quiescent. C remains prefreeze; no runtime or acceptance is implied by dispatch.
CDC owns native server/protocol execution; root remains exclusive IAB owner.
Runtime invocation must explicitly isolate cache/lock metadata even where the
frozen author packet omits those flags. B uses a fresh process per mode because
its held gates are process-owned; D's six fresh-tab cases share one append-only
process. All original packets remain unchanged and review inputs identifiable.

- 2026-12-16 v1.16 — Record accepted four-condition07 outcome and S02 close,
  preserve original cap/failed records, and retain old HF02/A/package evidence
  only by exact-byte applicability. Native servers stopped; no product delta.

Final closing roles: CC `/root/htmx_v4_cdc/v4_bd07_cc` supplied the unchanged
v4 doer-close proposal in a separate report root. Assigned S02 CRC
`/root/htmx_v4_cdc/v4_iteration07_crc` accepted all4 HF rows and that proposal.
Fresh Arc close CRC `/root/htmx_v4_cdc/v4_arc01_close_crc` was explicitly spawned
GPT-6 Luna/high/fork-none for distinct HB/Arc composition and final durable-tree
review. Both fixture CCs stayed independent of reviewers. Root alone used IAB;
CDC retained canonical/index ownership and wrote separate design verification
and retrospectives. The one reviewer cwd incident is disclosed in the packet;
no foreign generated output supplies acceptance and nothing was cleaned.
