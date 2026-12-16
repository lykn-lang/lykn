# Data and collections ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| DC-01 | The four examples preserve provenance and require only the existing substrate | Compare exact patch and headers to the four pinned LFE originals. Check dependencies, source scope and the three prior golden paths. | correctness-grade | SE-01, Operator | done | [Independent verification](cdc-verification.md) | All four candidates run with the existing toolchain and host APIs. |
| DC-02 | Each example demonstrates the amended or preserved behavior | Independently rerun real Lykn check, lint and all four standalone commands against the assignment's exact outputs. | correctness-grade | SE-02 | done | [Independent verification](cdc-verification.md) | Existing unused-type advisories visible during geometry and guessing runs. |
| DC-03 | Hand-authored layouts are reviewed before golden adoption | Read the sources and stdout formatter previews, check unchanged bytes, and obtain the Operator's layout disposition. | correctness-grade | SE-03, Operator | done | [Approved layouts](artifacts/layout-review.md#approved-golden-source) | Operator approval recorded on 2026-12-13. |
| DC-04 | The exact local candidate meets the existing project gate | Diff check, local commit, independent verification and real make check in a space-free checkout. | serious | SE-04 | done | [Independent scope check and CDC gate](cdc-verification.md) | The exact source pin passed the full gate. |
