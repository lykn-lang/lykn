# Catch-name and duplicate-function release promotion

On 2026-12-15, GitHub's release branch had advanced independently
to `425d4c2df79e53575da2cf8b1f9bf7b359b9fb95`. The previously
accepted patch at `fce60746` was rebased as the identical patch
`a9fe9cf0c8f229fdce1db6c828aa5428ad27a8e6`
(tree `b1ed8e32dd303f82313605198b033f1ad7e21a6b`). A range-diff
confirmed equivalence. After independent validation, local and GitHub
`release/0.6.x` advanced by one linear commit. The operator's
release authorization covers this accepted patch following rebase.

On the exact release checkout, Sol 6.1 High independently passed
`make check` and `make bundle-size-check`. Rust included 1,334 native
library tests. JS and Lykn passed 1,748 tests and 89 steps.
Documentation passed 486 tests, with 15 skipped blocks. Cold M6
passed five populations and 20 comparisons. Five compiler mirrors
and the concurrent deferred-body helper matched their embedded files.
DD-37 measured 73,360 gzip bytes against the 81,920-byte limit.
All six hosted CI jobs passed.
[GitHub Actions run 49637276470](https://github.com/lykn-lang/lykn/actions/runs/49637276470)

The release replay included real composition with the concurrent
tail try/finally, pre/post and match changes. The last function won,
the catch initializer wrote to its caught binding, cleanup preceded
postconditions, and the checked compiler rejected the invalid
selected parent in native, public and browser. The stripped
native control confirmed expected absence of checks.

A separate [inherited native arrow emission defect](inherited-native-arrow-tail.md)
produces invalid JavaScript for a statement-shaped conditional tail
containing try. The same Source produced byte-identical invalid
output with the existing published-ancestor compiler at `8f04d527`.
The failing original replay and minimal witness remain in evidence.
The patch passed its independent release composition gate.

The [release replay packet](release-catch-functions-replay.tar.gz)
contains 509 files with SHA-256
`79e67c16793f11630f2c5653e3ccfb5c37f1b788b7848e2400467337b4a249d1`. Extraction
reproduced all files byte-for-byte. Start with
`s10-release-catch-functions/review.md`.
