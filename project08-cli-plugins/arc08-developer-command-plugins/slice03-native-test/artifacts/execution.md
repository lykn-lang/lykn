# S03 CC execution record

## Bounded intake and source readback

Read the issued `cc-prompt.md`, S03 `slice-plan.md` and `ledger.md`, and the
current Arc08 `arc-plan.md` and `ledger.md`. Source identity was clean at
`a7b635960b6dc00e3c5e5e6a3c423dfcebc63dd9` / tree
`454cec0cba9611b043e54f8ee8b9285742fefbd5`, branch
`codex/cli-developer-commands`, in the assigned CLI task worktree. Read its
repository `AGENTS.md`; reuse the already loaded scoped collaboration, Rust,
testing, Lykn-surface and Deno guidance from S01/S02 without broad history
re-intake.

Source extents reviewed: `main.rs` Test Args/dispatch 191–218 and 415–435;
shared `dev_config`/`run_deno` boundaries 777–820; full `cmd_test` 958–1077;
owned helpers from `wipe_test_out_dir` through `run_deno_test` 1080–1359;
Test-owned unit cases 1934–2030. The whole-crate caller search covered
`run_doc_tests`, all listed Test orchestration helpers and config read/write
APIs under `crates/lykn-cli/src` and `tests`: the only `run_doc_tests` call is
old main.rs:1001; effective-config reads also serve compile.rs:127 and the
TestCompiler strict preflight at main.rs:1254; the effective writer is shared
through `dev_config` for non-Test commands and must keep its old behavior.
Other `find_project_root` callers in main and the config/dist APIs remain
unchanged.

After CDC's acceptance I closed the requested tail extent: main.rs:1061–1077
selects original directory patterns plus the compiled output directory (or
compiled outputs alone), appends trailing Deno args after `test --config
CONFIG --no-check -A`, and exits with `run_deno`'s status. The source-readback
coverage for `cmd_test` is therefore 958–1077.

Reviewed `doctest.rs` resource/config selection and complete `run_doc_tests`
(273–320, 604–end), plus its sole caller; `test_compiler.rs` in full and the
frozen embedded driver/resolver contract. Reviewed config root/effective
lookup, merge, writer and absolutization (config.rs:503–700), with the
existing effective-config tests (the established no-argument callers remain
process-cwd based). Existing `docs_pattern_gating.rs`, `scaffold_runway.rs`,
and `lyk_runner_kernel_only.rs` were read completely. The CLI guide ID-04b
test section and README Toolchain/user-command sections were read.

Contract readback: move only native Test orchestration and its owned assertions
behind a returning registered handler; preserve the 15-root-command catalogue,
shared run/config/Deno callers, TestCompiler's distinct materialized-root
child cwd, local JS compiler behavior, exact `test --config --no-check -A`
ordering, stream/status/error behavior, corpus/docs phase ordering, compile-only
interaction, and original logical display/compiler identity. New explicit-start
config APIs reuse existing config lookup/merge/writer and old no-argument APIs
delegate from actual cwd. Doctest becomes explicit-cwd and status-returning
without parser/harness changes. Keep logical paths separate from resolved I/O;
preflight all source/output pairs before test-output wipe and any materializing
compiler/config work; preserve nested source structure and duplicate semantics.

The authorized staging preflight is an explicit exception to the recipe's
general “No front-loaded new validation/error ordering” preservation rule:
canonical source resolution, safe-root validation, and collision detection
must happen before destructive output/compiler materialization, changing only
these newly selected staging error cases. This is the bounded user-selected
CLI-03 repair, not a general ordering change. After readback, root approved a
narrow correction to the mapping detail: canonical paths serve only source
existence/identity/collision; output placement and basename use the normalized
original logical source path and normalized invocation anchor. This retains
symlink aliases and `__tests__` names in staged output. Outside logical paths
still map under `__external__/<safe-root-id>/<rootless tree>`. POSIX/Windows
roots, native lossless identity, stable status-1 errors, no dropped/flattened
paths/unwrap, and sentinel-preserving distinct-source collision behavior
remain required. No frozen driver/resolver,
engine, permission, dependency or remote scope changes are authorized.

Before editing, the expected added evidence is real Lykn fixtures and actual
registered/public flows for nested relative/absolute-inside/outside/parent
staging, collision-before-wipe, `.lyk` strict rejection, compile-only/no-file,
real Deno delegation/pass-through/denial, and retained docs/fence/HTML/order
behavior. Existing scaffold/docs/kernel controls remain intact. Exactly the
nine issued source paths are in scope. One final combined `make check` follows
all edits; preserve original native exec/poll results, exits, counts and full
raw logs before formatting. Root receipt precedes each exact-path source
commit; no source edit, test or build has been made under this intake record.

## Intake exception and handoff

The issued assignment names this owning `artifacts/execution.md`, but the S03
directory initially contained only `cc-prompt.md`, `slice-plan.md` and
`ledger.md`; this required creating the `artifacts/` directory and this single
readback file. No other planning artifact or ledger was changed. Source lease
was not claimed before CDC's coherent acceptance. CDC accepted the readback
and transferred the exact nine-path source/index/native-Git/build/test/output
lease; implementation is active. Root and CDC output writers remain frozen.

## Author progress and focused receipts

Root approved the logical-source output mapping clarification above during
authoring; no correction assignment was issued. First focused binary handler
attempt (session 57257 plus poll) stopped at compile errors; corrected planned
record/prefix/test-builder issues. Second (session 30757 plus poll) stopped at
one remaining compile error (`String::display`); fixed it. Third binary-local
selection passed 3/3: parser repeated-fence, original test-name/
`__tests__` classification, and nested-path/collision planning.

The first native integration run (session 38739 plus poll) passed two controls
and failed the external-output assertion because the fixture expected `.lykn`
instead of staged `.js`; corrected that test expectation. The next attempt
(session 3501 plus poll) passed collision and compile-only staging but the
actual alias Deno run hit the still-effective stale-binary guard: the source
test file had newer mtime than `target/debug/lykn`. Built the actual CLI after
the integration source, retaining the guard, then reran. Current native test
integration result: 3/3 pass, including two same-basename external sources,
absolute-inside plus `../` staging, no source-adjacent JS, collision sentinel
preservation, and an actual successful symlink-alias directory Deno run with
the alias-named output present. No denial/pass-through/docs/config/scaffold
focused selection or final combined gate has run yet.

## Correction01 and checkpoint status

Root issued bounded correction01 after the first full gate. The correction
readback was limited to restoring production Deno stdin/environment
inheritance, qualifying corpus-only `--compile-only` docs wording, documenting
the selected outside-source staging/collision behavior, and retaining the
clippy function-item fix. The approved logical-source mapping clarification
remains in force. This is correction pass 1/5; it does not change the eight
open ledger rows or constitute acceptance.

Focused native receipts on the final product and docs behavior before the
fixture-only environment normalization: command-host `cargo test -p lykn-cli
--bin lykn command_host:: -- --nocapture` passed 18/18 (sessions 99748, 79516,
75599, 97010); native integration `cargo test -p lykn-cli --test native_test
-- --nocapture` passed 5/5 (sessions 82174, 53172, 31303, 95475, 32520); explicit
config test passed 1/1 (98185); `docs_pattern_gating` passed 1/1 (61670, 82761,
39b4cb); `scaffold_runway` passed 2/2 (36959, 82399); and
`lyk_runner_kernel_only` passed 2/2 after normal `make fresh-artifacts`
(session 48249/poll then 16754). The initial kernel-only attempt was 0/2 because
the existing copied binary was stale; the ordinary repository artifact refresh
made both original diagnostics pass without bypassing the guard. Native focused
outputs remain in the conversation's complete native tool receipts.

Full-gate attempts are retained separately:

* `final-make-check.raw.log`: first `make check` exited 2 at clippy before Rust
  tests; it reported one redundant closure in the recursive collector. That
  source issue was corrected to the exact function item, then affected host and
  native tests passed again (sessions 75599 and 95475).
* `final-make-check-attempt02.raw.log`: `make check` completed exit 0 on the
  original a7-based source tree before root's final production-inheritance and
  documentation corrections. The complete raw is retained; it ended with
  documentation 485/0 and “All checks passed.” It is historical evidence for
  those earlier bytes, not proof for the current tree.
* `final-make-check-attempt03.raw.log`: due a handoff race, a third old-base
  `make check` had already been dispatched when the root STOP arrived. It was
  allowed to complete, exit 0; its direct full raw also ends with documentation
  485/0 and “All checks passed.” Root explicitly classifies this as a redundant
  stale-base handoff attempt, not the planned current-tree final gate.

After attempt03, root authorized only restoration of fixture-only
`Stdio::null`, `NO_COLOR=1`, and `FORCE_COLOR` removal in
`tests/native_test.rs::run`; production compiler, runner and doctest children
retain inherited streams and environment. This one exact fixture edit is in the
candidate but was not rebuilt or rerun on the old base, per root's direct hold.
The attempt03 receipt predates this last fixture-only byte change and cannot be
claimed for the exact dirty worktree. Root owns the clean rebase to current
5387896383597c1d09c71476051cf80d8473235b and will issue a separate build/test
lease for the one required current-tree combined gate.

Root's fresh-ref checkpoint receipt then authorized an exact-nine-path
unaccepted commit. The fixture-only `Stdio::null`, `NO_COLOR=1`, and
`FORCE_COLOR` removal was restored in `tests/native_test.rs::run` only after
attempt03 completed; no product source received those controls. No build, test,
format, package-list, or full gate was run after this final fixture-only edit,
per root's direct hold. The source checkpoint is now commit
`19b808b2cbc751f3192904bc0921f541ae0be74d`, tree
`a9cbe98ababd8cbd028144566e92d9968a29f49a`, on
`codex/cli-developer-commands`; `git status --short --branch` is clean. Its
commit body explicitly states it is unaccepted and current-tree combined
validation remains pending. The current-source full gate belongs to root's
post-rebase build/test lease; attempt03 is not evidence for those rebased bytes.

## Correction02 readback — isolated default-output fixture

Root issued correction02 against the clean current source pin
`d3e8da5a6e8e61fafc923b960ce2a574835ec487` / tree
`70f5754eb70e0a1431fb59b5a3101fb1555ffd98`. Current `native_test.rs` combines
the checkout-local explicit `--out-dir` staging assertions with a second
default-output invocation from the repository. That second invocation wipes
shared `target/lykn/test`, which races the docs test using that same tree.
Repair scope is exactly `crates/lykn-cli/tests/native_test.rs`: preserve the
checkout-local explicit-output controls and move only default-output coverage
to an isolated temporary consumer with a real `project.json`, built-package
imports, and a nested selected Lykn fixture. The actual CLI/compiler path and
asserted default nested output remain exercised. Keep fixture-only stdin/color
normalization in `run`; production children inherit unchanged. No product code,
other source path, test skip, shared output lock, or full make is in scope.
Correction count is now 2/5; the prior current-tree make/check and package-list
receipts remain applicable to product code but not the one corrected fixture.

## Correction02 outcome and author handoff

Correction02 remained exactly one test file. The first forced-color run
(`correction02-native-test.raw.log`, native session 97993) exited 101 with 2/5
passing: the real CLI was rejected by the existing freshness guard because
the test source was newer than `target/debug/lykn`, and the isolated consumer's
macro-based fixture could not resolve `testing`. Root authorized the narrow
fixture-only repair: scoped `cargo clean -p lykn-cli --profile dev` (session
30506, exit 0), then the isolated Lykn fixture became the macro-free
`(bind default-value 1)`. No guard, product code, lock, target override or
shared output policy changed.

The corrected forced-color command `FORCE_COLOR=1 cargo test -p lykn-cli
--test native_test -- --nocapture` (session 19575) passed 5/5. A subsequent
`cargo fmt --all -- --check` first exited 1 only for one line-wrap in this
fixture; `correction02-fmt.raw.log` preserves that response. Applying that
single formatter line-wrap produced a passing format check (`correction02-fmt-attempt02.raw.log`,
exit 0). The Rustfmt-only adjustment was not followed by another test run, per
root's explicit hold. No pre-format fixture byte/hash artifact was captured;
the 19575 result is retained as the pre-line-wrap test evidence and is not
relabelled as a post-line-wrap execution. The current one-file diff contains
the isolated consumer and the formatter's line-wrap; `git diff --check` passed.
Exact clippy command `cargo clippy --all-features --workspace --all-targets
-- -D warnings` completed session 14582, exit 0; raw output is
`correction02-clippy.raw.log`.

Root's fresh receipt authorized commit-only of the exact one-file candidate.
It is committed as `c6593d20f31fe579bb9c55d99245bf708787bdc0`, tree
`42864c7a9a0352cf31fb6c4312a8f3c8f2c7ff2e`, on
`codex/cli-developer-commands`; post-commit source status was clean. The normal
committed `cargo package -p lykn-cli --list` exited 0, with 115 lines in
`correction02-package-list-postcommit.raw.log`.

The single combined current-tree `make check` remains attempt04/session 47651
at pre-correction commit d3e8da5a6e8e61fafc923b960ce2a574835ec487/tree
70f5754eb70e0a1431fb59b5a3101fb1555ffd98 and passed 0. It validates product
bytes and the earlier fixture, not the isolated correction02 fixture. Attempts
01–03 remain separately preserved above: attempt01 stopped at clippy, attempt02
passed on the original base, and attempt03 passed on that old base after a
handoff race and is explicitly redundant. CDC owns independent affected proof;
no second full make was authorized for this fixture-only change. Authoring
correction count is 2/5. All source/index/Git/build/test/output leases were
returned after the commit and package-list; CC makes no CDC acceptance or
ledger disposition claim.

## Structured native-result capture qualification

The original structured native exec/poll objects for sessions 47651, 19575,
the passing format check, Clippy 14582, and the package-list commands were not
retained in an exportable form. The full raw logs and live-conversation native
attestations remain available, but CC did not meet the before-format structured-
object capture protocol. No structured fields were reconstructed and no
command was rerun to create them. No pre-format fixture hash was captured.
