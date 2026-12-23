# Arc16 · Local parametric callables

The local arc and both promotions are complete.

| Increment | Compiler | Book | State |
| --- | --- | --- | --- |
| [C1](artifacts/promotion-receipt.md) | `4c124abf` | `9472482` | Pushed, workflows green, Book deployed |
| [C2](slice02-higher-order-calls/closing-report.md) | `5ddf0e40` | `b89c3c2` | [Pushed, workflows green, Book deployed](artifacts/c2-promotion.md) |

The same scale-reading example now checks a local generic declaration,
passes callbacks into other generic functions, converts a fault code and
computes a single string. The [composition review](cdc-verification.md)
includes the earlier consumers and changed lessons. The [retrospective](cdc-retrospective.md)
records the two fragile assumptions to test again at module boundaries.

Both integrated heads passed their hosted checks.
[Project11 Arc05 S03](../../project11-adt-research/arc05-parametric-callables-and-modules/arc-plan.md)
starts with the versioned type interface. Its runtime token compatibility
decision is separate. A standard Result, propagation and downstream
file libraries remain outside this local acceptance.
