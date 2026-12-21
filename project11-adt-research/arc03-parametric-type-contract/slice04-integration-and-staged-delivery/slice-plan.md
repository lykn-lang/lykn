---
project: project11-adt-research
arc: arc03-parametric-type-contract
slice: slice04-integration-and-staged-delivery
status: closed
version: "1.2"
planned-release: null
---

# How separately compiled programs keep their promises

2026-12-20 v1.2. Duncan accepted the [integration design](closing-report.md).
Only the two L0 correctness fixes and paired Book work are open for implementation.

2026-12-20 v1.1. [Integration proposal](closing-report.md) and
[independent assessment](cdc-verification.md) ready for operator review.
The original assignment follows.

2026-12-20. Autonomous Mode. Integrate PT-04 against the
[accepted producer decision](../slice03a-immutable-adt-defaults/artifacts/representation-decision.md),
[type syntax](../slice02-type-constructors-and-parameters/artifacts/syntax-decision.md)
and [callable contract](../slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md).
Use release c2fdff16 and private Book bcd896d as the comparison.

1. Trace actual module identity, metadata, runtime, declaration and
   exhaustiveness paths. Keep unimplemented requirements explicit.
2. Propose the interface revision and producer transition. Identify
   the precise conditions that justify trusting an imported helper.
3. Fix expected outcomes before implementation. Include mixed producers,
   dynamic boundaries, mutation, erasure, both compilers and real clients.
4. Route each proof to a distinct Project03 scope. Cross-link PA, PG,
   RP and LI criteria, ordered dependencies, publication and Book gates.
5. Sol 6.1/high CDC independently checks Luna 6/high CC's design and
   arbiter's integration. Return the [ledger](ledger.md), remaining
   choices and private Book companion for operator review.

Do not implement either compiler, activate a default, publish, or begin
the receiving arcs. Stop on conflicts with accepted language decisions.
No Python. Research tooling only in Lykn. No simulated substrates.
