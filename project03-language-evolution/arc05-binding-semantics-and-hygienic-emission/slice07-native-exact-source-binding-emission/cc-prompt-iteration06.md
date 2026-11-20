# S07 operator-authorized catch spread correction

Duncan authorized one additional pass on 2026-11-20 after the
[spread, default and shorthand double-check](artifacts/cdc/correction05.md#root-pre-correction-double-check).
This pass covers the catch `spread` operand role alone. The existing
Autonomous Mode arrangement uses Luna 6 High for implementation and Sol
6.2 High for independent verification. Start at clean
`c6baa9899a3ab42670223de0854a1155b2b64dbf`, tree
`43f9e4a1120e7f7c019a87ab3252a10be9bad132`, on
`codex/qualified-adt-core` in the existing
`contract-predicate-lowering` worktree. Preserve the hold, prior attempts
and release state. The authorization covers this pass only.

## Intake and source boundary

Read this issued prompt, the slice plan and ledger, the correction05
independent report and exact fixtures, task `AGENTS.md`, the relevant
writer/lowering code, and the Rust/testing guidance in the existing
manifest. Return a compact readback and evidence receipt. Use Lykn for
authored helper logic. Direct shell/Git operations and named Rust
product tests remain in scope.

In the native writer, `emit_try` invokes `emit_expr` on the historical
catch binder. `emit_array` and `emit_spread` use `emit_expr` on the
spread operand. `emit_rest_pattern` invokes `emit_pattern` on its
operand. `lower_legacy_catch_binding` already makes that distinction.
The current planner groups both heads in
`collect_catch_pattern_defs` and `visit_catch_pattern_defaults`.

In `crates/lykn-lang/src/emitter/runtime_names.rs`, make the
consumed child of a legacy catch `spread` recurse through the
legacy catch role in both definition collection and default/executable
visitation. Preserve the existing path through child slot 1 and the
writer's first-operand cardinality. This child must retain the legacy
shorthand rewrite mode, without registration as an ordinary pattern
root. Keep `rest` and nested ordinary `default`/`alias` pivots in
their current ordinary pattern mode. Leave the writer, canonical
lowering, ordinary declaration patterns, public backend and schemas
alone. Restrict product edits to this planner file and one targeted
regression in the existing `generated_name_hygiene.rs` suite.

## Proof and transfer

Use actual native CLI compilation and offline Deno execution, with
terminal status, exact stdout and source fixture identity. The
[original pair](artifacts/cdc/correction05-fixtures/) is
`catch-array-spread.lykn` and `catch-array-rest-control.lykn`;
both must print `100 8\n`. The four `root-{spread,rest}-{default,shorthand}`
fixtures exercise the other two pairs. Each default case must print
`100 41\n`; each shorthand case must print `100 8\n`. Require
successful compilation and execution for all six, and preserve unchanged
plain/rest/catch controls. Retain the observed held outputs and the
reason these fixtures are discriminating. Run the focused CLI suite,
affected planner and discard suites, rustfmt and the scoped diff check.

Commit exact paths with `git commit --only -F` and contiguous parsed
Codex and Billo AI trailers. Return the immutable source commit/tree,
actual focused commands and results, path scope, and clean build
ownership. Use an explicitly warm Deno cache with the existing project
dependencies and owned temporary and XDG paths. Stop before launching
the full gate, so Sol independently verifies the exact three pairs on
the immutable candidate first. With those green, Sol owns the
canonical `make check` including docs once, real materialized strict
child and 15 comparisons, committed-HEAD citations, and fresh gzip
measurement. Preserve complete command and status receipts. Root owns
the planning update and final disposition, after independent review.
