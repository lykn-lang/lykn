# Independent D28 compiler and Book rebase

The [D27 and D29 release promotion](release-selected-typed-iterator-discard-promotion.md)
first published `2f15f7cb` and passed all six hosted jobs. The
[original D28 work](two-selections-one-iterator-delivery.md) then
rebased on that release and current Book main.

| Work | Rebased commit | Parent | Tree |
| --- | --- | --- | --- |
| Compiler | `96ab9222be2d80eba0f5177aef991263d0e4d7fd` | `2f15f7cb3345cebacde99f05312463bc775d14de` | `9422f8236f3ae13f302053cec432f00c0c2cae58` |
| Book | `422d91ea1d830a09c7d8b297524a2b66d0dba411` | `8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199` | `7b5d12bf60e38c444fd96ca8333cdf2470c9f376` |

The original compiler and Book commits were recovered by verified Git
bundles from their Mac Pro worktrees. Recovery refs keep the original
commits available. The source branch is
`codex/s10-two-generator-selections-rebased`. The Book branch is
`codex/s10-two-generator-selections-book-rebased`.

Luna 6 High resolved three compiler rebase conflicts in the native
emitter and the canonical and mirrored public helpers. The
one-selection discard paths from D27 and D29 compose with D28's
two selections in named synchronous generators. Both parent
values are captured during one iterator traversal. The original
generator owns the guards at first resume. The complete chapter
rebased without conflict and has a patch-equivalent range-diff and
identical chapter bytes to the accepted original. The local Book
example's output matched the saved Mac Pro output byte-for-byte.

## Fresh compiler and Book verification

Sol 6.1 High independently accepted both exact commits.
The rebased compiler passed `make check` with 2,181 Rust tests,
1,765 JS and Lykn tests with 98 steps, and 486 documentation tests.
All six M6 populations and 20 byte comparisons passed. The cold
transport test started with an empty Deno cache and ran 104
evaluations across its actual 26 fixtures in both assertion and
output modes, plus the strict `arguments` compile-negative.
Its cache inventory retains Astring and the compiler's JSR
`@std/path` artifacts. The browser bundle measured 77,817 gzip
bytes against the 81,920-byte gate. The 28 main D28 replays
reproduced the frozen checked and stripped
outputs, original nominal identities, iterator closing behavior and
the named synchronous generator admission controls across native,
public, browser, real kernel-to-public writer, and standalone
embedded routes. Seven further evaluations verify that a descendant
guard precedes its parent guard. Eighteen D27 and 24 D29 preservation
evaluations reproduced their exact outputs.

Book §21.3 passed all seven executable fences using the rebased
compiler. Its standalone example reproduced the original call-time
setup and close, the yield of `alpha`, and the first-resume
`TypeError` before body effects. All 15 Book build-tool tests
passed. Sol rebuilt HTML and EPUB and compared the rendered lesson
and source; the EPUB integrity check passed. An initial render
inspector had a parse error. The corrected inspector verified the
same generated outputs, and both attempts are archived.

## Replay evidence

The [replay packet](two-selections-one-iterator-rebase-replay.tar.gz)
contains 788 files verified byte-for-byte after extraction.
Its SHA-256 is `830e9983b525f8b836c60c88b9345254147aa9eaa4cea1df0f5d43520d20b3f2`. Start at `cdc/review.md` for the
exact commands, source pins and independent results.
