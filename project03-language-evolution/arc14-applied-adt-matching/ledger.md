# L3 planning ledger

The Operator approved the arc scope and prerequisite sequence on 2026-12-21.

| Claim | Evidence required | State |
| --- | --- | --- |
| Entry | Promoted L2 and Arc10, accepted F1 with both profile pins, approved slice and migration census | [Release preflight](artifacts/preflight.md), [F1 promotion](../arc15-frozen-outer-adt-producers/artifacts/promotion-receipt.md), [bounded census](artifacts/migration-census-close.md) and [approved entry](slice01-local-qualified-arms/slice-plan.md) recorded |
| PA-03 · authentic patterns and typed fields | Fresh, aliased and joined subject, real incompatible payload use, wrong owners, slots, arity, and scope across both compilers | Local qualified arms verified at the [private Slice 01 close](slice01-local-qualified-arms/closing-report.md). Nested evidence is verified at the [private Slice 02 close](slice02-nested-evidence-guards/closing-report.md) |
| PA-03 · coverage and guards | Full-family, missing sibling, guarded partial rows, nested witnesses, and conservative unsupported positions | Local family coverage verified in Slice 01. The [private Slice 02 close](slice02-nested-evidence-guards/closing-report.md) verifies nested coverage and guard effects within the local proof scope. |
| PA-06 · boundary discipline | Writable and frozen outputs, actual writes and effects, restored facts for explicit validation and reconstruction | Slice 03 [boundary checkpoint](slice03-producer-boundaries/artifacts/producer-boundary-checkpoint.md) reproduces an inherited Public/browser stale-child argument and pins native captured validation. Portable applied reconstruction and the repair remain open |
| PA-07 · erased ABI | Multiple instantiations, singleton and owner identity, independent evaluations, declaration consumers and browser size | Slice 02 [pinned size gate](slice02-nested-evidence-guards/artifacts/browser-size-close.md) passes under the approved temporary 108 KiB cap. Arc-level ABI composition remains in Slice 03 |
| PA-04 · composition and teaching | Real build/dist and browser parity, full repo gate, independently replayed suite, paired Book examples and rendered HTML/EPUB | Slices 01 and 02 verify their workspace, staged package and paired Book scope. Arc-level composition remains in Slice 03 |
