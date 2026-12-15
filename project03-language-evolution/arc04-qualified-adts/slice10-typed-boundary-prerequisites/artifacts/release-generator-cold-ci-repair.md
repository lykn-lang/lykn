# Generator kernel-writer cold-cache CI repair

On 2026-12-15, `release/0.6.x` fast-forwarded from published generator
checkpoint `a1145d8146f3a79a5ba0bbfbfc4eb5bea55329c4` to
`6f1376bab66552972ce8e4a75d2811f081e75f3d` (tree
`8e650ccb9c68ed342458067d5483779b8609341c`) and was pushed and
ref-verified on GitHub. The earlier hosted job failures and warm local
acceptance remain recorded in the [promotion receipt](release-generator-formals-promotion.md).

The new Rust transport test had used the root Deno config for its
cached-only public writer subprocess. A fresh cache exposed a request
for unrelated development packages. The test now isolates the writer in
a temporary config and lock projected from the existing compiler
manifest and repository lock. Explicit frozen setup populates the
pinned Astring dependency, then the original writer and behavior checks
run with cached-only, no remote and denied network, plus frozen lock
enforcement. The source delta is confined to the Rust test harness.

Sol 6.1 High independently checked the exact candidate. The actual
test passed from a genuinely empty Deno cache with only Astring
present after setup. The first attempt, blocked at sandbox DNS, is
retained alongside the fresh successful retry. Full `make check`,
six cold M6 populations, 20 byte comparisons and `make test-publishing`
passed. The GitHub run on the repaired SHA completed with all six jobs
successful, including the three previously failing jobs.
[GitHub Actions run 49662353355](https://github.com/lykn-lang/lykn/actions/runs/49662353355)

The [replay packet](release-generator-cold-ci-replay.tar.gz) contains
866 receipt files with SHA-256
`f9a20d37fba11bc372697e598a722f32b7f794999e10c3df67c3592003ce3d34`.
Every packaged file matched after extraction. Start with
`repair/independent-6f1376ba/review.md` and `hosted/repaired-run.json`.
