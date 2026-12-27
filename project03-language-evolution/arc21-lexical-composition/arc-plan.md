---
project: project03-language-evolution
arc: arc21-lexical-composition
status: active
version: "1.1"
planned-release: unassigned
---

# Lexical composition

2026-12-27 · [LC-03 landed](release-87359a59.md) with six green jobs.
Duncan opened [LC-04](slice04-acceptance-and-teaching/slice-plan.md)
with GC-04. Review delivery and author experience together.

2026-12-26 · [LC-03](slice03-imported-owner-selection/closing-report.md)
verified checked imports on the task branch at 87359a59. Retain the
release boundary, API impact audit, guides and human review in LC-04.

2026-12-26 · [Release integration](release-9bfb6d09.md) completed with
six green jobs. Duncan opened [LC-03](slice03-imported-owner-selection/slice-plan.md)
and GC-03 jointly. Retain the same roles and worktrees. The endpoint
is the paired local implementation and review.

2026-12-26 · [LC-02](slice02-local-owner-selection/closing-report.md)
passed at 9bfb6d09 on the task branch. Continue with LC-03 module proof
after separate integration review. LC-04 owns the runnable examples,
Rust API audit and author guides in the [teaching handoff](slice02-local-owner-selection/artifacts/local-contract.md).

2026-12-26 · After both [Arc22 integrations](../arc22-required-constructors/release-d0ef1e3d.md)
passed, Duncan authorised [LC-02](slice02-local-owner-selection/slice-plan.md)
and GC-02 under the same Autonomous Mode roles below. The dedicated
task branch is based on d0ef1e3d. The author review is complete.

Duncan accepted explicit lexical imports on 2026-12-26 and asked to
implement them. This is the compiler work for [Project21 Arc02](../../project21-functional-composition/arc02-generalised-composition/arc-plan.md).
Use `(import "@lykn/fp" (>>> >>= >=>))` as the local consumer target.
Allow subsets and ordinary aliases. Preserve shifts outside the chosen
bindings. See [the comparison](../../project21-functional-composition/arc02-generalised-composition/slice01-context-and-dispatch/artifacts/selection.md)
and [compiler intake](../artifacts/composition-evidence.md).

In continuing Autonomous Mode the lead manages design, evidence and Git.
Sol 6.1 High CDC directs Luna 6 High CC and independently reviews each
candidate. Keep verification and retrospective in each slice. Use
`lang/.worktrees/p21-a02-composition` on `codex/p21-a02-composition`,
starting at 692c6bdd, and `lang/.worktrees/planning` for plans. Limit
implementation to this capability and its proven prerequisites. Keep
the five-pass correction limit, 120 KiB browser budget, full checks and
separate human review. No assumption of a release, push, licensing,
publication or new general-purpose type system.

[Ledger](ledger.md). Start with [S01](slice01-stable-callback-forwarding/slice-plan.md).
Check stable lexical forwarding independently of ADTs. Then test narrow
local selection and explicit owner evidence before encoding it at module
boundaries. Only require unrelated discrepancies if they block that path.
Keep public package and consumer evidence in Project21. Stop at verified
delivery or a concrete design or evidence boundary.

## Owner declaration review

Duncan requested examples together before choosing the library-author
syntax. See the [runnable Option control and the two sketches](../../project21-functional-composition/arc02-generalised-composition/artifacts/lexical-imports.md#library-author-review).
The [review](slice02-local-owner-selection/artifacts/owner-review.md)
led to one approved type-local mapping, `:implements ((>>= and-then))`.
Infer the changing slot from the checked function, keep every other
slot fixed and derive `>=>`. The local profile recognises operator-only
named imports from `@lykn/fp` at compile time, including aliases.
Reject unsupported import forms there. Hold module evidence for LC-03.

## Declaration prerequisite · 2026-12-26

Duncan chose a required `:constructors` list for all ADT declarations.
[Arc22](../arc22-required-constructors/arc-plan.md) owns that change.
Keep S01 independent. Resume LC-02 after Arc22, starting with a
type-local `:implements` example and its exact proof obligations.
The [implementation assignment](slice02-local-owner-selection/cc-prompt-iteration01.md)
records the approved scope.
