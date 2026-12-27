# LC-04 · Verified teaching subset, review pending

**Subsequent disposition.** [Integration and independent review](../release-249ab927.md)
and [Duncan's source review](../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md)
supersede the local status below. Preserve the original subset and compiler gaps.

[Plan](slice-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

The [release integration](../release-87359a59.md) passed before this work.
Language task commits 9298e3a2 and 274e9c35 add runnable examples,
Guide 06 and the repository skill. The associated Book task is 39b85e5.
These task commits have not been promoted. Neither compiler changed.

- T1 verified. See the [API and cost review](artifacts/api-and-cost.md).
- T2 verified for the [documented subset](../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/gates.md).
  The final [independent packet](../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/independent.tar.gz)
  includes the guide, runnable sources, imported alias, and Book controls.
  The [shared correction](cc-prompt-iteration01.md) used one of five passes.
- T3 verified for the requested release and local handback. The lead
  reproduced the independent 104-outcome run and 12 imported scores
  from the extracted packet, verified the cost controls, ran the
  canonical checks and handed these findings to [GC-04](../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/closing-report.md).
  Human approval and further integration are separate.
- T4 remains open. Compare the named wrapper with the concrete
  constructor and the explicit type annotations with Duncan. Keep the
  [compiler findings](artifacts/compiler-intake.md) visible at review.

Do not close the entire arc while the source review and disposition
of the newly exposed cases are pending.
