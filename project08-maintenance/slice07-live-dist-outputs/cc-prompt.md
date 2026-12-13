# Fix staging of orphaned warm outputs

Implement Project08 Slice07, [plan](slice-plan.md) and [ledger](ledger.md).
Use the existing managed Lykn task worktree, branch
`codex/lykn-live-dist-outputs`, base
`f0504067475ba9772b7a861082e1bab8774624e3`. Read source AGENTS,
Rust and testing guidance, and Lykn's anti-patterns, core idioms,
project structure and testing guides as relevant. Use Rust 1.97.0 and the
real Deno 2.9.6 already used by the issue #11 gate. CDC owns planning and
external actions. Source edits are yours. Report the exact local commit
and an LD-01 to LD-03 close walk to CDC and independent review.

The real baseline CLI reproduced the bug in
`/private/tmp/lykn-orphan-baseline.mmuYnm8a`. It built a live entry and
`nested/removed.lykn`, then staged stale JS and a regenerated declaration
after removal. `stage_runtime` calls `copy_js_files` with an output
filter only for plugins. Macro staging copies from a prior build, also
requiring a current source filter beyond its existing nested-member
check. Inspect production source and use the existing package traversal
and output rules. Keep filtering separate from plugin validation where
runtime and macro semantics differ.

- Reconcile what goes into dist with current owned Lykn and handwritten
  JS sources. A removed unreferenced source's warm JS and generated
  declaration must be absent even when `dist` immediately follows source
  deletion. Keep the valid live package consumable. Apply the same stage
  contract to tooling and warm macro routes, preserve nested ownership,
  and prove parent-owned macro bodies still stage.
- Preserve existing plugin assets and exports, compile-time macro
  behavior and regular authored exports. Keep normal written export
  metadata and byte rewrite semantics. If the same output moves from a
  Lykn source to an authored JS file, current source bytes must win
  even when the build cache has a newer timestamp. Avoid broad validation
  changes and avoid deleting historical or explicit build-cache output.
- Use focused real CLI regressions to prove failure on the released merge
  and success on the final candidate. Keep the cases local and use actual
  package builds, no hand-authored generated files or fake harnesses.
  Run the existing real package-kind and plugin routes. Run full
  `make check` on the final committed source from a space-free checkout,
  for which CDC can refresh the cached exact verification checkout.
  Describe the dist rule in the CLI guide alongside package behavior.

Use surface Lykn for authored research helpers, orchestration, validation,
evidence processing, JSON and command construction. Native shell or CLI
is for direct invocation and simple filesystem lifecycle. No Python
execution. Keep generated output ignored. Use the required contiguous
Git trailers and the existing Git identity. Commit only the intended
source, tests and docs locally. Release and planning publication are
outside this assignment.
