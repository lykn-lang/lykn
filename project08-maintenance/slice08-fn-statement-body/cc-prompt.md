# CC assignment · Lykn #13

Implement the approved Project 08 Slice08 on the local
`codex/lykn-13-fn-statement-body` branch at
`/Users/oubiwann/lab/lykn/lang/.worktrees/issue13-fn-statement-body`.
Verify clean baseline `0ad9890341de5350f9da662a52d8a9bd0f91ac70` before editing.
You own source, regression paths and the task worktree index. Other contributors
are working in the repository. Preserve their edits and branches. The endpoint
is a committed local candidate. Leave planning, release and GitHub untouched.

## Intake

Read task-worktree `AGENTS.md`, `skills/lykn/SKILL.md` (design and generated
output rules), `docs/guides/01-core-idioms.md` (function forms and implicit
return) and `docs/guides/06-functions-closures.md` (anonymous functions).
Use the installed rust-guidelines ownership and borrowing rules,
javascript-deno-guidelines Deno module and testing rules, and testing
`guides/03-validation-gates.md` proportionate proof and real-substrate rules.
Consult the code and its existing real test helpers specified below. Report
the actual texts and source extents read, current branch/cleanliness, and a
source-cited readback of the body/return contract before dependent source edits.
The planning worktree is `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`;
the authoritative slice plan and ledger are in
`project08-maintenance/slice08-fn-statement-body/`.

No Python execution is permitted. For any authored verification helper,
runner, validator, evidence processing, JSON or command-construction logic,
use Lykn. Native shell/CLI is for direct commands and simple file lifecycle.
Keep generated artifacts ignored and use the real CLI/runtime/APIs and
existing test helpers. No fakes, mocks, or git identity changes.

## Design and steps

1. Preserve the statement/value distinction at the anonymous function
   boundary. In `crates/lykn-lang/src/emitter/forms.rs`,
   `emit_fn_expr` already uses `emit_function_body(body, true, ...)`,
   native semantic roles distinguish a one-arm `if` from value-producing
   conditionals, and `should_skip_return_wrap` recognizes lowered
   statement/control forms using resolved heads. In the only-body/no-check
   branch, represent a lowered statement or control form as a kernel
   `(block ...)`. Reuse the existing explicit block case in
   `codegen/emit.rs::emit_arrow`, preserve the form's direct control targets,
   and avoid wrapping an existing block twice. Multi-form, empty, asserted,
   and ordinary expression bodies keep their established behavior. Cover
   the async `fn` route, which shares arrow rendering.
2. In `packages/lang/classifier.js` case `Fn`, make the matching distinction
   for a sole lowered body when no runtime checks already force a block.
   Reuse the existing statement/control recognition behind
   `surface-helpers.js::wrapReturnLast` to the extent it is binding-aware.
   Check resolved kernel heads via the existing `formHead` contract where
   needed so a bound call with a form-like name retains its implicit value.
   An explicit `block` should be an actual ESTree block with correct arrow
   metadata in `compiler.js`; stay at the smallest boundary which handles
   the real package pipeline. Existing two-arm value `if`, genuinely consumed
   one-arm rejection, control transfers and raw kernel contracts are
   preservation controls. Do not alter the tail-try contract in #12.
3. Keep changed JS sources byte-identical under
   `crates/lykn-lang/embedded/packages/lang/`. No dependencies or library
   surface changes. Scope source edits to those lowering/writer files and
   their mirrors as needed. If evidence warrants a different implementation
   within the same behavior, report the reason and tests. Stop for a material
   scope or contract change.
4. Add one focused paired regression in the existing semantic-role or
   DD-50.7 test homes. Reuse the real native/public compilation and execution
   route. The exact reported body is
   `(fn (:any ready) (if ready (console:log "ready")))`. Run with false then
   true, expect a single `ready` line and assert undefined for both
   invocations in a companion witness. Show that the regression fails on
   the pinned baseline, independently of textual formatting. Cover
   `:boolean` with normal and stripped native assertions, `async (fn ...)`,
   explicit `(return 42)`, two-arm `if` returning 0/42 and a genuine
   `(bind result (if true (console:log "ready")))` rejection. Keep tests
   proportional. If sharing classification, a lexical call that happens to
   share a form spelling is an important guard. Use the shipped runtime, no
   synthesized emitted JavaScript.
5. Run focused regressions, relevant existing controls, format and diff
   checks. Runtime/toolchain used at baseline: Rust 1.97.0 and Deno 2.9.6
   at `/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno`. The
   previous exact baseline CLI is `/private/tmp/lykn11-gate/bin/lykn`.
   Existing dependency cache is `/private/tmp/lykn-11-deno`. Use a separate
   target/work checkout for build ownership. No safety bypasses. CDC will
   run `make check` and delivery checks after your working tree is stable.

## Return

Commit only explicit assigned source/test paths with both required repository
trailers and normal hooks, using existing identity. Send the candidate hash,
changed paths, behavior and test exits/counts, baseline failure proof,
remaining limits and useful local receipt locations. Do not report independent
acceptance of your own work. CDC will hand the committed candidate to a
separate reviewer.
