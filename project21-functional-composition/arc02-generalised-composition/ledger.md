# Arc02 acceptance

[GC-03 landed](../../project03-language-evolution/arc21-lexical-composition/release-87359a59.md)
at 87359a59 with LC-03. [GC-04](slice04-applied-composition/ledger.md)
is active.

[Plan](arc-plan.md) · [Project ledger](../ledger.md)

GC-02 can use the [Project03 Arc22 handoff](../../project03-language-evolution/arc22-required-constructors/slice04-teaching-and-acceptance/artifacts/composition-handoff.md)
at local compiler d0ef1e3d. The [approved mapping](arc-plan.md#author-review)
passed the [local trial](slice02-three-family-selection/closing-report.md)
at 9bfb6d09.

Duncan selected lexical import on 2026-12-26. The [local trial](artifacts/lexical-imports.md)
exercises actual imports, shadowing and selective aliases with one
monomorphic provider. [Project03 Arc21](../../project03-language-evolution/arc21-lexical-composition/ledger.md)
owns the compiler prerequisites. See GC-03 for imported proof.

| ID | Acceptance and evidence | Status |
| --- | --- | --- |
| GC-01 | Same-program control across Option, Result and a third library owner. Verify value first and saved steps, distinguish implementation choice from typed proof. | [S01 local comparison](slice01-context-and-dispatch/closing-report.md) verified for three local owners. Independent packages remain under GC-03. |
| GC-02 | Resolve the same two-argument forms by static context. Reject wrong family, payload or error, missing and ambiguous evidence. Preserve lexical and JS operators. | [Verified locally](slice02-three-family-selection/closing-report.md) at 9bfb6d09 |
| GC-03 | Generic and imported stage proof on both compilers. Check evaluation order, erasure, declarations, diagnostics, budget, unused code and real consumers. | [Verified locally](slice03-imported-composition/closing-report.md) at 87359a59 |
| GC-04 | Applied retry error adaptation and Option lookup agree with direct matches. Preserve earlier errors, constructor callback and cause. Hand back the smallest verified API to Project11. | [Handback delivered](slice04-applied-composition/closing-report.md), [source approved](slice04-applied-composition/artifacts/source-review.md), generic constructor open |
| GC-05 | Bounded transducer decision per FP-05. Separate from generalisation. | queued |
