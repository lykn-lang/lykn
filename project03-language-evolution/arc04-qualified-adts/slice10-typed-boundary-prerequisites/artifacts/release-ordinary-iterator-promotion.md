# Release promotion of bounded ordinary iterator projection

GitHub `release/0.6.x` fast-forwarded from
`42149063bcab0c6bddfc4a9c965106cf40f5a088` to
`67f0e90d2786e5e11a3dda74db5191329407ae7d` with tree
`342aeb87d34edcec0a083d826268c83898be15dc`. This published the
[accepted ordinary iterator repair](ordinary-iterator-projection-delivery.md).

Sol 6.1 High independently validated the actual release checkout.
Fresh `make check` passed 2,173 Rust tests across 59 groups, 1,755
JS and Lykn tests with 94 steps, and 486 documentation tests.
All six M6 populations and 20 byte comparisons passed. The browser
bundle measured 76,881 gzip bytes against the 81,920-byte gate.

The empty-cache transport test passed 88 generated-module evaluations
and the strict `arguments` compile-negative. Fresh replay matched 16
Source, eight native kernel/public writer and two standalone embedded
Source evaluations. The initial auditor for the two explicit embedded
cases lacked permission to read their sibling receipt files. The same
auditor passed with explicit read access to those two files. Both
attempts are retained.

[Delivery 26](../cc-prompt-iteration26.md) extends the bounded
projection to the selected clause of a multi-clause callable.

All six hosted jobs passed on the published commit.
[GitHub Actions run 49722091034](https://github.com/lykn-lang/lykn/actions/runs/49722091034)

The [release replay packet](release-ordinary-iterator-promotion.tar.gz)
contains 509 files verified byte-for-byte after extraction. Its SHA-256
is `2f817c6c1708c9a1348e7571777a15fe33c9b57be1cefc3a448529e9c83d8c69`.
Start at `review.md` for the independent commands and results.
