# CDC retrospective

2026-12-13. The collaboration used framework 3.2.0 and the Operator's
Sol/high and Luna/high arrangement. The exact issue is already fixed on
the current release, with targeted regression evidence delivered at
`1a1cb052`. See the [reproduction](artifacts/reproduction-and-verification.md)
and [independent review](cdc-verification.md).

The issue comments correctly described an older release. Replaying the
identical exported and local forms on pinned artifacts separated an
already-delivered repair from a real coverage gap. The old compiler
failed the new exported test, establishing that the regression can
detect the missing field. The added getter and guard controls prevent
constructor assignment order from hiding a metadata error.

The independent reviewer also encountered an old debug CLI that still
failed even though the worktree contained the repair. The full gate
later encountered the release-mtime freshness diagnostic after the
test-only commit. The disposable checkout's scoped CLI rebuild restored
the established gate. No production source changes were needed for
either recovery.

For later compiler maintenance, confirm executable provenance before
using a worktree output as evidence. Run the original input on current
and historical builds before defining a production change. The route
map here also shows which public and native consumers require separate
proof.
