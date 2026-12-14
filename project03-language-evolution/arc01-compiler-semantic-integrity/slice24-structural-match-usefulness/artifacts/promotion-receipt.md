# Structural match usefulness promotion

On 2026-12-14 the Operator authorized promotion to `release/0.6.x` and Book
`main`, followed by publication of the planning close after hosted checks.

## Compiler release

GitHub `release/0.6.x` had advanced from S24's accepted base `7a5db687` to
`62120687d14f979787f9561bfc7dddc22a8f4897` with command-host and typed-boundary
work. The dedicated promotion branch replayed only source `4725ad29` as
`d5dba507541ceca8a9615d9040c53ef8338bbe6b`. The only changed path was
`crates/lykn-lang/src/analysis/match_check.rs`, with file bytes identical to
the accepted candidate. GitHub release fast-forwarded to the rebased commit and
readback matched. The promotion used the isolated branch to preserve the
canonical local release checkout's separate i18n commit `9f0623ba`.

Canonical `make check` exited 0 on the rebased commit, including 266 CLI
tests, 1,307 language tests, 1,732 corpus tests across 80 steps, and 485
documentation tests. The local transcript is under the promotion worktree's
ignored `target/s24-promotion/make-check-d5dba507.log` with SHA-256
`90508918dfeaed9a3d8f70c0130db97331fbcebe5f477947c55a70198b595bd6`.
Fresh native builds from the upstream and candidate trees replayed all seven
structural and three guard controls. The five false warnings disappeared,
genuine warnings and guard-only rejection persisted, and all nine accepted
JavaScript outputs were byte-identical. Eight runtime outputs and the expected
structural-only unmatched error also agreed.

All six hosted CI jobs succeeded at the exact promoted commit, including lint,
the Rust and JS/Lykn suites, documentation, Rust integration, bundle size, and
the publishing pipeline tests. GitHub reported the run complete at 23:12:44 UTC.

[Promoted compiler commit](https://github.com/lykn-lang/lykn/commit/d5dba507541ceca8a9615d9040c53ef8338bbe6b) ·
[Release CI](https://github.com/lykn-lang/lykn/actions/runs/49416289481)

## Lykn Book

Book `main` fast-forwarded from `26267637` to independent acceptance commit
`6461a26dfd4dca82125de40a8637c9a8397e626d`. GitHub readback matched and the
sole file, chapter 10 §5, retained SHA-256
`5d71cf27fa4f4a0efe93a91ca55be860e7749fef45065295a6a022c36692c7fa`.
The rebased native compiler and real built `@lykn/consl` reproduced all seven
Book variants, including five expected outputs, the genuine unreachable-arm
warning, and the two expected unmatched errors.

The hosted build and Pages deploy both succeeded on the exact Book commit.
The live chapter was verified in the in-app browser, including the pinned setup
link, fallback table, nested example, genuine warning, and unmatched error.
GitHub reports the published rolling `lykn-latest.epub` asset at 143,714,192 bytes,
updated at 23:10:14 UTC by this run.

[Book commit](https://github.com/cnbbooks/lykn/commit/6461a26dfd4dca82125de40a8637c9a8397e626d) ·
[Pages and rolling EPUB workflow](https://github.com/cnbbooks/lykn/actions/runs/49416339768) ·
[Live chapter 10 §5](https://cnbbooks.github.io/lykn/part2/chapter10/5-structural.html) ·
[Rolling EPUB](https://github.com/cnbbooks/lykn/releases/tag/latest)

## Planning publication

The four S24 planning commits were replayed in isolation. GitHub planning
advanced during publication, so the close and receipt were rebased onto
`16209d40015f7ee6a310f2f4ea396a553fce464e`, retaining the concurrent S10
records. The replay preserves published S23 promotion links and excludes
unrelated local planning work. The corresponding local close is `d0d44286`.
The independent Make transcript retains its original trailing blank line as
recorded at local acceptance.
