# Mutation and escape · local close

2026-12-20. Compiler `29fd099b37b4277131833cd32992736cd811d7ea` and Book `5d259dc438b749dec4602919fc841e1df139ee21`. See the [ledger](ledger.md), [initial dispatch failure](dispatch-gate.md), [S04a repair](../slice04a-mutation-value-emission/closing-report.md) and [resumed storage review](storage-review.md).

## What changed

A choice between a local Reading and null cannot prove that its result belongs to Reading. The compiler still needs to remember which Reading the result might expose. It now carries those origins independently from the evidence used to check a match. A completed call, storage or deferred capture invalidates the affected aliases. Passing a value to an updater takes effect after the arguments have evaluated. A nested call can finish earlier. A same-named local in a different scope does not expose the outer value.

The expanded checks [added indirect storage](artifacts/accepted/final-supplement.json). One more composition put the array construction inside a conditional or a scoped let. The first repair only observed array storage at binding introduction and missed both. Recording storage where the expression executes fixes those cases while keeping the unrelated shadow closed. The [nine nested controls](artifacts/accepted/contract.json) and [their driver](artifacts/accepted/array-boundary.lykn) retain the distinction.

## Verification

- **ME-01–02.** All [27 effect observations](artifacts/accepted/effects.tsv), 91 independent effect cases, 108 isolated probes, prior coverage controls and 72 storage checks agree. The original 471 decisions match the frozen expectation. The two supplemental sets bring the comparison to 552 programs. The [original mixed-reset witness](artifacts/accepted/composed-reset.json) prints 17 then 41 in checked, stripped and Public execution.
- **ME-03.** Replayed 430 sources (387 accepted, 43 rejected) and 982 previous documentation programs with 951 emitted modules. Only 76 diagnostic streams changed order. The [paired delta](artifacts/accepted/delta.json) retains 981 programs, replaces one compile example with a run example and adds three more successful runs. The optimized 985-program replay with 954 emitted modules had 79 order-only changes. No migration was required.
- **ME-04.** [Reader checks](artifacts/accepted/reader/reader-receipt.md) explain why an owner proof does not keep a payload numeric. The revised Chapters 10 and 14 plus Guide 05 cover the changed behavior. The independent review exercised checked and stripped output, the guard, the cell fallback and reconstruction. HTML and EPUB rendered and the page link was verified.
- **ME-05.** `make check` passed, including the Rust suite, 1,818 tests with 121 steps, and 491 documentation tests. Built and staged results agree on 80 route and 139 singleton and choice observations. The real build and dist, staged htmx module check, 21 expansion controls, ten package observations, 12 branch observations and all 42 S04a mutation executions passed. See [independent acceptance](cdc-verification.md) and [retrospective](cdc-retrospective.md).

## Handoff

S06 owns Public and browser enforcement for this local family proof. The direct explicit `:any` fallback remains an independent native rule. Project11 PA-03 and PA-06 still need to establish and invalidate generic instances. PG-07 and Project03 Arc06 LI-01 must establish imported result evidence. No promotion or publication.
