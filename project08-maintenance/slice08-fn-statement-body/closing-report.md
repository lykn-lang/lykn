# Proposed close receipt · Lykn #13 / Slice08

**Candidate:** `965fbbadf1f8630870463c2d8502aa4adf7cbb02` on `codex/lykn-13-fn-statement-body` (clean at handoff).

## Criterion evidence

- **FN-01 — sole one-arm `if`:** The shared regression fixture exercises the reported body, checks the false call's `undefined` result before the true call, then checks the true result. The public JS semantic-role suite passed 16 tests / 46 steps; the native semantic-role test passed in checked and `--strip-assertions` modes, with both generated modules executed by Deno. On the pinned baseline, native compile exited 0 but emitted invalid arrow syntax; Deno execution failed with `SyntaxError: Expression expected`. The pinned-baseline public compiler rejected the body with `if in expression position requires an else branch`.
- **FN-02 — preservation controls:** The paired fixture covers `:boolean` checks, stripped native assertions, `async (fn ...)`, a sole explicit `(return 42)`, two-arm values 0/42, and a lexical `label` call retaining its value. Public JS asserts rejection of a consumed one-arm `if`; the native compile-validation test passed with that same negative case among six validation cases. Native runtime regression: 1 passed / 0 failed, exercising checked and stripped variants.
- **FN-03 — shipped JS payload:** `packages/lang/expander-core.js` and `compiler.js` match their `crates/lykn-lang/embedded/packages/lang/` mirrors byte-for-byte. The native CLI integration test exercised the embedded compiler payload. **Browser entrypoint was not separately exercised by this contributor**; CDC delivery checks remain necessary for that route.
- **FN-04 — candidate gate and review:** `cargo fmt --all -- --check`, `git diff --check`, and embedded mirror comparisons passed. The full `make check` and delivery checks were not run by this contributor. CDC's full gate and the separate independent review remain pending; no acceptance is claimed here.

## Scope bubble-up

A checked lexical `block` callback with an additional `:boolean` parameter was observed by CDC to preserve value natively but return `undefined` publicly on baseline. The task's iteration prompt explicitly keeps this pre-existing checked lexical mismatch out of #13. The committed lexical-call guard uses the no-check `label` spelling; the checked mismatch should be tracked separately if desired.

## Changed paths

`crates/lykn-lang/src/emitter/forms.rs`; `packages/lang/expander-core.js`, `packages/lang/compiler.js` and byte-identical embedded mirrors; `test/forms/semantic-roles.test.js`; `test/fixtures/semantic-roles/fn-statement-body.lykn`; `crates/lykn-cli/tests/semantic_roles.rs`; `crates/lykn-cli/tests/compile_validation_parity.rs`.

## CDC close and handoff

The final commit is `78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`.
The original receipt refers to the same source tree before a commit-message
correction. The full gate and delivery checks now pass at the accepted tree,
including direct use of the browser entrypoint, minified bundle and actual
compiler materialized from the native CLI into a fresh cache. The exact
final HEAD also passed `make check`.

The implementation report above describes the native regression as a CLI
integration check. The separate cold-cache replay is the direct evidence
for the installed embedded JavaScript compiler.

All four rows close at the local candidate. The user-facing guide already
defines expression returns and statement/control bodies, so the repair
requires no new author-facing syntax. The published release and issue state
await a separate Operator decision.

Supporting artifact: [delivery verification](artifacts/delivery-verification.md).
The [independent source review](cdc-verification.md) and
[retrospective](cdc-retrospective.md) account for the remaining close records.
