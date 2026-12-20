# Arc10 · Local ADT subject evidence

**Promoted 2026-12-20.** The [promotion receipt](artifacts/promotion-receipt.md)
records `release/0.6.x`, Book `main`, all CI jobs and both live editions.
The [CDC retrospective](cdc-retrospective.md) covers the investigations and repairs.
The private checkpoints below preserve the original verification context.

2026-12-20. Compiler `c2fdff160fb5e300373de03630dc3b5181bb5b9a` on `codex/p03-a10-adt-subject-evidence`. Book `262e1d3e703366db39dd9feee9a5483d8db22d72` on `codex/p03-a10-adt-subject-book`. Both are private local branches. See the [arc ledger](ledger.md) and [final composition](slice06-public-parity/artifacts/accepted/composition.md).

## What changed for a reader

Naming a local qualified constructor result no longer hides a missing case. This holds through the supported aliases, frozen singleton reads and same-family alternatives. The compiler needs to establish membership in the family, even when the program happens to select the same case on every run. The Book shows a reader what to add to the match, how each compiler reports the omission and why arbitrary JavaScript still needs a defensive fallback.

| Checkpoint | Evidence and consequence |
| --- | --- |
| [S01](slice01-evidence-model-and-census/closing-report.md) and [S01a](slice01a-statement-let-dispatch/closing-report.md) | The original census uncovered a statement-let dispatch error. Repaired it and repeated the baseline before changing coverage. |
| [S02](slice02-immutable-local-bindings/closing-report.md) and [S03](slice03-qualified-singletons/closing-report.md) | Anchored immutable names and qualified singletons to local declaration identity. A constructor function and a constructed value remain distinct. |
| [S04](slice04-same-owner-joins/closing-report.md) | Required compatible owners on every normal alternative. A throw contributes no value to a later match. |
| [S04a](slice04a-mutation-value-emission/closing-report.md) | Repaired operand emission for `set!`, `reset!`, `set-symbol!` and `swap!`. Replayed computed operands, evaluation order and grouped statements. Chapter 13.2 demonstrates the write. |
| [S05](slice05-mutation-and-escape/closing-report.md) | Kept possible origins separate from proved membership. A changed payload, an escaped alias and a fresh reconstruction now have separate tests. |
| [S06](slice06-public-parity/closing-report.md) | Implemented strict Public checks and replayed the actual CLI, package, embedded and browser deliveries. Chapters 10, 16 and 33 and Guide 05 explain the shared behavior and the remaining boundary. |

## Handoff

Project11 can use this [evidence in the parametric contract](../../project11-adt-research/artifacts/implementation-sequence.md). A common owner does not settle a type argument. In particular, a singleton can lack a payload from which to infer an argument, and matching a tag cannot revalidate a changed payload. A typed helper result crossing a module boundary still depends on Arc06 LI-01 and the callable contract. No generic or import obligation closes here.

The [discovery register](../../backlog/discoveries.md) keeps four independent cases separate. D-2612-QKEY concerns literal keywords in quasiquoted objects. D-2612-MIXZ concerns a bare singleton beside qualified patterns. D-2612-LTHR covers a statement throw in a let initializer. D-2612-RSET covers a non-symbol reset target. None was used as evidence for a supported local flow.

## What to carry forward

Run a positive example and a deliberately missing sibling through every route. A successful selected arm by itself would have hidden the original gap. Compare emitted code for accepted inputs and include a cold-cache CLI run early whenever a canonical JavaScript compiler module changes. Recheck the branch bases, migration census and paired Book on any proposed release composition. Release integration, deployment, remote planning and the unrelated S13 optimization remain separate.
