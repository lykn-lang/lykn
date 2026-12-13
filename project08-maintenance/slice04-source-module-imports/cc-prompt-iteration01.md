# Deliver #11 source-module imports, iteration 01

Project 08, Slice04. This assignment is `cc-prompt-iteration01.md`, following
[cc-prompt.md](cc-prompt.md). Read the current [slice plan](slice-plan.md),
[ledger](ledger.md), repository AGENTS, Lykn source guidance and applicable
Rust and testing guidance. Continue as the selected Luna 6/high implementer
on the dedicated source branch `codex/lykn-11-source-module-imports`. Return
the exact candidate and evidence to CDC and the independent Luna 6/high
reviewer. Start at clean source
`20a2dabf1e30f4a7da2b99c9bba72409b6979268`, which includes the initial
implementation `d3d6eaee4993acc009558608e083bdad312c677c` and lint fixes.

For authored Lykn fixtures, read `docs/guides/09-anti-patterns.md`,
`01-core-idioms.md`, `10-project-structure.md`, and `16-testing.md` in
the source worktree. Use surface forms by default, and use kernel only
for a kernel-specific witness. Use the established Rust integration harness
for CLI orchestration and the real Deno runtime for built output, following
the distinction in `12-deno/12-02-testing.md`. Keep generated output under
target. The safe cycle fixture proves compatibility of the compiler's ESM
output for existing source; the normal project convention remains acyclic.

## Resolve the outstanding ledger rows

- **SI-01 and SI-03.** Independent review reproduced a cross-member
  bypass at d3d6eaee. With declared workspace members `./packages/parent`
  and `./packages/parent/child`, a parent entry importing
  `./child/b.lykn` builds successfully and generates duplicate child
  output under parent. The real witness is
  `/private/tmp/lykn-11-review-nested-member` and its `build.log`.
  Canonical containment under the parent directory is insufficient when
  a more specific declared workspace member owns the file. Reuse
  workspace membership data to resolve actual ownership in build and
  dist. Reject direct and symlinked cross-member source edges explicitly.
  An ordinary nested source directory within one member must still work.
  Preserve working nested member projects and make workspace run select
  the actual owning member. In a real clean nested fixture with independent
  valid entrypoints, verify both build/stage separately and that child
  Lykn output is not duplicated into parent. Verify the rejected edge
  through build, run and dist with no success from warm generated files.
  Keep external and pre-existing handwritten JavaScript behavior.
- **SI-04.** The real full gate at 20a2dabf passed build, lint and syntax,
  then the live `plugins_project` integration harness failed in five
  tests because its setup exports `exit-17.lykn` and `exit-17.lyk`
  from the same member. These fixture files intentionally share source
  bytes to check distinct suffix entrypoints, but also share the output
  stem. Keep the approved explicit collision diagnostic. Give the
  fixture's kernel input its own distinct stem and update the equivalent
  kernel export references, carrying forward the test assertions and
  all provider behavior. Keep this fixture correction scoped to the
  collision exposed by the change.
- **SI-02 and prior SI-03 evidence.** Preserve the unchanged original
  issue source, real fresh Deno consumer, static and dynamic operand
  context, `.js` compatibility and baseline-warm recovery. Re-run the
  focused source module tests, real `plugins_project` integration,
  writer auto-trait test as applicable, `git diff --check` and full
  `make check` at the exact candidate. Document any unrelated failed
  or unrun gate with its evidence.

Legacy staging of unreferenced removed modules was reproduced on both the
baseline and first candidate. General orphan-output pruning is a separate
Project 08 finding. This iteration handles declared-member ownership and
the existing collision test fixture. It adds no Project 09 package
feature, unrelated config changes, new dependencies or behavior for
general stale artifacts.

Use the real Rust 1.97.0 and Deno 2.9.6 toolchain and existing tests. Use
surface Lykn for authored research helpers, orchestration, validation,
evidence-processing, JSON and command construction; native shell/CLI is
for direct invocation and filesystem lifecycle. No Python execution
or fake harnesses. Keep products out of source paths. Commit only the
scoped files with the repository trailers, using existing Git identity.
Do not push, merge, release, close the issue or edit planning from the
source worktree. Return the new SHA/tree, exact check results and updated
SI-01 through SI-04 closing walk against both assignments.
