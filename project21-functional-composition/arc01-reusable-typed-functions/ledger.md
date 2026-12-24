# Arc01 acceptance

[Plan](arc-plan.md) · [Project requirements](../ledger.md)

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| RF-01 | Callbacks preserve object returns | Execute zero, one and multiple fields and collection folds. Compare checked, stripped, Public and browser. Include blocks, nested and async controls. | correctness-grade | FP-01 | done | [CDC](slice01-callback-expression-bodies/cdc-verification.md) · [Composition](artifacts/s01-integration.md) at f388e149 |
| RF-02 | Stored signature agreement | Replay good and bad typed bindings with and without adjacent generic declarations. Check rejection reasons as well as exits. | correctness-grade | FP-02 | open | — |
| RF-02a | Browser compiler fits 112 KiB | Compare the same functional input and outputs around the focused refactor. Independently measure DD-37, verify packaging and run full checks. | correctness-grade | RF-02, RF-05 | done | [114,686 gzip bytes at 6f6a68bb](artifacts/s02a-installation.md) · [Review](slice02a-browser-compiler-size/artifacts/cdc-local-bindings-review.md) |
| RF-02b | Local slots and ordinary results | Require ST-04 in all four routes, including skipped branches and invalid local calls. Retain the cap. | correctness-grade | RF-02 | open | [S02b](slice02b-local-stored-signatures/ledger.md) · [Native pattern repair](artifacts/s02b-native-lexical.md) · [ST-04 met at d1c82ab8](artifacts/ls05-composition.md). LS-06 teaching and closure remain open. |
| RF-02c | Embedded compiler stays current | Exercise same-version builds, the developer loop and standalone delivery. | correctness-grade | D-2612-EMCF | done | [S02c](slice02c-compiler-freshness/closing-report.md) at 9c69bcb9 |
| RF-02d | Local signature compiler fits the amended 120 KiB limit | Preserve exact LS-04 behavior before and after refactoring. Independently repeat the pinned DD-37 check and full delivery gates. | correctness-grade | RF-02b, RF-05 | done | [S02d](slice02d-local-signature-size/ledger.md) · [114,735 bytes at 0c440763](artifacts/ls04-amended.md) · [Prior 112 KiB failure](artifacts/ls04-final.md) |
| RF-03 | Factories retain proven signatures | Test captured add-two, generic capture and fixed specialization, wrong inputs, outputs, scope, mutation and stripped evidence. | correctness-grade | FP-02 | open | — |
| RF-04 | Composition can be reused | Execute the FP-03 order, timing, type-change and failure controls. Compare real source with the explicit closure. | correctness-grade | FP-03 | open | — |
| RF-05 | Teaching and delivery agree | Full checks, examples and guidance, Book and public impact, baseline deltas, browser cap, readability and fresh consumer per applicable increment. | serious | FP-06/07 | open | — |
