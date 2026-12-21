# Arc03 parametric type contract ledger

2026-12-20. [Acceptance](closing-report.md) closes the design. Earlier entries follow.

2026-12-20. [S04](slice04-integration-and-staged-delivery/ledger.md)
routes PT-04 for operator review. Keep implementation and activation
separate. IM-05 remains accepted independently of the proposed ABI names.

2026-12-20. [IM-05 accepted](slice03a-immutable-adt-defaults/artifacts/representation-decision.md).
PT-04 can proceed. Preserve PT-07 for legacy producers and nested aliases.
The following dated entries record the earlier questions.

2026-12-20. PT-04 requires the [S03a representation decision](slice03a-immutable-adt-defaults/closing-report.md)
before integration. [S03a review](slice03a-immutable-adt-defaults/cdc-verification.md)
supports discussion. Carry the [independent controls](slice03a-immutable-adt-defaults/artifacts/independent/replay.md)
into mixed-producer testing. PT-07 remains the accepted conservative
baseline even if some field facts can later survive opaque effects.

2026-12-20. The [S03 proposal](slice03-callable-relationships-and-gradual-boundaries/closing-report.md)
supplies PT-03/05/06/07 with [falsifiers and corrections](slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-matrix.md),
[current release evidence](slice03-callable-relationships-and-gradual-boundaries/artifacts/release-controls.md)
and [private Book examples](slice03-callable-relationships-and-gradual-boundaries/artifacts/book-receipt.md).
[Independent design review](slice03-callable-relationships-and-gradual-boundaries/cdc-verification.md)
found no blocker. [Operator acceptance](slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md)
closes the design rows. [S03a](slice03a-immutable-adt-defaults/ledger.md)
examines default mutability before PT-04 in S04.

2026-12-20. The [operator decision](slice02-type-constructors-and-parameters/artifacts/syntax-decision.md)
settles PT-02. The future [`:where` design](../artifacts/where-constraints.md)
stays outside the first rank-1 contract. The earlier status below is historical.

2026-12-20. [S02](slice02-type-constructors-and-parameters/closing-report.md)
supplies the type-constructor proposal for PT-02, the construction portion
of PT-06 and owner controls for PT-07. S03 retains callable expectations,
dynamic boundaries and the definition-site obligations of PT-05.
S04 retains the integration and module decisions. No compiler work is open.

2026-12-20. [Singletons](../../project03-language-evolution/arc10-adt-subject-evidence/slice03-qualified-singletons/closing-report.md),
[choices](../../project03-language-evolution/arc10-adt-subject-evidence/slice04-same-owner-joins/closing-report.md)
and [mutation](../../project03-language-evolution/arc10-adt-subject-evidence/slice05-mutation-and-escape/closing-report.md)
are available together on private compiler `29fd099b`, Book `5d259dc4`.
The contract still needs to say where the absent argument of a singleton
comes from, when two alternatives establish the same instance, and
what a payload write invalidates. Preserve the normal-exit distinction
in those examples. A throwing branch produces no instance to reconcile.

2026-12-20. [Arc10 S02](../../project03-language-evolution/arc10-adt-subject-evidence/slice02-immutable-local-bindings/closing-report.md)
preserves the whole owner family through supported immutable local
aliases. A checked or stripped payload write does not establish any
type argument. Repeat the alias, capture and changed-payload controls
when parametric evidence becomes available. No PT row closes here.

2026-12-19. [Project03 Arc10 S01a](../../project03-language-evolution/arc10-adt-subject-evidence/slice01a-statement-let-dispatch/closing-report.md)
supersedes the runtime warning below on private compiler `4c39dd12`
and Book `948f2436`. Retain literal, fallback, payload and unbranded
object controls for PT-04/07. The checked guard now rejects the foreign
object through direct and aliased annotations. Stripping still removes
that check. Neither observation proves a type argument or the continued
validity of a mutable payload. PT, PA and PG criteria remain separate.

2026-12-19. [Project03 Arc10 S01](../../project03-language-evolution/arc10-adt-subject-evidence/slice01-evidence-model-and-census/closing-report.md)
records the qualified owner/tag and mutable payload distinction for PT-07.
Include a complete Beta match with literal arms and an explicit fallback
control when testing instantiated results. D-2612-QLTM can make a native
statement let return Alpha with exit 0. Do not count that as type inference
or coverage evidence. PT design can continue. The runtime control and
separate PA/PG implementation obligations remain open.

2026-12-19. PT-04 and PT-07 consume the relevant
[Arc10 proof and counterexamples](../../project03-language-evolution/arc10-adt-subject-evidence/ledger.md).
Record the accepted slice and revision for each fact used. The design
and any local proof leave separate generic delivery criteria open.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| PT-01 | Current type capabilities and gaps are reproducibly characterized | Exact compiler/Book/guide pins, real positive and negative cases and links to receiving owners | correctness-grade | DD-17/DD-21 deferrals, Project11 Arc01, Project07 | done | [S01 close](slice01-current-types-and-consumer-witnesses/closing-report.md) and [independent replay](slice01-current-types-and-consumer-witnesses/cdc-verification.md) at 746202ca / 33abd069. |
| PT-02 | Type constructors and parameters have an explicit stable contract | Review syntax, lexical parameter identity, arity, substitution and instantiation/nominal semantics against concrete witnesses | correctness-grade | Operator, Option/Result proposal | done, design accepted | [Decision](slice02-type-constructors-and-parameters/artifacts/syntax-decision.md) and [review](slice02-type-constructors-and-parameters/cdc-verification.md) |
| PT-03 | Generic callable, inference and JS-boundary guarantees are explicit | Review typed callback and Result pipelines, dynamic/foreign behavior and runtime/static/declaration policy; record excluded features and reasons | correctness-grade | Option/Result proposal, gradual type discipline | done, design accepted | [Decision](slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md) |
| PT-04 | The design composes into independently reviewable implementation scopes | Decision record, explicit cases and receiving Project03 owners, Book/guide plan and preserved dependencies | correctness-grade | Operator, Project03 Arc04/06 and Project07 | done, design accepted | [S04](slice04-integration-and-staged-delivery/closing-report.md) and [Project03 scopes](../../project03-language-evolution/artifacts/parametric-delivery.md) |
| PT-05 | Rank-1 checking covers definitions and uses | Specify abstract identity versus constant 42, independent call instantiations, typed map, and-then, map-error and fold. Record exclusions and why the consumer needs no more. | correctness-grade | Operator, S02–03 | done, design accepted | [Matrix](slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-matrix.md) |
| PT-06 | Missing arguments have a deterministic resolution or diagnostic | Freeze Some, None, Ok and Err cases with return, argument, join, explicit, absent and conflicting context. Distinguish deliberate dynamic input from inference failure. | correctness-grade | Operator, S02–03 | done, design accepted | [Contexts](slice02-type-constructors-and-parameters/artifacts/construction-matrix.md) and [calls](slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-contract.md) |
| PT-07 | The contract distinguishes static instantiation, owner identity and mutable payload evidence | Review invariant alias counterexample, JS mutation, validation, checked/stripped behavior and erased output. Name the receiving PA and PG checks. | correctness-grade | Operator, qualified ADT and exhaustiveness contracts | done, design accepted | [Handoff](slice03-callable-relationships-and-gradual-boundaries/closing-report.md) and [replay](slice03-callable-relationships-and-gradual-boundaries/cdc-replay.md) |
