---
project: project03-language-evolution
status: closed
version: "0.4"
planned-release: unassigned
depends-on: [arc07-scoped-let]
related: [arc05-binding-semantics-and-hygienic-emission, arc08-grouped-mutation, project08-maintenance, project10-surface-examples]
---

# Binding discoverability

Make the three existing binding choices easy to discover and apply in Lykn
programs, the Book, and LLM authoring and review. Use runnable examples that
show why a particular scope is useful. The compiler behavior is the accepted
input from [Arc07](../arc07-scoped-let/closing-report.md), and `let` is the
canonical name for scoped binding.

## Teaching contract

| Use | Choose | What the reader should see |
| --- | --- | --- |
| One named value belongs in the surrounding scope | Single `bind` | `(bind name value)` introduces a name for subsequent forms in the surrounding scope. Typed and destructured single initializers are still single declarations. |
| Several related values belong in the same surrounding scope | Grouped `bind` | `(bind first value second (derive first))` evaluates its flat list of initializers in order. Later pairs and subsequent sibling forms can use the earlier names. Use a group when the relationships read naturally and the surrounding code needs the names. |
| Related values belong to a single body or result | Scoped `let` | `(let (first value second (derive first)) body...)` has the same sequential visibility inside the group and a private lexical scope for its body. The final body form supplies the result in expression position. |

Use matched examples with visible results and a genuine reason for each
lifetime. Show typed entries, mention the existing destructuring option, and
distinguish immutability of the binding from mutation of a referenced object
or a cell. The Book's main treatment belongs in Chapter 4
`src/part2/chapter4/1-bind.md`, with the lexical-scope section
`3-scope.md` and the surface overview checked for agreement.

## Slices

| Slice | Outcome | Required input |
| --- | --- | --- |
| 01 · Surface examples | Inventory all tracked Lykn source examples under `examples/surface/`. Select a small set where the related values genuinely need the enclosing scope. Revise and run those examples and retain single-`bind` and `let` controls for the teaching comparison. | Clean pinned source with supported grouping and scoped `let`. The candidate list below is a first inspection. |
| 02 · Guides and agent instructions | Update the binding sections of `docs/guides/00-lykn-surface-forms.md` and `docs/guides/01-core-idioms.md`, and the authoring and review guidance in `skills/lykn/SKILL.md`. Reconcile the relevant anti-pattern and conversion guidance. | Accepted source examples, syntax and scope evidence from S01. |
| 03 · Book and composed verification | Teach single `bind`, grouped `bind`, and `let` together in Chapter 4. Verify related Book examples and guidance, then run the Book doctests and builds with the accepted compiler. | S01 examples and S02 wording, exact Book/source commits and accepted goldens where affected. |

## Initial source census

Inspection used the Lykn `release/0.6.x` worktree at
`124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb` and the Book `main` at
`a83053c500fed491f9fe17c513179dd235c55ac9`. Recheck these sites at dispatch.

| File and site | Initial disposition |
| --- | --- |
| `examples/surface/account-transitions.lykn:36` | First candidate. Group the interest numerator and denominator, which the account closure reads together. Keep the existing explanation of their module scope and verify the account output. |
| `examples/surface/fish-messages.lykn:72` | First candidate. Group the three awaited request results in the enclosing `try` body. The log consumes all three, and the requests need to complete in order. Keep registration and both port closes in their existing positions. |
| `examples/surface/threading.lykn:42` | Conditional candidate. The paired fixtures and lookups are a plausible grouping example. Check the existing threading follow-up and prove the original lesson works before selecting it. The first two candidates are independently useful. [Arc07 closeout](../arc07-scoped-let/closing-report.md) |
| `examples/surface/message-channel.lykn:40` | Scope and effect-order control. Preserve promise setup interleaved with sends and the local `let` that combines `request` and `reply`. |
| `examples/surface/fetch-sequential-and-concurrent.lykn:31` | Single-`bind` control for the result cell. Its enclosing scoped `let` at line 48 gives a second scope example. |

S01 records the exact corpus and a short disposition for every inspected
source file. Adjacent declarations are candidates only when grouping
clarifies a relationship while preserving visibility, evaluation order and
effects. Review manual goldens for affected lessons with the
[Project10 example owner](../../project10-surface-examples/project-plan.md)
and [formatter owner](../../project08-maintenance/slice05-formatter-layout/slice-plan.md).

## Instructions for LLM contributors

Existing prose in the core idioms guide and skill already describes grouped
`bind`. Put the decision and a runnable example in the authoring and review
paths that CC and CDC actually use. Instruct authors to check who needs the
names, look for related consecutive `bind` declarations at the same scope
when drafting or refactoring, and choose one of the three forms using the
table. Instruct reviewers to check subsequent uses, initializer dependencies,
effect order, and incidental widening of scope. Preserve deliberately
separate bindings with independent roles or intervening effects. Show a
worked example where grouping improves the result and a worked example
where the right call is a scoped `let`.

Internal adoption should have a visible verification step. Have the
independent Luna/high reviewer apply the revised instructions to a small
source-backed set that exercises all three choices, including a single binding
with a genuine surrounding-scope use. Include an interleaved-effects case
where separate declarations preserve the sequence. Review each choice by
scope and dependencies. Use that result and the executable examples as
evidence of usable guidance. The Operator's observation about previous
CC/CDC usage motivates the work.

## Workflow and version history

The Operator selected the existing Autonomous Mode setup on 2026-12-17.
Use OpenAI Codex with GPT-6.1 Sol/high for CDC and GPT-6 Luna/high for separate
CC implementation and independent review. This checkpoint records the arc
plan and [acceptance ledger](ledger.md). Independent Luna/high planning review confirmed the
example candidates and the three-way guidance. At dispatch pin the source and
Book worktrees and open S01. Arc09 can proceed with the existing binding
implementation independently of [Arc08](../arc08-grouped-mutation/arc-plan.md).
Coordinate shared guide and example files and verify their final composition.
Apply the [Arc07 Book verification route](../arc07-scoped-let/slice03-book-guidance/cdc-verification.md)
and independent slice and arc closure with CDC retrospectives.

- 2026-12-17 v0.1 — Plan the example census and updates, explicit Book lesson
  and scope-based LLM authoring and review guidance.
- 2026-12-17 v0.2 — Operator authorizes Arc09 after Arc08 close, using the
  same Sol 6.1/high and separate Luna 6/high assignments. Planned until the
  accepted Arc08 source and Book candidates are available as the baselines.
- 2026-12-17 v0.3 — Open Arc09 from the closed Arc08 source `edc81976` and
  Book `0cf05779`. The same Sol 6.1/high coordination and separate Luna
  6/high implementation and review apply. [S01](slice01-surface-examples/slice-plan.md)
  starts the source examples while the independently owned
  [Book draft](slice03-book-guidance/slice-plan.md) uses the established
  Arc07 binding contract. Guide work follows S01; closure composes all three.
- 2026-12-17 — [Close S01](slice01-surface-examples/closing-report.md) after
  independent example checks. [Open S02](slice02-authoring-guidance/slice-plan.md)
  with the accepted grouped declarations and their scope and effect controls.
- 2026-12-17 v0.4 — [Close Arc09](closing-report.md) after independent
  examples, authoring guidance, and Book verification. Source `421bf523`
  and Book `de85d469` pass the composed gates.
