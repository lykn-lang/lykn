# Formatter layout ledger

Origin: [#10](https://github.com/lykn-lang/lykn/issues/10).

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| FL-01 | Compact/head/keyword layout and configurable-width policy are agreed | Operator-reviewed specimens at the current release pin and explicit CLI/config/default precedence decisions | correctness-grade | #10 | open | [Reference corpus and baseline](artifacts/release-formatter-baseline.md) | Corpus approved. Proposed policy awaits Operator decision. |
| FL-02 | Actual formatter implements agreed layout at multiple widths | Exact 17 default-width goldens plus transformed original-issue, scoped-let, package, narrow/wide and Unicode controls, manually reviewed | correctness-grade | #10 | open | | No auto-accepted snapshots |
| FL-03 | Formatting is stable and preserves meaning and supported comments | Second-pass byte equality, exact lexeme and comment preservation, normalized reader equality, real staged-package runtime tests, and check/write safety | correctness-grade | #10 | open | [Source-loss baseline](artifacts/release-formatter-baseline.md#observed-baseline) and [long ICU control](artifacts/release-formatter-baseline.md#long-icu-template-specimen) | Formatter-only retention. DD-62 remains separate. |
| FL-04 | CLI/docs and authoring consumers receive the accepted behavior | Help/config tests, source gates and independent P07/book handoff | serious | Programme | open | | Record source candidate and integration separately |
