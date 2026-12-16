# Release promotion of generator discard staging

GitHub `release/0.6.x` fast-forwarded from
`3243dd68cc74b948f7c1da0a285377236ad87116` to
`94d40c3b56e3e709efbc984a2408fb4149203307` with tree
`0727e1c1558e2f089a5e562e57881e32d2ee4df4`. This published
the [accepted generator discard repair](generator-discard-delivery.md).

Sol 6.1 High independently validated the exact release checkout.
The first canonical run stopped when the desktop sandbox blocked
a test compiler subprocess from reading its Source fixture. The
fresh canonical run with normal host access passed on the same commit.
It covered 2,173 Rust tests across 59 groups, 1,754 JS and Lykn tests
with 91 steps, and 486 documentation tests. All six cold M6 populations
and 20 byte comparisons passed. The fresh DD-37 measurement was 75,726
gzip bytes against the 81,920-byte gate.

The cold-cache transport test exercised 72 module evaluations across
18 positive fixtures, two modes and two backends, plus the strict
`arguments` negative. The fresh replay matched all 32 Source
executions and 16 native-kernel/public-writer executions. The probes
verified exact private guard values, iterator elision, the original
rest values after exposed-argument mutation, and async cancellation.

[Delivery 23](../cc-prompt-iteration23.md) continues with body-owned
redeclarations and the call-time copy of initialized formal values.

All six hosted jobs passed on the published commit.
[GitHub Actions run 49696250294](https://github.com/lykn-lang/lykn/actions/runs/49696250294)

The [release replay packet](release-generator-discard-promotion.tar.gz)
contains 1015 files, verified byte-for-byte after extraction. Its SHA-256
is `e4c07755b96400031954c94d4654e77221ecd28c65104a10083dc3d8110ede85`.
Start at `cdc/review.md` for the independent commands and exact results.
