# LI-01 and M1 reader promotion · December 23, 2026

The Operator requested this integration before S03. Both local trees
were clean and current at fetch. Each advanced by fast-forward, with
no rebase or merge commit. The coordinator refreshed both remote heads
again before pushing ordinary explicit refspecs. Only the approved pair
went to GitHub. No tag, package or planning branch was pushed.

| Target | Previous | Published | Hosted check |
| --- | --- | --- | --- |
| Compiler `release/0.6.x` | `5ddf0e40` | [9829360d](https://github.com/lykn-lang/lykn/commit/9829360de39425439eb83a3ad31b2cc0426c8e75) | [All six jobs passed](https://github.com/lykn-lang/lykn/actions/runs/51264505068) |
| Book `main` | `b89c3c2` | [4f85bf6](https://github.com/cnbbooks/lykn/commit/4f85bf6b2d4ea469b4044d8da1c93205214bef48) | [Build and deployment passed](https://github.com/cnbbooks/lykn/actions/runs/51264510816) |

## Local evidence

The [lead and Book checks](promotion-readers/lead.tar.gz) include
the release `make check` results. The 122 umbrella, 297 CLI and 1,463
library unit tests, integration tests, 1,928 JS and Lykn tests with
121 steps and 499 documentation tests passed. The publishing pipeline
passed locally. Deno 2.7.7 measured 114,091 gzip bytes, 597 below
112 KiB. The 14 product and seven source hashes match the [reviewed
reader](../slice02-versioned-graph-readers/closing-report.md). The build
and dist readers each repeated all 53 original and four supplemental
text observations. The local Book run passed 15 tooling tests, all
six lesson fences, HTML/EPUB generation and ZIP integrity.
Archive SHA-256 `84ff03b361cca3e4146334f60e8ddfaa3b6b2b23deb2e58ce79d2deaa4eb493f`.

The [independent replay](promotion-readers/cdc.tar.gz) passed 15 native
and 123 JS observations. The extracted Book program printed `3 0`
through checked and stripped native, Public, browser ESM, dist and
classic output. Alias, singleton and token identity survived forwarding.
Malformed graphs rejected before observable producer effects. Retain
the isolated cache miss and successful retry. Classic ran under Deno.
Archive SHA-256 `d154ac93b9942bedcabae3405206b0e30c27f4bcadd15d70fe0a03cc34b18e25`.

## Publication

[Chapter 16.6](https://cnbbooks.github.io/lykn/part3/chapter16/6-module-design.html#match-through-a-renamed-import)
and the downloaded rolling EPUB reproduced all six selected blocks
exactly. Deployment 8782619739 identifies the Book SHA. Asset 926200757
passed ZIP validation and its SHA-256 matched GitHub
`752b2a40fc183dccb73d500e55d1de627095fa83215f78892c9545243cbbea1e`.
The hosted action runtime deprecation warning was nonblocking.
No GUI review is claimed. This delivers the v1 route and internal
readers. Producer verification and imported generic use remain open.
