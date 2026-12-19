# Current types and consumer witnesses ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| CW-01 | Current guarantees and limits are distinguished by route | Pinned native and Public probes, checked/stripped behavior, JS, declarations, aliases, matching and module source references | correctness-grade | PT-01 | done | Reproduced. [Route map](artifacts/current-types.md) and [review](cdc-verification.md) |
| CW-02 | The generic contract has discriminating controls | Pair the actual baseline with abstract-body, constructor inference, callback, mutable alias and helper-return expectations. Separate proposed notation from executable source. | correctness-grade | PT-05–07 | done | Reproduced. [Design controls](closing-report.md#contract-controls-for-s02-and-s03) and [validation](cdc-verification.md#foreign-mutation-and-validation) |
| CW-03 | Application and prelude evidence are reproducible | Retain exact original Some and AT-01 controls, real file success and failure checks and decoder outcomes. Identify migration owners and disclosed limits. | correctness-grade | PT-01, RP-07–08 | done | Reproduced. [Prelude controls](artifacts/current-types.md#the-three-prelude-observations) and [file replay](artifacts/file-replay.md) |
| CW-04 | Readers and receiving engineers have a usable handoff | Pin Book and guide statements, mismatches, receiving owners, decision list and independent replay. | serious | AD-05, PT-04 | done | Reproduced. [Reader handoff](closing-report.md#reader-and-delivery-handoff) and [independent verdict](cdc-verification.md#final-row-disposition) |

2026-12-19. Four opening rows, four independently reviewed dispositions.
CW-02 covers discriminating examples and a reviewed list of relationships.
The surrounding PT-02–07 design questions remain open.
