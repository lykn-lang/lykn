# Deliver #11 source-module imports, iteration 02

Project 08, Slice04. Current assignment is `cc-prompt-iteration02.md`,
following [iteration 01](cc-prompt-iteration01.md) and the
[initial handoff](cc-prompt.md). Read the sibling plan and SI ledger,
the source AGENTS, and the Lykn and Rust guidance named by iteration 01.
Continue as the selected Luna 6/high CC on the dedicated
`codex/lykn-11-source-module-imports` source branch. Start at
`dce44d8bafcf68b5094cca93ca627723dc4d5674`. Return evidence to CDC and
the independent Luna 6/high reviewer.

## Resolve SI-03 and finish SI-04

Independent review confirmed a genuine remaining nested-member duplicate
in the macro package's warm staging path. A real old build creates
`target/lykn/build/parent-macros/child/b.js`. On the same warm workspace,
`lykn dist` at dce44d8b stages an old `parent-macros/child/b.js` and
its declaration. Review witness and logs are in
`/private/tmp/lykn-11-review-macro-warm`. The build-copy function applies
source-root canonical-prefix checks to generated paths. Those roots
cannot match.

Filter macro generated copy candidates using their paths relative to the
build member and the declared nested members' relative roots. Preserve
native macro source and regular generated output that belong to the
actual parent. The parent can stage its own macro sources and stub, and
the child stages its own separately. Keep the existing source-relative
macro handling. Add a real Rust CLI regression that reproduces the warm
layout and stages immediately, without an intervening current build
cleaning up. Use the actual older CLI or actual generated source/build
fixtures, not a replacement CLI or substitute staging behavior.

The real runtime and tooling member paths, nested run location,
cross-member source errors, original two-file case, and the repaired
plugin fixture remain accepted evidence subject to affected rechecks.
Retain the unrelated orphan-output finding as an explicit Project 08
follow-up. Apply the full ordinary `make check` to the final commit in a
private Git checkout with a space-free path, using the pinned tools.
If an existing gate fails there too, reproduce with the exact comparison
source before disposition. Retain the earlier gate outcomes and results
for every affected regression.

Use surface Lykn for authored research helpers, orchestration,
validation, evidence-processing, JSON and command construction.
Use native shell/CLI for direct invocations and filesystem lifecycle.
No Python execution or fake harnesses. Keep products out of source
paths. Make a scoped local source commit with the repository trailers
and existing identity. No release merge, push, publication, remote
CI trigger, issue closure or edits to the planning worktree.
Return exact SHA/tree and the SI-01 to SI-04 closing walk.
