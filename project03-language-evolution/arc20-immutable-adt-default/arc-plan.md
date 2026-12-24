---
project: project03-language-evolution
arc: arc20-immutable-adt-default
status: complete
version: "1.0"
planned-release: null
---

# Immutable ADT cases by default

## Assignment · 2026-12-23

Duncan authorized the [M3 promotion](../arc19-module-compatibility/promotion.md)
and, after both green hosted checks, activating the
[IM-05 contract](../../project11-adt-research/arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/representation-decision.md)
and rebuilding current libraries together. This is the explicit migration.
Keep the [current graph clarification](../artifacts/parametric-delivery.md).
No 0.5 package support, registration, publication, new release, broader
propagation, R1 or R2. No push of the new implementation in this assignment.

An ordinary constructor returns a finished, shallowly frozen case.
Protect every own slot including the tag, preserve hidden ownership,
singleton identity, checked and stripped behaviour and shared nested
objects. Bare constructor syntax must not silently re-enable mutation.
Keep foreign data and ordinary objects under their owners' control.
Keep the source distinction between flat and nominal identities and
the existing explicit producer controls. Never upgrade imported facts
on sight. Producers, export symbols, declarations and verification
must agree. Do not infer that a referenced object is immutable.
Preserve rejection of unsupported and stale inputs.

## Preflight

Use lang/.worktrees/p03-a20-immutable on codex/p03-a20-immutable at
`9640eba2` and .worktrees/p03-a20-immutable-book on
codex/p03-a20-immutable-book at `4befccc`. Keep planning separate at
lang/.worktrees/planning. Start clean. Coordinator owns Git, shared build
outputs, project reception and integration. Duncan requested Autonomous
Mode through this arc. OpenAI Luna 6 High CC handles implementation.
Use separate CC contexts for native Rust and Public JS because the
compilers have disjoint code, test and build paths. OpenAI Sol 6.1
High CDC independently verifies the combined work. Each correction
retains failures and the five-pass limit. Re-fetch before commits,
rebase or fast-forward only. No other branches or working copies changed.

Read both AGENTS.md files, collaboration-framework 3.2.0 with project
management, work-verification 2.8.0, agent-coordination 2.0.1, testing
1.3.0, rust-guidelines 2.0.0, javascript-deno-guidelines 1.0.0 and
the pinned Lykn skill and guides. Use installed Deno 2.9.6, the pinned
Deno 2.7.7 for DD-37, the existing esbuild and the 112 KiB hard cap.

## Delivery

1. [Construction and imports](slice01-construction-and-imports/slice-plan.md).
2. [Library rebuild and teaching](slice02-rebuild-and-teaching/slice-plan.md).

Use the [acceptance ledger](ledger.md). Preserve all earlier evidence.
