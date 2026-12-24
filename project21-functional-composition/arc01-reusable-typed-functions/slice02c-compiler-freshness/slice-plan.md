# S02c · Keep the CLI compiler current across development builds

Status closed · Project21 Arc01 · 0.6.x candidate · D-2612-EMCF

[Arc](../arc-plan.md) · [Reproduction](../artifacts/embedded-compiler-freshness.md)
· [Acceptance](ledger.md) · [CC assignment](cc-prompt.md)

Duncan raised recurring stale-compiler failures and wants rapid release
integration. This slice starts independently from c69dbae3, so the fix
can precede browser size or local callback work. Sole source home is
lang/.worktrees/p21-compiler-freshness on codex/p21-compiler-freshness.
No edits in other source worktrees. The separate callback task must
refresh against any accepted release update before promotion.

1. Keep packages/lang as the authoring tree. Compare relative paths and
   bytes before using the tracked crate copy. Provide a simple explicit
   refresh. Keep direct Cargo builds and standalone packages working.
2. Give each distinct embedded compiler a deterministic cache directory.
   Two 0.6.0 CLIs must run side by side without rewriting one another.
   Preserve cold extraction locking and recovery for damaged files.
3. Verify drift, rebuilds, repeated and concurrent use, package delivery
   and representative macros. Record any cost and remaining limits.
   Defer general cleanup policy and new CLI flags.

Lead owns Git, full checks, cross-build and archive verification.
Sol 6.1 High CDC manages Luna 6 High CC and independently reviews.
Retain first failures, exact evidence and retrospective in this slice.
Any release integration has a separate fresh-tip gate.

CDC closed all five rows on source commit
`9c69bcb9c775ab3b31710f8b7b5aeb2d65682799` after independent focused review,
lead full/citation gates and cross-build/package reconciliation. See
[verification](cdc-verification.md) and [closing report](closing-report.md).
Lead retains integration and publication ownership.
