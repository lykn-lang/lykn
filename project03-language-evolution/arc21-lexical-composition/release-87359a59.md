# LC-03 and GC-03 release integration

[Language review](slice03-imported-owner-selection/closing-report.md) · [Imported composition](../../project21-functional-composition/arc02-generalised-composition/slice03-imported-composition/closing-report.md)

On 2026-12-27 Duncan authorised the lead to refresh, fast-forward
release/0.6.x to 87359a59, validate, push and wait for successful hosted CI
before opening LC-04 and GC-04. The language task branch, local planning
history and Book were excluded from the push. No package publication.

The clean release matched GitHub at 9bfb6d09. The accepted task commit
was its direct child. All 17 paths, tree fec3ff608d415d51f87be325b99d541f86d233bd
and binary diff matched after the fast-forward. The diff SHA-256 was
`05527cc8594867145c57f93a98966517f4c8d9c974743bd526435067391b650d`.
The refreshed CLI matched the task binary with SHA-256
`36f67521d898ecc3e1d17f836e87a6146263d100ceee93851f7540ca47b2a1f3`.

The lead ran make check in the release worktree. All 2,503 Rust tests
in 71 groups, 2,030 JS/Lykn tests with 121 steps and 503 documentation
tests passed. The cited-path check passed on 66 documents. Pinned Deno
2.7.7 measured 121,410 gzip bytes against 122,880. The existing astring
conditional-export warning remains visible in the log.

The lead replayed 276 routes (146 executions and 130 expected refusals),
32 supplemental observations and 93 declaration comparisons. Independent
Sol 6.1 High CDC freshly reproduced the 276 and 32, checked 8 inference
and shadow controls, 29 native checks, 116 local outcomes, 28 Public and
browser authority observations and 8 native erasure checks. These sets
overlap. CDC retained the corrected local copy path in the receipt.

A second fetch confirmed the direct parent. The ordinary push advanced
only release/0.6.x. GitHub advertised the exact commit
`87359a591d72bade70838067f93ed3122d4316d3`.
All six jobs in [CI 52068365394](https://github.com/lykn-lang/lykn/actions/runs/52068365394)
succeeded. The paired application and teaching work may start.

[Receipts](artifacts/release-87359a59.tar.gz) have SHA-256
`725d0d1a7ea5a7f97c913f8cf4f44f28b9428e964f7217ca1b730c20b676db88`.
They omit executables and compiler build directories. From the extracted
p21-promotion-87359a59 directory, regrade captured outputs with
`deno run --no-config --allow-read=probe/data,control probe/audit.js probe/data control/rows.json`.
The extracted replay passed.
