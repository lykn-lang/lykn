# Exported ADT bindings ledger

Origin: [#9](https://github.com/lykn-lang/lykn/issues/9).

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| EA-01 | Exported/unexported same-module witnesses have matching correct field bindings | Before/after native/public execution returns 42 for E("x",41), no ReferenceError | correctness-grade | #9 | open | | Current source pin and actual output required |
| EA-02 | Repair preserves ordered pattern behavior, metadata isolation and existing ADTs | Nested/zero/alias/guard/read-once/compile-isolation controls and affected full gates | correctness-grade | #9, Arc04 S02 | open | | No imported/nominal feature dependency |
| EA-03 | Delivered consumers and related plans/docs receive the accepted result | Embedded/package checks where affected, independent review and Arc04/06/P07 handoff | serious | Programme | open | | Distinguish task-only versus integrated acceptance |
