---
project: project09-htmx-port
arc: arc01-compatibility-baseline
status: closed
version: "1.9"
depends-on: []
---

# Upstream contract

Prepare a reproducible contract for **4.0.2 core and same-release SSE**, with
hx-live's inputs and core dependencies identified separately for Arc10. Deliver
the manifest, crosswalk and probe handoff that let Slice02 select a real
reference substrate and let later arcs implement against a stable contract.
The [planning assessment](artifacts/htmx-4.0.2-plan-assessment.md) supplies
additional source evidence and names the remaining decisions.

## Decision and assignment history

- Original `cc-prompt.md`: preserved v2 prompt. The [v2 closing report](closing-report.md)
  and [independent static verification](crc-verification.md) record the
  completed v2 inventory. Those outcomes and denominators remain v2 history.
- 2026-12-15: Operator selected 4.0.2, core/SSE first, separate later hx-live;
  then took ownership of downstream application migration. This plan and ledger are amended.
- **Completed assignment:** [v4 correction iteration03](cc-prompt-iteration03.md),
  independently accepted 2026-12-16 at candidate3cc9f556. Original v4 iteration01
  was issued 2026-12-15 after the Operator requested the 4.0.2 plan push and
  Autonomous Slice01. The plan push remains `d8327bb2`.
  This turn ends after an independently reviewed, locally committed Slice01
  close and prepared Slice02 handoff. No Slice02 execution or further push.

## Autonomous execution preflight

Three contributors: CDC coordination, CC evidence authoring, fresh CRC review.
Operator-selected OpenAI models/settings are GPT-6.1 Sol/high for CDC and
GPT-6 Luna/high for both CC and CRC; no substitutions authorized. Dispatch
records below distinguish requested settings from tool-reported availability.
CDC owns canonical planning mutations and Git index in `.worktrees/planning`,
branch `planning`, starting clean at `d8327bb2`. CC and CRC each own separate
scratch directories. They read frozen upstream and canonical inputs; CRC
does not repair CC work. No product source is authored and thus no source
task branch is opened. Local planning commits are authorized; external actions
beyond the already completed plan push are not.

The evidence-only budget is one exact release tree and matching registry
artifact, the retained v2 Project09 records and one observed clean compiler
candidate. Required artifact homes are the existing `artifacts/` directory;
v4 machine indexes/helpers may be added only for the full population/identity
checks. Canonical close/review/retrospective files retain their v2 bytes as
prefix and gain clearly labelled v4 addenda; current v4 verdicts link back to
the original v2 outcome. No duplicate current acceptance record is created.

Observed source candidate: `.worktrees/0.6.x`, `release/0.6.x`, clean
`c12e0da7373079be16b7f06a6cf45687a486242c`. Its remote tracking ref differs;
this is a local source candidate, not current remote or actual compiler proof.
The upstream scratch at `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`
is clean at the exact release pin below, with its matching acquired registry
metadata/tarball/extraction. Slice02 must establish real tool/browser identity
and execution. Slice01 does static source/identity/accounting only.

Author readiness: inspected exact runner, package build transforms, SSE case
shape, input tree IDs, current package metadata, current plan/ledger and
preserved v2 follow-ups. The numbered prompt supplies a bounded reading/data
manifest, whole-set comparison and reverse-mapping recipe, a cursor-reset
construction example, failure oracles and explicit ownership. Testing's
proportionate-proof and work-verification's separation rules support static
checks here; actual compiler, HTTP, stream, DOM and package proofs stay in
Slice02. Material identity/oracle/policy ambiguity stops affected claims.

### Assignment and role history

- 2026-12-15: CDC `/root/htmx_v4_cdc` received the requested GPT-6.1 Sol/high
  dispatch. The active prompt is `cc-prompt-iteration01.md`; the v2 prompt is
  unchanged. CC/CRC tool context IDs and final candidate identity follow in
  dated entries after dispatch. One v4 execution pass is issued; the normal
  five-correction limit is retained and has not been reset by the retarget.

## Inputs

| Input | Pin / treatment |
| --- | --- |
| Active upstream | [4.0.2 exact tree](https://github.com/bigskysoftware/htmx/tree/b3ad39a947fe6ee48dd5e9958959e24964dac430): core, `src/ext/hx-sse.js`, later `src/ext/hx-live.js`, dist, declarations, notice, docs and tests |
| Research seed | [Retarget research](artifacts/htmx-4.0.2-retarget-research.md); selected hashes reproduced locally, full inventory/runtime acceptance still open |
| Published package | [Exact registry metadata](https://registry.npmjs.org/htmx.org/4.0.2) and tarball `dist.integrity`. [Planning byte check](artifacts/htmx-4.0.2-plan-assessment.md#what-the-assessment-verified) covers 14 selected files. |
| Lykn implementation inspected | `.worktrees/0.6.x`, `release/0.6.x`, exact `6f1376bab66552972ce8e4a75d2811f081e75f3d`; re-pin at execution |
| Retained v2 core | 2.0.11 `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`; official SSE 2.2.4; original Arc02 proof revisions stay as recorded |
| Historical downstream application context | The original consumer used core 2.0.8 and SSE 2.2.4. Asset hashes and comparison limits are in the [v2 manifest](artifacts/manifest.md). The active control is the frozen 4.0.2 release. |

## Work and evidence

| Order and rows | Deliverable | Required content |
| --- | --- | --- |
| 1 · HC-01 | `artifacts/v4-release-manifest.md` | Record the tag/peeled commit, tarball SRI and SHA-256, license/notices, exact source and installed/browser artifacts, declaration and metadata inputs, runner configuration, lockfiles, fixtures, and versioned docs. Group large sets by Git tree identity with a reproducible path list. For each relevant dist file, record path, mode, hash and comparison against the registry, or explain the missing comparison. Record the source-to-dist recipe and any static differences, including the classic/private rewrite, ESM default/global adapter, extension copy/minification, and declaration forwarding. Separate out release contents outside selected scope. |
| 2 · HC-02 and HC-05 | `artifacts/v4-contract-matrix.md` with a reproducible case index if needed | Assign stable requirement IDs. For each, record upstream locator, observable contract, type/docs alignment, case IDs, proof needed, target arc and status. Map each configured and applicable manual case back to a requirement or exclusion. Include source-only internal seams and substitute-Fetch cases with their public/native analog or a specific open question. Record retained Arc02/03 fixtures and follow-ups as reusable with a new oracle, changed, removed, separately owned, or unresolved. |
| 3 · HC-04 and HC-06 | `artifacts/v4-feasibility-handoff.md` | Choose representative Slice02 sentinels from the matrix, with exact upstream assets, observation and failure discriminator. Propose an in-app browser route, current compiler candidate, real build/dist commands, import and registration variants, viable fixture reuse, and an owner/re-entry condition for each open decision. Supply the generic standalone consumer's minimum acceptance cells to Arc05. |

The matrix covers HCON, aliases and explicit inheritance; trigger grammar and
native events; form controls, encoding, validation and shadow DOM; mutable
context and event phases; concurrency and abort/timeout; headers and status
defaults; swaps, morph/preservation, OOB and partials; boost/history refetch;
initialization, cleanup, script policy, and the public and extension APIs.
For SSE include ordinary request streams and persistent connections, response
takeover/release, parser boundaries, async handlers, retry/replay and visibility
and cleanup. Capture live's interface, tests and core hook dependencies under
Arc10. Account for other extensions in the upstream corpus and identify useful
unmodified host controls. Give excluded translations an explicit scope reason.

Derive the corpus from the pinned runner and tracked tree, then account for
runner support and relevant manual flows separately. Reconcile, per population,
every path and each statically enumerated case with its recorded disposition.
List skips, generated/conditional cases and ambiguous nested observations
explicitly. Give unresolved dynamic populations a locator and how their
denominator will be established. Retain the distinction between declarations,
assertions and executed outcomes. Check both that every requirement has an
oracle or an owned gap and that every scoped case has a reverse disposition.

Label evidence as source inspection, an already recorded runtime observation,
or a proposed runtime probe. For conflicting sources, name each versioned
witness and the needed decision. Prefer verified dist for runtime outcomes,
frozen source and runner for implementation/test provenance, and versioned
types/docs for the declared interface. Record the conflict instead of
silently porting a behavior from the current website.

Use these four families to size the handoff. The frozen matrix determines
exact assertions and which modes exercise each family.

| Sentinel for Slice02 | Observable discriminator |
| --- | --- |
| Native request and response | A listener mutates the live request context before encode, a real server records the changed request, and the selected fragment swaps while a sibling stays put. Include cancellation and a real error response. |
| Abort and history refetch | Hold an older HTTP response while a replacement proceeds. Observe actual cancellation and that the late response cannot overwrite it. Use browser navigation and server records to distinguish full resource refetch from a cached or fragment-only result. |
| Stream and ownership | In a finite streamed request, observe a message before EOF and distinguish request release from transport completion. In a persistent connection, observe named dispatch versus unnamed swap, cursor/reconnect behavior, and termination after removal or close. |
| Runtime and package interop | Compile small Lykn specimens for mutable host references, callback receivers, promises/finalization and a readable stream. Exercise cold ESM, classic global, browser registration and a miswired package control through the [real build/dist gate](../arc-plan.md#real-libhtmx-build-and-dist-gate). |

Carry over the v2 prompt limitation as environment history because v4 prompt
is an optional extension outside translation scope. Carry over the old
shadow-root filter failure as a v4 native form-collection/context question.
Forward relevant compiler, ADT and consl dependencies to their existing owners
with a concrete v4 caller or triggering condition.

Downstream maintainers can use the research handoff to check their own
migrations. Arc01 verifies the inventory and standalone contract.
See the [approved package direction](../../../project07-core-library-research/project-plan.md).

## Artifacts, verification and stop conditions

Use the existing `artifacts/` home and preserve v2 receipts, prompts and
checklists. Return the three deliverables with a ledger walk and the exact
reproduction inputs. An independent reviewer reruns identity/hash checks,
reconciles both population directions, and traces representative core, SSE,
live and excluded-extension rows into the matrix and probe handoff. Inspect
every unresolved applicability or oracle decision before opening dependent
work. A planning or filesystem check does not execute the upstream suite.

Proposed execution scope is one frozen release tree and one matching
registry package, the retained Project09 v2 records and a clean Lykn source
pin. Use read-only inspection and repeatable identity/accounting commands.
Stop affected rows on conflicting release identities, a missing required
oracle or an unresolved tool/host policy. Log the exact evidence, owner,
dependent work and re-entry condition. Unrelated rows can proceed. Keep
separate permission for runtime experiments, alternate browsers and source
translation. The slice produces plans and research evidence only.

Use surface Lykn for any new helper, JSON, orchestration, validation or
evidence-processing logic. Native shell/CLI is for direct invocation and
simple filesystem lifecycle. No Python execution is permitted. Upstream
recipes are inspection inputs. Preserve source-only checks as such and use
genuine HTTP/browser observations later for runtime acceptance.

## Version history

- 2026-12-16 v1.9 — Close five HC rows at independently reproduced static
  contract strength and retain HC-03 no-op after acceptance of3cc9f556.
  Preserve both rejected returns/reviews and the v2 records. S02 is prepared,
  independently reviewed, unissued and unexecuted; scope ends at local closure.

- 2026-12-16 v1.8 — Preserve a85b7e97 and its failed correction review;
  issue iteration03 for the native HF-02 oracles, exact sibling-consumer
  layout, one private-symbol omission, query ordering and current handoff
  authority. No runtime or source scope added, no evidence/budget reset.

- 2026-12-15 v1.7 — Preserve rejected first candidate095f350a and the fresh
  CRC first/completion review; issue iteration02 for F1–F10 without source or
  runtime work, acceptance reduction, push or Slice02 dispatch.

- 2026-12-15 v1.6 — Issue the Operator-authorized v4 iteration01 under
  Autonomous Mode with separate CC/CRC scratch ownership, static evidence
  budget, local-only closure and unexecuted Slice02 handoff endpoint.

- 2026-12-15 v1.5 — Detail the 4.0.2 execution sequence, explicit denominator
  and reverse mapping, evidence paths, native sentinel handoff and review.
  Correct the status of the preserved v2 close. No v4 prompt has been issued.

- 2026-12-15 v1.4 — Retain Arc02/03 v2 evidence and pin v4 proof ownership.
  Add a standalone public consumer example and classify the former prompt
  and parameter-filter obligations against upstream 4.0.2.
- 2026-12-15 v1.1 — Project v1.2 retarget, selected source research and
  release hashes, explicit original-draft supersession, external downstream application transfer
  and separate live inventory (then proposed as Arc07).
- 2026-12-13 v1.0 — Original 2.0.11/SSE 2.2.4/downstream application baseline preparation.

### First v4 return and review assignment — 2026-12-15

CC `/root/htmx_v4_cdc/v4_contract_cc` accepted the explicit Luna/high dispatch
and returned the frozen first packet, now retained in local planning commit
`095f350a324a973fc57827f776630f6fd4f29629`. It is unaccepted; all v4 HC work
remains open and Slice02 remains prepared/unissued/unexecuted. The first return
has 973 tracked release paths, 73 registry files, 88 configured test files,
1,846 lexical declarations with two skips and separately recorded loop
expansions, 27 manual paths, three support files, 128 reference files and
30 guide/extension/navigation paths. These are CC-attested static counts.

CDC found potential stream-oracle, transport-name, ledger-convention, link and
handoff-specificity defects. CC stopped without rewriting the frozen return.
[Directive01](cdc-directive01.md) assigns fresh independent CRC review of this
exact candidate, including those concerns, whole-set accounting and all six
HC rows. Corrective work, if confirmed, requires a new S01 numbered prompt;
the original issued prompt and first-return evidence remain preserved. CRC
is requested as OpenAI GPT-6 Luna/high; no substitution is authorized.

### First independent v4 review and correction — 2026-12-15

Fresh `/root/htmx_v4_cdc/v4_contract_crc` accepted the explicit Luna/high dispatch.
Its [v4 first review and completion](crc-verification.md#v4-first-independent-review-2026-12-15)
rejects candidate095f350a. Independent native checks reproduce all973 release
entries,73 registry file bytes/modes,88 runner paths and counts,1,846 lexical
declarations,126 test paths,27 manual,3 support,128 references,30 versioned
inputs and17 source extensions. Grouped runner mappings are valid. Static
identity evidence and the high-level retained-v2 owners are reproduced; no
runtime, compiler, build/dist, benchmark, install or source test ran.

F1–F10 retain concrete stream stimulus/transport, current HF convention,
link/attribution/package recipe, header inventory, runtime skips, out-of-glob
paths, reference base and extension-count corrections. The CRC first pass was
partial; completion supplied full native population checks and retained-v2
witnesses. Its discarded awk attempt and factual qualifications remain recorded;
no acceptance relies on that attempt. The correct original source skip census
also needs eight this.skip call sites, separately from two declaration skips.

**Current assignment:** [iteration02](cc-prompt-iteration02.md), the first v4
corrective pass, issued after the complete independent review. Prior prompt,
first candidate and failed review remain preserved. CC retains separate new
scratch ownership; canonical mutation/index ownership stays with CDC. All v4
HC rows remain open, HC-03 no-op retained, S02 prepared/unissued/unexecuted.
No architecture/scope change is required. Same CRC reviews the exact corrected
return; no iteration or evidence-strength reset.

## Design handoff history

- Directive01: fresh CRC acknowledged, independently returned first candidate
  095f350a for correction and completed missing first-pass checks. Its failed
  review, completion and factual qualification are preserved. No scope amendment.
- Directive02: issued to the same CRC for exact correction candidate
  `a85b7e97bb1bd5e23c8c4794c1ad5fea765d3d24`. CC's correction scratch remains
  frozen; CDC's only import edits removed four extra EOF blank lines, now under
  independent review too. All HC work remains open pending the verdict; S02 is
  prepared/unissued/unexecuted. The untracked candidate-build/dist files belong
  to the unrelated desktop checkout; release/0.6.x remains clean at c12e0da.

### Correction re-entry — 2026-12-16

CRC independently rejected a85b7e97 under directive02. F1–F10 are largely
repaired, with unchanged identity/corpus/v2 evidence explicitly retained;
C1 native HF-02 recipes, C2 consumer cwd/config/source coherence, C3 missing
__buildIdentifier mapping and skip-query ordering keep HC-02/04/06 open.
The full correction review and current-versus-historical intake clarification
remain in crc-verification.md. Iteration03 is the second v4 corrective pass;
all prior returns and both numbered assignments stay preserved. Same CC/CRC
and scratch separation; five completion rows stay open, HC-03 no-op retained,
S02 prepared/unissued/unexecuted. Existing dated December15 records are not
redated after the environment rollover.

- Directive03 (2026-12-16): same CRC receives exact iteration03 candidate
  3cc9f556 for focused C1–C3/query/authority review, retaining unaffected
  reproduced inputs. CDC's disclosed reading/EOF/native-metadata qualifications
  are included in that candidate. No runtime, source, publication or broader
  planning work; accepted result proceeds only to compact closure and handoff.

## Accepted endpoint — 2026-12-16

Directive03's same independent CRC accepted exact3cc9f556 with no remaining
static handoff defect. The ledger now has five done at reproduced strength
(including explicitly retained prior independent proof) and HC-03 no-op.
Latest authority is the accepted iteration03 close and CRC candidate/verdict/HC
walk; older rejected sections remain provenance. The required CDC retrospective
is complete. All future runtime/parity/Arc05/human gates remain open. S02's four
HF rows are open and its reviewed prompt stays prepared/unissued/unexecuted.
Local planning closure is the endpoint; no publication, sync or source action.
