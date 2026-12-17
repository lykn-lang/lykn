# htmx port acceptance ledger

Effective 4.0.2 contract: [current project plan](project-plan.md), Operator decision
2026-12-15. HT-01–04/06 now use 4.0.2. Previous v2 evidence retains only its
original scope. HT-05's original downstream application obligation is preserved below with its
explicit transfer. HT-08 adds live. HT-07 retains the original console-package
and logging composition obligation.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HT-01 | The 4.0.2 core/SSE contract and separately owned live scope have frozen inputs, owners and oracles | Reconcile release source, published artifacts, declarations, notices, docs/test inventory and version discrepancies | correctness-grade | Full port; 2026-12-15 retarget | open | [Accepted static inventory and handoff](arc01-compatibility-baseline/slice01-upstream-contract/crc-verification.md); [current arc gate](arc01-compatibility-baseline/ledger.md) | Full static input/corpus/oracle accounting is independently accepted in Slice01. Arc/project reconciliation remains open; it is not inferred from child closure. |
| HT-02 | Surface-Lykn core matches the complete frozen 4.0.2 core contract | Reconciled upstream tests and paired real-browser cases, including context mutations, cancellation, races, morphing/history and extension hooks | correctness-grade | Full port | open | [Historical v2 Arc02](arc02-core-request-and-swap/closing-report.md) (reproduced only at its original pins) | Reuse applicable fixtures; all v4 claims require v4 oracles. |
| HT-03 | Surface-Lykn SSE matches the same-release v4 SSE contract and compatible core host | Real Fetch/ReadableStream HTTP fixtures, parser boundaries, response takeover/release, replay/retry/visibility/cleanup and unmodified extension controls | correctness-grade | Full port; v4 retarget | open | | Supersedes native EventSource/SSE 2.2.4 as the required mechanism. |
| HT-04 | Actual packages/assets preserve exports, initialization and selective imports | Stage/import package and declarations; real ESM/classic controls; inspect no-import, core, core/SSE, core/live, core/SSE/live graphs and effects as each scope lands | correctness-grade | Stdlib direction | open | [Historical Arc02 delivery](arc02-core-request-and-swap/cdc-verification.md) | Arc05 verifies core and SSE delivery. The live graphs also gate Arc10 and project completion. |
| HT-05 | Original criterion: verify an asset-only replacement in an early downstream application | Check the recorded scope transfer against the current plan | correctness-grade | Original downstream adoption scope | no-op | [2026-12-15 ownership decision](project-plan.md#downstream-application-ownership-and-handoff) | Application maintainers own 2.x → 4.x migration and adoption. The standalone public example owns port acceptance. |
| HT-06 | Another maintainer can reproduce the baseline and candidate | Check source/artifact identities, license/notice decision, compiler/browser/version matrix, package recipes, docs and update/revalidation procedure | serious | Maintained stdlib package | open | | Arc05 adds the public core/SSE example. Arc10 extends reproduction to live. Publication and downstream application adoption have their own owners. |
| HT-07 | The optional consl package and htmx logging preserve their public and native behavior | Exercise installed consl and verify any v4 htmx logging caller against actual hooks; replay package and browser graphs | correctness-grade | Operator, Arc08 | open | [Arc08 acceptance](arc08-consl/ledger.md) | Retain independent package evidence. Resolve adoption against the v4 caller before requiring any dependency. |
| HT-08 | Complete opt-in hx-live matches frozen 4.0.2 and composes with accepted core/SSE | Reconcile live inventory/tests; real binding/helper, mutation/morph, async scheduling and observer/timer cleanup cases; demonstrate core/live and core/SSE/live | correctness-grade | Operator 2026-12-15, separate later arc | open | | Arc10 follows the core/SSE milestone. |

## Amendment history

- 2026-12-16 — Replace the superseded spot-check-only status with accepted
  Slice01 static accounting; retain the higher-scale HT-01 reconciliation gate.
  Slice02 native HF-02 is accepted, with upstream/package/composition work open.

- 2026-12-15 — Link the scoped registry check and restore the real package
  gate as Arc01 feasibility evidence carried into HT-04. Keep the v4 rows open.
- 2026-12-15 — Allocate Arc09 to 4.0.2 core and Arc10 to live. Preserve
  the Arc03 v2 evidence and HT-07's logging/package boundary. Require
  a standalone public core/SSE example under HT-04/06.
- 2026-12-15 — Retarget HT-01–04/06; explicitly discharge HT-05's internal
  application gate by Operator transfer, without claiming downstream application success; add
  HT-08 and the two milestone boundaries. Preserve all prior evidence links.

- 2026-12-16 — The [independent Arc01 walk](arc01-compatibility-baseline/artifacts/v4-arc01-composition-crc.md)
  accepts HB01 at static composition strength, and HF03's exact full-workspace/
  fresh-consumer technical gate is independently reproduced. HF01/HF04/HB02/HB03
  remain open at the five-refinement cap, with a concrete
  [Operator re-entry choice](arc01-compatibility-baseline/artifacts/v4-open-arc-handoff.md).
  These child/arc-row results do not close HT01/04/06 or the project.

- 2026-12-16 — Arc01's [v4 close](arc01-compatibility-baseline/closing-report.md#v4-iteration07-bounded-close)
  accepts both slices and all3 HB rows at bounded static/reference/native/package
  strengths after the single explicit07 exception. [Fresh Arc CRC](arc01-compatibility-baseline/artifacts/v4-iteration07-arc-crc.md)
  and [CDC verification](arc01-compatibility-baseline/cdc-verification.md#v4-iteration07-design-and-composition-acceptance)
  verify composition, not child-status inheritance. HT01/04/06 and other project
  gates stay open for their own project reconciliation/full product/human
  obligations; this arc close does not silently accept them or start Arc09.
