# Compatibility baseline acceptance

Amended 2026-12-15 under [project plan v1.42](../project-plan.md). All v4 completion rows remain open.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HB-01 | Frozen 4.0.2 core/SSE surface and upstream tests define complete versioned parity, with live owned separately | Reconcile manifests, docs/source/test rows, distributions and version discrepancies in both directions | correctness-grade | HT-01 | open | [Research seed](slice01-upstream-contract/artifacts/htmx-4.0.2-retarget-research.md) (source inspection only) | Selected hashes are not the full matrix or acceptance. |
| HB-02 | Real comparison substrate distinguishes wrong output while preserving v4 browser behavior | Reproduce upstream request/context/swap and Fetch-stream lifecycles on pinned browsers; demonstrate rejection of a changed expected result | correctness-grade | HT-02/03 | open | | Native EventSource proof was the superseded v2 approach; real v4 streams now required. |
| HB-03 | Planned surface-Lykn interop and package shape are executable | Bounded async/stream/context/receiver specimens, actual staged cold imports and browser ESM/global registration, graph and declaration checks | serious | HT-04 | open | | Route concrete compiler/package blockers; old Arc02 delivery proves only its original bounded v2 candidate. |

Canopy migration/adoption is external Operator work and not an additional
arc gate. Keep the old consumer pin as historical context in Slice01.
