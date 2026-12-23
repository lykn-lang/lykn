# Arc14 · release integration

On December 22, 2026, Central time, `lang/.worktrees/0.6.x` advanced
`release/0.6.x` by fast-forward from `5b895dcd23c02cd6c585ded44525483c4b51ed63`
to [64b8b2e859025187076cbbf4c512f459c1f7626c](https://github.com/lykn-lang/lykn/commit/64b8b2e859025187076cbbf4c512f459c1f7626c).
Two commits changed five files. There were no merges or upstream changes
to rebase. An ordinary push updated only the release branch. The remote
tip matched the accepted commit immediately after the push.

This delivers the [private close](../closing-report.md), including
the selected-field checks inside `do`, the tracked embedded compiler,
the regression suite and Guides 00 and 01. The [Book](acceptance/publication.md)
was already live at `9c769baf`. No Book or planning push, registry
publication, or Project11 consumer acceptance was part of this operation.

## Local validation

- Clean release tree, committed path checks, lint, Rust checks, 1,888
  JS/Lykn tests with 121 steps and 496 documentation tests passed under
  `make check`. The embedded compiler cold-cache test passed.
- With fresh release artifacts, both Cargo commands from
  `make test-publishing` passed. The first selected 31 distribution
  tests. The second ran `cargo test -p lykn-cli --tests`.
- Canonical, embedded, build and dist analyzers were byte-identical.
  The release CLI and classic bundle matched the private candidate.
  Pinned Deno 2.7.7 measured 104,375 gzip bytes under the temporary
  108 KiB limit, leaving 6,217 bytes. The measurement retained the
  dependency export-condition warnings.
- [Luna 6 High CC](promotion/cc.tar.gz) passed all 168 observations per
  stage, including 28 shared classic observations. The coordinator
  repeated the same grid after the final restage. Both runs matched
  build and dist observations byte for byte.
- [Independent Sol 6.1 High CDC](promotion/cdc.tar.gz) checked the
  five-file range and replayed 39 sources on both profiles. All 390
  build, 390 dist and 78 separate classic observations passed. The
  152 admitted generated file pairs matched. Browser APIs and the
  real classic bundle were exercised under Deno.

## Retried checks

The coordinator started the publishing checks while the full release
test suite and a separate replay were still using the checkout.
The CLI tests use the same generated test and dist directories. A
test-module write lost its parent directory and the first independent
dist run lost `project.json` on 22 of 390 observations. These were
infrastructure failures. Preserve the complete logs and original
observations. On the same commit, the publishing checks finished,
`make check` ran alone, then dist and classic were freshly staged before
both grids were repeated. No check was disabled. Serialize these
writers or use separate checkouts on future promotions.

The coordinator's repeat initially expected the Public helper in the
driver directory. Compiling it from the retained Lykn source fixed
the path before the repeat. The independent receipt preserves two
audit drafts and explains the final route-specific diagnostic check.
The [replay instructions](typed-prefix/replay.md) describe the grid
and comparison rules.

## Hosted verification

[CI 51220867231](https://github.com/lykn-lang/lykn/actions/runs/51220867231)
completed successfully on the exact push SHA. All six jobs passed.
They covered lint, Rust/JS/Lykn tests, documentation, Rust integration
including ignored tests, publishing pipeline tests and the browser budget.
The [Linux measurement](https://github.com/lykn-lang/lykn/actions/runs/51220867231/job/158210296567)
was 104,371 gzip bytes, leaving 6,221 bytes. A post-CI fetch confirmed
local and GitHub release tips still matched `64b8b2e8`.

The [release logs](promotion/release.tar.gz) include the initial failure,
serial rerun, artifact hashes, remote tips, workflow metadata and size log.
Verify the three archives against [SHA256SUMS](promotion/SHA256SUMS).
