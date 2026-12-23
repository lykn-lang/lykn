---
project: project11-adt-research
arc: arc04-local-parametric-adts
status: closed
version: "0.9"
planned-release: null
depends-on: [arc03-parametric-type-contract]
related: [project03-language-evolution]
---

# Local parametric ADTs

**Accepted privately** at compiler `7afe1df8` with Book `9c769baf`.
The [close](closing-report.md) supersedes the original held result for
this private pair only. Historical assignments follow.

## Correction 01 · unused declarations

The first pass held PA-01/04. Public and browser compile two unused
parameterized owners with a common case into an invalid module. Preserve
that release observation. Correct only the affected Project03 emission and
its regressions in `lang/.worktrees/p11-a04-unused` on
`codex/p11-a04-unused` from `64b8b2e8`. See [iteration 01](cc-prompt-iteration01.md).
Luna 6 High CC implements and Sol 6.1 High CDC independently tests the
candidate. Require the full local gates and repeat the affected acceptance
cases. Private acceptance can unlock private C1 on the exact reviewed tree.
Release integration, publication and external actions remain separate.

## Acceptance assignment · December 22, 2026

The Operator commissioned the PA-01–07 acceptance review in Autonomous
Mode, then C1 planning and implementation only after a green decision.
Use Project03's [promoted L3](../../project03-language-evolution/arc14-applied-adt-matching/artifacts/promotion-receipt.md)
at compiler `64b8b2e8` and Book `9c769baf`. Luna 6 High CC owns
constructor replay and evidence reconciliation. Fresh Sol 6.1 High
CDC independently checks consumer composition and all seven claims.
The coordinator assembles the acceptance record. Keep fresh evidence
under `artifacts/acceptance` and preserve the prior Project03 receipts.
See the [assignment](cc-prompt.md). No push or downstream release.

[Project03 promoted L1 and L2](../../project03-language-evolution/arc13-local-parametric-construction/artifacts/promotion-receipt.md)
for S01 and local S02 construction, with the temporary 96 KiB budget.
Pattern substitution and whole-program acceptance retain separate gates.

**Coordination with [Project03 Arc10](../../project03-language-evolution/arc10-adt-subject-evidence/arc-plan.md).**
Apply substitution only where the static instance is proved. Repeat the S02 binding chain, S03 singleton and S04 mixed joins with parameterized owners. Use S05 foreign writes to show why an intact owner and tag cannot certify a nested payload. Require only the accepted checkpoints used by each case.
This dependency concerns PA-03 and PA-06. Contract design can proceed in parallel.

Deliver parameterized type declarations and concrete instantiations usable
in a single Lykn compilation unit. This is the first engineering milestone
of the accepted parametric type contract, illustrated by Option and Result
with distinct payload types. Independent acceptance must establish the
agreed type guarantees in both native and public compilation and real
consumers. Project03 owns the compiler implementation; Project11 owns
the requirement, proof mapping and composition acceptance.

## Candidate delivery slices

| Slice | Usable result | Dependencies |
| --- | --- | --- |
| S01 declaration representation and validation | Type parameters, scope/arity/duplicate diagnostics and type-constructor identity reach the actual reader, classifier and resolved type representation required by the accepted design. Preserve prior nonparametric declarations and relevant raw/interop boundaries. | Arc03 accepted contract and current local owner/case source facts |
| S02 instantiation and construction | Construct and use concrete parameterized types, including the agreed inference or explicit instantiation path. Verify incompatible payload rejection and zero/fielded cases, nested and recursive admitted types, and legacy controls. | S01 and applicable local nominal/guard behavior |
| S03 qualified matching and selected payloads | Resolve cases and substituted field types in patterns and admitted typed boundaries; validate the agreed narrowing, exhaustiveness and owner/instance identity, including wrong-owner and open-value controls. | S02, relevant Project11 exhaustiveness contract |
| S04 checks, representation and local compiler composition | Verify native/public checked and stripped consumers, actual static/runtime distinctions, correct JS/TS representation and size behavior, formatter/reader/guide and paired Book examples. Audit all affected compiler routes within their supported boundary. | S01–03, Arc03 runtime/declaration policy |

Open receiving slices against the current accepted source and agreed
contract. The implementation should preserve type parameter relationships
rather than encoding generic payloads as an undifferentiated dynamic type.
When runtime evidence cannot establish a parameterized claim, the accepted
dynamic/foreign-boundary policy governs. The generic ADT identity, constructor
and pattern rules must compose with existing qualified nominal semantics.

Design can proceed beside ongoing Project03 implementation. Production
work consumes the specific accepted local ADT identity, type guards and
exhaustiveness inputs it needs, with no blanket prerequisite on unrelated
compiler work. Cross-module generic metadata and general callable
composition belong to Arc05.

## Discriminating local cases

S02 runs the [Arc03 inference cases](../arc03-parametric-type-contract/arc-plan.md#first-contract-to-evaluate)
through both source compilers in checked and stripped modes. Pair each
ambiguous use with a repaired use. Include nested applications, two uses
of the same zero-field singleton at different expected types, and a branch
joining Ok and Err. Check a contradictory join and invalid type arity.

S03 tests a writable box through two aliases. If a narrower box could be
widened, a write through the wider alias could invalidate the first read.
Reject that assignment using types admitted by the contract. Exercise an
actual JS payload mutation too. A successful owner and tag check can still
select the right case after that mutation. Require fresh evidence before
trusting the extracted payload or reasoning about nested coverage. Include
a validated reconstruction and a stripped-build control. Apply the
[closure rules](../artifacts/exhaustiveness-contract.md) to each fact separately.

S04 compares emitted JS for one and multiple instantiations of the same
declaration. Verify one namespace, token and set of factories per evaluated
owner, one singleton per zero-field case, distinct independently evaluated
owners, and no per-argument runtime specialization. Check strict TS consumer
behavior separately and document any limits of the declaration model.
Measure the official browser compiler budget separately from application
output. Pair the first delivered construction and matching examples with
Book Chapters 10 and 14, including a failed inference and a foreign write.

## Version history

- 2026-12-22 v0.9 — Accept all seven local criteria after independent re-entry.

- 2026-12-22 v0.8 — Hold the first pass and commission bounded correction 01.

- 2026-12-22 v0.7 — Open the cross-project acceptance review on the release pair.

- 2026-12-19 v0.3 — Coordinate PA-03 and PA-06 with the local subject evidence work.

- 2026-12-19 v0.2 — Require contextual construction, mutable-alias
  rejection, foreign revalidation and concrete erased-output checks.

- 2026-12-19 v0.1 — Identify local parametric ADT delivery as a bounded
  downstream capability following the type-system contract.
