# Independent composition verification

On 2026-12-13, Luna/high reviewer `/root/htmx_baseline_review` confirmed
HB-01–04 against both slice outputs under the Sol/high coordinator's
Autonomous Mode assignment.

The reviewer reconciled the pinned source and case coverage
[S01](slice01-upstream-contract/crc-verification.md), inspected the actual
in-app browser results, and independently reproduced both the changed-fragment
rejection and the staged-package results
[S02](slice02-reference-and-feasibility/crc-verification.md). The browser
session was run by the coordinator. The independent check reproduced its
comparator rather than issuing additional browser actions. The earlier
upstream/ESM server and later classic server have distinct recorded hashes.

The evidence is sufficient for the verified compatibility baseline. Deno's
staged export map resolves both entrypoints. The npm-style map exposes only
root. Full upstream test execution, a release browser matrix and downstream application
adoption remain downstream project gates.

## v4 independent Arc01 composition — open at cap

The original 1044-byte v2 record above is preserved. A fresh explicitly
dispatched GPT-6 Luna/high CRC `/root/htmx_v4_cdc/v4_arc01_crc`, distinct from
implementation and package reproduction, reviewed source/registry/docs/case/
owner maps, native evidence, package replay and the open handoff. Its exact
report is retained at [the v4 composition artifact](artifacts/v4-arc01-composition-crc.md),
SHA-256 `6c84f8b44aebb256c9855f9127bab631afe5582e658e14451deda6dee11322eb`.
HB01 is done at static source-accounting strength. HF03 is independently
reproduced separately; HF01/HF04/HB02/HB03 and Arc01 remain open. This addendum
is not an arc close, source repair or extension of the five-refinement cap.

# Arc01 v4 composition and open-handoff CRC

Date: 2026-12-16. Verdict: Arc01 remains **OPEN**. This is an independent
composition and handoff review, not an implementation, canonical planning edit,
new refinement, or authorization to extend the exhausted five-refinement cap.
I reviewed the canonical planning records read-only and did not start servers or
operate a browser.

## Scope and method

I reviewed the Arc01 plan/ledger, composition-scope decision, S01 release
manifest and contract matrix, static inventory/reverse maps, owner crosswalk,
skip-site accounting, feasibility handoff, S02 ledger and retained CRC/source/
native records. The canonical planning home inspected was
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch `planning`, at
`2cab2701382b862b93100011cc59b4c7ffe067c7`. The assigned source home is
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, branch `release/0.6.x`, at
`c12e0da7373079be16b7f06a6cf45687a486242c`.

The independent package reproduction is the separate CRC record
`/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/independent-package-review.md`
(SHA-256 `9e9a36aabccd60023542868b0c406917b30e5f792f16f0231471236a360e99ef`).
It independently built the exact 25 Lykn/29 source-config inputs, reproduced
full workspace format/check/lint/build/dist, and reproduced fresh good/broken
consumer graphs, runtime outputs, complete IIFEs, and narrow declaration
controls. This CRC does not claim to have run those package commands itself.

## Independent arc-row verdicts

| Row | CRC disposition | Evidence and boundary |
|---|---|---|
| HB-01 | **Done, static source-accounting strength** | My independent forward and reverse reconciliation found the frozen 4.0.2 source/type/docs/case matrix maps all 88 configured runner files, 27 manual paths, three support files, eight out-of-glob paths, 128 reference paths, and 30 versioned docs/extension/navigation inputs. It separately accounts for 17 extension basenames (two translation scopes; 15 consumer/exclusion inventory), the full 973 tracked source tree and 73-file registry payload, 1,846 lexical declarations (1,844 without declaration-level skip and two `it.skip`), and eight distinct runtime skip sites (six conditional, two unconditional), without representing any count as executed tests. The reverse map reaches every runner/manual/support/out-of-glob path and names the requirement group/owner; the source/type/docs disagreements, live ownership, exclusions and retained-v2 gaps are explicit. S01 CRC independently accepted HC-01/02/04/05/06 at bounded static/accounting strength and HC-03 as a no-op. This row does not assert full runtime parity, a test-suite run, or implementation completion. |
| HB-02 | **Open** | The request/activation receipts and finite-stream positives are bounded. The real A receipt's changed-expected discriminator rejects one altered expected field, not every wrong browser outcome. B has no native run; persistent C failed and lacks complete cursor/cleanup progression. These are insufficient to close the real reference behavior row. |
| HB-03 | **Open** | HF-03's package/build/distribution gate is independently reproduced (below). But native interop and this package shape do not close the full delivery/activation composition. D's source terminal-error predicate is incomplete; B has no native result; C's persistent lifecycle remains failed; required classic/ESM package activation behavior remains only partly evidenced. Arc05-owned missing npm SSE export, richer API declarations, typed SSE events, and staged notice/readme/license gaps are explicitly observed and assigned; Arc01 does not require implementing those downstream deliverables here. |

These are independent dispositions, not copied child statuses. Slices do not
automatically close arc rows.

## Slice and feasibility row walk

- **HF-01 open:** A's classic/ESM request, cancellation, error, selected target,
  and sibling observations are bounded positives. Strict cross-event
  request/context identity and native `after:settle` are not established in A.
  B remains without native race/history evidence because the frozen asset helper
  returns a `Response` while the generated `:returns :promise` guard rejects
  it. C finite-only classic/ESM is positive, but persistent C failed: one click
  produced two initial null-cursor GETs, then invalid cursor progression and a
  mismatch. No named-event Drain/Finish, persistent ESM, retry, or complete
  cursor/reset sequence is established. The observed later target change does
  not prove the named snapshot was mutated; the proposed initialization/rescan
  explanation remains source-supported inference, not a unique demonstrated
  cause.
- **HF-02 done, exact candidate03 scope only:** independent acceptance covers
  four actual Lykn/native specimens: live References plus POST, callback
  receiver and removal, held `AbortError` child-finally-caller ordering, and
  acknowledged two-read stream/lock-release behavior. This is not transport
  disconnect proof, htmx implementation, or combined-server behavior. Final
  package review confirms source/emitted byte applicability; it did not rerun
  these native specimens.
- **HF-03 done, reproduced for the exact frozen composed candidate:** the
  separate package CRC reproduced the full real workspace gates and fresh good
  and broken consumers. It recorded actual graph totals 1/3/4 and package
  subgraphs 0/2/3, runtime markers, 72/266/400-byte IIFE bodies, and real
  missing-sibling failure phases. Its 115-entry source/build/dist manifest
  verified; build outputs match and dist differs only in two `.build-stamp`
  metadata files. Initial esbuild attempts failed before the actual binary was
  seeded into the owned cache; those failures remain preserved, and seeded
  direct replays pass. The separately built compiler hashes differ
  (`0691ccaf…` and `c96002eb…`) with same source provenance; no binary
  reproducibility claim is made. These results prove the stated build/dist and
  consumer gate, not all package behaviors or an integrated router.
- **HF-04 open:** resolver graphs, runtime markers, retained outputs and broken
  wiring reproduce. Actual classic/ESM activation and selected D06 delivery
  observations remain scoped. The terminal native `ErrorEvent` source predicate
  is still incomplete: classic/ESM must require zero native errors, and the
  negative case exactly one genuine early upstream SSE `ReferenceError` with
  correct source/order and no later errors. D06 per-run native scans happened
  to satisfy strict outcomes, but do not supply the missing source completion
  predicate. This is a definite current fixture/oracle criterion, separate
  from disclosed Arc05-owned format/type/notice limitations. Held request-body
  timeout cancellation/release was not observed.

## Same-origin scope interpretation

I accept the scope clarification in
`artifacts/v4-composition-scope.md`: the frozen plans' "one real same-origin
server" means one actual Lykn service for each isolated specimen and its
acknowledged gates. The explicitly issued reset/immutable-batch layout and the
module-to-receipt mapping support that reading. The exact assembled source
workspace builds together, while each browser/server entrypoint remains
separate. There is no claim that a combined router or concurrent set of
interactions ran. That matches the written clarification and does not silently
reduce scope.

## Re-entry conditions after the cap

No implementation or new pass is authorized by this review. If the Operator
chooses a narrowly scoped post-cap remediation, preserve the existing open
ledger IDs, prompts, failures, and evidence; do not reset or rename the budget.
The four concrete conditions are:

1. **B asset route and race/history:** correct the actual resolved-`Response`
   return contract in the owned fixture, inspect generated guard, and verify a
   real asset GET/status/type/body hash. Then hold A, start B, require real held
   readback and each correct ACK (stop if absent or eight-second gate expires),
   and observe native abort/finally, the server's late A response attempt, and
   retained B DOM. Separately prove strict ctx/request identity, history
   refetch, sibling/pane and event receipts. Do not infer transport rejection
   from a client abort.
2. **C held-body timeout/cleanup:** inspect and use the guarded shared reader for
   receipt and ACK request bodies; with an actual held loopback HTTP body observe
   the deadline/error, reader cancellation settlement and unlocked body. Finite
   JSON and source inspection alone do not pass this behavior.
3. **C persistent activation/lifecycle:** fix fixture activation so one visible
   connection action produces exactly one initial GET before advancing. Record
   synchronous native snapshots separately from later asynchronous target
   reads. Only after the one-GET gate passes, run the full named/no-swap,
   unnamed/swap, cursor inheritance/id-only/NUL/empty-reset, café, removal/close,
   Drain/Finish progression on the actual native surface, preserving ESM/retry
   gaps. Do not hide duplicate requests with client deduplication or label the
   source inference as proven cause.
4. **D terminal error oracle:** make classic/ESM completion reject any actual
   native error, and make the negative mode accept only exactly one genuine
   early upstream SSE `ReferenceError` with correct source and order and zero
   later errors. Exercise rejection with a genuine unexpected browser exception
   from surface-Lykn code, not a synthetic event/receipt; preserve clean and
   rejected-control outcomes plus registration/identity/cleanup predicates.

These repairs target the fixture/oracle criteria above. They do not silently
authorize Arc05 product formats, API typing, notice/license packaging, or a
sixth refinement. Any post-cap attempt requires an explicit Operator decision
about the bounded scope and budget before work resumes.

## Disposition

Arc01's static contract baseline and exact package feasibility gate are
reproducibly established at their stated strengths. The v4 native reference
proof and remaining activation/stream/error criteria are not complete, and
HF-01/HF-04/HB-02/HB-03 remain open. Therefore Arc01 remains open; no arc close
or downstream acceptance is justified. The Operator's next choice is either
to authorize the bounded four-condition remedial pass and dependent native
reproduction gates, or to pause Arc01 with this evidence preserved.

## V4 final durable handoff verification

2026-12-16. Independent Luna/high CRC `/root/htmx_v4_cdc/v4_arc01_crc`
reviewed committed handoff candidate f734cd494788480b2da62733bf186d0f8cf040b4.
The [exact separate addendum](artifacts/v4-final-handoff-crc.md), SHA-256
5e743cad9f7a94d3ef6448cb9455f27069923f0023208040dc6e428133ae8028,
confirms consistent open dispositions, four conditions, budget, source pin,
owner boundaries and key committed links. It also qualifies the later external
planning publication. A transcription typo in its source revision was corrected
by the reviewer before preservation; the original composition report remains
unchanged. No implementation repair, refinement or native rerun occurred.

The reviewer's corrected addendum follows verbatim.

# Arc01 handoff CRC addendum

Date: 2026-12-16. Reviewed exact planning candidate
`f734cd494788480b2da62733bf186d0f8cf040b4` (parent
`0ec51ce7e672df7d078efe8fd23e49daf7a173da`) read-only. The main independent
composition report remains unchanged at
`arc01-composition-crc.md`, SHA-256
`6c84f8b44aebb256c9855f9127bab631afe5582e658e14451deda6dee11322eb`.

## Result

The committed `artifacts/v4-open-arc-handoff.md`, Arc01
`cdc-verification.md`, `crc-verification.md`, arc and S02 ledgers, `arc-plan.md`,
S02 `slice-plan.md`, project ledger/plan and Arc01 CDC retrospectives agree on
the disposition: HF02, exact HF03 and HB01 are done at qualified strengths;
HF01/HF04/HB02/HB03 remain open; Arc01 and Project09 remain open. The handoff is
not a close report. It keeps the five-refinement cap intact and makes no repair,
Arc09 or publication authorization. The four re-entry conditions align with
the reviewed source/native blockers. The notice, useful-type, npm SSE and full
format observations remain identified as Arc05-owned limitations, distinct
from the D source-level terminal-error predicate that still blocks HF04/HB03.

The exact HF03 independent replay report and SHA match my reviewed evidence.
The handoff's source-to-build/native-receipt mapping, 115-file denominator,
staged consumers, broken control, stamp differences and non-reproducible
compiler-binary hashes preserve the replay's qualifications. The accepted
same-origin interpretation remains one real service per isolated specimen;
neither the handoff nor the CDC verification claims a combined router. Key
relative references among the handoff, composition CRC, CDC verification,
independent-package report, slice ledgers and artifact packets resolve in the
committed tree. The canonical tree contains the CRC artifact at the hash cited
by the handoff.

The source-home qualification accurately separates the compiler proof pin
`c12e0da` from the later clean `release/0.6.x` descendant. It does not imply a
rebuild or re-pin. The CDC retrospective distinguishes observed mechanisms
from causes and limits proposed process recommendations to future observation.
I found no inconsistency requiring correction in this committed candidate.

## Publication timing qualification

After `f734cd49`, root directly queried live GitHub planning and observed
`504a9f939a3ac5da93c3555c52d7d5c43d66f206`, containing the exact handoff
candidate and the prior HF03 evidence commit as ancestors. A read-only tree
comparison found no Project09 path differences from `f734` through `504a`.
This task issued no push. The handoff's statement that post-sync records were
local was accurate at the handoff observation time and is superseded by this
later observation; it must not be read as current publication status.

The final read-only source-home check found clean `release/0.6.x` at
`97e959a45bef05baa45c78f06f752f09a44f8e8f`. The handoff's `d1680619…`
statement remains a dated observation. The exact compiler proof remains pinned
to `c12e0da`; no re-pin or rebuild occurred. The source branch was not published
or integrated by this CRC.

**Final independent disposition remains:** no arc close; no post-cap repair is
authorized; the Operator's choice is the bounded four-condition remediation
with dependent gates, or a pause with all evidence preserved.

## V4 iteration07 composition acceptance

2026-12-16. Fresh independent `/root/htmx_v4_cdc/v4_arc01_close_crc`, explicitly
GPT-6 Luna/high/fork-none, accepted HB01–03 at their stated static/reference/
feasibility strengths. This is separate from the iteration07 source/native
reviewer, both CCs and CDC. The [exact standalone Arc report](artifacts/v4-iteration07-arc-crc.md)
is SHA4a332529fe9fb11f4f8f5481d1a142545415458301e6140640048b8baba2f46c.
The accepted source/output identity is the128-file final manifest
fa9c36adade61e8b12bd3dd04a818b7735d20cb06b026ce1a056d929b210a0f5.
The report follows verbatim. Final durable-tree review will be a distinct
record; no original verification or failed attempt is rewritten.

# Arc01 v4 iteration07 composition CRC

Date: 2026-12-16. Independent GPT-6 Luna/high CRC review of the final bounded
iteration07 evidence and Arc01 composition. This review did not modify
canonical planning, product source, fixture sources, or generated output; it
did not operate a server or browser. Scope is exactly Arc01, after the one
Operator-approved post-cap fixture pass. It does not authorize another pass,
source integration, publication, or Arc09.

## Governing scope and evidence cut

I inspected Project09's plan and ledger, Arc01's plan/ledger and existing
composition/open-handoff records, both slice plans/ledgers and their prompts,
S01's accepted HC record, the current Arc/Slice verification and retrospective
records, the complete 203-line iteration07 prompt, frozen iteration07 source
and generated inventories, independent CRC reports, primary IAB receipts,
raw direct receipt JSON, and prior HF02/HF03/HB discriminator evidence.
Canonical planning was read-only at
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch `planning`,
initially observed at `ce6eb8596237e5293bb5c580c2a712a2393983b9` for this pass;
the workspace contained the expected untracked iteration07 artifact tree.
The compiler/source proof remains tied to the assigned
`release/0.6.x` source pin `c12e0da7373079be16b7f06a6cf45687a486242c`.
No later source-home revision is treated as a rebuild or re-pin.

I loaded the project-management arc-close and canonical-layout rules,
work-verification row closure/silent-drop/independent-review guidance, and
methodology-stewardship retrospective contract. Arc closure requires an
independent row walk and current composition evidence; child closure or CRC
attestation alone is insufficient. The current authorized boundary is the
single iteration07 pass, followed by independent review and close, with stop
before Arc09.

## Arc ledger dispositions

| Row | CRC disposition | Evidence and limit |
|---|---|---|
| HB-01 — frozen v4 contract completeness | **Done at static source-accounting strength.** Retain the prior independent report SHA-256 `6c84f8b44aebb256c9855f9127bab631afe5582e658e14451deda6dee11322eb` and S01 accepted static row walk. | The forward/reverse/owner reconciliation accounts for the pinned versioned source, tests, docs, registry, runtime skips and downstream owner map. Counts are inventory denominators; no upstream test suite or full parity run is claimed. Iteration07 does not alter this evidence.
| HB-02 — real comparison substrate discriminates wrong output and preserves v4 browser behavior | **Done for the bounded pinned reference specimens.** | The retained real A ESM comparator accepts the actual receipt and rejects a one-field changed expected value (surface comparator SHA `2344de46f199a1da4a54810c0ee90ce9a0e74c62f3da6a1e0229f75cd40c5b92`, generated comparator SHA `7e76e627e94b5f2ad095ccd46b0ce278bcc16c4aa11087a0c7725b01d7f889bf`; actual receipt SHA `3028b5b7bc3902e206826010598b238a3e9b1f97b71f572aeef8239f2683db57`). New B classic/ESM and C classic/ESM native specimens satisfy the iteration07 criteria in the actual receipts and raw JSON reviewed by the independent S02 CRC. B records held A before B, A abort/B 200, server-side late-A attempt, history-link requests and distinct native Back/Forward refetches. C records finite POST controls, one held persistent GET before release, named no-swap and unnamed UTF-8/cursor behavior, targeted close, drain and cleanup. The C protocol separately demonstrates both real timed-out request-body routes cancelling with settled cancel, released reader and unlocked body. |
| HB-03 — planned Lykn interop and package shape are executable | **Done at bounded fixture/package feasibility strength.** | Retain HF-02's exact accepted candidate03 real native interop evidence. Retain HF-03's original independently reproduced fresh consumer graphs, broken-sibling controls, runtime/IIFE and narrow typing results at their original inputs. The final iteration07 union has 32 frozen inputs, 33 build outputs and 63 dist outputs; the independently verified output manifest SHA is `fa9c36adade61e8b12bd3dd04a818b7735d20cb06b026ce1a056d929b210a0f5`, and input manifest SHA is `6ec78cab933a49299114d461d51d22eb207b561d2842061013fa23546e59bf47`. I independently ran the read-only SHA check against all 128 manifest entries: 128/128 `OK`. Independent CRC build bytes match; dist differs only in the two generated stamps. Marker source/build bytes remain identical and its prior consumer evidence is not broadened. D's six actual native cases show error counts `0/1/1/2/0/1`, actual typed same-origin Error marker and ordered upstream ReferenceError, rejection of all three unexpected-error variants, and preserved successful request/cleanup results. |

These dispositions are based on the explicit clarified scope: one real same-origin
Lykn service for each isolated specimen. The composed source union was generated
together; that does not assert a combined router or concurrent cross-family
behavior. The iteration07 S02 CRC record
`/private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/records/final-disposition-addendum.md`
(SHA-256 `786e0d264918ff626175313da381830aff4802816eb6c7b3889ecf9c74f2cc4b`)
corrects earlier wording and is the authoritative bounded HF row status for
this pass. The original final-union report SHA `465403a0ae557f2e4d2c0e06e5216cd996c506c920ed6cb51395351a4cc8119d`
must be read with that addendum; its earlier combined-stream and B-receipt
pointer inaccuracies are superseded there.

## Slice walk and composition

- **Slice01 — delivered.** Five HC rows are independently accepted at their
  bounded static/accounting strength; HC-03 remains an accepted no-op. The
  exact upstream release/test/owner map and handoff provide the frozen contract
  consumed by Slice02. Historical v2 closure does not substitute for this v4
  outcome.
- **Slice02 — delivered for the approved bounded v4 entrance proof.** Following
  the one explicitly approved post-cap pass, HF-01 and HF-04 are independently
  satisfied at the observed real-browser/native scope; HF-02 and HF-03 remain
  accepted at their exact prior strengths with byte applicability established.
  The final 32-input composed fixture regenerated and staged successfully, and
  the repaired B/C/D native specimens satisfy the approved re-entry gates. The
  output/result limits above remain part of the outcome.

All three Arc ledger capabilities now compose: the versioned contract and its
owners are accounted for; a real reference substrate exercises the approved
request, history and stream behaviors with a changed-expected discriminator;
and the approved Lykn native/package entrance specimens are executable from
real generated output. The iteration07 new work changes only owned test fixture
and oracle sources. It does not change product APIs or claim full upstream
parity. The complete 203-line prompt, prior prompts, failed attempts and
five-refinement history remain preserved; iteration07 is recorded as the one
authorized post-cap pass, not as a reset.

## Silent-drop and ownership boundaries

No Arc01 ledger row or either slice is absent from the close walk. Prior
positive, failed, and constrained evidence remains identified, including the
five-refinement cap, the original failed persistent-C run, the D06 predicate
gap, exact source/compiler pins, and the iteration07 working-directory
incident. The incident's canonical ignored `target/lykn/dist/` side effect was
disclosed in the CRC correction; it was not inspected, cleaned, or treated as
proof. Only the later explicit-workdir scratch generation counts for the final
union. Earlier failures and limitations are not erased by the passing bounded
remediation.

The following are **not Arc01 delivery criteria completed by this close** and
remain with their recorded owners/gates: full upstream runner execution and
complete core/SSE parity (Arc09/04/05 as mapped); full live/SSE delivery and
typed-event work (Arc04/05/10); wider browser-engine support matrix; richer
public API/declaration/type support, npm SSE selective export, minified/formats
and license/notice packaging (Arc05); standalone integrated application/docs
and book material, maintainer adoption, and explicit Operator acceptance.
Static counts are not passing test counts. B's late response is server-side
attempt evidence only; there is no transport-disconnect claim. C's server split
writes do not establish browser read segmentation, and the protocol's bounded
read timeout does not establish native EOF/disconnect. The helper's `eof:true`
stop flag is not native EOF. WaitUntil-specific ordering remains a future
assertion. No Arc09 implementation or integration occurred.

## Artifact inventory and independence

Primary S02 CRC inputs: final-disposition addendum SHA `786e0d264918ff626175313da381830aff4802816eb6c7b3889ecf9c74f2cc4b`; C protocol runtime review SHA `a57d3dbd4a77ead1678708ccf636fb4c4e083bc069a069e42ed707cda9593a4f`; D/B/C browser reconciliation SHA `36f24597543cd1f87d425236f8ab77274b32c90871b22aff37f8f4f3ea47346b`; final union generation review SHA `465403a0ae557f2e4d2c0e06e5216cd996c506c920ed6cb51395351a4cc8119d`, subject to the addendum correction. Root-owned IAB primary receipts and raw direct JSON remain at the paths and hashes recorded in that addendum and the D/B/C review; the final durable canonical candidate must link the receipts/artifacts actually retained there.

The receipts were produced by the authorized root browser operator. The S02
CRC independently checked hashes, raw JSON event classes/order/counts,
source/output manifests, and composed build/dist output. This Arc CRC is a
separate fresh high-scale reviewer: I checked the source accounting/accepted
HB01 report, read the composition evidence, and independently verified all 128
final-union manifest entries; I did not claim to rerun browser/native/package
consumers. The CDC and CRC records must cover the same candidate before Arc01
is marked closed.

## Arc bubble-up

Arc01 supplies Project09's planned v4 contract and bounded feasibility entrance
proof, so it is ready to hand the agreed inputs to dependent arcs. No new
project-level capability or sequencing change is demonstrated. Downstream
full-parity, product-shape, adoption and human acceptance gates stay with the
project plan and their owning arcs. Project09 remains **active**; this is not a
project close and does not authorize work past the Operator's recorded stop
before Arc09.

## Retrospective handoff

The existing CDC arc retrospective is the current historical synthesis through
the open-handoff stop. CDC must append a dated iteration07 closure synthesis
under the Arc retrospective contract before the canonical arc close is
finalized, including what the four-condition gates fixed, the CRC/CDC
corrections, the accidental cwd invocation, and which earlier process
recommendations are adopted, deferred, or not yet evaluated. Do not infer that
the iteration07 remediation proves a general process improvement. This CRC
does not write or independently validate CDC's retrospective.

## CRC verdict

The Arc01 composition criteria are **independently satisfied at the bounded
strengths above**, contingent on the canonical close candidate preserving these
limits, linking durable evidence, and receiving CDC's independent higher-scale
verification on the same exact tree. No unresolved Arc01 ledger criterion
remains in this CRC review. This does not close Project09 or waive any project,
operator, publication, or downstream gate.

## V4 iteration07 final committed-tree acceptance

2026-12-16. The distinct fresh GPT-6 Luna/high Arc CRC context
`/root/htmx_v4_cdc/v4_arc01_close_crc` independently accepted exact canonical
close candidate `3137ca6384ae4e0d3c872ad23d13b87d8ea3c993` with no blocking
findings. Its [final durable-tree review](artifacts/v4-iteration07-durable-close-crc.md)
is preserved byte-for-byte, SHA-256
`684969849f3b40f7e5bab2280069f33ee09e0a198e4d1c6c5f4d2142cbf0faa7`.
The review verifies archive reconstruction, recorded output applicability,
links and historical prefixes on that committed tree; it performs no new
runtime, generation or browser work. CDC adopts this verdict for the bounded
Arc01 close. All four HF and three HB rows are accepted at their recorded
strengths. Project09 remains active, its HT rows remain open, and this final
receipt adds no integration, publication or next-arc authority.
