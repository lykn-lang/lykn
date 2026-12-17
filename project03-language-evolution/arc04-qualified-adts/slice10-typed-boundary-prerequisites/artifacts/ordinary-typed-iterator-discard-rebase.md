# Independent D27 rebase verification

Local `release/0.6.x` fast-forwarded to GitHub's
`c1b83f6447b218b747432f16ab1e0fb44c5e91d0`. All six hosted jobs
passed on that SHA.
[GitHub Actions run 49954399612](https://github.com/lykn-lang/lykn/actions/runs/49954399612)

The published [original D27](ordinary-typed-iterator-discard-delivery.md)
at `c47022a7` replayed on a successor branch without conflicts.
Git range-diff reports an equivalent patch. Sol 6.1 High independently
accepted `5c53f3f7721961c0f46778e9b4232b2d7e202aa9`, tree
`fcb647f0bc2ea7412bcfa49b6c548d696d486700`, on the published
[codex/adt-typed-boundaries-20-rebased](https://github.com/lykn-lang/lykn/tree/codex/adt-typed-boundaries-20-rebased)
branch with the upstream release as sole parent.

Fresh `make check` passed 2,180 Rust tests, 1,763 JS and Lykn
tests with 94 steps, and 486 documentation tests. Six materialized
M6 populations and 20 byte comparisons passed. The cold transport
ran 96 generated modules and its strict compile-negative. D27
replayed 24 Source and kernel routes and three embedded evaluations.
The new upstream tail-try, guard and receiver checks passed. The
browser bundle measured 77,641 gzip bytes against 81,920.

[Delivery 29](../cc-prompt-iteration29.md) composes this bounded
typed-discard capability with the winning clause's iterator setup.

The [replay packet](ordinary-typed-iterator-discard-rebase-replay.tar.gz)
contains 41 files verified byte-for-byte after extraction.
Its SHA-256 is `0f12485c9c7fb05dfac1332d165801980d505dec53f085034252555a1069b317`. Start at `review.md` for exact
commands and outcomes.
