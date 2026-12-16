---
project: project03-language-evolution
arc: arc07-scoped-let
status: closed
version: "0.6"
planned-release: unassigned
depends-on: []
related: [arc05-binding-semantics-and-hygienic-emission, project02-language-toolchain-alignment, project10-surface-examples]
---

# Scoped let and binding guidance

Deliver a body-scoped, sequential surface `let` with destructuring
and ordinary Lykn shadowing. Teach when to choose it, when to declare
a name in the surrounding scope, and when wider module visibility has
a reason. The [design record](artifacts/scoped-let-design.md) captures
the Operator's 2026-12-13 decisions, the compiler constraints, and
the source and book audit scope. [Ledger](ledger.md)

## Planned increments

| Increment | Useful result | Input |
| --- | --- | --- |
| 01 · Surface form and minimal guidance | One runnable scoped `let` on the native CLI and public JavaScript compiler, with sequential/destructured binding, scope and code generation proofs, plus the surface reference and repo skill updated to describe the implemented syntax | Operator design decisions, selected source branch, current binding/dispatch and `do` completion inputs |
| 02 · Source guidance and examples | Repository-wide examples and documentation audit, concrete rewrites and documented deliberate module-scope cases. Coordinate any proposed change to formatter goldens with their owners | Accepted compiler increment and exact source pin |
| 03 · Book narrative and composition | Revised Chapter 4, book-wide code/prose reconciliation and book build/doctest evidence using the accepted compiler | Accepted language contract and compiler, selected book checkout and pinned baseline |

## Dependencies and verification

Consume the existing declaration, destructuring, DD-60 name validation
and hygienic emission facilities. Resolve the required source-identity
support at the selected baseline with Arc 05’s owner. Verify the exact
name-resolution behavior the scoped form needs. Coordinate only the
Arc 05 work that supplies a required input. Keep scoped `let` in the language
project and the book prose in the book repository.

Use real backend and CLI checks. The arc gate includes the normal
language `make check`, focused value/scope/compiler checks, runnable
changed examples, the full eligible book doctest sweep and the actual
book build. Plan explicit evidence for source/embedded compiler parity
where the embedded compiler ships, diagnostics and raw kernel coverage.
An exact selected revision and independent acceptance are required
for delivery. The preliminary inspection pins are in the design record.

The Operator authorized increment 01 in Autonomous Mode on 2026-12-13.
The dedicated source branch, exact pin, model selections and review gate
are in the [slice plan](slice01-surface-compiler/slice-plan.md). The release target
remains unassigned.

## Version history

- 2026-12-13 v0.1. Recorded the standalone `let` design, shadowing
  decision, kernel boundary, teaching policy, and source and book roadmap.
- 2026-12-13 v0.2. Clarified immutable bindings and object references,
  specified the book sidebar, and opened the first compiler slice.
- 2026-12-13 v0.3. Recorded built-in hygienic lowering to staged
  initializers and nested immutable regions, and resumed increment 01.
- 2026-12-14 v0.4. Native and public scoped let behavior independently
  accepted at `28e5a22b`, including the kernel, empty-scope and macro
  compatibility controls. The slice records open Git metadata cleanup.
  Source-wide teaching audit and book narrative remain pending.

- 2026-12-14 v0.5. Closed Slice 01 at the byte-identical reworded
  compiler pin. The Operator authorized the rest of the arc in the same
  Autonomous Mode and asked that the latest examples be included.
  Slice 02 composes the accepted change with a pinned release baseline
  containing all 17 Project 10 examples and audits those live sources.
  Slice 03 delivers and validates the revised book. Both use Sol 6.1/high
  coordination and distinct Luna 6/high implementation and review.
  The endpoint is Arc 07 close.

- 2026-12-14 v0.6. Closed both guidance slices and Arc 07. The
  scoped compiler was composed with the release containing all
  Project 10 lessons. Source and Book guidance are independently
  accepted at the exact local pins in the
  [closing report](closing-report.md). Release targeting is unassigned.
