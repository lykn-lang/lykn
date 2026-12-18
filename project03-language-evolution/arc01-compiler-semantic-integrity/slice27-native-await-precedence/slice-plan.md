---
project: project03-language-evolution
arc: arc01-compiler-semantic-integrity
slice: slice27-native-await-precedence
status: closed
version: "1.1"
planned-release: unassigned
---

# Native await expression precedence

On 2026-12-17 Duncan authorized the native await repair after the
[S14 release promotion](../../arc04-qualified-adts/slice14-generator-iterator-typed-discard/artifacts/promotion-receipt.md).
The green release base is `16b2ff53f7bb21c3d9dd1aae8e786387df022c19`.
Source lives in `.worktrees/contract-predicate-lowering` on
`codex/native-await-precedence`. Luna 6 High owns implementation
and Sol 6.1 High owns independent acceptance in Autonomous Mode.
The canonical planning worktree owns the prompt, ledger and evidence.

The [original finding](../../arc04-qualified-adts/slice14-generator-iterator-typed-discard/artifacts/generator-iterator-typed-discard-delivery.md#native-await-grouping-finding)
established successful compilation and incorrect runtime values
when await consumes a conditional. The same native writer omits
grouping at binary/logical, assignment and arrow operands, and
when member access, exponentiation or construction consumes the
awaited value. A separate async generator witness reproduces
await over yield. All six focused families were reproduced on the
green release and have exact public execution controls.

Correct the native writer's expression grouping using semantic
form roles and the existing precedence rules, preserving the
expression tree's evaluation, timing and value. Keep ordinary
await calls readable. The public compiler uses an ESTree
AwaitExpression and serves as a parity control. The earlier
[async-expression slice](../../slice15-async-expression-values/slice-plan.md)
retains its existing value-lowering contract.

[Implementation assignment](cc-prompt.md) and [ledger](ledger.md)
define the bounded endpoint. This unit closes after independent
validation of a task commit. Release publication of the repair
requires its own integration decision.

Sol 6.1 High independently accepted
`be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc`.
AP-01 through AP-03 are done. The
[closing report](closing-report.md), [verification](cdc-verification.md)
and [retrospective](cdc-retrospective.md) record the exact replays,
tests, and released scoped-let finding. The accepted commit is
published on the task branch.

The [promotion receipt](artifacts/promotion-receipt.md) records
the exact direct fast-forward to `be18fd34` on `release/0.6.x`,
the independent release gate and all six successful hosted CI jobs.
