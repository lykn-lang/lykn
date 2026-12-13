# Formatter layout ledger

Origin: [#10](https://github.com/lykn-lang/lykn/issues/10).

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| FL-01 | Compact/head/keyword layout and configurable-width policy are agreed | Operator-reviewed specimens and explicit CLI/config/default precedence decisions | correctness-grade | #10 | open | | Any narrowing of requested width control requires disposition |
| FL-02 | Actual formatter implements agreed layout at multiple widths | Original/concrete/long/nested/comment/Unicode golden cases, manually reviewed | correctness-grade | #10 | open | | No auto-accepted snapshots |
| FL-03 | Formatting is stable and preserves meaning and supported comments | Second pass byte equality, reader/runtime controls and check/write safety | correctness-grade | #10 | open | | No repository-wide churn or grammar change |
| FL-04 | CLI/docs and authoring consumers receive the accepted behavior | Help/config tests, source gates and independent P07/book handoff | serious | Programme | open | | Record source candidate and integration separately |
