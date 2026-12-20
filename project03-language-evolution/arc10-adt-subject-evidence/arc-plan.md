---
project: project03-language-evolution
arc: arc10-adt-subject-evidence
status: closed
version: "1.6"
planned-release: "0.6.x"
related: [arc01-compiler-semantic-integrity, arc04-qualified-adts, arc06-adt-modules-and-library-integration, project11-adt-research]
---

# Preserve ADT evidence through local value flow

2026-12-20. [Closed](closing-report.md) and [promoted](artifacts/promotion-receipt.md)
to `release/0.6.x` and Book `main`. The operator separately authorized
promotion and publication after private verification.

A reader names a freshly constructed value, passes it through a local alias,
and matches it in an expression. The compiler should still identify the
family and report a missing case just as it does for the constructor in
place. A successful Alpha run must never conceal the missing Beta arm.

The [observed difference](../../project11-adt-research/arc03-parametric-type-contract/slice01-current-types-and-consumer-witnesses/artifacts/selected-case-control.md)
and [Slice 25's explicit deferral](../arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/slice-plan.md#one-delivery-two-ordered-gates)
are the starting point. [Project11's coverage contract](../../project11-adt-research/artifacts/exhaustiveness-contract.md)
governs the target. Preserve the current direct-root compatibility check
for unproved subjects and S26's separate direct-parameter fallback rule.
Keep the runtime defensive throw.

## Delivery order

The [S01 investigation](slice01-evidence-model-and-census/closing-report.md)
found [D-2612-QLTM](slice01-evidence-model-and-census/artifacts/statement-let.md).
The [S01a repair](slice01a-statement-let-dispatch/closing-report.md) restores
correct dispatch on the private pair. S02 checked the four original
qualified occurrences and the new Book occurrence on that repair. S06
repeated the migration census on the complete implementation.

| Slice | Reader-visible result and dependency | Paired Book proof |
| --- | --- | --- |
| [01 Evidence model and census](slice01-evidence-model-and-census/slice-plan.md) | Reproduce the gap, inventory retained matches, freeze the first safe rule and identify actual migration risks on the release. | Audit §§10.5–10.8 and bindings. Preserve paired runnable examples and specify future edits. No teaching ahead of behavior. |
| [01a Qualified statement let](slice01a-statement-let-dispatch/slice-plan.md) | Fix D-2612-QLTM and repeat S01 before S02. | Demonstrate actual arm and payload selection inside a scoped statement. |
| [02 Immutable local bindings](slice02-immutable-local-bindings/slice-plan.md) | Carry a known local fielded constructor's owner through simple immutable bind, sequential grouped bind, scoped let and transitive aliases. Recheck the migration delta before enforcement. Requires S01 and S01a. | Name the same value and then alias it. Compare a complete and missing-case match in a call, return and initializer in §§10.6–7 and the binding lesson. |
| [03 Qualified singletons](slice03-qualified-singletons/slice-plan.md) | Establish identity and stability of zero-field qualified values, direct and through S02. Keep legacy products out unless separately proved. | Match a local empty case, cover all siblings and explain the difference between a case and a zero-argument call in §§10.2, 10.7. |
| [04 Same-owner joins](slice04-same-owner-joins/slice-plan.md) | Carry facts across if/cond only when all reachable normal outputs prove one owner. Model effects, abrupt exits and scope. Requires S02–03. | Show two branches producing different cases, then one foreign branch in the conditional and match chapters. |
| [04a Mutation value emission](slice04a-mutation-value-emission/slice-plan.md) | Repair D-2612-MVAL in all four single mutation forms before S05 resumes. | Chapter 13, executable values and ordering. |
| [05 Mutation and escape](slice05-mutation-and-escape/slice-plan.md) | Specify and implement sound invalidation for mutable bindings, calls, escaping values and revalidation. Earlier slices must already be safe by declining unsupported flows. | Pair a foreign payload write with a later check in Chapters 10 and 14. Show checked/stripped differences. |
| [06 Public parity and composition](slice06-public-parity/slice-plan.md) | Implement and compare coverage on actual strict Public source, staged packages, browser and native macro/embedded delivery. Require S02–05 evidence. | Reconcile §§10.7, 16.6 and 33.4–6, diagnostics and route limits using identical examples, rendered editions and an actual browser consumer. |

Each increment has a fresh scope, assignment, ledger, counterexamples,
migration delta, independent acceptance and retrospective. Each behavior
change includes readable paired Book and applicable guide updates, executed
examples and rendered HTML/EPUB. Recheck drifts on the integrated pair before
promotion. Use real consumer build/dist, relevant test suites, `make check`
and the existing pinned 90 KiB browser budget at composition. Never silently
change warning categories or insert a catch-all to make a corpus pass.

## Boundaries with Project11

Track owner membership, discriminant stability, payload facts and static
instantiation separately. Each binding is identified lexically. An owner
namespace alias and a value alias have different proofs. Cover the full
declared family regardless of the observed constructor. Unsupported flow
loses the affected fact. Patterns, copied tags, annotation spelling and
removable assertions cannot establish membership. Reuse the existing
analysis and invalidation boundaries. Do not add a second type checker.

The [parametric contract](../../project11-adt-research/arc03-parametric-type-contract/arc-plan.md)
can advance concurrently. Its S02–04 specify substitution, callback,
join and evidence rules. Arc10 owns the nonparametric value flow.
Project11 PA-03/06 tests generic payloads and invariant writes against it.
Project03 Arc06 LI-01 and Project11 PG-07 own trusted imported helper
results. No typed import, generic syntax, library, general open-JS policy,
legacy layout change or S13 optimization is assumed here.

## Operational scope

2026-12-19. The operator approved the six-slice arc and autonomous continuation
after setup. OpenAI Sol 6.1 High coordinates and independently verifies.
OpenAI Luna 6 High executes. The primary arbiter owns canonical planning,
architecture and integration. Use separate task branches for implementation.
No Python. Keep unrelated work, publication, release integration and pushes
outside this authority. Pause for serious issues, material new policy,
unsafe migration or unresolved evidence. No automatic waiver at a gate.
[Composition ledger](ledger.md) tracks the whole result.

## Version history

- 2026-12-20 v1.6 — Record compiler CI, the published Book and the scoped planning close.

- 2026-12-20 v1.5 — Close private composition through S06, including the S04a mutation repair, paired Book and embedded delivery.

- 2026-12-20 v1.4 — Insert S04a after S05 exposed a native emission defect. The operator authorized the repair and continuation through S06.

- 2026-12-19 v1.3 — Close the private dispatch prerequisite and record the paired census.

- 2026-12-19 v1.2 — Insert approved dispatch repair before S02.

- 2026-12-19 v1.1 — Record the S01 dispatch finding and S02 stop.

- 2026-12-19 v1.0 — Open the dedicated home for the deferred subject proof.
