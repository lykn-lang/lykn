# L3.3 iteration 06 · native frozen wrapper

Work from `725bccc4` in `lang/.worktrees/p03-a14-s03` on
`codex/p03-a14-s03-producer-boundaries`. Read the assigned AGENTS,
Rust and testing guidance, Lykn skill and Guides 00, 05 and 09,
[plan](slice-plan.md), [ledger](ledger.md) and [finding](artifacts/native-frozen-wrapper.md).
Luna 6 High CC owns native analysis and focused Rust regression tests.
Sol 6.1 High CDC independently verifies the exact proposed diff.

Reproduce the [witness](artifacts/witnesses/native-frozen-opaque-child.lykn).
Repair the native proof that survives an opaque effect on a selected
frozen outer value with a mutable child. Use the actual field shape and
available facts. Audit other uses of the same proof. Preserve evidence
for frozen own scalar fields, a primitive captured before mutation and
unaffected reads. Cover aliases, typed uses after mutation, ordinary
producers, and selected owners. Keep the public compiler as a control.
Check native strict analysis and checked and stripped emission, including
runtime controls. No syntax, representation, Book, promotion or unrelated
work. Coordinator owns combined gates, planning, and local commits.

No Python execution is permitted. All authored research helpers,
orchestration, validators, evidence processing, JSON and command construction
must use Lykn. No Python, Ruby, Fennel, handwritten JavaScript/Node or shell
substitutes. Shell only for direct invocation and simple filesystem lifecycle.
