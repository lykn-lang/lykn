# Compatibility baseline acceptance

Status updated 2026-12-16 after [Slice01 static acceptance](slice01-upstream-contract/crc-verification.md)
and [Slice02 bounded native HF-02 acceptance](slice02-reference-and-feasibility/crc-verification.md#v4-iteration03-native-acceptance).
All arc completion rows remain open pending their own composition/runtime proof.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HB-01 | Frozen 4.0.2 core/SSE surface and upstream tests define complete versioned parity, with live owned separately | Reconcile manifests, docs/source/test rows, distributions and version discrepancies in both directions | correctness-grade | HT-01 | open | [Accepted Slice01 inventory and handoff](slice01-upstream-contract/crc-verification.md), reproduced static input at3cc9f556 | Inventory is complete at source-accounting strength; arc-level composition and real reference proof are not inherited from child closure. |
| HB-02 | Real comparison substrate distinguishes wrong output while preserving v4 browser behavior | Reproduce upstream request/context/swap and Fetch-stream lifecycles on pinned browsers; demonstrate rejection of a changed expected result | correctness-grade | HT-02/03 | open | | Native EventSource proof was the superseded v2 approach; real v4 streams now required. |
| HB-03 | Planned surface-Lykn interop and package shape are executable | Bounded async/stream/context/receiver specimens and the [real build/dist gate](arc-plan.md#real-libhtmx-build-and-dist-gate), including actual staged cold imports, browser registration, graph and declaration checks | serious | HT-04 | open | [Accepted native candidate03](slice02-reference-and-feasibility/crc-verification.md#v4-iteration03-native-acceptance) | Native child proof is accepted; final full-workspace/package and distinct composition proof remain due. Historical v2 results retain their original scope. |

Application maintainers own downstream migration and adoption. Keep the old
consumer's asset versions as historical context in Slice01.

On 2026-12-16 Slice02 [final refinement06](slice02-reference-and-feasibility/cc-prompt-iteration06.md)
was issued after independent source/native findings. HF02 stays accepted;
remaining HF rows and all HB rows remain open. Positive request, isolated finite
and delivery subobservations retain their bounded scope; D ESM cleanup failure
is preserved. Final native and full-workspace/package/composition proof remains
due under the unchanged cap and local-only publication state.
