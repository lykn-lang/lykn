---
project: project08-maintenance
slice: slice03-exported-adt-pattern-bindings
status: planned
planned-release: null
depends-on: []
---

# Exported local ADT pattern bindings

Primary owner of [GitHub #9](https://github.com/lykn-lang/lykn/issues/9).
Planned, not assigned; the [programme contract](../project-plan.md) governs.

## Useful result and dependencies

Exporting a type in the same module must not change constructor-field matching.
The report's `(export (type T (E :string a :number b)))` plus a match returning
`(+ b 1)` must bind the same fields and return `42` for `(E "x" 41)` as its
unexported counterpart. Today's issue comment reproduces the ReferenceError on
2d0470ea. This is prior reported evidence, not a fresh run in this planning task.

[P03 Arc04/S02](../../project03-language-evolution/arc04-qualified-adts/slice02-existing-adt-correctness/slice-plan.md)
accepted nested/zero-field repairs only. Its acceptance stays intact. Coordinate
with [Arc04 owner/case work](../../project03-language-evolution/arc04-qualified-adts/arc-plan.md)
and [Arc06 module interfaces](../../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md),
but do not make this same-module fix wait for qualified/nominal or imported ADTs.

## Scope and verification

Inspect actual export unwrapping/type metadata collection and pattern consumers
at the current source pin before choosing a repair. Require the original paired
exported/unexported runtime witness in native and public compilers, plus actual
packaged/materialized public delivery where its files change. Exercise typed
field selection, renamed pattern locals, nested/zero-field cases, guard fallback,
field read order/once-only behavior, and consecutive compilation isolation.
Assert correct values and no undeclared bindings; text shape alone is insufficient.
Preserve supported export spellings, string-tag compatibility and public API.
Add a representative guide example or an evidence-backed no-op disposition.

Out: importing ADT metadata across modules, new qualification/branding/ABI,
fixing unrelated pattern semantics, or claiming broader Arc04 acceptance.
If current source already fixes the report, prove it with the paired regression
and independent delivery check rather than authoring an unnecessary change.

## Re-entry and exit

CDC refreshes source and overlaps with the Arc04 implementer, then prepares a
bounded implementation prompt after design readiness. No source work or prompt
is issued now. Retain supporting observations under `artifacts/` if needed.
Exit requires all [EA rows](ledger.md), independent verification at the final
candidate, explicit integration state, and a bubble-up to Arc04/Arc06 and P07
authoring consumers. No source propagation or issue closure is implied.

## Parallel handoff for Project 09

**First executable result.** At the refreshed accepted baseline, run the
exact exported and unexported local type pair on the native and public
paths. Both should return 42 after repair, with matching field values and
order. Preserve the failure if it reproduces. Compare the before/after
runtime result and complete the existing EA ledger.

**Likely ownership.** Native and public declaration collection,
type metadata and pattern binding, with paired compiler regressions.
Inspect export wrappers and the shared metadata population path before
changing match lowering. Prefer supplying the same local constructor
metadata to the existing match implementation under either export status.
The local repair can proceed independently of source imports and formatter
changes. Check overlap with Project 03's active compiler or delivered
payload work before writing shared files.

**Project 09 handoff.** Report the accepted compiler routes and exact
commit if the port chooses exported, locally matched ADTs. Keep the
same-module fix distinct from imported ADT interfaces. Suggested task
branch `codex/lykn-9-exported-adt-bindings`.

## Version history

- 2026-12-13 v1.0: Own #9 as a bounded correctness regression, not new ADT semantics.
- 2026-12-13 v1.1: Prepared the isolated parallel handoff for Project 09.
