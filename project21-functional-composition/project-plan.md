---
project: project21-functional-composition
status: active
version: "1.7"
planned-release: unassigned
depends-on: []
blocks: []
related: [project03-language-evolution, project07-core-library-research, project10-surface-examples, project11-adt-research, project15-named-options-and-filesystem]
---

# Functional composition in Lykn

2026-12-26. The next owner-selection trial in Arc02 awaits
[Project03 Arc22](../project03-language-evolution/arc22-required-constructors/arc-plan.md).
The consumer import choice stands. Keep library-author syntax separate
from the required constructor list.

**First useful result.** Define a reusable transformation once, pass it
as a callback, then invoke it on different inputs with the same checked
input and output types on both compilers. Start with a closure that adds
a captured number. Show exactly when the value is captured and exactly
when the function runs.

Duncan asked whether general function composition could remove the need
for a special `and-then-with` helper. [Findings](artifacts/inventory.md)
and [design and decision tests](artifacts/design.md) answer the four
questions. The [ledger](ledger.md) defines completion. [Arc01](arc01-reusable-typed-functions/arc-plan.md)
is in reader review after [S05 delivery](arc01-reusable-typed-functions/artifacts/release-692c6bdd.md).
Duncan selected [`>>>`, `>>=` and `>=>`](artifacts/design.md#composition-spellings)
for ordinary composition, monadic bind and Kleisli composition.
The [shared language contract](artifacts/design.md#shared-language-contract)
is the goal for library authors. [Arc02](arc02-generalised-composition/arc-plan.md)
is active. Its [first comparison](arc02-generalised-composition/slice01-context-and-dispatch/closing-report.md)
separates explicit implementation arguments, lexical imports and automatic
selection. Duncan chose [lexical imports](arc02-generalised-composition/artifacts/lexical-imports.md).
Typed dispatch, package ownership and publication remain open.

## Two increments

| Order | Capability and first consumer | Inputs and delivery home |
| --- | --- | --- |
| Arc01 · Reusable typed functions | A closure factory and a saved two-stage unary pipeline that change types correctly. Cover captures, object results and ordinary fixed-argument adapters. Provide a runnable surface lesson with the first working increment. | Start from [C1/C2](../project03-language-evolution/arc16-local-parametric-callables/closing-report.md), [binding rules](../project03-language-evolution/arc05-binding-semantics-and-hygienic-emission/closing-report.md) and the [pin and cases](artifacts/inventory.md). Use dedicated source worktrees from the refreshed release. Coordinate shared compiler edits with Project03. Deliver tests, examples and relevant guide/Book changes together. |
| Arc02 · Reuse the same functions with fallible steps | Compose real retry validation and a second failing operation. Compare a closure, reusable composition and explicit matching on Option and Result. Decide the smallest useful API, run the bounded reducer comparison and hand back a runnable recommendation. | Requires Arc01's checked functions and Project11's [existing reader controls](../project11-adt-research/arc06-option-result-and-propagation/slice01-local-result-design/artifacts/README.md). Use local ADTs and the previously failing generic examples. Deliver reusable ordinary operations in optional `lang/lib/fp` if selected and proven, otherwise a checked source idiom with its limits. Container-specific delivery belongs to Project11. |

At kickoff plan only the first arc and its first usable slice. Start
by replaying object-returning callbacks and precise function signatures.
Resolve [D-2612-AROB](../backlog/discoveries.md#d-2612-arob--native-zero-argument-fn-object-body-emits-invalid-arrow-syntax)
with Project03 if still present before depending on stripped callback
results. Give a shared repair one owner. Keep the two arms of the
compiler in agreement. Do not wait for canonical Option or Result
packages to start.

## Boundaries and return to the ADT work

- Project21 owns reusable ordinary functions, fixed partial application,
  and the comparison of composition styles. Prefer a small Lykn library
  or documented source pattern. New syntax requires separate review.
- Project03 owns language-wide semantics and module evidence. Isolate and
  route any wider compiler work with a failing example and acceptance test.
  A generic export or unbounded type-system change cannot silently become
  a prerequisite for all FP work.
- Project11 Arc06 retains the API decisions, nominal identity, optional
  packages and `try!`. [Drop `and-then-with`](arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md). Project07 owns the
  actual file workflow. No changes to existing filesystem or ADT contracts.
- This is a sequencing pause on the current Arc06 work. It does not
  block other sessions or add a circular dependency to Project11.
  Return as soon as the retry example and the ordinary composition
  decision are ready. A full transducer library, an async pipeline or
  the [later list](artifacts/design.md#related-work) cannot delay that review.

## Definition of done

A fresh consumer repeats the accepted examples with no undocumented
globals. It detects wrong signatures, skipped steps, state leakage and
changed error values. Deliver the selected ordinary API or an explicit
decision that existing syntax suffices, including any genuine blockers.
The two terms of comparison are an explicit typed closure and an actual
consumer. Blanket `:any`, a single backend or attractive pseudocode
cannot discharge a checked capability. Resolve or explicitly defer each
affected row with Duncan. State the residual cost and next owner.

Follow the [delivery and review rules](../README.md#delivery-and-review).
Exercise native checked and stripped, Public and browser checked, and
any supported equivalent modes. Report unsupported modes. Check generated
JS, declaration consumers, formatter, diagnostics, Guide 06, skill,
runnable examples, relevant Book chapters and human readability per
increment. Use Lykn for research tooling. No Python, Ruby, Fennel,
handwritten JS helpers or new Node/npm dependencies. For any package,
verify fresh dist, imports, retained effects, zero payload when unused,
and the unchanged browser budget. Keep integration and publication separate.

## Workflow

2026-12-23. Duncan selected Autonomous Mode through Arc01. The current
lead context owns project direction, design guidance, Git and integration
checks. OpenAI Sol 6.1 High CDC directs OpenAI Luna 6 High CC and
independently verifies her implementation. CDC reports to the lead.
Use the dedicated branch and boundaries in the arc plan. At each slice retain
the original observations, CC handoff and independent reproduction in
`cdc-verification.md`. No closed criteria in this inventory. Escalate
public API, syntax, scope and release choices to Duncan. Close with
a composition replay, row-by-row `closing-report.md`, recorded source
review and Duncan's acceptance. Use fresh remote checks and linear
history throughout.

## Version history

- 2026-12-27 v1.7 — Record the applied source review and remove the proposed helper.
- 2026-12-26 v1.6 — Sequence owner selection after required constructor lists.

- 2026-12-26 v1.5 — Adopt lexical imports and open the compiler work.

- 2026-12-26 v1.4 — Both S05 integrations passed. Duncan continued the
  same Autonomous Mode roles for Arc02. Record the first comparison.

- 2026-12-26 v1.3 — Record value-first `>>=` and a shared language-level `>=>`.

- 2026-12-26 v1.2 — Record Duncan's composition spellings and the next reader example.

- 2026-12-23 v1.1 — Start Arc01 on Duncan's implementation authorization.

- 2026-12-23 v1.0 — Open a two-arc plan from the Arc06 API discussion.
  Record the existing controls, language gaps and handback before implementation.
