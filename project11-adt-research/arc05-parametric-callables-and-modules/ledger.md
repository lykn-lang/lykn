# Arc05 parametric callable and module ledger

2026-12-23. [LI-01 and M1 reader promotion](../../project03-language-evolution/arc17-parametric-module-interfaces/artifacts/reader-promotion.md)
passed at compiler `9829360d` and Book `4f85bf6`.
[M1 S03 producer verification](../../project03-language-evolution/arc17-parametric-module-interfaces/slice03-producer-verification/closing-report.md) [passed all six hosted jobs](../../project03-language-evolution/arc17-parametric-module-interfaces/producer-promotion.md) at `86eccc36`. [S04](../../project03-language-evolution/arc17-parametric-module-interfaces/slice04-imported-consumers/closing-report.md) [passed hosted checks](../../project03-language-evolution/arc17-parametric-module-interfaces/consumer-promotion.md) on compiler `c73f176c` and Book `e95e09c`.
Project11 received M1 as evidence for PG-03 and PG-06. Arc05 retains overall review. [M2](../../project03-language-evolution/arc18-imported-helper-evidence/promotion.md) passed CI at compiler `6f2774dd` and Book `d305b49`. [M3](../../project03-language-evolution/arc19-module-compatibility/closing-report.md) passed privately for one rebuilt 0.6 graph. [Immutable default activation](../../project03-language-evolution/arc20-immutable-adt-default/promotion.md) passed hosted checks at compiler `438fdc2a` and Book `d805d824` after all seven packages were rebuilt.

2026-12-23. [M1 readers](../../project03-language-evolution/arc17-parametric-module-interfaces/slice02-versioned-graph-readers/closing-report.md) passed privately at `9829360d`.
[S03](../../project03-language-evolution/arc17-parametric-module-interfaces/slice03-producer-verification/slice-plan.md) has entry evidence. Producer verification,
consumer lowering and Project11 reception remain open.

2026-12-22. [LI-01](../../project03-language-evolution/arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/closing-report.md)
passed privately. [M1 S02](../../project03-language-evolution/arc17-parametric-module-interfaces/slice02-versioned-graph-readers/ledger.md)
is active at `3f20af81` with Book `4f85bf6` as reference. AD-08 stays open.

2026-12-22. [C2](../../project03-language-evolution/arc16-local-parametric-callables/artifacts/c2-promotion.md)
passed both hosted gates. [M1 design](../../project03-language-evolution/arc17-parametric-module-interfaces/slice01-interface-contract-and-entry/closing-report.md)
passed. [LI-01](../../project03-language-evolution/arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/ledger.md)
now precedes M1 delivery. AD-08 remains open.

2026-12-22. [C2](../../project03-language-evolution/arc16-local-parametric-callables/slice02-higher-order-calls/cdc-verification.md) passes locally at `5ddf0e40` with Book `b89c3c2`. No C2 promotion, imported proof or standard Result claim.

2026-12-22. [Promotion](../../project03-language-evolution/arc16-local-parametric-callables/artifacts/promotion-receipt.md) delivers PG-01. [C2](../../project03-language-evolution/arc16-local-parametric-callables/slice02-higher-order-calls/ledger.md) receives PG-02 and outstanding local PG-04/05 checks.

2026-12-22. [Arc04 accepted privately](../arc04-local-parametric-adts/closing-report.md).
[C1 evidence](../../project03-language-evolution/arc16-local-parametric-callables/slice01-rank-one-definitions/ledger.md)
passes for PG-01 and the local definition portion of PG-05 at private
compiler `4c124abf` and Book `9472482`. The skipped callback control
remains with C2. Keep PG-04 open for composition.

2026-12-20. [L0b private evidence](../../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/slice02-function-head-diagnostics/closing-report.md)
establishes the malformed-head baseline for PG-01/05. Carry the
class-method and object-key controls into callable syntax work.
The callable implementation and its teaching obligations remain open.

2026-12-20. [C1, C2, M1, M2 and M3](../../project03-language-evolution/artifacts/parametric-delivery.md)
receive PG-01–07. Keep LI-01 identity distinct from helper-result proof.
The [producer decision](../arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/representation-decision.md)
is accepted. Earlier notes follow.

2026-12-20. [S03 accepted](../arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md).
Require explicit and threaded customer-credit pipelines with the same
types and an incompatible callback diagnostic after macro expansion.
PG-03/04/06/07 take the [S03a producer matrix](../arc03-parametric-type-contract/slice03a-immutable-adt-defaults/closing-report.md)
as input to the pending representation decision. Do not infer a producer's
mutability contract from a tag, token or declarations alone.
Keep [effects and higher ranks](../artifacts/callback-effects.md) separate.

2026-12-20. PG-01/05 take [D-2612-FHED](../arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/release-controls.md)
as a migration prerequisite. Check unsupported and malformed list heads
without a panic in native and Public. Preserve the primitive control and
repeat D-2612-RLST with callback returns before enabling new slots.

2026-12-20. Use [the S05 storage and escape evidence](../../project03-language-evolution/arc10-adt-subject-evidence/slice05-mutation-and-escape/closing-report.md)
on compiler `29fd099b` and Book `5d259dc4` for PG-03 and PG-07.
An opaque call can invalidate what is known about an argument. Inferring
anything about its result requires a separate trusted signature and
module identity. Repeat the control across a real package boundary
when Project03 Arc06 LI-01 supplies that evidence.

2026-12-19. PG-03 and PG-07 consume the relevant
[Arc10 proof and counterexamples](../../project03-language-evolution/arc10-adt-subject-evidence/ledger.md).
Record the accepted slice and revision for each fact used. The design
and any local proof leave separate generic delivery criteria open.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| PG-01 | Generic callable signatures preserve accepted parameter/return relationships | Positive and discriminating incompatible-call tests, explicit/inferred instances and dynamic boundary controls | correctness-grade | Arc03 contract, Option/Result proposal | promoted | Direct calls and explicit expected types, see [C1](../../project03-language-evolution/arc16-local-parametric-callables/slice01-rank-one-definitions/cdc-verification.md) |
| PG-02 | Generic callback transformations retain independent success and error types | Actual transformations, folds and sequencing with wrong callback/return controls and agreed eager/lazy effect behavior | correctness-grade | Arc03 contract, Option/Result proposal | promoted | [C2](../../project03-language-evolution/arc16-local-parametric-callables/slice02-higher-order-calls/cdc-verification.md) |
| PG-03 | Parametric interfaces and declarations work through actual modules | Installed/staged consumers, aliases/reexports, resolved type owner identity and strict native/public/JS/TS interface checks | correctness-grade | Project03 Arc06, Arc03 contract | open | [M1 consumer evidence](../../project03-language-evolution/arc17-parametric-module-interfaces/closing-report.md). [M3 current package evidence](../../project03-language-evolution/arc19-module-compatibility/closing-report.md) received for review. |
| PG-04 | Generic callable and module evidence composes | Actual accepted source/compiler routes, checked/stripped and build gates, paired docs and independent pipeline comparison | correctness-grade | Operator, Project07 consumer needs | open | [C2](../../project03-language-evolution/arc16-local-parametric-callables/slice02-higher-order-calls/cdc-verification.md) covers the local component. [M3 pipeline](../../project03-language-evolution/arc19-module-compatibility/slice01-package-selection-and-composition/cdc-verification.md) passed on four routes. Arc review remains. |
| PG-05 | Definitions are valid for every admitted instantiation | Reject constant-return identity without callers and with only numeric callers. Accept identity at two types together. Reject an incompatible skipped callback. Repeat under stripping. | correctness-grade | PT-05, S01–02 | promoted | Skipped handlers pass in [C2](../../project03-language-evolution/arc16-local-parametric-callables/slice02-higher-order-calls/cdc-verification.md) with definitions in [C1](../../project03-language-evolution/arc16-local-parametric-callables/slice01-rank-one-definitions/cdc-verification.md) |
| PG-06 | Module metadata evolves explicitly and independently of runtime ABI | Record v2 decision and current v1/v2 reader and producer results, malformed and stale inputs, substitution through reexports, and runtime token identity after a clean rebuild. | correctness-grade | LI-01, S03 | open | [Design accepted](../../project03-language-evolution/arc17-parametric-module-interfaces/slice01-interface-contract-and-entry/closing-report.md). [M1 implementation](../../project03-language-evolution/arc17-parametric-module-interfaces/closing-report.md). [M3](../../project03-language-evolution/arc19-module-compatibility/closing-report.md) received. No historical compatibility target. |
| PG-07 | A closed imported helper result has evidence beyond its owner's existence | Name receiving owner. Compare direct constructor, verified helper and declaration-only JS at real staged boundaries. Check missing-case versus fallback diagnostics, different loader instances and stripped checks. | correctness-grade | Exhaustiveness contract, S03–04 | open | [M2](../../project03-language-evolution/arc18-imported-helper-evidence/promotion.md) passed CI at compiler `6f2774dd` and Book `d305b49`. [M3](../../project03-language-evolution/arc19-module-compatibility/closing-report.md) passed privately for one rebuilt 0.6 graph. [Arc20](../../project03-language-evolution/arc20-immutable-adt-default/promotion.md) passed CI. Ordinary foreign results omit required fallback diagnostics. [Correction 01](cc-prompt-iteration01.md) is open. |
