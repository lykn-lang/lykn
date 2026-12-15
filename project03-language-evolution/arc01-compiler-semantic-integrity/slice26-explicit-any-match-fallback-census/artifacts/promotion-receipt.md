# Slice 26 compiler and Book promotion

On 2026-12-15 the operator authorized the compiler promotion to
`release/0.6.x`, the paired Book promotion to `main`, and publication of the
planning close after hosted CI and the Book deployment were verified.

## Compiler release

GitHub and the clean local release checkout fast-forwarded from
`5718221306e695cb4cc4d126e5c3e570d6d1f2a7` to the reviewed source commit
`425d4c2df79e53575da2cf8b1f9bf7b359b9fb95`. The commit touches the 12 accepted
source, example, test and guide paths.

Canonical `make check` passed again on that exact commit before promotion.
The JS and Lykn corpus passed 1,748 tests with 89 steps. The documentation
suite passed 486 checks. The transcript is in the candidate worktree at
`target/s26-promotion-make-check.log`. Its SHA-256 is
`7fbd2a1d693da84c058f2b06546e3dbeef303fb1a142612032aaa020684b9842`.
The built CLI SHA-256
`96302d7f2237a5bca0aab3ad9b71c03e0a8ca245d249c79676fec8915f6ccf95`
matches the independently tested native binary at local acceptance.

All six hosted CI jobs passed on the exact promoted commit. The last job,
Rust + JS + Lykn tests, completed at 11:37:11 a.m. Central time.

[Compiler commit](https://github.com/lykn-lang/lykn/commit/425d4c2df79e53575da2cf8b1f9bf7b359b9fb95)
· [Release CI](https://github.com/lykn-lang/lykn/actions/runs/49603984774)

## Lykn Book

GitHub and the clean local Book checkout fast-forwarded from
`2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5` to the reviewed six-section commit
`72fd7b4bc17d4e20dd3f64506e1175c0ae128fd7`. On that exact commit, the local
`make test-build` passed all 15 protocol tests. The configured mdBook HTML and
EPUB renders passed, and `unzip -tq` confirmed EPUB integrity. The local render
reported the existing mdBook Mermaid version mismatch warning.

The hosted Book build and Pages deploy both passed. Deployment 8575605392
records the exact Book commit. The deploy job finished at 11:35:19 a.m.
Central time. All six revised pages were checked in the in-app
browser on the public site. The audit covered the direct `:any` diagnostic,
the wildcard and named fallback examples, and the corrected sibling fallback
arm in the Deno KV storage example.

GitHub reports the rolling `lykn-latest.epub` asset at 143,717,321 bytes,
updated at 11:34:57 a.m. Central time. Its published SHA-256 is
`72f13faf5b090ad372da57b58d6063f8ec60d2054bd29f7d745044f7b8bcf114`.

[Book commit](https://github.com/cnbbooks/lykn/commit/72fd7b4bc17d4e20dd3f64506e1175c0ae128fd7)
· [Pages and EPUB workflow](https://github.com/cnbbooks/lykn/actions/runs/49603976852)
· [Live exhaustiveness lesson](https://cnbbooks.github.io/lykn/part2/chapter10/7-exhaustiveness.html)
· [Live storage example](https://cnbbooks.github.io/lykn/part8/chapter37/3-storage.html)
· [Rolling EPUB release](https://github.com/cnbbooks/lykn/releases/tag/latest)

## Planning publication

The isolated publication worktree started from GitHub planning
`b320c65a5e8c8fa57b1d30d7edd5398a8e847502`. It replayed the six Slice 26
planning changesets in a scoped commit `c20776cce4e573ef37aa5ac9370b2756eec26f98`.
The replay matched the original `a4218e65` slice directory byte for byte.
Four shared-plan conflicts were reconciled to retain the already published
Slice 25 entries and keep version numbers increasing. The frozen observer
patch retains its original Git blob, including the unified-diff context
spaces. The canonical local planning checkout retains its unpublished work.

The pre-existing `Some` and `Point` example runtime failures and the
value-position `throw` discovery retain their dispositions in the
[local closing report](../closing-report.md).
