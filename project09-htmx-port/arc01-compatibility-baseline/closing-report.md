# Compatibility Baseline closing report

Arc01 delivered a pinned compatibility contract and a runnable comparator for
the first core port increment. Both slices are closed.

| Slice | Outcome |
| --- | --- |
| [01 Upstream contract](slice01-upstream-contract/closing-report.md) | Frozen core 2.0.11, official SSE 2.2.4 and the downstream application's 2.0.8/SSE 2.2.4 baseline. Independent source reconciliation covers 862 ordinary core declarations, one skipped core declaration and 28 SSE declarations. The inventory preserves the upstream denominator and consumer-specific oracles. |
| [02 Reference and feasibility](slice02-reference-and-feasibility/closing-report.md) | The pinned assets, generated Lykn ESM and generated classic IIFE performed the same GET/fragment and named-SSE interaction in-app. A real Lykn package built and staged and Deno resolved and ran its two entrypoints in a fresh consumer. |

## Composition

- **HB-01 done.** The reviewed release artifacts, source/test mappings,
  compatibility families and downstream application crosswalk define the parity target.
  The SSE source/test commit has identical runtime bytes to the published
  package. Its relationship to the inaccessible registry gitHead is unresolved.
- **HB-02 done.** The official reference and both Lykn delivery forms exercised
  real DOM, HTTP and EventSource against the loopback fixture. The independent
  reviewer ran the comparator against the browser receipt and confirmed that
  changing only the expected fragment caused it to fail.
- **HB-03 done.** The chosen Lykn source and toolchain produced both working
  browser output forms and a staged Deno package. The compiler needed
  expression-form `?` in the callback. The configured Rust 1.97.0 toolchain was
  unavailable, so the native CLI was built with Rust 1.100.1.
- **HB-04 done.** The reviewer reproduced real `lib/htmx` staging,
  both entrypoints, the positive compiled sibling, the missing-sibling failure
  and the three package contribution graphs.

The [independent composition record](crc-verification.md), [ledger](ledger.md)
and [retrospective](cdc-retrospective.md) accompany this close. The
[arc plan](arc-plan.md) preserves execution authorization and the closing
decision. A supplemental [distribution manifest](slice01-upstream-contract/artifacts/distribution-manifest.tsv)
records the SHA-256 of all 32 files in the pinned core distribution and all
eight files in the published SSE package. The original inventory checksums
retain their prior reviewed scope.

## Bubble-up to the project

The compatibility contract and checked feasibility path satisfy the Arc01
roadmap and HT-01. Keep core ESM and an opt-in SSE subpath in the same package
for the planned JSR package, and build classic browser artifacts as the
downstream application delivery target. Core alone excludes SSE. Arc02 may use `.js`
relative specifiers with the current CLI, leaving #11 in its existing
maintenance lane.

Use the pinned source and case index to develop and reconcile executable
comparisons in Arcs02–04. The inventory reviewed the declarations and the
baseline ran a sentinel. Upstream runner execution and equivalent case
replays are owned by those arcs and the Arc05 reconciliation. Arc05 also
owns supported browser versions, declarations, minification, license notices,
the classic global API, and the release disposition of inventoried AMD and
CommonJS forms. The npm-style output's missing SSE export is a fact for
that disposition. Arc06 owns actual downstream application parity. The compiler callback
case is available to Project08 for diagnosis if needed by implementation.

## V4 iteration07 bounded close

2026-12-16. The historical v2 close above remains its exact3647-byte prefix
(SHA31a7c76da5a76dd9e1add2c4c7ac6b9ee532aa4348a05efc1e3b464fe05101fa).
The fresh [Arc CRC](artifacts/v4-iteration07-arc-crc.md), SHA
4a332529fe9fb11f4f8f5481d1a142545415458301e6140640048b8baba2f46c,
accepts all three HB rows at bounded strengths. Its revised proposal below
corrects the original proposal's owner-line typo: core/request Arc09; SSE Arc04.
[CDC design/composition verification](cdc-verification.md#v4-iteration07-design-and-composition-acceptance)
covers this same128-file candidate. Final committed-tree link/preservation
review is recorded separately before handback.

Current durable evidence: [S02 accepted close](slice02-reference-and-feasibility/closing-report.md#v4-iteration07-accepted-close),
[S02 independent verdict](slice02-reference-and-feasibility/artifacts/v4-feasibility/iteration07/independent/records/proposed-v4-close-review.md),
[complete packet and native matrix](slice02-reference-and-feasibility/artifacts/v4-feasibility/iteration07/README.md),
[final manifest](slice02-reference-and-feasibility/artifacts/v4-feasibility/iteration07/composed/records/source-output-manifest.sha256),
and [Arc retrospective](cdc-retrospective.md#v4-iteration07-closure-synthesis).
The following unchanged CRC proposal records its pre-adoption conditions;
this section and the final independent durable review record their disposition.
Project09 stays active; no next-arc work or publication is authorized here.

# Proposed v4 Arc01 closing addendum

Date: 2026-12-16. This proposed addendum supplements the historical Arc01 v2
`closing-report.md`; it does not rewrite that report or its accepted v2
results. It is ready for canonical adoption only after CDC records independent
acceptance of this same final candidate and completes the Arc retrospective.

## Capability and verdict

Arc01's v4 capability was to establish the finite htmx 4.0.2 core/SSE contract
and the real comparison substrate for the first v4 delivery increment. The
contract and bounded feasibility capability are delivered at the strengths
recorded below. This closes Arc01 only; it does not claim full v4 core/SSE
parity, product release readiness, or completion of Project09.

## Slice outcomes

| Slice | Outcome | Evidence |
|---|---|---|
| [01 Upstream contract](slice01-upstream-contract/closing-report.md) | **Delivered** — five static/accounting HC rows accepted; HC-03 remains a documented no-op. | Existing independent S01 CRC at candidate `3cc9f5569aa200d1dbd4f98f5f4f504cbc23f010` and the retained v4 contract/crosswalk artifacts. Static accounting does not mean upstream tests ran. |
| [02 Reference and feasibility proof](slice02-reference-and-feasibility/closing-report.md) | **Delivered** — the Operator-approved bounded v4 feasibility package and native specimen gates pass after the single iteration07 repair pass. | Final-union source/output manifests, independent generated-output CRC, iteration07 primary browser receipts/raw server receipts, C stalled-body protocol reconciliation, and bounded-retention evidence for exact HF02/HF03. See the iteration07 CRC artifact inventory and CDC verification for exact links and hashes. |

## Arc composition

The three Arc ledger rows are independently accepted with explicit boundaries:

- **HB-01 done, static source-accounting strength.** Frozen 4.0.2 source,
  registry, docs, runner/manual/support cases, declaration/runtime skips and
  ownership are reconciled in both directions. No full upstream suite or full
  parity execution is asserted.
- **HB-02 done, bounded real-browser reference strength.** The actual A
  comparator accepts its receipt and rejects a changed expected field. B
  classic and ESM preserve the held-A/B/history behavior, including native
  Back/Forward refetches. C classic and ESM preserve the approved finite and
  persistent-stream lifecycle, including one activation, named/no-swap,
  unnamed UTF-8/cursor behavior, close/drain, and cleanup. The C protocol
  observes real reader timeout, cancellation settlement, release and unlocked
  body for receipt and ACK routes.
- **HB-03 done, bounded native/package feasibility strength.** Exact HF02
  candidate03 native interop acceptance is retained. HF03's independently
  reproduced build/dist and fresh-consumer/broken-sibling evidence remains at
  its original scope; the iteration07 final union independently regenerates
  the complete source workspace and preserves the marker package's accepted
  bytes. D's six actual native cases exercise the required error policy,
  including genuine unexpected errors and terminal rejection.

The evidence composes for one actual same-origin Lykn service per isolated
specimen. The 32-input final union builds together; no combined router or
cross-family concurrency was run. B's late A evidence is a server-side
response attempt, not client delivery or transport disconnect. C split writes
do not prove browser read segmentation; the protocol read timeout and its
`eof:true` stop flag do not prove native EOF. These qualifications stay attached
to the closed rows.

## Project bubble-up

Arc01 delivers the project plan's frozen compatibility contract and bounded
host/package entrance proof. It reveals no new project capability or ordering
change. The next implementation work remains behind the recorded downstream
handoff and operator gate; this close does not start Arc09.

## Preserved owners and open gates

Arc01 closure does not absorb the following obligations: full upstream parity
and remaining core/request implementation (Arc09); SSE lifecycle
implementation (Arc04); public-package, declaration/type, npm SSE export,
supported formats, minification, notices and standalone integrated delivery
(Arc05); live behavior (Arc10); full browser support matrix; docs/book; maintainer
adoption; and explicit project/operator acceptance. Existing plans and owner
records remain authoritative for them. Static denominators are not executed
test counts.

The original five-refinement cap and its failures stay intact. Iteration07 is
exactly one explicitly authorized post-cap repair pass. The preserved
working-directory incident and corrected CRC interpretation remain attached to
the evidence; the accidental ignored canonical target output was not inspected
or used as evidence. No source integration, push, publication, release, or
Arc09 work occurred.

## Evidence and verification links

Adopt links to the final durable canonical candidates, not transient scratch
paths. At minimum link the distinct Arc CRC composition report, the current
CDC higher-scale verification, the completed CDC retrospective, the current
S02 CRC disposition/retention addendum, final-union source/output manifests,
and exact primary B/C/D receipts with their raw JSON/server records. Preserve
the original independent HB01 report and open-handoff history as dated
provenance. The final CRC and CDC records must identify and cover the same
candidate tree; neither record replaces the Operator's remaining project and
publication gates.

## Retrospective handoff

CDC's current Arc retrospective records the work through the remediation
decision, not its outcome. Append a synthesis of the iteration07 correction
gates, successful and failed observations, reviewer/source-readiness
corrections, cwd incident, and follow-through on earlier recommendations.
Distinguish direct observations from explanations; do not claim a generalized
process improvement without a controlled comparison.

## Closure state

**CRC proposes Arc01 closed, contingent on CDC independently verifying this
exact durable close candidate and its linked artifact inventory and completing
the required retrospective.** Project09 remains active. No downstream
authorization is implied.
