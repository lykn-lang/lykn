# S28 release promotion

Duncan authorized S28 release integration on 2026-12-18.
GitHub release had advanced sixteen commits from the original
`be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc` base to
`89b1ad72f16d4d7a0e18a15e3bc55c9924ff862b`, including qualified
ADT activation, explicit exports and declaration packaging.

The accepted task branch `codex/scoped-let-await` retains its
original history at `4be6c3ee307d674281461b81df7915fa13f943fc`.
On the integration branch `codex/s28-release-rebase`, replay of
the two accepted commits onto the latest release finished without
conflicts. The retained range-diff shows both patches equal.

| Original | Rebased |
| --- | --- |
| `ad609a62` | `6b57083c712da5c39f8b5736ea7eaed3c0c45def` |
| `4be6c3ee` | `44630d6c93f9e0a162894435f075a72b386a495e` |

The canonical release checkout fast-forwarded through the upstream
base to [`44630d6c93f9e0a162894435f075a72b386a495e`](https://github.com/lykn-lang/lykn/commit/44630d6c93f9e0a162894435f075a72b386a495e),
tree `37e1d8627ee6f2e8ef998447dc2cc5bc1abd048d`. Both task
patches and their cumulative 26 changed paths are preserved.

Sol 6.1 High independently accepted the exact release candidate.
Canonical `make check` passed with 2,256 Rust tests across 65
result groups, 1,805 JS/Lykn tests and 117 steps, and 491
documentation tests with 15 intentionally skipped blocks. All six
actual M6 populations and 20 delivery comparisons passed. The
first canonical attempt was denied filesystem access during the
sandboxed run. Its failure is retained; the complete retry with
normal host access and fresh receipts passed.

All 343 original evaluations (49 Sources across seven routes)
and seven raw-kernel rejection controls passed. An additional
seven-route witness composed the new qualified ADT resolution
with an awaited scoped-let value and checked/stripped boundaries.
The frozen expected results were `[8,"TypeError"]` checked and
`[8,4]` stripped, reproduced on every route. The original
legacy S14 witness also passed unchanged.

Both distinct initially empty Deno caches passed their transport
gates: 108 generator evaluations plus the strict negative and
26 scoped-let evaluations. The fresh standalone binary materialized
the delivery files, executed the macro trigger with result 42,
and provided the real compiler for the standalone replays. Three
changed JS mirrors matched their materialized copies exactly.
DD-37 measured 84,960 gzip bytes against the current upstream
92,160-byte (90 KiB) gate.

The [independent release packet](s28-release-validation.tar.gz)
contains the review, exact inputs and receipts. Its stable archive
was extracted and compared successfully (3,471 entries), with
SHA-256
`21763c74cb5ac07ddece7564845a467ba8a7cb49aef44481889fb5a7e5ea1917`.
The first archive attempt raced the live hosted watcher; the
verified archive excludes that live log and cache bodies.

After a fresh remote check, the normal fast-forward push to
`release/0.6.x` succeeded. All six jobs passed in
[GitHub CI run 50411145549](https://github.com/lykn-lang/lykn/actions/runs/50411145549)
on the exact integrated commit. The completed
[hosted CI result](s28-hosted-ci.json) records the SHA and job
conclusions. S28 release integration is complete.
