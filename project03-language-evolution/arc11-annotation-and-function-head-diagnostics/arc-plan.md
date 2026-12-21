---
project: project03-language-evolution
arc: arc11-annotation-and-function-head-diagnostics
status: closed
version: "1.2"
planned-release: null
---

# Keep unsupported type syntax out of compilation

Closed locally on 2026-12-20. [Promoted on 2026-12-21](artifacts/promotion-receipt.md)
to `release/0.6.x` and Book `main` after [independent assessment](cdc-verification.md).
The [closing report](closing-report.md) preserves the verification scope.
The original private assignment follows.

2026-12-20. Implement the [two accepted L0 corrections](../artifacts/parametric-delivery.md)
in parallel from release/0.6.x `c2fdff16`. Pair with Book main `262e1d3`
on private branches. Keep the parametric preview separate. Verify the
combined source with `make check`, the real compiler routes and the
rendered Book. Review independently before local close. No promotion.

* [L0a](slice01-list-return-diagnostics/slice-plan.md) addresses D-2612-RLST.
* [L0b](slice02-function-head-diagnostics/slice-plan.md) addresses D-2612-FHED.

No generic grammar, producer change, unrelated cleanup or library work.
