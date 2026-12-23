---
project: project03-language-evolution
arc: arc16-local-parametric-callables
status: active
version: "0.2"
planned-release: null
---

# Local parametric callables

[C1 accepted privately](slice01-rank-one-definitions/closing-report.md)
at `4c124abf` and Book `9472482`. C2 remains queued.

The Operator authorized C1 planning and implementation after
[Project11 Arc04 acceptance](../../project11-adt-research/arc04-local-parametric-adts/closing-report.md).
Use Autonomous Mode through C1 only. Follow the
[accepted callable decision](../../project11-adt-research/arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md)
and the [delivery sequence](../artifacts/parametric-delivery.md).

| Slice | Outcome | Entry |
| --- | --- | --- |
| [S01 · C1](slice01-rank-one-definitions/slice-plan.md) | Prove local rank-one named definitions independently of calls. Instantiate direct calls afresh and constrain a stored value to one instance. | Private compiler `7afe1df8`, Book `9c769baf` |
| S02 · C2 | Transform results, sequence and fold, including skipped callbacks, effect order, explicit conversion and real macro expansion. | Accepted C1 and separate authorization |

Project11 Arc05 receives the [evidence](ledger.md). M1–3, imports,
libraries, propagation and changed runtime defaults remain separate.
No release update, push, deployment, budget change or external action.

## Assignment · December 22, 2026

Use `lang/.worktrees/p03-a16-c1` on `codex/p03-a16-c1` and paired
`.worktrees/p03-a16-c1-book` on `codex/p03-a16-c1-book`. Plans and
receipts stay in `lang/.worktrees/planning`. Separate Luna 6 High CC
contributors own native and Public because the implementations and
product tests are independent. This prevents a shared port from masking
a disagreement. The coordinator owns the common contract, teaching,
CLI builds, composition, commits and scope. A fresh Sol 6.1 High CDC
reviews both, the Book and actual output independently. Respect the
[acceptance ledger](slice01-rank-one-definitions/ledger.md). Preserve
failed runs. Review before any acceptance claim.
