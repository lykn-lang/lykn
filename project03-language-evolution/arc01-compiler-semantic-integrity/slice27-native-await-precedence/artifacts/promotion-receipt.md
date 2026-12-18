# S27 release promotion

Duncan authorized release integration of
[`be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc`](https://github.com/lykn-lang/lykn/commit/be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc)
on 2026-12-17, with exact hosted CI before the scoped-let repair.
Fresh GitHub refs confirmed its sole parent `16b2ff53` was still
the release tip. The canonical release checkout fast-forwarded
directly to the accepted task commit, tree
`c3d547aafc7a23353cb1738ec787a71382dd5823`.

Sol 6.1 High independently verified the actual release. Canonical
checks passed with 2,226 Rust, 1,777 Deno tests and 104 steps,
and 491 documentation tests. Six embedded populations and
20 byte comparisons passed, as did the 108 cold transport
executions and strict negative. All 154 seven-route replays
passed with the actual fresh standalone payload. DD-37 measured
78,303 gzip bytes against 81,920.

The direct push succeeded. All six jobs passed in
[GitHub CI run 50217630138](https://github.com/lykn-lang/lykn/actions/runs/50217630138)
on the exact commit. [Hosted results](s27-hosted-ci.json) and
the [independent release packet](s27-release-validation.tar.gz)
retain the evidence. Packet SHA-256
`53996a5df1b5e31c867eba34ceecbc8ffa47a806aa108572b7dfa82b267a6659`.
