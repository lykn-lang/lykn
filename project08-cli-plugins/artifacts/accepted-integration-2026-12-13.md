# Accepted CLI and book integration — 2026-12-13

Duncan authorized rebasing/validating/pushing accepted Arcs01–03 and
fast-forwarding/pushing accepted Arc05. Arc06 remains paused.

## CLI source

Fresh fetch found that the concurrent release catch-up had already rebased all
27 accepted plugin commits onto `99a09c7f`. `git range-diff` matches every patch
from original `82f1b65b..08a20a1a` to `99a09c7f..7beed687` exactly. The latest
release also contains the separately accepted compiler integration.

- Validated local and live GitHub `release/0.6.x`:
  `2d0470ea3ecddfe63bad77eeb062815021bf7314`, tree
  `8b20abff437394deb08ebfc4fa111759eb9e7065`.
- Normal source push returned `Everything up-to-date`; no duplicate rebase,
  new merge commit or forced push was introduced by this task.
- Unchanged `make check` in `lang/.worktrees/0.6.x` exited0: Rust checks,
  main suite1592/0 across73steps, documentation482/0. Tracked tree stayed clean.
- Existing [source CI49142210549](https://github.com/lykn-lang/lykn/actions/runs/49142210549)
  remains failed at this same head. Failed logs include ANSI-sensitive exact
  summary assertions in `plugin_create.rs:335/951` despite generated tests4/0,
  and Linux `ExecutableFileBusy` launch errors. These are recorded follow-up
  issues; local success is not reported as current Linux CI success.

## Book

Book `main` fast-forwarded from `f55da0e` through the five accepted Arc05 commits
to `ee850eab204d43ffe431f9813ba1913495b3e214`, then pushed to `cnbbooks/lykn`.
Normal `make test-build` exited0 (native15/0), `make build-mdbook` exited0
(HTML+EPUB), and `unzip -t book/epub/Lykn.epub` exited0. The newly validated
release binary ran whole-book `test --docs src --fence lisp`:178files,
429blocks passed/0failed/19skipped.

The existing [publishing run49143075905](https://github.com/cnbbooks/lykn/actions/runs/49143075905)
completed successfully, including Pages deployment and rolling-latest EPUB.
No versioned release tag was created by this task.

## Scope and receipts

Arc06 source remains on `codex/cli-plugin-onboarding` at `dc121515` with its
two paused uncommitted files. Its book task branch remains `ee850eab`; no
Arc06 implementation, review, rebase or acceptance was resumed. Original
accepted task branches and historical evidence remain intact.

Native stdout/stderr and exact patch mapping are in
[`accepted-integration-2026-12-13-receipts.tar.gz`](accepted-integration-2026-12-13-receipts.tar.gz),
SHA256 `c6948ce2c1ac89073d2eee61b897173fd1f0a9c22561be68af3be47c135d2529`.
Only this local planning receipt is new; planning was not pushed.

## Separately requested CI repair

Duncan then paused planned feature work and requested green release CI.
Source commit `641618012a3fe7b9f3d097431be9963ff621d2e6` changes only
`crates/lykn-cli/tests/plugin_create.rs`: plain subprocess output independent
of inherited `FORCE_COLOR`, and Unix executable copying in a child process to
avoid the [inherited writable-descriptor race](https://github.com/rust-lang/rust/issues/114554).
All assertions, isolated fixtures and test concurrency remain enabled.

The forced-colour baseline failed101; `NO_COLOR` alone also failed101 while
`FORCE_COLOR` remained inherited. The complete repair passed all8 tests.
The first full run hit the existing stale-binary guard after the test-only
edit. A real `cargo clean -p lykn-cli --release` followed by unchanged
`make check` passed, including main1592/0 and documentation482/0.

Normal push advanced GitHub `release/0.6.x` from `2d0470ea` to `64161801`.
[CI49144657276](https://github.com/lykn-lang/lykn/actions/runs/49144657276)
passed all six jobs: lint, docs, bundle size, Rust integration (including
ignored tests), publishing pipeline and the combined Rust/JS/Lykn suite.
The older failed run above remains historical. This result does not validate
or resume Arc06, whose branch and two uncommitted files remain untouched.

Additional native receipts:
[`ci-repair-2026-12-13-receipts.tar.gz`](ci-repair-2026-12-13-receipts.tar.gz),
SHA256 `6cd4c55d118cd627ba95929b385c7193f3d755d190a7c925bfeb101dd4eba9a6`.
