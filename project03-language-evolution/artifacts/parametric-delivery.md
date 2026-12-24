# Receiving the parametric type contract

2026-12-23. [Project11 S01 review](../../project11-adt-research/arc06-option-result-and-propagation/slice01-local-result-design/cdc-verification.md)
supplies R1 with a [constructor baseline](../../project11-adt-research/arc06-option-result-and-propagation/slice01-local-result-design/artifacts/prelude.md).
R2 receives [IIFE, RETN, TAIL and TEXP](../../backlog/discoveries.md#d-2612-texp--native-try-initializer-emits-invalid-javascript).
First reconcile expression completion, explicit returns and checked exit
behavior before relying on them for propagation. No implementation
assignment or propagation approval yet.

2026-12-23. [Project11 Arc05 integrated](../../project11-adt-research/arc05-parametric-callables-and-modules/promotion.md)
on compiler `c69dbae3` and Book `34fc767`. R1 and R2 remain held
while Project11 prepares the local design controls.

2026-12-23. [Project11 Arc05](../../project11-adt-research/arc05-parametric-callables-and-modules/closing-report.md)
accepted the Project03 generic match repair privately on compiler `c69dbae3` and Book `34fc767`.
Both require promotion. PG-07 separates fallback diagnostics on unproved
inputs from verified owner coverage and payload freshness. R1 and R2
remain separate.

2026-12-23. [LI-01 and M1 reader promotion](../arc17-parametric-module-interfaces/artifacts/reader-promotion.md)
passed at compiler `9829360d` and Book `4f85bf6`.
[M1 S03 producer verification](../arc17-parametric-module-interfaces/slice03-producer-verification/closing-report.md) [passed all six hosted jobs](../arc17-parametric-module-interfaces/producer-promotion.md) at `86eccc36`. [S04](../arc17-parametric-module-interfaces/slice04-imported-consumers/closing-report.md) [passed hosted checks](../arc17-parametric-module-interfaces/consumer-promotion.md) on compiler `c73f176c` and Book `e95e09c`.
Project11 received M1 as evidence for PG-03 and PG-06. Arc05 retains overall review. [M2](../arc18-imported-helper-evidence/promotion.md) passed CI at compiler `6f2774dd` and Book `d305b49`. [M3](../arc19-module-compatibility/closing-report.md) passed privately for one rebuilt 0.6 graph. [M3 promotion](../arc19-module-compatibility/promotion.md) passed both hosted checks. [Arc20](../arc20-immutable-adt-default/promotion.md) promoted immutable defaults at `438fdc2a` and `d805d824`.

2026-12-23. [M1 readers](../arc17-parametric-module-interfaces/slice02-versioned-graph-readers/closing-report.md) passed privately at `9829360d`.
[S03](../arc17-parametric-module-interfaces/slice03-producer-verification/slice-plan.md) has entry evidence. Producer verification,
consumer lowering and Project11 reception remain open.

2026-12-22. [C2 promotion](../arc16-local-parametric-callables/artifacts/c2-promotion.md) passed.
[M1 entry and design](../arc17-parametric-module-interfaces/slice01-interface-contract-and-entry/closing-report.md)
passed. [LI-01](../arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/ledger.md)
passed privately. [M1 S02](../arc17-parametric-module-interfaces/slice02-versioned-graph-readers/ledger.md) is active.

**2026-12-22.** [Project11 accepts local ADTs](../../project11-adt-research/arc04-local-parametric-adts/closing-report.md)
on the private correction `7afe1df8`. [Arc16 S01](../arc16-local-parametric-callables/slice01-rank-one-definitions/slice-plan.md)
delivers [local definitions and direct calls](../arc16-local-parametric-callables/slice01-rank-one-definitions/closing-report.md)
at [promoted compiler `4c124abf` and Book `9472482`](../arc16-local-parametric-callables/artifacts/promotion-receipt.md). [C2](../arc16-local-parametric-callables/slice02-higher-order-calls/slice-plan.md) passed [private composition](../arc16-local-parametric-callables/closing-report.md).

**Accepted scopes · 2026-12-20 · L0–L2 promoted 2026-12-21.** Project03 owns
compiler and build work. Project11 owns the [language contract](../../project11-adt-research/arc03-parametric-type-contract/arc-plan.md)
and consumer acceptance. These names divide the work for review. Open
each implementation slice separately on the then-current release.
[Arc11](../arc11-annotation-and-function-head-diagnostics/artifacts/promotion-receipt.md)
delivered L0a and L0b on `release/0.6.x` at `ee48ef22`.
[The paired L1/L2 promotion](../arc13-local-parametric-construction/artifacts/promotion-receipt.md)
delivered local declarations and construction at `c11e41bf`, with the
temporary 96 KiB browser cap. Arc04, Arc06 and Arc10 retain their acceptance.

**2026-12-22.** [Private L3 acceptance](../arc14-applied-adt-matching/closing-report.md)
at `64b8b2e8` clears the [initial hold](../arc14-applied-adt-matching/acceptance-review.md).
The [release promotion](../arc14-applied-adt-matching/artifacts/promotion-receipt.md)
verified that same compiler pin on `release/0.6.x`. The published Book
remains at `9c769baf`. Separate consumer gates continue to apply.

## Start with the two ways an old compiler can mislead us

| Scope | Entry and exit | Review and paired lesson |
| --- | --- | --- |
| L0a · return shapes | Reproduce [D-2612-RLST](../../project11-adt-research/arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/release-controls.md). Census list returns, source and expansion. Until supported, reject unsupported shapes at the annotation. Never drop them or check against `undefined`. Preserve named returns. | PA-01/03/04. Chapter 10 contrasts a named result, an unsupported list and its correction. |
| L0b · function heads | Independently reproduce [D-2612-FHED](../../project11-adt-research/arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/release-controls.md). A malformed or unsupported head must result in a located diagnostic before binding or emission. Retain ordinary, exported and multi-clause controls. | PG-01/05. §7.1 shows the failed definition and the supported spelling, paired with §10.2 on returns. |

Run the censuses in parallel. Check real applications, libraries, macros,
tests and Book examples. Classify existing valid uses, malformed fixtures
and intentional negatives separately. Resolve migration before changing
the grammar. Compose both repairs before changing shared annotation logic.

## Local compiler work

| Scope | Depends on | Acceptance and teaching |
| --- | --- | --- |
| L1 · lexical types | L0 | PA-01. Named parameter scopes, duplicate and arity diagnostics, regular recursion and legacy controls in reader, formatter, expansion and both analyses. Teach the head, parameter shadowing and malformed declarations in §10.8. |
| L2 · construction | L1 | PA-02/05. Retain ordered arguments, typed `bind`, partial constructor context and exact joins. Pair the empty case and success-only ambiguity with their fixes in §10.8. |
| F1 · producer | Accepted [representation](../../project11-adt-research/arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/representation-decision.md), Arc04 local/export baseline | Isolate a candidate profile for monomorphic values first. Extend to L2. Compare real JS descriptors, typed writes, readonly declarations, brand and singleton identity, stable host and protected host behavior. Teach §10.8 and Chapter 14 using the same caller before and after migration. No public switch here. |
| L3 · pattern and boundary composition | L2, F1, [Arc10](../arc10-adt-subject-evidence/closing-report.md) | PA-03/04/06/07. Compose qualified match, guards and aliases with substitution, erased output, writable controls and nested invalidation. Chapters 5 and 10 explain missing siblings versus unknown data and reconstruct a value. |
| C1 · rank-one definitions | L1 and L0b for initial work, L3 for acceptance | PG-01/05. Check rigid parameters before use, fresh direct calls and exact monomorphic storage. Chapter 10 compares identity with a constant body even when nobody calls it. |
| C2 · higher-order calls | C1 and L3 | PG-02/04 local component. Test inference, joins, skipped callbacks, explicit error conversion, threaded calls and opaque effects. Chapters 10 and 14 follow one changing success type and one retained error. |

F1 monomorphic work and L1 can proceed independently. Coordinate edits to
the two type representations and emitters by integrating one change at a
time. A fielded case in the candidate profile cannot escape before freezing.
Profile selection belongs to the producer build. Fence candidate products
and invalidate caches across profiles. Preserve old source and build
defaults during evaluation. Re-run the [Arc04 purity gates](../arc04-qualified-adts/slice13-trusted-initialization-purity/ledger.md)
on applicable paths without treating them as already delivered.

## Imported evidence and rollout

| Scope | Depends on | Acceptance and teaching |
| --- | --- | --- |
| [Arc06 LI-01](../arc06-adt-modules-and-library-integration/ledger.md) | Arc04 owner/export contracts and the actual accepted naming inputs | Independently implement and verify the original exact v1 graph with real loaders and factories. Chapter 16 follows a renamed case through a barrel. Can proceed beside local work. |
| M1 · v2 interface | LI-01, L3, C2 for complete signatures | PG-03/06. Validate exact mixed graphs, binder scope, substitution, identity and real output provenance without running modules. Reject stale, unsupported or inconsistent required inputs. Chapter 16 compares two installations and one re-export. |
| M2 · helper proof | M1 and C2 | PG-07. Bind every normal exit to the actual producing function and mode. Prove family separately from instantiation and field facts. Compare direct, verified and declaration-only producers in Chapters 10, 14 and 16. |
| M3 · current graph rehearsal | F1, M1, M2 | PG-03/04/06/07. Rebuild current consumers together. Compare writable and frozen output, direct and transitive stale inputs, actual JS, strict TS, real library use and costs. Teach the current contract in Chapters 14, 16 and 33. |

**December 23 clarification.** The Operator identified no deployed
consumer base requiring backward compatibility. Rebuild all in-progress
libraries together before 0.6.0. No 0.5 support target, historical
installer work, dual distribution or migration window. The original
compatibility proposal remains in the history at b66fa336. Keep real
current-graph checks for incorrect or stale required inputs before
evaluation, including transitive edges. Never relabel cached outputs.
Rebuild dependencies and consumers as a unit. Default activation and
distribution remain separate. Retain LI-02–06 separately.

## Library and language consumers

**R1 · prelude migration.** Project03 owns D-2612-SOME. Reproduce the
original unbound constructor and preserve independent local shadow cases.
Require a clear missing-import diagnostic and real optional imports in
separate package graphs. Coordinate retirement with RP-07 and the optional
library owner after API approval. Do not inject constructors. Pair §10.8,
Chapter 16 and guide 05. Package implementation is a separate assignment.

**R2 · propagation.** After RP-01, a bounded local experiment may compare
a concrete Result to explicit matching independently of generic modules.
Project03 owns the control-flow implementation for RP-02/06. Imported
delivery still needs real optional owners under RP-03/04. The current M3 rehearsal passed privately.
Chapter 10 tracks one evaluation and lexical completion. Pair cleanup
with §9.5 and rejection with §17.4. Revisit Chapter 21 only for a
generator-specific decision. RP-05/08 retain the [file comparison](../../project11-adt-research/arc06-option-result-and-propagation/arc-plan.md#reference-application),
unchanged control, typed application and human review. No propagation
spelling or implicit conversion is approved here.

## Before accepting any stage

Pin both compiler routes, the package graph where relevant, guides and
Book. Compare supported checked and stripped output, diagnostics and
actual runtime behavior. Record unavailable modes explicitly. Require
reader, formatter, macro, kernel, browser, embedded and package regression
checks where affected. Preserve no-Node builds. Compare one and many
instantiations, allocation and throughput, emitted bytes, used and unused
bundles, effects and the current 112 KiB browser gate on actual candidates.
No cost claims from manual freezing. Run the applicable real project checks,
inspect HTML and EPUB, execute runnable examples, check failing examples
against real diagnostics and review guide 00 and guides 03–06, 10, 15–16
as applicable. Record independent verification against exact revisions.
Keep wider release, human and publication gates separate.
