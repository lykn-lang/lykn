# Live generator defaults release promotion

On 2026-12-15 the fetched and local release tip was
`6f1376bab66552972ce8e4a75d2811f081e75f3d`. The release checkout
advanced by fast-forward to
`8c687e5451ed4266f6d2b43f2a329b243912b20c`, tree
`803a3d1f55be8ce3f1128d40a6e9d20943e7893c`. After independent
acceptance by Sol 6.1 High, the branch was pushed and the exact GitHub
ref was verified. This promotes the [delivery 19 checkpoint](generator-live-defaults-delivery.md).

The first fresh `make check` in the release checkout passed.
It ran 1,338 native library tests, 1,754 JS and Lykn tests with
91 steps, and 486 documentation tests. Six cold M6 populations,
20 delivered-file comparisons and ten mirror checks passed.
The release bundle measured 75,292 gzip bytes against the
81,920-byte DD-37 limit.

Sol replayed 16 Source routes and eight native JSON transports in
the release checkout, including the escaped live binding, nested TDZ
and ordering, own storage slots and guard timing. The actual generator
transport test passed from an empty Deno cache. Its preparation
populated only Astring, and writer execution used the existing
frozen offline configuration.

All six hosted jobs passed on the exact pushed SHA.
[GitHub Actions run 49669126340](https://github.com/lykn-lang/lykn/actions/runs/49669126340)

The [replay packet](release-live-defaults-replay.tar.gz) contains
713 files with SHA-256
`b7c89d916d9b46a8dc182ffb4b3684a05a2889673fac2d5da39127beb2e112bb`.
All files matched byte-for-byte after extraction. Start with
`review.md` for the independent route inventory and `hosted.json`
for the final GitHub results.
