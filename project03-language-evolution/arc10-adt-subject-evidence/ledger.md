# Arc10 verification ledger

2026-12-20. [Promoted and verified](artifacts/promotion-receipt.md).
The local evidence below applies unchanged to `release/0.6.x` at
`c2fdff16` and Book `main` at `262e1d3e`. All six CI jobs and both
Book jobs passed. Live HTML and EPUB content matched the local pair.

| ID | Criterion | Evidence required for composition | Status |
| --- | --- | --- | --- |
| AE-01 | First safe proof and migration baseline | S01 model, original negative replay, corpus inputs and exclusions, policy decisions | [done](slice01-evidence-model-and-census/closing-report.md) |
| AE-01a | Qualified statement let selects the correct arm | [QL-01–05](slice01a-statement-let-dispatch/ledger.md), paired evidence and independent replay before S02 | [done locally](slice01a-statement-let-dispatch/closing-report.md) |
| AE-02 | Naming a safe constructor preserves family checks | S02 direct/bind/group/let chains, shadowing and stale-evidence negatives, whole-family diagnostics in retained positions and both modes | [done locally](slice02-immutable-local-bindings/closing-report.md) |
| AE-03 | Stable qualified singletons participate | S03 frozen owner/case evidence against legacy, foreign and copied controls | [done locally](slice03-qualified-singletons/closing-report.md) |
| AE-04 | Joins respect normal flow | S04 same-owner, mixed, abrupt, deferred and effectful branch controls | [done locally](slice04-same-owner-joins/closing-report.md) |
| AE-04a | Mutation values emit executable JavaScript | [MV-01–05](slice04a-mutation-value-emission/ledger.md), keep the original S05 witness | [done locally](slice04a-mutation-value-emission/closing-report.md) |
| AE-05 | Mutable aliases never manufacture evidence | S05 mutation/escape and validation controls separating family, tag and payload. Hand off PA-03/06 and PG-07 | [done locally](slice05-mutation-and-escape/closing-report.md) |
| AE-06 | Supported routes agree | S06 native, Public, staged, embedded, macro and actual browser decisions, runtime, build/dist and budget | [done locally](slice06-public-parity/closing-report.md) |
| AE-07 | Existing callers and readers can migrate | Each production slice inventories new diagnostics, resolves each owned change and verifies paired Book/guide changes. Reconcile integrated tips, independent checks and remaining owners at arc close. | [done locally](closing-report.md) |

### 2026-12-20 · Private composition

Compiler `c2fdff16` and Book `262e1d3e` satisfy the local proof, migration
and delivery gates. The [integrated results](slice06-public-parity/artifacts/accepted/composition.md)
supersede the historical prerequisite notes below. Promotion followed this private review.

### 2026-12-19 · Native scoped dispatch prerequisite

[D-2612-QLTM](slice01-evidence-model-and-census/artifacts/statement-let.md)
blocks AE-02. Replay complete, wildcard, payload and scope controls in
both native modes against strict Public before enabling new diagnostics.
Preserve the separate pre-fix and post-repair census. AE-01 closed with
independent review. No emission fix or expanded enforcement is implied.

### 2026-12-19 · Prerequisite satisfied on private branches

Compiler `4c39dd12` and Book `948f2436` supersede the runtime stop above.
AE-02 can proceed on this pair. Its coverage proof and migration gate
remain open. Account for the added §10.6 match, bringing the inventory
to 145 sites, five with qualified fielded bindings for review.
