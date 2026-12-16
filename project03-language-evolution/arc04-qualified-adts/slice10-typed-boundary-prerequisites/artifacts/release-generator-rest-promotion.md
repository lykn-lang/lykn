# Release promotion of generator rest projection

GitHub `release/0.6.x` fast-forwarded from
`c04a4660ccdf5e906ecc0884c2e096b47074105c` to
`3243dd68cc74b948f7c1da0a285377236ad87116` with tree
`293fb1916f389d4a2711bd53b45fb11fbd8303bb`. This published
the [accepted generator rest repair](generator-rest-delivery.md).

Sol 6.1 High independently validated that exact commit in the release
checkout. Fresh `make check` passed on its first attempt with 2,173
Rust tests in 59 groups, 1,754 JS and Lykn tests with 91 steps, and
486 documentation tests. All six cold M6 populations and 20 byte
comparisons passed. The fresh release DD-37 measurement was 75,662 gzip
bytes against the 81,920-byte gate.

The actual cold-cache transport test exercised 56 module evaluations
across 14 positive fixtures, two modes and two backends, with an
additional strict `arguments` binding rejection. The independently
recompiled Source replay matched 32 expected traces, four duplicate
binding SyntaxErrors and four forbidden binding rejections. Native
kernel JSON transport matched 16 expected traces, two duplicate binding
SyntaxErrors and two forbidden binding rejections.

The first-resume rest guard and selected-parent guards matched expected
results. Earlier getters and defaults could alter visible
`arguments` without changing the original rest values. The replay
also checked live rest writes, TDZ, cancellation, and intact iterator
behavior. [Delivery 22](../cc-prompt-iteration22.md) addresses discards.

All six hosted jobs passed on the published commit.
[GitHub Actions run 49681144271](https://github.com/lykn-lang/lykn/actions/runs/49681144271)

The [release replay packet](release-generator-rest-promotion.tar.gz)
contains 1,123 files, verified byte-for-byte after extraction, with SHA-256
`87b6c826730ed093bd2a9cc692b90a95413bfaa99195400c3755a7f5d212a586`.
Start at `cdc/review.md` for the independent commands and exact results.
The packet includes the cold-cache inventory and the exact hosted
job results.
