# Lykn #13 independent review

**Verdict:** No blocking finding in the reviewed source diff. Independent review covered final commit `78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`, tree `75b7e75d63cf0470f5a567bfab54720c1d0b56c6`, against baseline `0ad9890341de5350f9da662a52d8a9bd0f91ac70` (tree `72c09e5992bfd121b9f856c7dc89045617dd3b8a`). The preceding metadata-only commit `965fbbadf1f8630870463c2d8502aa4adf7cbb02` has the same tree (`git diff --exit-code`); review/build evidence is therefore byte-identical to the final source tree.

## Review evidence

- Source diff: 9 paths, limited to the Rust anonymous-function emitter, public JS expander/compiler plus byte-identical embedded mirrors, one shared semantic-role fixture, and Rust/JS test registration/controls. Task worktree was clean at final hash.
- Resolved lowering seam: `packages/lang/expander-core.js` applies the block conversion only after scope-aware expansion and checks heads through `formHead`; a bound `label` call therefore remains a value expression. Rust `as_form_head()` likewise returns `None` for resolved bindings. A raw `=>` does not enter the `astNode.type === "Fn"` branch. Existing two-arm value `if` and true consumed one-arm rejection remain on their prior value-context paths.
- Public compiler block metadata: `compiler.js` marks an arrow with an ESTree `BlockStatement` as non-expression-bodied. Explicit block handling in the new shared fixture executes successfully.
- Mirror inspection: `cmp -s packages/lang/compiler.js crates/lykn-lang/embedded/packages/lang/compiler.js` and the matching `expander-core.js` comparison both exited 0.

## Independently executed checks

Runtime/toolchain: Rust `1.97.0`; Deno `2.9.6`; Deno cache `/private/tmp/lykn-11-deno`. Candidate source was exported from the exact tree into `/private/tmp/lykn13-review-candidate`; Cargo output is isolated in `/private/tmp/lykn13-review-target`.

- `cargo build --release --manifest-path /private/tmp/lykn13-review-candidate/Cargo.toml -p lykn-cli` — passed. One Cargo build invocation; no test subprocesses.
- `DENO_DIR=/private/tmp/lykn-11-deno LYKN_TEST_DENO=/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno CARGO_TARGET_DIR=/private/tmp/lykn13-review-target cargo test --manifest-path /private/tmp/lykn13-review-candidate/Cargo.toml -p lykn-cli --test semantic_roles anonymous_fn_statement_bodies_preserve_statement_and_value_roles` — passed: 1 selected, 61 filtered. The test's checked and stripped native modes each performed check, compile, and runtime commands: 6 child subprocesses total. The shared runtime fixture proves false/true one-arm behavior and undefined results, explicit block, checked Boolean, async `fn`, explicit return, value-producing two-arm `if`, and bound `label` returning 42.
- `DENO_DIR=/private/tmp/lykn-11-deno LYKN_TEST_DENO=/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno deno test --config project.json -A --filter 'public JavaScript compiler' test/forms/semantic-roles.test.js` — passed: 2 selected tests, 46 steps, 14 filtered. The fixture suite launched 46 real Deno runtime subprocesses; its `fn-statement-body` step confirms bound `label` evaluates to 42 and the statement/value cases run correctly. The other selected test confirms public rejection of the consumed no-else conditional.
- `CARGO_TARGET_DIR=/private/tmp/lykn13-review-target cargo test --manifest-path /private/tmp/lykn13-review-candidate/Cargo.toml -p lykn-cli --test compile_validation_parity stdout_and_file_routes_reject_the_same_validation_inputs` — passed: 1 selected, 2 filtered. Six invalid cases each exercised stdout and file compile routes: 12 CLI child subprocesses; consumed no-else remains rejected in both routes.

Successful focused test subprocess count: 64 (6 native semantic-role + 46 public semantic-role runtime + 12 native validation-parity CLI children). Build subprocesses are excluded from this test count.

## Limits and attribution

One initial native test attempt omitted `LYKN_TEST_DENO` and failed to spawn `deno`; the exact test passed after supplying the configured Deno path. An optional direct run of two additional JS test files did not start because their imports require generated `target/lykn/build/lang/{reader,compiler}.js`; it reported two TS2307 module-resolution errors before test execution. I did not treat that as candidate behavior evidence. CDC separately reports the complete `make check` and all five delivery smoke paths passed; those are CDC evidence, not independently executed checks in this review. Raw-kernel behavior was inspected at the dispatch boundary; no new raw-kernel semantic dispatch was added. No remote action or source/planning edit was made.
