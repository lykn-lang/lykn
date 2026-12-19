---
project: project11-adt-research
arc: arc03-parametric-type-contract
status: planned
version: "0.1"
planned-release: null
related: [project03-language-evolution, project07-core-library-research]
---

# Parametric type contract

Establish a coherent, evidence-led contract for reusable type constructors
and parametric functions in Lykn. The intended capability is to express
relationships such as Option<T>, Result<T,E> and the transformation from
Result<A,E> to Result<B,E> while preserving the error type. These are
mathematical/API notations; the Lykn source syntax is an open design choice.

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
| S04 integration and staged delivery contract | Reconcile both compilers, module/type metadata and the existing qualified ADT/exhaustiveness work. Freeze acceptance examples, migration, permitted dynamic behavior and separate Project03 receiving implementation scopes. | S01–03, specific accepted Project03 contracts |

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

## Version history

- 2026-12-19 v0.1 — Add the parametric-type design arc at Duncan's request,
  carrying DD-17/DD-21 and Option/Result use cases into a staged review.
