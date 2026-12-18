# S14 release promotion

On 2026-12-17 Duncan authorized promotion of accepted source
`2872d6a518b68d7f093417050f5f626d7f58e320` followed by independent
release validation and hosted CI. GitHub had advanced by six
staging and documentation commits to
`e4078b7a99ccdba3f87da499073c6fa0c9e1db55`. None touched the
seven S14 paths. A separate local rebase branch preserved the
original published task branch. Range-diff reported patch equivalence.

Release fast-forwarded to
[`16b2ff53f7bb21c3d9dd1aae8e786387df022c19`](https://github.com/lykn-lang/lykn/commit/16b2ff53f7bb21c3d9dd1aae8e786387df022c19),
tree `1eed8efac6c5791f185a7716e715b21213bc385c`.

Sol 6.1 High independently reproduced canonical checks on the exact
release tree. Rust 2,224, Deno 1,776 with 98 steps and documentation
491 tests passed. Six embedded populations and 20 materialization
comparisons passed. Cold transport ran 27 fixtures in four routes
each plus a strict negative. The 28 exact S14 replays passed across
the native, public, browser, kernel JSON and fresh standalone
embedded routes. DD-37 measured 78,303 gzip bytes against 81,920.
Current staging tests passed in the full gate.

The normal fast-forward push succeeded. GitHub
[CI run 50209938166](https://github.com/lykn-lang/lykn/actions/runs/50209938166)
completed successfully with six successful jobs at the exact commit.
The [hosted receipt](s14-hosted-ci.json) and
[independent release packet](s14-release-validation.tar.gz)
retain the results. Packet SHA-256
`31f71302a96da006dae6e1af8637117cf953f2759950e004134ee2250e2d4943`.
The prior S14 task evidence remains at its original revision.
