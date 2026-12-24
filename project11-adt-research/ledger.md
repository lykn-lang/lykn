# Project11 verification ledger

2026-12-23. AD-09 stays open. [Project21 FP-04/08](../project21-functional-composition/ledger.md)
will inform the Arc06 API review. The current discussion of new
sequencing helpers is paused. No transfer of package or propagation ownership.

2026-12-23. [Arc06 S01 engineering review](arc06-option-result-and-propagation/slice01-local-result-design/cdc-verification.md)
is complete. [The API and propagation decisions](arc06-option-result-and-propagation/slice01-local-result-design/artifacts/contract.md)
remain with Duncan. Project03 receives the lexical return and prelude
evidence. Keep AD-09 open and implementation held.

2026-12-23. [Arc05 integrated](arc05-parametric-callables-and-modules/promotion.md)
on compiler `c69dbae3` and Book `34fc767`. Both GitHub runs passed.
[Arc06 S01](arc06-option-result-and-propagation/slice01-local-result-design/slice-plan.md)
is a private design trial. Hold dependent implementation for review.

2026-12-23. [Arc05](arc05-parametric-callables-and-modules/closing-report.md) closed privately at
compiler `c69dbae3` and Book `34fc767`. All seven criteria and AD-08
passed. The earlier promoted pair still lacks the open generic fallback
correction. Integrate that pair of corrections before the next release.
[Arc06](arc06-option-result-and-propagation/arc-plan.md) owns the
optional Result API and propagation design. AD-09 remains open.

2026-12-23. [LI-01 and M1 reader promotion](../project03-language-evolution/arc17-parametric-module-interfaces/artifacts/reader-promotion.md)
passed at compiler `9829360d` and Book `4f85bf6`.
[M1 S03 producer verification](../project03-language-evolution/arc17-parametric-module-interfaces/slice03-producer-verification/closing-report.md) [passed all six hosted jobs](../project03-language-evolution/arc17-parametric-module-interfaces/producer-promotion.md) at `86eccc36`. [S04](../project03-language-evolution/arc17-parametric-module-interfaces/slice04-imported-consumers/closing-report.md) [passed hosted checks](../project03-language-evolution/arc17-parametric-module-interfaces/consumer-promotion.md) on compiler `c73f176c` and Book `e95e09c`.
Project11 received M1 as evidence for PG-03 and PG-06. Arc05 retains overall review. [M2](../project03-language-evolution/arc18-imported-helper-evidence/promotion.md) passed CI at compiler `6f2774dd` and Book `d305b49`. [M3](../project03-language-evolution/arc19-module-compatibility/closing-report.md) passed privately for one rebuilt 0.6 graph. [Both M3 hosted checks passed](../project03-language-evolution/arc19-module-compatibility/promotion.md). [Immutable default activation](../project03-language-evolution/arc20-immutable-adt-default/promotion.md) passed hosted checks at compiler `438fdc2a` and Book `d805d824` after all seven packages were rebuilt.

2026-12-23. [M1 readers](../project03-language-evolution/arc17-parametric-module-interfaces/slice02-versioned-graph-readers/closing-report.md) passed privately at `9829360d`.
[S03](../project03-language-evolution/arc17-parametric-module-interfaces/slice03-producer-verification/slice-plan.md) has entry evidence. Producer verification,
consumer lowering and Project11 reception remain open.

2026-12-22 v1.48. [LI-01](../project03-language-evolution/arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/closing-report.md)
passed privately. [M1 S02](../project03-language-evolution/arc17-parametric-module-interfaces/slice02-versioned-graph-readers/ledger.md)
is active at `3f20af81` with Book `4f85bf6` as reference. AD-08 stays open.

2026-12-22 v1.47. [C2](../project03-language-evolution/arc16-local-parametric-callables/artifacts/c2-promotion.md)
passed both hosted gates. [M1 design](../project03-language-evolution/arc17-parametric-module-interfaces/slice01-interface-contract-and-entry/closing-report.md)
passed. [LI-01](../project03-language-evolution/arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/ledger.md)
now precedes M1 delivery. AD-08 remains open.

2026-12-22 v1.46. [C2 accepted privately](arc05-parametric-callables-and-modules/ledger.md)
at `5ddf0e40` with Book `b89c3c2`. AD-08 remains open for PG-03/04/06/07.

2026-12-22 v1.45. [C1 and Arc04 promoted](../project03-language-evolution/arc16-local-parametric-callables/artifacts/promotion-receipt.md). Higher-order checking remains open under AD-08.

2026-12-22 v1.44. [C1 accepted privately](arc05-parametric-callables-and-modules/ledger.md)
at `4c124abf` with Book `9472482`. AD-08 remains open for higher-order
calls, callback checks and module interfaces.

2026-12-22 v1.43. [C1](arc05-parametric-callables-and-modules/ledger.md)
is the first local component of AD-08. The wider requirement remains open.

2026-12-22 v1.42. [AD-07 accepted privately](arc04-local-parametric-adts/closing-report.md)
at `7afe1df8` with Book `9c769baf`. Keep AD-08 and AD-09 separate.

2026-12-21 v1.41. [L1/L2 promotion](../project03-language-evolution/arc13-local-parametric-construction/artifacts/promotion-receipt.md)
delivers PA-01 and bounded PA-02/05 on `release/0.6.x` with Book §§10.2
and 10.8. Keep applied matching, imported evidence, and callable generics open.

2026-12-21 v1.40. [Private L2 verification](../project03-language-evolution/arc13-local-parametric-construction/artifacts/gates.md)
supplies the construction evidence for PA-02/05. Generic matching,
import/export evidence, and the frozen producer transition remain open.

2026-12-21 v1.39. [L2](../project03-language-evolution/arc13-local-parametric-construction/ledger.md)
receives PA-02/05. Retain separate review of matching, export and producer behavior.

2026-12-21 v1.38. [Arc04 PA-01](arc04-local-parametric-adts/ledger.md)
receives the [private L1 pair](../project03-language-evolution/arc12-lexical-type-parameters/artifacts/gates.md).
PA-02–07 retain the value, composition and consumer obligations.

2026-12-21 v1.37. [AD-05 receives the two published L0 lessons](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/artifacts/promotion-receipt.md).
Use compiler `ee48ef22` and Book `c711761` as the delivery floor for L1.
PA and PG retain their generic-language and Book obligations.

2026-12-20 v1.36. [L0 pair verified privately](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/closing-report.md).
AD-05 receives two current-language lessons. PA and PG retain their
generic implementation, composition and Book obligations.

2026-12-20 v1.35. [AD-06 accepted](arc03-parametric-type-contract/closing-report.md).
The [L0 corrections](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/arc-plan.md)
serve AD-05, PA-01/03/04 and PG-01/05. Earlier entries follow.

2026-12-20 v1.34. [S04 proposal](arc03-parametric-type-contract/slice04-integration-and-staged-delivery/closing-report.md)
supplies the AD-06 integration handoff and the [Chapter 10 companion](arc03-parametric-type-contract/slice04-integration-and-staged-delivery/artifacts/book-receipt.md)
for AD-05. Operator review remains open. This does not close AD-07–09.

2026-12-20 v1.33. [S03a accepted](arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/representation-decision.md).
Carry outer freezing and mixed producers into AD-05–07. Delivery remains open.

2026-12-20 v1.32. [Current and explicitly frozen cases](arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/controls.md)
inform AD-06/07 and the [private Book](arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/book-receipt.md)
informs AD-05. A versioned default still needs approval. The assignment
changes no compiler behavior, release target or publication status.

2026-12-20 v1.31. [S03 design accepted](arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md).
[S03a](arc03-parametric-type-contract/slice03a-immutable-adt-defaults/ledger.md)
examines default case mutability for AD-05–07. Keep all delivery rows open.

2026-12-20 v1.30. [Callable relationships](arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/closing-report.md)
inform AD-06/07. [The draft and its gates](arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/book-receipt.md)
contribute to AD-05 without closing delivery. D-2612-FHED travels with
PG-01/05. No callable language decision or release claim follows.

2026-12-20 v1.29. [PT-02](arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/syntax-decision.md)
is accepted. [S03](arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/ledger.md)
owns the next design evidence for AD-06 and AD-07 and the private lesson
for AD-05. [D-2612-WHER](artifacts/where-constraints.md) is held for
design. Delivery rows require real implementation evidence.

2026-12-20 v1.28. [Arc03 S02](arc03-parametric-type-contract/slice02-type-constructors-and-parameters/closing-report.md)
supplies design evidence for AD-06 and the future AD-07 checks.
PT-02 awaits the language decision. D-2612-RLST travels with PA-01/03/04.
The current release probes exercise only existing behavior. No project
criterion closes on a proposed syntax or an expected output.

2026-12-20 v1.27. [Arc10 composition](../project03-language-evolution/arc10-adt-subject-evidence/slice06-public-parity/artifacts/accepted/composition.md)
supplies the promoted nonparametric control for AD-04 and AD-06–09.
The paired Book examples distinguish a missing sibling from an undetermined
subject. Repeat that distinction for generic instances and imported results.
This does not close any Project11 row.

2026-12-19 v1.26. AD-04 and AD-06–09 now have a receiving
[Project03 local evidence arc](../project03-language-evolution/arc10-adt-subject-evidence/ledger.md).
Recheck which facts survive naming, mutation, calls and imports for each
consumer. Preserve the paired AD-05 Book obligation. No parent row closes.

2026-12-19 v1.25. [Arc03 S01](arc03-parametric-type-contract/slice01-current-types-and-consumer-witnesses/closing-report.md)
supplies independently reviewed PT-01 evidence for AD-06. Earlier rejection
of the historical example does not fix missing prelude bindings. Keep
RP-07 and the Book §10.8 correction together. AD-01 and AD-05 retain the
Guide 05 timing mismatch and future paired delivery. AD-06–09 remain open.

2026-12-19 v1.23. AD-06 through AD-09 include the following additional
open checks. Review each child row on the accepted source and Book
revisions. The plan decision establishes no implementation result.

- AD-06 includes [PT-05–07](arc03-parametric-type-contract/ledger.md) for the rank-1 contract, abstract bodies, inference, mutation and erasure.
- AD-07 includes [PA-05–07](arc04-local-parametric-adts/ledger.md) for constructor inference and diagnostics, writable aliases and erased owner identity.
- AD-08 includes [PG-05–07](arc05-parametric-callables-and-modules/ledger.md) for generic definitions, version compatibility and helper result evidence.
- AD-09 includes [RP-06–08](arc06-option-result-and-propagation/ledger.md) for propagation, the prelude regression and the file comparison with AD-05's paired lessons.

2026-12-19: the operator-requested parametric extension adds four planned
arcs. AD-06–09 track their independent delivery and consumer composition;
the original AD-01–05 retain their open dispositions and existing evidence.
See the [amended project roadmap](project-plan.md#roadmap).

2026-12-15 [S26 local close](../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/closing-report.md)
completes eight production rows at source `425d4c2d` and Book `72fd7b4b`. Native
fallback enforcement and all measured migrations are accepted locally. Wider
research, public, library, ABI and human criteria remain open.

2026-12-15: [S26 production iteration](../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/cc-prompt-iteration01.md)
opens PE-01…08 after Operator review: native plain:any fallback enforcement,
25migrations and6Book files. Some runtime/prelude repair remains separately
tracked; broader contract and publication/human gates do not close.

2026-12-15: [Project03 S26 checkpoint](../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/artifacts/checkpoint-report.md)
verifies five census-only OC rows at57182213/Book2c90:25sites in20baseline-valid
inputs,13files. Explicit fallback migrations and4additional Book caller pages
await Operator review. No live policy, Book edit or broader research/human gate
closure is claimed.

2026-12-15: [Project03 S26 census-only](../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/slice-plan.md)
opens five OC rows for direct:any formal planning/migrations at57182213 and
read-only Book2c90. Operator reviews results before any enforcement or Book
mutation; broader agreement, research, library and human gates remain open.

2026-12-14: [Project03 S25 local close](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/closing-report.md)
reproduces all eight NC rows at b58e10eb/Book2c90f1a8. Narrow native full-family
checking and the six-file lesson are accepted local components; broader contract,
research synthesis, public/open/library/ABI and human/edition gates remain open.
No source/Book promotion or new publication occurred. Earlier gate entries are
retained history.

2026-12-14: [Project03 S25 Gate A accepted](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/artifacts/gate-a-cdc-review.md)
at local ad8281de, with0 projected corpus caller migrations. Current
[Gate B](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/cc-prompt-iteration01.md)
delivers native diagnostics and six Book files. Eight NC rows and broader
research/composition/public/library/ABI/human gates remain open; no publication.

2026-12-14: [Project03 S25 Gate A active](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/cc-prompt.md).
Eight NC rows open; proof/migration acceptance precedes native diagnostics and
Book updates. No AD research/library/composition or human gate closes.

2026-12-14: [Project03 Arc01 S25 scoped](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/slice-plan.md),
eight NC rows open. Native proof/migration precedes uniform position checking
and paired Book chapters10/33. S23/S24 warning pair is promoted, but no broader
AD research/composition/policy/library/human gate closes. Implementation held.

2026-12-14: [Project03 Arc01 S24 accepted locally](../project03-language-evolution/arc01-compiler-semantic-integrity/slice24-structural-match-usefulness/cdc-verification.md),
source4725ad2/Book6461a26. All five SU rows reproduced: conservative structural
warning correction and truthful chapter10 §5. Guard S23 is promoted; structural
S24 is task-only. AD-04/05 retain broader composition, migration, edition/human
and library duties; no research/project or policy gate is inferred closed.

2026-12-14: [Project03 Arc01 S24](../project03-language-evolution/arc01-compiler-semantic-integrity/slice24-structural-match-usefulness/slice-plan.md)
scopes structural warnings and Book §5 from promoted115eb9a4/Book26267637.
All SU rows remain open; no AD row is closed by planning this follow-up.

2026-12-14: [Project03 Arc01 S23](../project03-language-evolution/arc01-compiler-semantic-integrity/slice23-guard-aware-match-usefulness/cdc-verification.md)
delivers one task-only guard-warning/Book pair (source115eb9a4, Book28643306).
This receiving-owner evidence does not close the project's broader rows.

| ID | Criterion | Evidence or acceptance | Status |
| --- | --- | --- | --- |
| AD-01 | The developer-facing contract is release-pinned and agrees with observed behavior | Review guide and Book claims against actual compiler routes and named positive and negative witnesses. Keep mismatch and untested route visible. | Focused exhaustiveness independently reproduced in [Arc01 Slice02](arc01-adt-capability-audit/slice02-exhaustiveness-audit/cdc-verification.md). Full initial contract/Book review and Operator acceptance remain open. |
| AD-02 | Historical deferrals and active engineering responsibilities are traceable | Reconcile design records, current plans, both backlog homes, completed fixes and actual delivery pins. Confirm dispositions with receiving owners. | Initial inventory in Arc01. Disposition review open. |
| AD-03 | The recommended language and library boundary has concrete comparators and consumer evidence | Review theory, primary references, interop constraints and real use cases. Distinguish optional helpers from compiler guarantees. | Initial comparison in Arc01. [Exhaustiveness contract](artifacts/exhaustiveness-contract.md) records the agreed language policy and closure evidence. Consumer and library decisions remain open. |
| AD-04 | Research composes into actionable, scoped decisions | Review priorities, compatible migration and explicit hold or handoff for every accepted finding. | The Operator accepted the [exhaustiveness policy](artifacts/exhaustiveness-contract.md). Project03 S23 guard component is task-only accepted as recorded above; migration, broader composition and remaining handoffs stay open. Other implementation remains held. |
| AD-05 | Every implementation slice pairs its change with a readable, accurate Lykn Book update | Name sections and reader outcomes in the slice plan. Verify examples and diagnostics on applicable pinned routes, read the rendered passages in context, and record the paired language and Book revisions. See [Lykn Book delivery](project-plan.md#lykn-book-delivery). | First bounded pair accepted in Project03 S23 (source115eb9a4, Book28643306); applies to every future delivery. Broader implementation and edition/human acceptance remain held/open. |
| AD-06 | Parametric type contract is settled and scoped | [Arc03 ledger](arc03-parametric-type-contract/ledger.md) covers language decisions, independently reviewed implementation handoffs and Book scope | [Design accepted](arc03-parametric-type-contract/closing-report.md) |
| AD-07 | Local parametric ADTs compose in Lykn | [Arc04 ledger](arc04-local-parametric-adts/ledger.md); accepted native/public declarations, instances, constructor/pattern, type-boundary and delivery evidence | [Accepted privately](arc04-local-parametric-adts/closing-report.md) |
| AD-08 | Generic callables and imported parameterized interfaces compose | [Arc05 ledger](arc05-parametric-callables-and-modules/ledger.md); typed callbacks and actual native/public/module/JS/TS consumer proofs | [Promoted](arc05-parametric-callables-and-modules/promotion.md) |
| AD-09 | Optional Option/Result and structured error propagation compose in a consumer | [Arc06 ledger](arc06-option-result-and-propagation/ledger.md); accepted local and imported propagation, typed library relationships, file/decoder evidence and human source review | Open |
