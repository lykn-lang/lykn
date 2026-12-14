---
project: project03-language-evolution
arc: arc07-scoped-let
slice: slice02-source-guidance
status: closed
planned-release: unassigned
depends-on: [slice01-surface-compiler]
---

# Repository binding guidance and examples

The 2026-12-14 Operator request includes all 17 newly released Project 10
examples. The former compiler base preceded those examples. Compose
the five accepted compiler commits from `b04652364e570cc1ca846c5f52fccae36e24caf6`
onto the dedicated local `codex/scoped-let-release` branch based on
`fede5999b6b40bc4e35637e7edf95ae759445345`. This baseline contains
Project 10 pin `7c61da5c94f96a2a4323e43602ffdaa422357e1f` and
subsequent release changes. Preserve the accepted compiler branch and
normal release code. Isolate compiler composition from editorial changes.
Resolve integration conflicts by retaining both baseline and feature
semantics, with real compatibility probes. An unresolved semantic
conflict is a stop condition.

Use the [design teaching policy](../artifacts/scoped-let-design.md#teaching-policy)
throughout tracked examples, documentation, README entry points and the
Lykn skill. Scope local related bindings, respect explicit effects and
intentional wider scope, preserve stdout and inputs, and explain retained
runs. Audit the 17 Project 10 sources one by one. Current lesson changes
get their own source revision. The assigned historical #10 layout pins
continue to identify the accepted historical bytes.

Run the real full repository gate after composition, run changed examples
with exact observable behavior controls against release baseline, and
check applicable documentation fences. Independent review consumes the
exact candidate, and CDC owns acceptance and retrospective. Continue to
[Slice 03](../slice03-book-guidance/slice-plan.md).

## Closure

The source branch is independently accepted at
`fe14d206619a58aa95d6a9949b249f931be1ae5d`. The
[ledger](ledger.md) and [verification](cdc-verification.md) cover the
release overlap, auditable example behavior, retained historical
goldens and the complete exact-commit gate. The Book consumed
this compiler tree in [Slice 03](../slice03-book-guidance/slice-plan.md).
