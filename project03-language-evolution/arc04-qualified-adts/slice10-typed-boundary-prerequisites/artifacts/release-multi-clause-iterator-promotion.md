# Release promotion of selected-clause iterator projection

GitHub `release/0.6.x` fast-forwarded from
`67f0e90d2786e5e11a3dda74db5191329407ae7d` to
`d7ab04f41c6e3b52706956a65ff3a0fb457fa457` with tree
`c1d424be5c702231be101e2bc3e83812ad6626ac`. This published
the [accepted multi-clause iterator repair](multi-clause-iterator-projection-delivery.md).

Sol 6.1 High independently validated the actual release checkout.
Fresh `make check` passed 2,173 Rust tests across 59 groups, 1,755
JS and Lykn tests with 94 steps, and 486 documentation tests. All six
M6 populations and 20 byte comparisons passed. The browser bundle
measured 77,587 gzip bytes against the 81,920-byte gate.

The empty-cache transport test passed 92 generated-module evaluations
and the strict `arguments` compile-negative. Fresh replay matched
20 Source, 10 native kernel/public writer and three standalone
embedded Source evaluations. Four additional compile-only controls
preserved legacy direct and macro-expanded body overlaps. The first
actual-release validation passed in full.

[Delivery 27](../cc-prompt-iteration27.md) opens a fixed typed
positional discard in the ordinary single-clause iterator projection.

All six hosted jobs passed on the published commit.
[GitHub Actions run 49732891031](https://github.com/lykn-lang/lykn/actions/runs/49732891031)

The [release replay packet](release-multi-clause-iterator-promotion.tar.gz)
contains 456 files verified byte-for-byte after extraction.
Its SHA-256 is `8838f4c2df1cd30eb8cc3913b08179e6e8253210d477de04e67c67c1ad5bd4de`. Start at `review.md` for the
independent commands and results.
