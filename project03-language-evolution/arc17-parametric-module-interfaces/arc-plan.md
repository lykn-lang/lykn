---
project: project03-language-evolution
arc: arc17-parametric-module-interfaces
status: active
version: "0.3"
planned-release: null
---

# Parametric module interfaces

## Current work

[LI-01 passed](../arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/closing-report.md).
[S02](slice02-versioned-graph-readers/closing-report.md) passed privately
at `9829360d` with Book `4f85bf6` as reference.
[S03](slice03-producer-verification/slice-plan.md) has an entry experiment
and an open producer verification assignment. S04 follows producer proof.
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
