---
project: project03-language-evolution
arc: arc17-parametric-module-interfaces
status: complete
version: "1.1"
planned-release: null
---

# Parametric module interfaces

[Private acceptance](closing-report.md) covers M1 only. S03 is on release.
[Compiler and Book promotion](consumer-promotion.md) passed both hosted gates.

## December 23, 2026 · S03 promotion and S04 assignment

The Operator authorized a fast-forward of compiler release/0.6.x
from 9829360d to 86eccc36, full validation, ordinary GitHub push
with release CI, then M1 S04 only after exact green CI. The other
workflows do not publish on this push. No new release, tag, registry,
Book or planning push. Use the [promotion brief](producer-promotion.md).

Autonomous Mode continues through S04 and the Arc17 acceptance review.
Use planning at lang/.worktrees/planning, the private codex/p03-a17-m1
branch at lang/.worktrees/p03-a17-m1 and a dedicated Book worktree.
The coordinator owns local commits and integration. Separate Luna 6 High
CC contexts cover independent Rust and Public compiler implementations
with separate build trees. Sol 6.1 High CDC uses separate scratch and
replays pinned products independently. Keep the existing five-pass
limit and all failed evidence. Preserve the 112 KiB base gate, the
opt-in compiler decision, and the Project11 reception and operator
gates. M2 and M3 require separate assignments.

## December 23, 2026 · release integration and S03 assignment

The Operator authorized a linear promotion of compiler `9829360d`
to `release/0.6.x` and Book `4f85bf6` to `main`. Verify local builds,
review independently, refresh remote heads, push those two branches
and wait for exact-commit CI, Pages and rolling EPUB before S03.
No registry, tag, planning push or new source promotion is assigned.

Autonomous Mode continues through S03 only. The coordinator owns Git,
integration and planning in `lang/.worktrees/planning`. Luna 6 High CC
covers the native and Public compiler paths in distinct contexts to
keep the implementations and tests separate. Sol 6.1 High CDC verifies
independently with isolated products and counterexamples. Retain
the five-pass correction limit and all failed evidence. Use private
`codex/p03-a17-m1` in `lang/.worktrees/p03-a17-m1`. Keep the Book
read-only after integration. Carry forward the 112 KiB base budget
and opt-in browser decision. Consumer activation belongs to S04.

## Current work

[LI-01 passed](../arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/closing-report.md).
[LI-01 and S02 were promoted](artifacts/reader-promotion.md) at
`9829360d` and Book `4f85bf6`. [S03](slice03-producer-verification/closing-report.md)
[passed CI](producer-promotion.md) at `86eccc36`. [S04](slice04-imported-consumers/closing-report.md) [passed CI](consumer-promotion.md) on compiler `c73f176c` and Book `e95e09c`.
Use the [opt-in browser design](slice02-versioned-graph-readers/browser-entry.md)
for v2 support. The ordinary browser compiler remains v1-compatible.

## Assignment · December 22, 2026

The Operator requested M1 after [C2 promotion](../arc16-local-parametric-callables/artifacts/c2-promotion.md).
Autonomous Mode with Luna 6 High CC and separate Sol 6.1 High CDC.
The coordinator maintains planning on `lang/.worktrees/planning`, reviews
the interface design, owns Git and keeps acceptance separate from CC.
Use `lang/.worktrees/p03-a17-m1` on `codex/p03-a17-m1` at `5ddf0e40`
and Book main `b89c3c2` as the reading baseline. Use a dedicated Book
branch before authoring. Private M1 only. No new release integration,
publication, budget change, helper trust or default producer change.

## Delivery

1. [S01](slice01-interface-contract-and-entry/slice-plan.md) checks entry
   evidence and freezes the mandatory version and compatibility decisions.
2. S02 validates exact typed interface graphs, lexical binders, type
   applications, callable signatures, v1 lift and version failures in
   both compilers. Requires independent [LI-01](../arc06-adt-modules-and-library-integration/ledger.md)
   acceptance, L3, C2 and S01. Preserve local and anonymous behavior.
3. S03 binds the producer and graph to the actual compiler output and
   staged import routes, with stale and counterfeit controls.
4. S04 composes both readers, imported owner and declaration consumers,
   reexports, two installations, mixed profiles, Chapter 16, guides and
   [Project11 reception](../../project11-adt-research/arc05-parametric-callables-and-modules/ledger.md).

[Ledger](ledger.md) follows the [delivery split](../artifacts/parametric-delivery.md).
The next Project03 work after M1 is a separate M2 assignment for imported
helper evidence. M3 owns the compatibility rehearsal. Keep both open.
