# S01 · Stable callback forwarding

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

2026-12-26. [Verified on ac262de0](closing-report.md) on the task branch.

Isolate D-2612-KFWD using the existing archived scalar and ADT controls.
Preserve evaluation order and kill unsafe evidence. Compare both compilers.
Keep the implementation independent of operator names and package names.
Lead owns integration gates, scope, planning and Git. CDC independently
checks the code and behaviour. Preserve failures, commands and evidence
without changing S01 research snapshots in Project21.

### Correction 01 · 2026-12-26

The initial prototype restored the two positive cases but used a
module-wide write scan. [Correction 01](cc-prompt-iteration01.md)
narrows preservation to the exact callable parameter of the current
rigid function. A separate assignment grammar cannot reliably distinguish
shadowing or all writes. Require a compatible negative control so an
unrelated mismatch cannot discharge SF-02. Retain all initial test attempts.
