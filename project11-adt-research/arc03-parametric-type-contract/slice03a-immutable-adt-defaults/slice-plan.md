---
project: project11-adt-research
arc: arc03-parametric-type-contract
slice: slice03a-immutable-adt-defaults
status: closed
version: "1.2"
planned-release: null
---

# Should Lykn cases be immutable by default?

2026-12-20 v1.2. [Decision accepted](artifacts/representation-decision.md)
after [research](closing-report.md) and [Book evidence](artifacts/book-receipt.md).
S04 may now design the transition.

## Original research assignment

2026-12-20. Under the [accepted callable rules](../slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md)
investigate whether changing a case field should require constructing a
new case. Preserve the current ABI throughout this research. No decision
to enable freezing, infer purity or change variance. S04 waits for review.

Autonomous Mode per operator. Sol 6.1/high CDC independently verifies
and records a retrospective. Luna 6/high CC investigates compatibility
and trade-offs under [this assignment](cc-prompt.md). Arbiter owns the
Book, real controls and canonical integration in lang's planning worktree.
Use release/0.6.x at `c2fdff16`, Book `codex/p11-parametric-types-book`
at `21528e6` plus the scoped draft delta. Keep commits local. No compiler
changes, network publication, merges, new dependencies or Python.

Follow the [ledger](ledger.md). Compare real current instances with the
same values explicitly frozen by an application. This tests a semantic
boundary, never the code size or throughput of a proposed emitter.
Review mutable JS interop, identity, descriptors, nested mutation,
replacement via constructors, stripped/checked behavior, typing and
installed consumers. Include a bounded migration search and honest
limitations. Carry the callable examples into the Book with execution
and both render checks. Escalate material contradictions to the operator.
