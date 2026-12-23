# Correction 01 · preserve declaration identity when owners go unused

Read [the assignment](arc-plan.md) and [acceptance criteria](ledger.md).
Use `lang/.worktrees/p11-a04-unused` only for source. Start at
`64b8b2e8`, branch `codex/p11-a04-unused`. Check AGENTS and the
JavaScript/Deno and testing skills. No Git writes by contributors.
Do not change release, Book, supported syntax, ABI or budget.

Reproduce both unused declarations, then execute the generated module.

```lykn
(type (One T) (Value :T x))
(type (Two T) (Value :T y))
(console:log "ok")
```

Fix the common cause on strict Public and browser paths. Preserve native
ordinary erasure, frozen selection, legacy ADTs, qualified constructor
and singleton identity and existing invalid declaration diagnostics.
Test neither, one and both owners used, shared names and an unrelated
top-level binding with the case name. Verify actual execution. Ensure
the canonical and tracked embedded sources agree. Use staged focused
tests. CC records changes and failures. The coordinator owns full
validation, dist and size. CDC independently replays and checks scope,
then revisits affected PA rows. Evidence under `artifacts/acceptance`.

Use Lykn exclusively for authored helper, script, orchestration, validator,
evidence-processing, JSON and command-construction logic. No Python
execution or parity exception. No Ruby, Fennel, handwritten JS/Node,
shell helpers or other substitutes. Direct shell/CLI invocations and
simple filesystem lifecycle only. Repository compiler source and its
normal product tests remain in their own languages.
