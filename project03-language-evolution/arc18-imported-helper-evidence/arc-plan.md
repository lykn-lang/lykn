---
project: project03-language-evolution
arc: arc18-imported-helper-evidence
status: complete
version: "1.1"
planned-release: null
---

# M2 · Imported helper results

The Operator authorized M2 after the [M1 promotion](../arc17-parametric-module-interfaces/consumer-promotion.md).
A caller should be able to exhaustively match the result of a checked
imported helper. Establish its owner, then separately establish its
arguments and usable field facts. Preserve the distinction from a
declaration-only foreign value. See the [delivery contract](../artifacts/parametric-delivery.md)
and [Project11 closure rules](../../project11-adt-research/artifacts/exhaustiveness-contract.md).

[Subsequent authorized promotion](promotion.md) passed compiler CI and Book deployment.

## Assignment

Autonomous Mode through this arc only. Start at release c73f176c and
Book e95e09c after both hosted passes. Use codex/p03-a18-m2 under
lang/.worktrees/p03-a18-m2 and codex/p03-a18-m2-book under
.worktrees/p03-a18-m2-book. Planning stays on lang/.worktrees/planning.
The Operator selected OpenAI Luna 6 High CC and Sol 6.1 High CDC.
Separate CC contexts handle native and Public paths because their
implementations differ. A separate CDC independently reviews pinned
work. The coordinator owns integration, Git, planning and release gates.
Preserve failed attempts, at most five correction passes per assignment,
and existing human, project and release gates. No M2 publication, M3,
new ABI or standard library work. Retain the ordinary 112 KiB hard cap.

## Delivery

1. [S01](slice01-verified-helper-results/slice-plan.md) joins the
   [M1 reader and product checks](../arc17-parametric-module-interfaces/closing-report.md)
   to [local callable checking](../arc16-local-parametric-callables/closing-report.md).
   Implement one shared, decidable class of source-backed helpers on
   both paths. Require real staged use and rejection controls.
2. [S02](slice02-composition-and-teaching/slice-plan.md) composes the real package, runtime, JS and declaration controls
   with a surface example, guides and Book chapters 10, 14 and 16.
   Verify full gates and receive [PG-07](../../project11-adt-research/arc05-parametric-callables-and-modules/ledger.md)
   evidence. M3 retains the wider migration rehearsal.

[Composition ledger](ledger.md) · [Private acceptance](closing-report.md)

## Version history

- 2026-12-23 v1.1. Record promotion following separate authorization.

- 2026-12-23 v1.0. Accept the private pair after independent review and replay.

- 2026-12-23 v0.1. Open after both M1 hosted checks.
