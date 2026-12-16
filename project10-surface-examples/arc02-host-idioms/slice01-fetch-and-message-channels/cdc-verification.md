# Fetch and message-channel independent verification

Exact candidate `45af7b2273aaf519f7d677eed8fa84c8c8287d8e` on
`codex/project10-surface-examples` in the managed
`lykn-project10-surface-examples/lang` worktree. Independent review by
`p10_starter_review`, Luna 6/high, separate from implementing context
`p10_starter_cc`. CDC verified the exact source and ran the full gate.
The layout decision is open.

| Row | Disposition and observed evidence |
| --- | --- |
| FC-01 | Pass. Exactly three additions and no config, dependency or permission changes. The reviewer inspected all five pinned LFE inputs and the file-specific MIT-style permission notice. All eleven approved examples are byte-identical. |
| FC-02 | Pass. In a private space-free archive, real Lykn check, lint and run each exited 0 for all three. Exact outputs below. Inspection of compiled JavaScript confirmed actual Fetch call ordering, reply direction through native ports, one-shot listening before posting, and both closes in finally for each message demo. |
| FC-03 | Ready for Operator review. All three read-only previews and `fmt --check` exit 1 confirm differences. Source hashes match before and after. [Layout review](artifacts/layout-review.md) records the candidate. |
| FC-04 | Pass. Local source is clean and diff check passed. Full `make check` completed at the exact source pin from a space-free checkout. |

## Runtime and gate receipts

The reviewer reran the pinned release CLI with Deno 2.9.6 and a private
Deno cache. From the same committed source CDC independently ran
`bin/lykn check` and `bin/lykn lint` for the three source paths, and
`bin/lykn run examples/surface/FILE.lykn` without additional flags.
All executions exited zero. Exact stdout by file:

- `fetch-sequential-and-concurrent.lykn` printed
  `{"sequential":["first","second","café"],"concurrent":["first","second","café"]}`.
- `message-channel.lykn` printed
  `{"oneWay":"hello","request":"ping","reply":"pong"}`.
- `message-counter.lykn` printed `[1,2]`.

Native Fetch initiated each sequential request after awaiting the previous
body. The concurrent path called the reader for all inputs before the
aggregate wait. The real port runs terminated promptly; compiled cleanup
calls closed both ports. The two message runs emitted the known compiler
unused-binding advisories on stderr, while lint had no findings.

The exact-pin normal `make check` passed in the verified space-free clone.
Build, lint and Rust tests passed, alongside 1,592 suite tests with 73 steps
and 482 documentation tests. These three examples remain layout candidates.

## Async refinement and linear rebase

Independent review reproduced the whitespace-only requested layout at
`1c2a67c9f60a756578cbaea19b7871d74f50c9e4`. Its three async wrappers
each contain a nested complete func, and the real compiler produced
byte-identical JS before and after the layout change. Fetch check,
lint and run passed in a private snapshot.

CDC verified that the GitHub and local `release/0.6.x` tips both resolved
to `9e67f9800a15e6747977ea5ba83a0ae389d8a4cf`. GitHub allowed rebase
and squash, with merge commits disabled. No remote task branch was
present. The task range relative to its old base `64161801` had ten
commits and zero merges. The old base was outside the new release
ancestry, so CDC preserved recovery branch
`backup/project10-pre-linear-rebase-1c2a67c9` and explicitly replayed
only the task range on top of the verified release tip. The result is
`6d71fa0c6687bd684b8ea53789678a5dad0ad79a`.

Git range-diff marked all ten patches equal. The binary patch and all
fourteen example files compared byte-identical before and after the
rebase. The release tip is an ancestor, the release-to-task range
contains ten commits and zero merges, and the worktree and diff checks
are clean. The branch inherits the release's linear-history AGENTS.md.
The reviewer independently confirmed the exact new base, source scope,
layout and byte-equivalence.

At the rebased pin CDC rebuilt the actual compiler and ran `make check`
in a space-free checkout, with all Rust, build and lint gates passing,
1,660 suite tests with 73 steps and 482 documentation tests. The rebased
compiler produced the same JS before and after the Fetch layout change.
All 14 direct checks, lints and runs passed. Every stdout line matched
its earlier oracle, and the two host messaging runs retain their known
unused-binding advisories. The revised host layout candidate is ready
for the Operator's golden adoption decision.

## Operator decision

The Operator approved freezing the revised host batch on 2026-12-13.
The approved revision and source hashes were rechecked at `6d71fa0c`.
The source files did not change after exact-candidate verification.
