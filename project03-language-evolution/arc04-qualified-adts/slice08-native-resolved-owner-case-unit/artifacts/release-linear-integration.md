# Release 0.6.x linear history and native preparation integration

On 2026-12-13 the operator authorized rewriting only the three recent
December 13 merges on `release/0.6.x`, force-pushing that result and
fast-forwarding the independently accepted native semantic preparation.
The retained boundary is `7beed687abe12ddefe9a007b0003147b5a94d15e`.

| Original merge | Rebased sequence tip | Exact common source tree |
| --- | --- | --- |
| `2d0470ea` | `474615c2918cadddf02da5947910dd9cb17c760d` | `8b20abff437394deb08ebfc4fa111759eb9e7065` |
| `f0504067` | `fef3d9bd783e51e07ab26c9f676fc9617f13b608` | `692c4e6ae2dfe4cd9263a2cac1a8e4fb72c5af14` |
| `8a9a4e74` | `ab4d8d8ae2cb8fcb29b74be8369964dcc1eae26d` | `372ee31e3e8406759a8af6159ffd63968a791a5b` |

Three independent `git range-diff` comparisons account for all 26 original
non-merge patches, including the intervening plugin test fix. Each patch
matches. Git verifies no new merge commits after the retained boundary.
The checked candidate adds only the explicit linear-history and
published-rewrite rules in `AGENTS.md` at
`3bdca96c83bef9ff09d9d70f1ad306cc9efab672`. Sol 6.1 High independently
verified the committed checkpoints, ranges, recovery ref and guidance
delta. Cited paths passed for 64 documents and 601 historical citations.

The operator-authorized GitHub update used
`--force-with-lease=refs/heads/release/0.6.x:8a9a4e74db06e3e1ae5e2ceea7a469e53fa0f43a`.
A fresh remote query verified `3bdca96c83bef9ff09d9d70f1ad306cc9efab672`.
The local recovery branch `backup/release-0.6-before-linear-rewrite-20261213`
retains the full original tip and ancestry. A verified incremental bundle
was also captured under `/private/tmp/lykn-release-linear.582RixFr/`.
Older release ancestry and other GitHub refs were outside the rewrite.
The prior evidence records keep their original Git pins.

## Native preparation

The [accepted S08 source](../cdc-verification.md) `d8e75d81` was rebased
onto `3bdca96c`. Its sole replay `ead939c33ea62130b8904e9223c8b297a69b937b`
has a matching patch and a tree byte-identical to the accepted result
except for the new guidance file. The original S08 commit remains at
`backup/adt-s08-native-before-linear-20261213`. The native typed owner and
case increment starts from this rebased source.

Independent Sol 6.1 High accepted that exact rebased tree
`be9b9bdbbe5f637dd4f8b28ed8366e71df6bad9c`. Fresh focused CLI 12/12,
native analysis 115/115 and canonical `make check` passed. The full gate
included 1,956 Rust tests, 1,660 JS/Lykn tests with 73 steps, and 482
documentation tests. The compiled CLI matched the prior accepted binary
at SHA-256
`b35586f221b15bb9a9d9c23af0f1d1afaabc3a55a801eafbef6084a323800628`.
The sandboxed attempt could not fetch cold JSR test dependencies. The
unchanged network-enabled rerun passed.
[Independent rebased-candidate verification](release-linear-verification.tar.gz)
retains both attempts, the focused checks and exact source receipts. The
verified archive SHA-256 is
`a8e81ff0cd027983d5985ab297be0da6b792914737abe6791efc56dbd9b0397a`.

After the independent release of the build lease, local
`release/0.6.x` fast-forwarded from `3bdca96c` to `ead939c3`.
Committed citations passed again for 64 documents and 601 historical
citations. The checkout was clean. At that checkpoint GitHub was at the
verified history-and-policy revision `3bdca96c`.

The exact local release checkout built successfully with
`make build-release`. Its `bin/lykn` SHA-256 is
`e8b866f6fb2ea7d158f23d2c0df56403cf416ff428b08416e0261f7b41325042`.
That binary rejected the incompatible typed literal through `check`
with an empty stdout and compiled the complete inline-exported match.
The emitted module printed `hello`.

The operator then authorized the S08 push. After a fresh fetch verified
GitHub still at `3bdca96c`, a regular push fast-forwarded GitHub
`release/0.6.x` to `ead939c33ea62130b8904e9223c8b297a69b937b`. A fresh
remote query confirmed that exact tip.

The synchronized guidance is committed locally in main, the managed release
and planning worktrees, and the Lykn task worktrees used by this project.
The separate CLI plugin onboarding/Linux witness checkout retains its owned
review pin. It inherits the local repository's fast-forward-only Git defaults
and receives the guidance when rebased onto the rewritten release.
