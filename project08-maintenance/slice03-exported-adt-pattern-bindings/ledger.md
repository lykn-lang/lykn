# Exported ADT bindings ledger

Origin [#9](https://github.com/lykn-lang/lykn/issues/9).
[Independent verification](cdc-verification.md) and
[reproduction](artifacts/reproduction-and-verification.md).

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| EA-01 | Exported/unexported same-module witnesses have matching correct field bindings | Before/after native/public execution returns 42 for E("x",41), no ReferenceError | correctness-grade | #9 | done | Independent exact-candidate native and public tests. CDC reproduced the historical native failure with the exact committed export fixture. | Release already returns 42 with either declaration. |
| EA-02 | Repair preserves ordered pattern behavior, metadata isolation and existing ADTs | Nested/zero/alias/guard/read-once/compile-isolation controls and affected full gates | correctness-grade | #9, Arc04 S02 | done | Independent targeted controls and exact full gate. | Compiler implementation and payload match the release baseline. |
| EA-03 | Delivered consumers and related plans/docs receive the accepted result | Embedded/package checks where affected, independent review and Arc04/06/P07 handoff | serious | Programme | done | Exact-candidate staged ESM, browser IIFE and cold materialized proof reproduced by CDC and inspected independently. | Guide no-op. Local candidate and integrated compiler behavior have separate receipts. |
