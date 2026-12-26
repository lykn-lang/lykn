# S04 correction 4 — remove lesson lint shadow without losing the control

Project21 / Arc01 / S04. Luna 6 High CC implements and returns to Sol 6.1 High
CDC. Execute this small active follow-up to
[iteration03](cc-prompt-iteration03.md), [iteration02](cc-prompt-iteration02.md),
[iteration01](cc-prompt-iteration01.md) and the preserved [initial prompt](cc-prompt.md).
Substantive correction **4 / 5**. Source candidate is committed
`bc8d85380816400da50ba4398fa880a3a2e9e478`; Book is frozen/committed at
`bf316209b6f28d79e959cf0849319338074c300b`. No Book or compiler change is allowed.

## Reproduced finding and authorized delta — SC-07/10/11

Lead's full gate stopped at
`examples/surface/saved-composition.lykn:83:7 [shadowing] snapshot`.
Raw failure: task `target/p21-lead/s04/gate01/check.log`. The live cell, snapshot
and lexical shadow semantics worked, but this runnable lesson must satisfy the
repository's lint gate. Do not suppress lint. Lead explicitly authorized:

1. In the lesson's final local `let`, rename the comparison binding from
   `snapshot` to `comparison` and reference that name in its log call. Keep the
   outer captured snapshot and live cell unchanged.
2. Change output wording to `"live, snapshot, comparison:"`; preserve values
   **8 5 100** and all other expected output.
3. Update the matching expected call in
   `test/forms/parametric-callables.test.js`. Keep lexical shadowing in dedicated
   controls; do not remove, weaken or reinterpret the existing scope tests.

This is the complete product delta: two named source/test files only. No new
proof, public API, grammar, effect, library/package/import, emitter or Book work.

## Intake and focused verification

Required-full before edits: this prompt and the lesson's cell/snapshot block;
required-section: the saved lesson test's complete expected call array, and the
lead lint failure. Record extent/readback in existing `target/p21-cc/s04/intake.md`.
All prior constraints remain binding; do not reread unrelated archived matrices.

Use a distinct next attempt directory and retain the previous lint/output
evidence. Run the focused lesson lint and formatting checks plus the saved lesson
test on both Public/browser entries. Verify complete actual lesson stdout native
checked/stripped and Public/browser, including the renamed line 8 5 100, original
0/false partials and unchanged timing/errors. The retained compiler bytes are
valid: optimized CLI lead export `target/p21-lead/s04/final/export/bin/lykn`
SHA-256 `66cb5cf1fdf951e60843c5ccce263efb2f03e5f422abbd94646efd627fa6b05c`,
expander `4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63`.
Use an existing task CLI for focused checks if needed; do not rebuild Rust.

Lead authorized focused tests/staging for this bounded delta, but keeps all Git,
full gates, historical comparison, publishing/size/citation checks and archiving.
Return the small local diff and focused results promptly, with corrected lesson
hash and tracked diff identity. Explicitly re-freeze/return the focused window
immediately; finish prose reporting in parallel afterward. No release/main/shared
lead or CDC evidence writes. Surface Lykn only for new tooling, fixtures, JSON,
scoring and orchestration; no Python execution or scripting substitute.

The old `artifacts/cc-execution.md` is historical freeze attestation, not this
correction's completion. Preserve it and append this pass's actual outcome or
provide a distinct report if needed. CDC independently verifies the changed line
and retained output; lead supplies a new committed pin and full-gate receipt.
