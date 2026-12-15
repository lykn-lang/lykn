# Destructured and loop-header vars release promotion

On 2026-12-14 the operator authorized a fast-forward of
`release/0.6.x` to `308a161ee6da19bbed00327af93c7df581c63aff`
(tree `69dec7d16be21800b17307639395c2535b1045b0`) after independent
release validation. The fetched base was `14ead3cd`. The local and
GitHub release branches advanced by one single-parent commit.
GitHub's branch tip was confirmed after the push.

Sol 6.1 High independently replayed `make check` and
`make bundle-size-check` from the release checkout. Both passed on
the first attempt. The Rust gates included 1,310 native library tests.
JS and Lykn passed 1,741 tests and 89 steps. Documentation passed
485 tests, with 15 skipped blocks recorded. Cold M6 passed all five
populations and 20 comparisons. Five embedded compiler mirrors matched.
The browser bundle measured 70,213 gzip bytes against the 81,920-byte
budget.

The [release replay packet](release-pattern-vars-replay.tar.gz) contains
425 files with SHA-256
`2e5f71096b40897a17c34b9ed250e46c5fc433e6980c36af305ac8b9f8677ec2`.
Extraction reproduced all packaged files byte-for-byte. The independent
review and raw logs are under `s10-release-pattern-vars/`. All six hosted CI jobs passed.
[GitHub Actions run 49457577453](https://github.com/lykn-lang/lykn/actions/runs/49457577453)
