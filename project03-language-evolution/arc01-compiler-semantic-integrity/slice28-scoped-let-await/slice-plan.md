---
project: project03-language-evolution
arc: arc01-compiler-semantic-integrity
slice: slice28-scoped-let-await
status: closed
version: "1.4"
planned-release: unassigned
---

# Scoped let and await completion

Duncan authorized the scoped-let await repair after the
[S27 promotion](../slice27-native-await-precedence/artifacts/promotion-receipt.md).
The green release base is `be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc`,
tree `c3d547aafc7a23353cb1738ec787a71382dd5823`.
The task branch is `codex/scoped-let-await` in
`.worktrees/contract-predicate-lowering`. Luna 6 High implements
and Sol 6.1 High independently reviews in Autonomous Mode.
The canonical planning worktree owns the records.

The scoped-let [surface contract](../../arc07-scoped-let/artifacts/scoped-let-design.md)
already specifies lexical sequential initialization and normal
body statement/value/return behavior. The original S27 discovery
was an await inside a statement scoped-let that public Source
and browser lowered into a synchronous IIFE. Reproduction on the
green release adds six related failing families: awaited
initializer in nested expression, promise-tail identity,
nested statement, early return, typed return tail, and a
destructuring default. Native also fails the genuine value
shapes because its outer scoped-let IIFE is synchronous. Public
incorrectly treats a source scoped-let tail as a kernel
declaration for typed returns. The deferred async callback
control already passes.

Restore statement and value roles using existing direct result
regions and established boxed async value completion. Preserve
the original caller/loop/control target where the form is a
statement or directly consumed. An explicit await in the
current region suspends that region; a nested async callable
alone creates no suspension. Preserve Promise identity for a
Promise-valued final expression following an earlier await.

The [assignment](cc-prompt.md) and [ledger](ledger.md) define
the bounded compiler repair and validation. Prior Arc07
contract and evidence remain authoritative. The endpoint is
an independently accepted task commit, with release integration
a separate decision.

Before the first candidate pin, the independent baseline
reproduced a native statement-role validator failure in valid
scoped-let guard and loop bodies. The
[iteration01 assignment](cc-prompt-iteration01.md) adds the
bounded classifier correction to LA-01. The original prompt
and focused producer evidence remain preserved.

The independent raw-kernel typed-tail negative exposed public
emission of a declaration in a value slot on the released
baseline. [Iteration02](cc-prompt-iteration02.md) corrects this
other half of the scoped-let statement/value distinction.
The earlier candidate and canonical observations retain their
original pin.

Sol 6.1 High independently accepted
`4be6c3ee307d674281461b81df7915fa13f943fc`.
LA-01 through LA-03 are done. The
[closing report](closing-report.md), [verification](cdc-verification.md)
and [retrospective](cdc-retrospective.md) retain the 343 exact
executions, seven negative diagnostics and both cold gates.
The accepted final task tip is published on its task branch.

Duncan authorized release integration on 2026-12-18. Both accepted
patches rebased cleanly onto the latest release base `89b1ad72`.
Sol 6.1 High independently accepted the exact integrated
commit `44630d6c`, including the additional qualified ADT and
scoped-let composition replay. GitHub CI passed all six jobs.
The [promotion receipt](artifacts/promotion-receipt.md) records
the published release and retained validation evidence.
