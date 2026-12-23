# Slice 03 compiler integration · December 22, 2026

The release checkout fast-forwarded from
`36da0b1496e1ffd2024b519e9530421993cda201` to
[`5b895dcd23c02cd6c585ded44525483c4b51ed63`](https://github.com/lykn-lang/lykn/commit/5b895dcd23c02cd6c585ded44525483c4b51ed63).
Both fetches found GitHub at the starting tip. The ten-commit range
changed seven files and contains zero merges. A single ordinary push
updated `release/0.6.x`. The remote ref read back at the exact target.

## Local verification

The coordinator ran `RUST_TEST_THREADS=1 make check` on the integrated
checkout with Rust 1.97.0 and Deno 2.9.6. Build, lint and tests passed,
including 1,425 language library tests, 295 CLI tests, 1,884 Deno tests
with 121 steps, and 495 documentation tests. The release executable
matched the reviewed binary byte for byte. Canonical, embedded and built
core expanders matched. On Apple arm64, `make bundle-size-check` with
Deno 2.7.7 measured 104,049 gzip bytes, 6,543 under the 108 KiB cap.

- Luna 6 High [CC replay](cc.tar.gz) passed 276/276 checks for each of
  build and dist, including 46 shared classic observations per stage.
  All 60 generated files matched. The first comparison lacked the
  compiled helper. The corrected comparison passed. Nine publishing
  tests encountered sandbox restrictions. The full target passed on
  retry with local access.
- Sol 6.1 High [independent CDC replay](cdc.tar.gz) reviewed the range
  in a fresh detached checkout. All 360 typed result, 142 cross-arm
  and eight recursive checks passed. The focused suites passed 44
  Public/browser and 121 native library plus three integration tests.
  The first native run encountered two subprocess permission errors.
  The same command passed with subprocess access and no exclusions.
  Both archives retain the initial failures.

## Hosted verification

[CI 51205750379](https://github.com/lykn-lang/lykn/actions/runs/51205750379)
completed successfully on the exact push SHA. All six jobs passed,
covering lint, the combined Rust, JS and Lykn suite, documentation,
Layer 2 Rust integration, publishing tests and bundle size. The
[DD-37 job](https://github.com/lykn-lang/lykn/actions/runs/51205750379/job/158159648288)
used Linux x86-64 and Deno 2.7.7. Its 104,043 gzip bytes leave 6,549
bytes below the temporary 108 KiB limit. GitHub confirmed the same
release tip again after CI.

The [release receipts](release.tar.gz) include local identity, range,
checks, push, remote refs, CI jobs and the hosted size measurement.
Verify all three archives with `shasum -a 256 -c SHA256SUMS` using
the [checksum file](SHA256SUMS).

The [cross-arm repair](../cross-arm/README.md) and
[typed match results](../typed-match/README.md) are included in this
compiler push. Book and planning refs on GitHub were outside this push.
No package was published. The teaching review and disposition of the
historical 31-source set remain open for Slice 03.
