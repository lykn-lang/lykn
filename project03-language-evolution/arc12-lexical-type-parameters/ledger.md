# Arc12 verification ledger

Start after [planning reconciliation](artifacts/preflight/reconciliation.md)
and [independent release controls](artifacts/preflight/preflight.md).

| Gate | Required evidence | Status |
| --- | --- | --- |
| L1 | [Declaration resolution](slice01-declaration-resolution/ledger.md) | Private acceptance for PA-01 |
| Pair | [Integrated checks](artifacts/gates.md), [independent assessment](cdc-verification.md) and [handoff](closing-report.md) | Verified `06cc2343` and `b5bf4d1` |
| Release | [Joint L1/L2 promotion, CI and deployment](../arc13-local-parametric-construction/artifacts/promotion-receipt.md) | Promoted |
