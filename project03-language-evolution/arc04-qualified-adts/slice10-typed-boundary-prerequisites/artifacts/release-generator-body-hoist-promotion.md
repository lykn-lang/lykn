# Release promotion of generator body redeclarations

GitHub `release/0.6.x` fast-forwarded from
`94d40c3b56e3e709efbc984a2408fb4149203307` through the two linear
delivery commits to `b131ac88647178a1eb3dbc6f34e44771d984dbd0`
with tree `c2c02b974d537328490cbde2c2c92e79db5b0454`. This
published the [accepted body redeclaration repair](generator-body-hoist-delivery.md).

Sol 6.1 High independently validated the exact physical release
checkout. The fresh canonical gate passed with 2,173 Rust tests in
59 groups, 1,755 JS and Lykn tests with 93 steps, and 486 documentation
tests. The six cold M6 populations and 20 delivered byte comparisons
passed. DD-37 measured 76,251 gzip bytes against the 81,920-byte gate.

The isolated kernel transport test passed from an empty Deno cache,
with 80 positive module evaluations and the strict `arguments`
negative. Independent fresh replay matched 20 Source and 10
native-kernel/public-writer executions. The first replay began before
the release build refreshed the materialized public compiler and used
its older output. The retained rerun used the freshly rebuilt release
package and agreed with the native traces.

[Delivery 24](../cc-prompt-iteration24.md) applies the validated iterator
setter mechanism to one bounded generator formal shape.

All six hosted jobs passed on the published commit.
[GitHub Actions run 49709548766](https://github.com/lykn-lang/lykn/actions/runs/49709548766)

The [release replay packet](release-generator-body-hoist-promotion.tar.gz)
contains 1299 files, verified byte-for-byte after extraction. Its SHA-256
is `da80010aa4185c78ca70c3a13f0e150358aca793b75cf2d150d1dc99ff1f1b8b`.
Start at `cdc/review.md` for the independent commands and exact results.
