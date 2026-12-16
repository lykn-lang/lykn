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
