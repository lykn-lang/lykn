# Ordinary and async formal projection release promotion

On 2026-12-14 the operator authorized `release/0.6.x` to advance
to `5edc13c3881c450c042dca991ccb4bf920b7386a` (tree
`35eb3a5546634f1669d6e5041107987a30b5b429`) after independent
validation. The fetched release was `c6593d20`. The local release
checkout and GitHub branch each fast-forwarded across the four
accepted commits `696c09fc`, `fb697cdf`, `9d5e0ed9` and
`5edc13c3`. The published GitHub ref was read back at that exact pin.

Sol 6.1 High independently replayed the release checkout's first
`make check` and `make bundle-size-check`; both exited zero.
All Rust gates, including 1,309 native library tests, passed. The
JS/Lykn suite passed 1,741 tests and 89 steps; documentation passed
485 tests with 15 explicitly skipped blocks. The cold M6 suite
passed 20 byte comparisons and the retained five test populations.
All four compiler mirrors matched. The bundle measured 68,882 gzip
bytes against the 81,920-byte budget.

The [release replay packet](release-formal-projection-replay.tar.gz)
contains 423 files and SHA-256
`f2d3982a49a5fa7002af6bc4f33fa8a83c2140a5fd0c6d54f82a2527118f0a07`.
The extracted files matched the original release receipts.
The root of the packet is `s10-release-async/`, including the
independent `review.md`. This promotes the [ordinary](ordinary-callable-delivery.md)
and [bounded async](async-callable-delivery.md) work. TB-02 remains
open for own async hoists, generators and typed selections reached
through array iteration.

[Hosted CI run 49447167147](https://github.com/lykn-lang/lykn/actions/runs/49447167147)
completed successfully at the promoted revision. All six jobs passed,
including the bundle, publishing and Rust integration gates.
