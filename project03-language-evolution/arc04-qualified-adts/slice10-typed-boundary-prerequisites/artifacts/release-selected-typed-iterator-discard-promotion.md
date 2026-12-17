# Release promotion of the ordinary and selected-clause typed discards

GitHub `release/0.6.x` fast-forwarded from
`c1b83f6447b218b747432f16ab1e0fb44c5e91d0` to
`2f15f7cb3345cebacde99f05312463bc775d14de`, tree
`8b052547623d6c915dfa955478f9f224146100ec`. The two linear commits
publish the [rebased D27 ordinary discard](ordinary-typed-iterator-discard-rebase.md)
and [D29 selected-clause discard](selected-typed-iterator-discard-delivery.md).

Sol 6.1 High independently validated the actual release checkout.
Fresh `make check` passed 2,180 Rust tests across 59 groups, 1,763
JS and Lykn tests with 94 steps, and 486 documentation tests.
All six M6 populations and 20 byte comparisons passed. The browser
bundle measured 77,659 gzip bytes against the 81,920-byte gate.

The empty-cache transport test ran 100 generated-module evaluations
and the strict `arguments` compile-negative. Four Sources passed
24 actual native, public, browser and native KJSON/public-writer
replays and four fresh standalone embedded replays. The checks
reproduced guard order and original parent identity, array/object
dispatch isolation and the nearby generator and two-discard holds.

All six hosted jobs passed on the published commit.
[GitHub Actions run 49998013708](https://github.com/lykn-lang/lykn/actions/runs/49998013708)

The [release replay packet](release-selected-typed-iterator-discard-promotion.tar.gz)
contains 291 files verified byte-for-byte after extraction.
Its SHA-256 is `4bc18ac71d0e80a6f93ff305d55eff6c8ab1220ff36905a579fd7221673d38fc`. Start at `review.md` for the
independent commands and results.
