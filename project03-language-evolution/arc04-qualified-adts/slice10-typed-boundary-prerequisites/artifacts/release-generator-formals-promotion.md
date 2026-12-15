# Checked generator formals release promotion

On 2026-12-15, the operator authorized fast-forwarding
`release/0.6.x` to `a1145d8146f3a79a5ba0bbfbfc4eb5bea55329c4`
and independently validating the release checkout before pushing.
The fetched and local base was
`c12e0da7373079be16b7f06a6cf45687a486242c`. Both branches advanced
through one single-parent commit. The release tree is
`6d19e681a89de2e0aa55812c98be70b533bbc528`.

Sol 6.1 High independently passed release-local `make check` on
its first attempt. The Rust gates included 1,338 native library
tests. JS and Lykn passed 1,754 tests and 91 steps. Documentation
passed 486 tests with 15 skipped blocks. Six cold M6 populations
and 20 comparisons passed. Nine compiler mirrors and the concurrent
surface file matched. Release-local independent evidence includes
84 compile attempts, 18 native kernel writer transports and the
24 void rejections plus four valid staged routes. The browser
bundle measured 74,181 gzip bytes against the 81,920-byte limit.

Hosted CI later failed in three jobs at the newly added Rust
kernel-transport test. A cached-only writer subprocess had relied
on the repository Deno configuration and a warm developer cache.
The hosted runners lacked acorn or esbuild. The same test failure
was reproduced with a fresh local Deno cache. The failure happened
while starting the test writer, before generator behavior could run.
[GitHub Actions run 49659779801](https://github.com/lykn-lang/lykn/actions/runs/49659779801)

The [test-only CI repair](release-generator-cold-ci-repair.md) passed
fresh independent checks and all six hosted jobs at `6f1376ba`.

The [release replay packet](release-generator-formals-replay.tar.gz)
contains 1,386 files with SHA-256
`bfa4f2cb9b43d71cc7f348f361df818ecae3c88e2908e418ca40e3ec9d929ad6`. Extraction
reproduced every packaged file byte-for-byte. Start with
`s10-release-generator-formals/review.md`. The hosted logs and
cold-cache reproduction are retained beside the independent
release-local results.
