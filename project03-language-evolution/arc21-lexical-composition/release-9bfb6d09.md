# LC-02 and GC-02 release integration

[Local source verification](slice02-local-owner-selection/closing-report.md) · [Composition comparison](../../project21-functional-composition/arc02-generalised-composition/slice02-three-family-selection/closing-report.md)

2026-12-26. Duncan authorised the release/0.6.x fast-forward to
9bfb6d09, validation, GitHub push and hosted CI. Keep LC-03 and GC-03
behind a successful hosted run on the exact source. No new release
publication, Book push or planning push is in scope. The release push
runs six CI jobs including publishing tests.

The lead owns Git and integration. Sol 6.1 High CDC checks the exact
release independently of the Luna 6 High implementation lanes. Keep
the previous scope, planning worktree and dedicated source branch
codex/p21-a02-composition. No Python execution. All new research
and replay logic must be Lykn.

A fresh fetch matched the clean release at d0ef1e3d. The reviewed
commit was its single direct child. Both binary diffs matched and
the 22 file digests matched the accepted tree after fast-forward.

## Release disposition

The lead verified the binary diff with SHA-256
`bfd2d9a2963563f1c700422f584d53ca762514c700a5e6008fced7c837db0ef5`.
The release CLI matched the accepted binary 98784a75. make check passed
2,497 Rust tests in 71 groups, 2,021 JavaScript and Lykn tests with 121
steps and 503 documentation tests. The cited-path gate passed on 66
documents. Deno 2.7.7 measured 121,048 gzip bytes against 122,880.
The lead replayed 184 outcomes using fresh release copies. Independent
CDC confirmed all 29 checks and 116 route outcomes. Research helpers
retain their unused-binding warnings.

A second fetch confirmed the direct parent. The ordinary GitHub push
advanced only release/0.6.x. [CI run 52053321743](https://github.com/lykn-lang/lykn/actions/runs/52053321743)
reported six successful jobs on 9bfb6d09f11c2f191ba51f42bb4e90a1be8dff70.
[Receipts](artifacts/release-9bfb6d09.tar.gz) have SHA-256
`24eeb4652ffb48334e2b9e137a955e72c1fa6d68ca87481c532efa45091e6c29`.
LC-03 and GC-03 may proceed.
