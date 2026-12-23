# Implement local higher-order calls

Read [plan](slice-plan.md), linked contracts, [ledger](ledger.md),
the source worktree AGENTS and relevant skills. Use the assigned private
worktree. Start with the four exact helper declarations in the contract
and the annotated pipeline. Use current Lykn syntax for any migrated
forms. Preserve before/after evidence. No hard-coded owner, case, helper
or binding names. Check rigid function bodies even unused. Infer direct
typed fn and named generic arguments monomorphically. Check all normal
exits and callback arguments exactly, including callbacks skipped at
runtime. Preserve effect order, invalidation, erasure and prior controls.
Keep unsupported operations fail-closed and report actual limits.

Native CC owns Rust and its tests under crates except embedded. Use
a separate cargo target. Public CC owns canonical packages/lang,
embedded JS mirror and JS product tests. Use an isolated source import
map. No shared build, staging or Git writes by contributors. Return
focused commands, evidence and remaining issues. Sol CDC independently
checks both, including renamed controls, direct and threaded runtime,
invalid skipped callback, mutation and erasure. Coordinator owns
documentation, final package staging, full gates and scoped commits.

Use only Lykn for authored tooling, validators, scripts, orchestration
and JSON processing. No Python, Ruby, Fennel, handwritten JS helpers or
shell scripting. Direct commands and filesystem lifecycle are fine.
Compiler source and normal product tests retain their own languages.
