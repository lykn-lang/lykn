# Slice08 ledger

| ID | Criterion | Proof | Status |
| --- | --- | --- | --- |
| FN-01 | Sole one-arm `if` in `fn` emits a block, executes its effect once for true and yields undefined both ways | [Independent baseline and candidate checks](cdc-verification.md) | done |
| FN-02 | Assertions on and off and async `fn` preserve the statement body. Explicit return transfers directly, value tails retain values, and consumed one-arm `if` remains rejected | [Independent runtime and rejection controls](cdc-verification.md) | done |
| FN-03 | Shipped JS compiler routes use the same fix | [Native, staged ESM, minified browser and cold embedded replay](artifacts/delivery-verification.md) | done |
| FN-04 | Exact local candidate passes repository checks and independent review | [Full gate](artifacts/delivery-verification.md#full-gate) and [independent review](cdc-verification.md). Operator merge decision remains pending. | done |
