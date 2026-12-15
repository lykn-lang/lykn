# Native default value lowering release promotion

On 2026-12-15, the fetched and local release branch pointed to
`8c687e5451ed4266f6d2b43f2a329b243912b20c`. The release checkout
fast-forwarded to `c04a4660ccdf5e906ecc0884c2e096b47074105c`,
tree `3b7eee17ef102511ef6a233c92af21f6f3636fa9`. After Sol 6.1 High
independently accepted that checkout, the branch was pushed and the
exact GitHub ref was verified. This promotes the
[delivery 20 native default repair](native-default-value-lowering.md).

The first fresh `make check` passed on the release checkout with
2,173 Rust tests, 1,754 JS and Lykn tests with 91 steps, and
486 documentation tests. All six cold M6 populations and 20
delivered-file comparisons passed. The actual transport test passed
from an empty Deno cache with 44 generated module executions. The
writer used pinned Astring and the user macro used the compiler's
frozen JSR dependencies.

Independent release replay matched eight Source and four native kernel
JSON executions for the original nested-default and ordinary user-macro
fixtures. The first exercise retains ordered initialization and the
escaped later binding's `ReferenceError` on abrupt setup. The second
covers lexical shadowing, array defaults, a discarded binding and an
async function. All six hosted jobs passed on the pushed release.
[GitHub Actions run 49674714522](https://github.com/lykn-lang/lykn/actions/runs/49674714522)

The [replay packet](release-native-defaults-replay.tar.gz) contains
622 files with SHA-256
`9cc21acaf0ec5de61c181e3710b302b577b0598810bfdb848a06500173bd751a`.
All files matched byte-for-byte after extraction. Start with
`review.md` for the independent release review and
`hosted.json` for the final job results.
