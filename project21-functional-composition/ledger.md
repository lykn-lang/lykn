# Project21 acceptance ledger

2026-12-27. [Teaching and return assistance landed](../project03-language-evolution/arc21-lexical-composition/release-249ab927.md).
Use [LD-02 through LD-05](../project03-language-evolution/arc23-local-type-derivation/ledger.md) to revisit the
named reader and generic constructor. [PV-07](../project03-language-evolution/arc24-polymorphic-values-and-partial-application/ledger.md)
owns the later comparison with partial application. Keep GC-04 A2 open.

2026-12-27. [GC-04 review](arc02-generalised-composition/slice04-applied-composition/closing-report.md)
records the verified subset for FP-04, FP-06 and FP-07 and the
[FP-08 recommendation](arc02-generalised-composition/slice04-applied-composition/artifacts/project11-handoff.md).
[Duncan completed the source review](arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md) and dropped
`and-then-with`. Keep final disposition pending the compiler findings.
FP-05 is independently queued.

2026-12-27. [GC-03 landed](../project03-language-evolution/arc21-lexical-composition/release-87359a59.md)
at 87359a59. [GC-04](arc02-generalised-composition/slice04-applied-composition/ledger.md)
is active. The [typed comparison](arc02-generalised-composition/slice04-applied-composition/artifacts/trace.md)
preserves failure identity. Retain the checked constructor and ordinary
ADT payload gaps for review.

2026-12-26. [GC-02 landed](../project03-language-evolution/arc21-lexical-composition/release-9bfb6d09.md)
on release/0.6.x. [GC-03](arc02-generalised-composition/slice03-imported-composition/closing-report.md)
verified three source-backed modules locally at 87359a59. Preserve the
Project11 handback, application walkthrough and Book work in GC-04.

2026-12-26. [Arc02 GC-02](arc02-generalised-composition/slice02-three-family-selection/closing-report.md)
verified automatic selection for three local families at 9bfb6d09.
Imported library consumers and the Project11 handback remain open.

2026-12-26. [Project03 Arc22](../project03-language-evolution/arc22-required-constructors/closing-report.md)
delivered the grammar locally for the next [Arc02 owner trial](../project03-language-evolution/arc22-required-constructors/slice04-teaching-and-acceptance/artifacts/composition-handoff.md).
No composition criterion closes from the declaration work.

[Plan](project-plan.md) · [Design](artifacts/design.md) · [Existing observations](artifacts/inventory.md).
FP-01 verified on the task branch. The preflight includes known failures. Keep the pinned
results, compare against current behavior and require independent reproduction
of the accepted outcome at close.

The [stored signature review](arc01-reusable-typed-functions/slice02-stored-function-signatures/closing-report.md)
closes S02 on the task branch at 72d9a31c.
[Book bce682b9](arc01-reusable-typed-functions/artifacts/release-48c6660e.md)
includes the lesson. [Release 72d9a31c](arc01-reusable-typed-functions/artifacts/release-72d9a31c.md)
includes the S02e repair. All six hosted jobs passed before S03 opened.
The [S03 review](arc01-reusable-typed-functions/slice03-returned-closures/closing-report.md)
completes FP-02 at 6e5a5513 and Book 94d727e.
[Both integrations passed](arc01-reusable-typed-functions/artifacts/release-6e5a5513.md).
[S04](arc01-reusable-typed-functions/slice04-saved-composition-and-partials/closing-report.md)
completes the local FP-03 comparison at ab1706ab and Book bf31620.
[Both changes landed and passed CI](arc01-reusable-typed-functions/artifacts/release-ab1706ab.md).
Duncan chose [`>>>`, `>>=` and `>=>`](artifacts/design.md#composition-spellings).
[S05](arc01-reusable-typed-functions/slice05-composition-lesson/slice-plan.md)
teaches the local forms. [Both hosted S05 runs passed](arc01-reusable-typed-functions/artifacts/release-692c6bdd.md).
[Arc02 S01](arc02-generalised-composition/slice01-context-and-dispatch/closing-report.md)
establishes explicit controls. FP-04 must verify the [shared language contract](artifacts/design.md#shared-language-contract).
Typed generic delivery, the rest of the review and arc acceptance remain open.

[Lexical imports](arc02-generalised-composition/artifacts/lexical-imports.md)
are the selected direction for FP-04. The private trial leaves generic
module proof and dispatch open.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| FP-01 | Callback bodies preserve their values | A one-field object returns its property, two-field objects parse and retain both fields, and the shipped collection fold gives the same complete output on each supported route, including native stripped. Include zero-argument and explicit block controls. | correctness-grade | Arc01, D-2612-AROB | done | [S01](arc01-reusable-typed-functions/slice01-callback-expression-bodies/closing-report.md) · [lead](arc01-reusable-typed-functions/artifacts/s01-integration.md) | f388e149 on the task branch. Integration separate. |
| FP-02 | Returned and stored functions preserve a fixed signature | Replay precise adder, typed binding with and without generic neighbours, typed factory use, generic capture and stored identity. Require 42 where applicable. Reject bad arguments, incorrect return, unresolved escape and unwanted re-generalization at the correct site. | correctness-grade | Arc01, C1/C2 | done | [Stored](arc01-reusable-typed-functions/slice02-stored-function-signatures/closing-report.md) · [Returned](arc01-reusable-typed-functions/artifacts/s03-composition.md) | Direct local factories with stable scalar generic captures. A broad callable guard alone is insufficient. |
| FP-03 | Reusable composition and partial application are predictable | Build stages once, call twice on distinct inputs. Check 10 vs 8, changed intermediate type, captured cell vs snapshot, shadowing, thrown identity, stage and callback counts. Negative controls for invalid joins, receiver loss and added arguments. Preserve all four thread forms and discard rules. | correctness-grade | Arc01, user questions 1 and 2 | done | [S04 comparison](arc01-reusable-typed-functions/artifacts/s04-composition.md) | Use a closure for a fixed sequence. A local helper fits independently supplied stages. FP-07 retains source review. |
| FP-04 | Option and Result compose without losing failure context | Compare explicit match, ordinary composition and a specialized candidate. Preserve zero and None. Skip all later calls after a failure. An earlier Err is never relabelled. Preserve cause and domain payload. Test the constructor callback, −1 and 12/10, mismatched E, wrong owner and explicit conversion. | correctness-grade | Arc02, user question 3 | open | — | Distinguish local, generic and imported evidence. |
| FP-05 | The transducer decision has a reproducible basis | Compare one transformation with an array and a generator, sum and collection, receiving 60 and [20,40]. Compare eager, lazy, loop and reducer order, pulls, stop, completion, throws and independent state. Record the decision and any future owner. | serious | Arc02, user question 4 | open | — | No production transducer commitment. |
| FP-06 | Actual consumers preserve the selected delivery contract | Run real native and Public routes, browser entry, declarations, formatter and make check. For library delivery repeat on a fresh dist consumer, alias and re-export. Inspect type evidence, unused and selected bytes, effects and browser budget. Record a justified no-package disposition if applicable. | correctness-grade | Both arcs, optional stdlib | open | — | Package publication is separate. |
| FP-07 | A reader can choose the right technique | Execute the revised threading example and Guide 06 excerpt with every binding supplied. Contrast a saved function with immediate evaluation. Check Book and skill examples, diagnostics, source ergonomics and Duncan's review. | serious | Both arcs, K9RT and W7KD | open | — | Verify documentation alongside delivery. |
| FP-08 | Project11 receives an actionable choice | Replay the composed retry consumer from a clean checkout. List what ships, what remains a sketch and why. Identify exactly which shared functions to use, whether any dedicated helper earns its place and which compiler rows remain. Record the Arc06 decision and retain unresolved operator choices. | serious | Arc02, AD-09 | open | — | A full sequence library cannot gate handback. |
