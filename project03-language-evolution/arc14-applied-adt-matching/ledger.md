# L3 planning ledger

The Operator approved the arc scope and prerequisite sequence on 2026-12-21.

**December 22 · [Arc acceptance held](acceptance-review.md).** See the
[verification record](cdc-verification.md) for the fresh independent checks.

| Claim | Evidence required | State |
| --- | --- | --- |
| Entry | Promoted L2 and Arc10, accepted F1 with both profile pins, approved slice and migration census | [Release preflight](artifacts/preflight.md), [F1 promotion](../arc15-frozen-outer-adt-producers/artifacts/promotion-receipt.md), [bounded census](artifacts/migration-census-close.md) and [approved entry](slice01-local-qualified-arms/slice-plan.md) recorded |
| PA-03 · authentic patterns and typed fields | Fresh, aliased and joined subject, real incompatible payload use, wrong owners, slots, arity, and scope across both compilers | Local qualified arms verified at the [private Slice 01 close](slice01-local-qualified-arms/closing-report.md). Nested evidence is verified at the [private Slice 02 close](slice02-nested-evidence-guards/closing-report.md). **Held** on incompatible [typed prefixes](artifacts/acceptance/repair.md) in Public/browser. |
| PA-03 · coverage and guards | Full-family, missing sibling, guarded partial rows, nested witnesses, and conservative unsupported positions | Local family coverage verified in Slice 01. The [private Slice 02 close](slice02-nested-evidence-guards/closing-report.md) verifies nested coverage and guard effects within the local proof scope. |
| PA-06 · boundary discipline | Writable and frozen outputs, actual writes and effects, restored facts for explicit validation and reconstruction | Slice 03 [integrated compiler repairs](slice03-producer-boundaries/ledger.md) cover reconstruction and stale applied arguments. [Native alternatives](slice03-producer-boundaries/artifacts/cross-arm/README.md) verified at `643f8b68`. |
| PA-07 · erased ABI | Multiple instantiations, singleton and owner identity, independent evaluations, declaration consumers and browser size | Slice 03 [consumer checks](slice03-producer-boundaries/artifacts/composition/abi/README.md) repeated at `5b895dcd`. [Pinned size](slice03-producer-boundaries/artifacts/typed-match/size.log) passed at 104,049 gzip bytes. |
| PA-04 · composition and teaching | Real build/dist and browser parity, full repo gate, independently replayed suite, paired Book examples and rendered HTML/EPUB | [Release](slice03-producer-boundaries/artifacts/compiler-integration/README.md) at `5b895dcd`, [Book](slice03-producer-boundaries/artifacts/teaching-close/README.md) at local `9c769baf` and [behavioral retention](slice03-producer-boundaries/artifacts/closure/README.md) verified. Historical source identity remains unavailable. [Published Book](artifacts/acceptance/publication.md) verified. **Partial** pending Public/browser static rejection in the [independent replay](artifacts/acceptance/independent/README.md). |
