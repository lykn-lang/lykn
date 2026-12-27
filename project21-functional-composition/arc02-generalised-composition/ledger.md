# Arc02 acceptance

[Plan](arc-plan.md) · [Project ledger](../ledger.md)

GC-02 can use the [Project03 Arc22 handoff](../../project03-language-evolution/arc22-required-constructors/slice04-teaching-and-acceptance/artifacts/composition-handoff.md)
at local compiler d0ef1e3d. The three-family trial is open.
The [approved mapping](arc-plan.md#author-review) is under
[implementation in GC-02](slice02-three-family-selection/ledger.md).

Duncan selected lexical import on 2026-12-26. The [local trial](artifacts/lexical-imports.md)
exercises actual imports, shadowing and selective aliases with one
monomorphic provider. [Project03 Arc21](../../project03-language-evolution/arc21-lexical-composition/ledger.md)
owns the compiler prerequisites. Keep automatic selection and imported
proof open.

| ID | Acceptance and evidence | Status |
| --- | --- | --- |
| GC-01 | Same-program control across Option, Result and a third library owner. Verify value first and saved steps, distinguish implementation choice from typed proof. | [S01 local comparison](slice01-context-and-dispatch/closing-report.md) verified for three local owners. Independent packages remain under GC-03. |
| GC-02 | Resolve the same two-argument forms by static context. Reject wrong family, payload or error, missing and ambiguous evidence. Preserve lexical and JS operators. | open |
| GC-03 | Generic and imported stage proof on both compilers. Check evaluation order, erasure, declarations, diagnostics, budget, unused code and real consumers. | open |
| GC-04 | Applied retry error adaptation and Option lookup agree with direct matches. Preserve earlier errors, constructor callback and cause. Hand back the smallest verified API to Project11. | open |
| GC-05 | Bounded transducer decision per FP-05. Separate from generalisation. | queued |
