# Compatibility baseline acceptance

Status updated 2026-12-16 after the distinct
[independent Arc01 composition review](artifacts/v4-arc01-composition-crc.md).
HB01 is done only at static source-accounting strength; HB02/HB03 remain open.
HF02 and exact reproduced HF03 are accepted separately, not an arc close.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HB-01 | Frozen 4.0.2 core/SSE surface and upstream tests define complete versioned parity, with live owned separately | Reconcile manifests, docs/source/test rows, distributions and version discrepancies in both directions | correctness-grade | HT-01 | done | [Fresh independent arc walk](artifacts/v4-arc01-composition-crc.md); [S01 inputs](slice01-upstream-contract/artifacts/v4-release-manifest.md) | Accepted only at static source-accounting/composition strength after an independent forward/reverse/owner reconciliation; no test execution, runtime parity or implementation completion is asserted. |
| HB-02 | Real comparison substrate distinguishes wrong output while preserving v4 browser behavior | Reproduce upstream request/context/swap and Fetch-stream lifecycles on pinned browsers; reject a changed expected result | correctness-grade | HT-02/03 | open | [Fresh arc disposition](artifacts/v4-arc01-composition-crc.md); [open handoff](artifacts/v4-open-arc-handoff.md) | A and finite C are bounded positives; the actual A receipt rejects one changed expected field. B is unrun and persistent C failed. These do not complete the row; no mocks or EventSource substitution. |
| HB-03 | Planned surface-Lykn interop and package shape are executable | Native async/stream/context/receiver specimens and real build/dist, staged cold imports, browser registration, graphs and declaration observations | serious | HT-04 | open | [Independent HF03](slice02-reference-and-feasibility/crc-verification.md#v4-final-workspace-and-package-reproduction); [fresh arc disposition](artifacts/v4-arc01-composition-crc.md) | HF02 and exact full-workspace/consumer HF03 are accepted separately. D's terminal error predicate, B native proof and C persistent lifecycle remain open. Arc05-owned product type/notice/format observations are distinct from current fixture blockers. |

Application maintainers own downstream migration and adoption. Keep the old
consumer's asset versions as historical context in Slice01.

On 2026-12-16 Slice02 [final refinement06](slice02-reference-and-feasibility/cc-prompt-iteration06.md)
was issued after independent source/native findings. HF02 stays accepted;
remaining HF rows and all HB rows remain open. Positive request, isolated finite
and delivery subobservations retain their bounded scope; D ESM cleanup failure
is preserved. Final native and full-workspace/package/composition proof remains
due under the unchanged cap and local-only publication state.

Final v4 execution disposition, 2026-12-16: independent arc CRC accepts HB01
at static composition strength; HB02/HB03 remain open. The arc is not closed.
The [four-condition handoff](artifacts/v4-open-arc-handoff.md) retains required
re-entry and the Operator's bounded remediation-or-pause choice at the exhausted
five-refinement cap. Historical v2 close/review bytes remain unchanged.
