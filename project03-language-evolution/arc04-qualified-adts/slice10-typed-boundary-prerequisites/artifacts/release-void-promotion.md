# Return-only void promotion

On 2026-12-15 the Operator authorized promotion of the
[accepted void increment](void-admission-acceptance.md) to `release/0.6.x`
and its paired Book sections to `main`.

## Compiler release

GitHub's release tip was `a9fe9cf0c8f229fdce1db6c828aa5428ad27a8e6`.
Its tree matched the independently verified prerequisite `70db112d`.
Both void commits replayed with equal patches in `git range-diff`.
The released tree matches local acceptance `4b951146` byte for byte.
The release advanced by two commits to
`c12e0da7373079be16b7f06a6cf45687a486242c`.

On the integrated release checkout, `make check` exited zero.
The Rust gates passed, the JS and Lykn suite passed 1,752 tests and 89 steps,
and documentation passed 486 tests. The compiled binary SHA-256
`0330f462df5f6cd4a367f386ef3d619158bb2521e019361489291a449571ffe0`
matches the accepted optimized binary. The promotion test log is
`target/s10-void-promotion-make-check.log` in the release worktree, SHA-256
`d043e7c5f63fa41120acfc9eaf8b4d538bbaf54849cc88a497d2eb78c2fb486e`.

All six hosted jobs passed on the released commit, including lint, documentation,
the Rust/JS/Lykn suite, the Rust integration suite, bundle size, and the
publishing pipeline. [Compiler CI run](https://github.com/lykn-lang/lykn/actions/runs/49644011001)

## Book deployment

Book `main` advanced from `72fd7b4bc17d4e20dd3f64506e1175c0ae128fd7`
to `28d1e050a36a82c6ee5f4fc3f08737a522fae30d` by replaying the
two-page void delta from `7f1def67`. The exact changed paths are
`src/part2/chapter5/2-type-keywords.md` and `src/part2/chapter7/1-func.md`.
The earlier D14 sections have their own [local acceptance](book-lessons-acceptance.md).

Book `make test-build` passed all 15 protocol tests and the configured
HTML and EPUB build passed. The integrated release compiler passed
all six executable fences on the two promoted pages with zero skips.
GitHub Actions completed both the build and Pages deploy jobs.
[Book publish run](https://github.com/cnbbooks/lykn/actions/runs/49643999663)

The live Pages site served the return-only diagnostic in the type keywords
lesson and the `undefined 42` example in the named functions lesson. Both
were verified in the in-app browser and by HTTP readback.
[Type keywords](https://cnbbooks.github.io/lykn/part2/chapter5/2-type-keywords.html#the-full-table)
· [Void functions](https://cnbbooks.github.io/lykn/part2/chapter7/1-func.html#void-functions)

The published rolling EPUB passed archive integrity. The corresponding
chapter entries contained the same diagnostic and example output. The
downloaded EPUB SHA-256 is
`ae9f9ca4f7cbb251b45fda10a7b1d89c6c8892c4b2e33d2951981ec517e7119c`.
[Published EPUB](https://github.com/cnbbooks/lykn/releases/tag/latest)

## Planning reconciliation

The publication started from GitHub planning `258447be` and took the related
local Slice 10 records from `ab13ca9c` with the Arc 04 status and linked
await/member discovery. The earlier
[catch/function release](release-catch-functions-promotion.md) and published
[generator brief](../cc-prompt-iteration09.md) retain their history and bytes.
Both histories had a file numbered iteration 09. The paused local brief is
preserved byte for byte as [paused evidence](../cc-prompt-iteration09-paused-evidence.md).
The D10 predecessor reference was recorded when that local brief occupied
the iteration 09 filename.

TB-03 is published. Generator and iterator design, wider Slice 10
composition, and handoff remain open.
