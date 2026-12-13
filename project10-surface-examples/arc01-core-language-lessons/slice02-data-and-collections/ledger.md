# Data and collections ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| DC-01 | The four examples preserve provenance and require only the existing substrate | Compare exact patch and headers to the four pinned LFE originals. Check dependencies, source scope and the three prior golden paths. | correctness-grade | SE-01, Operator | open | | Any infrastructure-dependent candidate is discarded with evidence. |
| DC-02 | Each example demonstrates the amended or preserved behavior | Independently rerun real Lykn check, lint and all four standalone commands against the assignment's exact outputs. | correctness-grade | SE-02 | open | | Data includes negative/empty cases without extra harnesses. |
| DC-03 | Hand-authored layouts are reviewed before golden adoption | Read the sources and stdout formatter previews, check unchanged bytes, and obtain the Operator's layout disposition. | correctness-grade | SE-03, Operator | open | | Keep candidate and approved goldens distinct. |
| DC-04 | The exact local candidate meets the existing project gate | Diff check, local commit, independent verification and real make check in a space-free checkout. | serious | SE-04 | open | | Keep failed or unavailable gates visible. |
