# L3 planning ledger

The Operator approved the arc scope and prerequisite sequence on 2026-12-21.

| Claim | Evidence required | State |
| --- | --- | --- |
| Entry | Promoted L2 and Arc10, accepted F1 with both profile pins, approved slice and migration census | [Release preflight](artifacts/preflight.md), [F1 promotion](../arc15-frozen-outer-adt-producers/artifacts/promotion-receipt.md), [bounded census](artifacts/migration-census-close.md) and [approved entry](slice01-local-qualified-arms/slice-plan.md) recorded |
| PA-03 · authentic patterns and typed fields | Fresh, aliased and joined subject, real incompatible payload use, wrong owners, slots, arity, and scope across both compilers | Local qualified arms verified at the [private Slice 01 close](slice01-local-qualified-arms/closing-report.md). Nested evidence remains in Slice 02 |
| PA-03 · coverage and guards | Full-family, missing sibling, guarded partial rows, nested witnesses, and conservative unsupported positions | Local family coverage verified in Slice 01. Nested coverage and guard effects are technically verified in [Slice 02](slice02-nested-evidence-guards/artifacts/verification-receipt.md). The current browser size gate holds acceptance. |
| PA-06 · boundary discipline | Writable and frozen outputs, actual writes and effects, restored facts for explicit validation and reconstruction | Slice 01 verifies local writable and frozen controls and call-entry invalidation. Broader boundaries and restoration remain in Slice 03 |
| PA-07 · erased ABI | Multiple instantiations, singleton and owner identity, independent evaluations, declaration consumers and browser size | Slice 01 [pinned size gate](slice01-local-qualified-arms/artifacts/browser-size-close.md) passes under the temporary 98 KiB cap. Arc-level ABI composition remains in Slice 03 |
| PA-04 · composition and teaching | Real build/dist and browser parity, full repo gate, independently replayed suite, paired Book examples and rendered HTML/EPUB | Slice 01 verifies its workspace, staged package and paired Book scope. Arc-level composition remains in Slice 03 |
