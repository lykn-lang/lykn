---
project: project11-adt-research
arc: arc03-parametric-type-contract
status: closed
version: "1.4"
planned-release: null
related: [project03-language-evolution, project07-core-library-research]
---

# Parametric type contract

2026-12-20. [Design closed](closing-report.md). The operator accepted
PT-04 and opened the L0 compiler corrections. Earlier assignments follow.

2026-12-20. [S04 integration proposal](slice04-integration-and-staged-delivery/closing-report.md)
separates v1 identity, a versioned graph, frozen producers and trusted
helper results. Review the [Project03 intake](../../project03-language-evolution/artifacts/parametric-delivery.md)
before opening implementation. The [Book lesson](slice04-integration-and-staged-delivery/artifacts/book-receipt.md)
remains private. Earlier assignments below are historical.

2026-12-20. [S03a accepted](slice03a-immutable-adt-defaults/artifacts/representation-decision.md).
Fully freeze the outer case under a versioned producer transition.
Keep the [compatibility baseline](slice03a-immutable-adt-defaults/artifacts/migration.md)
and [Book companion](slice03a-immutable-adt-defaults/artifacts/book-receipt.md)
together. [S04](slice04-integration-and-staged-delivery/slice-plan.md)
opens for integration design. Older entries follow.

2026-12-20. [S03 accepted](slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md).
Insert [S03a](slice03a-immutable-adt-defaults/slice-plan.md) before S04.
Autonomous Mode ends at an independently reviewed recommendation and
paired private Book draft. Sol 6.1/high coordinates and verifies, Luna
6/high researches the migration. The arbiter owns controlled probes,
Book integration and planning. Preserve the existing runtime pending
operator review. Earlier notes below are historical.

2026-12-20. [S03 design return](slice03-callable-relationships-and-gradual-boundaries/closing-report.md)
proposes a named generic head, exact first-delivery callback relationships
and separate mutation rules. Review these before S04. Carry
[D-2612-FHED](slice03-callable-relationships-and-gradual-boundaries/artifacts/release-controls.md)
and D-2612-RLST into the migration plan. The [Book preview](slice03-callable-relationships-and-gradual-boundaries/artifacts/book-receipt.md)
is private. No compiler, package or release work was authorized.

2026-12-20. The operator accepted [Option A and typed bind](slice02-type-constructors-and-parameters/artifacts/syntax-decision.md).
[S03](slice03-callable-relationships-and-gradual-boundaries/slice-plan.md)
opens on that decision and the [24 cases](slice02-type-constructors-and-parameters/artifacts/construction-matrix.md).
Keep [future `:where` constraints](../artifacts/where-constraints.md)
separate. Draft the Chapter 10 lessons privately, with a bridge from
Chapter 5. S04 and implementation remain unopened. Earlier notes follow.

2026-12-20. [S02](slice02-type-constructors-and-parameters/slice-plan.md)
opens in Autonomous Mode for the PT-02 design and independent review.
Sol 6.1/high coordinates and verifies, Luna 6/high authors the design.
The planning worktree owns the record. Compiler and Book changes,
publication and the later slices remain outside this authorization.

**Coordination with [Project03 Arc10](../../project03-language-evolution/arc10-adt-subject-evidence/arc-plan.md).**
Decide how lexical type parameters, joins and writable payloads consume or invalidate a fact. Keep owner membership, discriminant stability, instantiated arguments and current payload validity distinct. An immutable value binding may carry a proved family even when no type arguments can be recovered.
This dependency concerns PT-04 and PT-07. Contract design can proceed in parallel.

2026-12-19. [S01 baseline](slice01-current-types-and-consumer-witnesses/closing-report.md)
is independently verified and closed locally. PT-01 supplies the inputs
for the S02 type constructor and binder discussion. PT-02–07 remain open.
The parallel S13 candidate was excluded from the audit.

Establish a coherent, evidence-led contract for reusable type constructors
and parametric functions in Lykn. The intended capability is to express
relationships such as Option<T>, Result<T,E> and the transformation from
Result<A,E> to Result<B,E> while preserving the error type. These are
mathematical/API notations. Use the accepted S02 spelling in new Lykn examples.

The historical [DD-17 open questions](../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0022-dd-17-type-match-algebraic-data-types-and-pattern-matching.md#open-questions)
and [DD-21 open questions](../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0026-dd-21-type-analysis-and-exhaustiveness.md#open-questions)
defer parametric ADTs and type analysis. The
[Option/Result proposal](../artifacts/option-result-api-proposal.md)
identifies the actual payload and callback relationships. The current
release at planning time is 746202ca; refresh and verify that pin at
activation. The original design and accepted optional-package policy
remain evidence. Duncan requested that this deferred capability have
concrete planned arcs on 2026-12-19.

## Candidate design slices

| Slice | Usable result | Dependencies |
| --- | --- | --- |
| S01 current type-system and use-case audit | Inventory current annotation, constructor, matching, call, alias, JS boundary, declaration and module guarantees. Freeze positive/negative decoder, filesystem and generic helper witnesses and identify existing implementation owners. | Project11 Arc01 evidence, current release and accepted local ADT contracts |
| S02 type constructors and parameter binding | Compare relevant language models and settle parameter declaration/application syntax, scope, arity, substitution, recursive shapes and nominal identity under instantiation. Specify the applicable kind/arity rules and diagnostic domain. | S01 concrete evidence |
| S03 callable relationships and gradual boundaries | Decide explicitly how generic functions, callback types, instantiation/inference, constraints and variance operate where applicable; distinguish known type relationships from dynamic or foreign values. Set runtime guard, type erasure/reification and declaration policies. | S02 contract; S01 use cases |
| S03a immutable ADT defaults | Compare runtime and language guarantees, migration cost, escapes and updates. Return a decision before S04. | S03 accepted, qualified ADT ABI, Arc10 |
| S04 integration and staged delivery contract | Reconcile both compilers, module/type metadata and the existing qualified ADT/exhaustiveness work. Freeze acceptance examples, migration, permitted dynamic behavior and separate Project03 receiving implementation scopes. | S01–03, operator disposition of S03a, specific accepted Project03 contracts |

These are candidate slices, sized and opened near execution. Research and
contract review may progress independently of unfinished imported ADT
implementation. Delivery consuming imported type evidence requires the
relevant accepted Project03 Arc06 checkpoint. In particular, ensure stable
identity is the resolved type owner plus the defined instantiation policy,
rather than a case spelling or an accidental emitted name.

Decisions to make explicitly include the minimum polymorphism/inference
needed by concrete consumers, homogeneous versus varying payloads,
interaction with recursive and nested ADTs, callback and error-type
relationships, open/dynamic observations and type checks on foreign values.
Advanced type-system mechanisms should earn scope through actual use cases.
The eventual implementation must retain Lykn's opt-in package and minimal
emission policy, existing no-new-Node/npm dependency boundary, and a
precise statement of what is static, checked at runtime or unknown.

Book and guide treatments are part of the contract. The delivered lessons
must teach actual syntax and guarantees, including a failed type relationship
and a readable working pipeline. The compiler implementation scopes belong
to Project03; Project11 owns the type-language contract, use-case evidence
and review of the delivered capability.

## First contract to evaluate

Start with rank-1 polymorphism. Quantify a named function's type parameters
at its outer signature. At each call, instantiate those parameters afresh.
Callbacks may use the enclosing parameters. No caller has to supply a
callback that is itself universally quantified. Use explicit declarations
and local inference from arguments and expected types. These examples are
contract notation pending a Lykn syntax decision.

| Witness | Required relationship |
| --- | --- |
| `identity<A>(x: A) -> A` | Accept a body returning x. Reject a body returning 42 even when uncalled or called only with numbers. Check the body with A abstract, then check each use independently. |
| `map(Result<A,E>, A -> B) -> Result<B,E>` | Change the success type while preserving E. |
| `and-then(Result<A,E>, A -> Result<B,E>) -> Result<B,E>` | Require compatible error types across the two operations. |
| `map-error(Result<A,E>, E -> F) -> Result<A,F>` | Change only the error type. Both branches of a fold must agree on one output type. |

S02 and S03 must explain how a return annotation, argument position,
branch join or explicit application supplies an absent type argument.
`Some(42)` constrains T, bare `None` provides no T, `Ok(42)` leaves E
open and `Err("missing")` leaves T open. Diagnose unresolved or conflicting
arguments with the missing parameter and a usable correction. Never silently
choose `:any`. Record where an explicit dynamic input ends a static guarantee.

Use the [existing payload and token contract](../../project03-language-evolution/arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md#runtime-representation-match-guards-and-mutation)
as the baseline. Keep mutable generic containers invariant, erase type
arguments in ordinary JS and share one token per evaluated owner declaration.
Different type arguments constrain static use. The runtime token proves only
the family under the existing membership rules. Specify how an aliased
write or foreign call invalidates payload facts and how validation restores
them. Check what survives assertion stripping. Any proposed reification must
show a concrete need and account for emitted code, identity and interop.

Defer higher kinds, higher ranks, GADTs, type classes or trait constraints,
whole-program inference and implicit generalization of arbitrary bindings.
Reopen one only with a concrete failing consumer and a reviewed scope change.
S04 assigns the [interface version decision](../arc05-parametric-callables-and-modules/arc-plan.md)
and the trusted helper-result proof before any imported claim. S01 includes
the [historical prelude failure](../../backlog/discoveries.md#d-2612-some--adt-example-calls-an-unbound-some-constructor)
and the [file application](../arc06-option-result-and-propagation/arc-plan.md#reference-application)
in its baseline. Freeze expected outcomes before implementation.

## Version history

- 2026-12-20 v1.4 — Accept S04 and hand off L0a and L0b.
- 2026-12-20 v1.3 — Return PT-04 integration, Book and receiving scopes for review.
- 2026-12-20 v1.2 — Accept the frozen outer case and versioned transition.
- 2026-12-20 v1.1 — Record the immutability recommendation and unresolved transition.
- 2026-12-20 v1.0 — Accept callable rules and investigate immutability before S04.
- 2026-12-20 v0.9 — Present the callable proposal, binder panic and Chapter 10 preview.
- 2026-12-20 v0.8 — Accept PT-02 and open S03 with a private Book companion.
- 2026-12-20 v0.7 — Record S02 design review and D-2612-RLST migration ownership.

- 2026-12-20 v0.6 — Open S02 on promoted local evidence after the planning reconciliation.

- 2026-12-19 v0.5 — Coordinate PT-04 and PT-07 with the local subject evidence work.

- 2026-12-19 v0.4 — Accept S01 evidence and hand off the contract questions.

- 2026-12-19 v0.3 — Open the release-pinned evidence slice only.

- 2026-12-19 v0.2 — Bound the initial polymorphism contract and add
  abstract-body, inference, mutation and erasure witnesses.

- 2026-12-19 v0.1 — Add the parametric-type design arc at Duncan's request,
  carrying DD-17/DD-21 and Option/Result use cases into a staged review.
