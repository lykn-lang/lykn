# Arc16 C1 and the Arc04 correction · integration

On December 22, 2026, Central time, the coordinator fetched both GitHub
tips and fast-forwarded the clean local branches. No upstream changes
needed rebasing. After validation a second fetch confirmed the ancestry.
Ordinary pushes and `ls-remote` confirmed the exact targets.

| Worktree | From | To |
| --- | --- | --- |
| `lang/.worktrees/0.6.x` · `release/0.6.x` | `64b8b2e8` | [4c124abf](https://github.com/lykn-lang/lykn/commit/4c124abfc76759fdeacb4bb2e174676fe4f6971c) |
| `book` · `main` | `9c769baf` | [9472482](https://github.com/cnbbooks/lykn/commit/94724827f3424b7f4a59a4379353147858e67f95) |

This includes [unused local generic owner erasure](../../../project11-adt-research/arc04-local-parametric-adts/closing-report.md)
and [local rank-one functions](../slice01-rank-one-definitions/closing-report.md).
No planning push, registry publication or C2 promotion.

## Local evidence

- `make check` passed the build, lint and Rust gates, 1,897 JS/Lykn
  tests with 121 steps and 498 documentation tests. The committed
  cited-path check passed. `make test-publishing` passed separately.
  Only then did the coordinator stage fresh dist and browser products.
- The CLI, classic bundle and all four copies of the expander match
  the private pins. Deno 2.7.7 measured 107,105 gzip bytes with
  3,487 left. Normal tests used Deno 2.9.6.
- Book `make test-build` passed including 15 tests. `make build-mdbook`
  rendered HTML and EPUB. ZIP integrity passed. The release CLI passed
  14 enabled examples in the two chapters and 149 in the two guides,
  with three and five skips respectively. This is a targeted fence check.
- [Luna 6 High CC](promotion/cc.tar.gz) repeated the 12 lessons and
  23 boundaries. All 280 observations passed. A first invocation
  included a duplicate stage argument. Its original JSON was overwritten.
  The report identifies the mistake and preserves the corrected results.
- [Sol 6.1 High CDC](promotion/cdc.tar.gz) independently replayed 97 sources on five routes
  for each of build and dist, plus 97 classic observations and 35 exact
  lesson observations. All 1,102 passed. The browser compiler ran in
  Deno. HTML and EPUB checks included both new lessons and navigation.
  These overlapping consumer counts do not represent unique programs.

## Hosted checks

The [compiler run](https://github.com/lykn-lang/lykn/actions/runs/51233337771)
and [Book run](https://github.com/cnbbooks/lykn/actions/runs/51233342919)
passed on the exact pushes. All six compiler jobs succeeded including
Rust integration and the publishing pipeline. Both branch tips still
matched after a fresh fetch. The [coordinator packet](promotion/lead.tar.gz)
contains logs, exact jobs and downloaded chapter content. This clears
C2 entry. The [independent packet](promotion/cdc.tar.gz) also records
nine erasure and eight Book assertions.

The Book build and deploy jobs passed. [Pages deployment 8779104577](https://api.github.com/repos/cnbbooks/lykn/deployments/8779104577/statuses)
reached success. The live [generic function](https://cnbbooks.github.io/lykn/part2/chapter7/1-func.html)
and [contextual result](https://cnbbooks.github.io/lykn/part2/chapter10/2-type.html)
pages contain the lessons and reciprocal links. The rolling EPUB asset
925399942 passed ZIP integrity and contains both lessons and links.
Its SHA-256 was `d2efc3b0f12fa0aa0b7166ea6b97010c0a8a27d204d5346f7adbfd47db4d35f2`.
Checks inspected the HTTP and EPUB content. No graphical browser claim.
The hosted actions warned about Node 20 declarations running under
Node 24. The first metadata query asked for a field unsupported by
the local GitHub CLI. The successful retry used the asset fields.
