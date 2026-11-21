# CC assignment — public catch grammar parity

Follow [the slice plan](slice-plan.md), [acceptance ledger](ledger.md) and
[S08 baseline](../artifacts/s08-readiness.md). Use the existing dedicated
source worktree
`/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`,
`codex/qualified-adt-core`, opening commit
`698a6ecea1319e94df70a8cf22434384bf113992`, tree
`bf6ef6419e35a4deb4a0c3c6bfa3d9d95d33c929`. Work in Autonomous Mode.
Read source AGENTS.md, Lykn guidance, and JavaScript/Deno guidance. No Python
execution is authorized. Use Lykn for authored helper, script, harness and
evidence logic and retain repository-native Deno product regression tests.
Existing Cargo, Deno, Make and direct shell commands apply.

Extract [the baseline archive](../artifacts/s08-baseline.tar.gz) into owned
scratch. Reproduce the three known public failures from actual native JSON
(`native-catch-array-rest-control.json`, `native-root-rest-default.json`,
`native-root-rest-shorthand.json`) and collision-free Source. Keep the opposing
explicit, default and shorthand spread controls. Record actual commands,
exit statuses, expected stdout and stderr before and after. Reproduce native
inputs at the opening pin or verify their byte identity with fresh native JSON
emission. Reuse the baseline Lykn runner and the existing public test helpers.

Trace `try`, `array`, `object`, `spread`, `rest`, and `default` in
`packages/lang/compiler.js` and compare native writer call sites. Scope an
internal catch binder role to the writer-owned legacy array elements, object
property values and spread operands. Object keys and default RHS retain
ordinary expression dispatch. In a catch binder, a structural rest operand and
the default left side use the existing ordinary pattern writer. Preserve
legacy object pairs, computed keys, shorthand, raw catch scalar handling,
arity diagnostics, expression and ordinary pattern entrances. Prefer a private
mode and reuse existing dispatch. Keep legacy form selection stable; the
`catch-bound-callee.lykn` baseline still prints `[ 7 ]` in both compilers.
Avoid changing native implementation or allocating exact Source names here.
If the ordinary branch exposes a Source discard mismatch, prove it at that
branch and reuse the established discard lowerer there. Report any issue
outside the agreed contract to root with a minimal opposing replay.

Add targeted regression coverage to the existing test structure and synchronize
canonical/embedded paths using the repository convention. Supply actual
canonical Source, fragment, public kernel JSON, browser IIFE, and cold XDG
standalone materialized checks, including same-process recovery. Use the
existing offline runner and warmed dependency cache, and record any dependency
or browser build boundary accurately. Workspace-generated helpers are Lykn;
existing native Deno product tests use their normal language.

Run the focused tests, `make check` including fresh artifacts and the cold M6
materialization, `make check-cited-paths`, and `make bundle-size-check`.
Use unique scratch and XDG dirs, avoid concurrent writes to build devices,
and verify child status and the reported test population. Review exact source
and mirror scope, then commit only the named touched source paths with both
usual Co-authored-by trailers. Preserve failed attempts. Return exact commit,
tree, paths, evidence location, commands/status and whether source/build
sessions are terminal. The CC may attest proposed evidence. Root owns planning
files, source integration and disposition; separate CDC verifies from the
immutable candidate.
