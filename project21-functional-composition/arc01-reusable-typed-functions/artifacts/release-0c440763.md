# Release checkpoint for exact local signatures

[Arc01](../arc-plan.md) · [Accepted LS-04 inputs](ls04-amended.md) ·
[Previous checkpoint](release-4d6dcb27.md)

The clean release/0.6.x worktree advanced from 4d6dcb27 to
`0c440763d76f9b30ee3fcd09e886cb8749bd74fb` by fast-forward. This adds
33587bde (temporary 120 KiB policy) and 0c440763 (compiler and tests).
The lead and independent CDC checked the scope, embedded tree and patch
against the accepted callback worktree. All 13 paths matched. The release
binary matched the accepted binary, SHA-256
`4a1a3638e566cf377fed5176b67c9ffd0a33d4d149a1e8547ec71b3383e875d9`.

## Local validation

* Release `make check` passed 2,465 Rust tests in 70 groups with zero
  ignored or filtered, 1,976 suite tests with 121 steps and 501 documentation
  tests. Citation checks covered 66 documents and 601 historical entries.
  `make test-publishing` passed 836 tests in 54 groups with 91 filtered
  by the initial selector. Populations overlap.
* DD-37 with Deno 2.7.7 measured 840,229 raw, 387,757 minified and
  114,735 gzip bytes. The new hard gate leaves 8,145 bytes of headroom.
* A standalone release export matched all 1,060 prior observations,
  including emitted programs and known open cases. Only absolute test roots
  were normalized. The 464 local expectations included 216 successful
  executions, 224 required rejections and 24 structural checks. Another
  16 wrapper and mutation controls passed. Agreement preserves the LS-05
  baseline and makes no acceptance claim for those open cases.
* CDC independently verified 120 assertions across native checked and
  stripped, staged Public and browser routes, 62 native regressions and
  two actual S01 macro tests. All 47 files extracted into a fresh compiler
  cache matched source. See `release-0c440763/verification.md` in the packet.

## GitHub

The lead fetched again and pushed the verified SHA normally. The remote
ref matched. [Run 51542455111](https://github.com/lykn-lang/lykn/actions/runs/51542455111)
completed on this exact push with all six jobs green, including the
publishing pipeline tests. LS-05 opened afterwards on the callback
branch. Book and planning remain separate. No registry publication.

## Evidence

[Release packet](release-0c440763.tar.gz) SHA-256
`f6b04850d7d4453967583a293351481b1b8ed85a819783b3461a31dbbd4d27f4`
contains the release logs, observations, independent receipts, remote
ref and GitHub job results. Extract it alongside the
[accepted packet](ls04-amended.tar.gz) in an empty directory. The lead
replayed the following checks and compared both reports byte for byte.

```sh
root=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead
deno run --no-config --allow-read=ls-release local-full.js ls-release >scored
cmp scored ls-release-full-score.log
deno run --no-config --allow-read=ls-amended,ls-release compare-size.js ls-amended ls-release "$root/ls-amended" "$root/ls-release" exact >compared
cmp compared ls-release-vs-ls-amended.log
cmp release.patch ls-amended.patch
```
