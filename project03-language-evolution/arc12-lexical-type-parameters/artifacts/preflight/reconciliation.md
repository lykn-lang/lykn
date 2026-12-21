# Planning reconciliation · 2026-12-21

The starting planning checkout had 58 commits unique to its history
and GitHub had 20. Preserve the original on the local branch
`codex/backup-planning-before-l1` at `398407a0926a0c71bf625f04d5aea9ab59d3ae48`.
The fetched GitHub tip was `11c4d7b962125f4b0cb1029904eb9147e16eabaf`.

Rebuild the remaining local history on that tip in an isolated worktree.
Retain 36 Project09 commits and four private planning changes for S13.
Separate the private portions of `79db6c3a` and `bc2c8c63` from material
already upstream. Preserve `d7f40073` and `b16dae4a` by replay.
The resulting tip `27f1be1517ca0486635a4a5eb81ab1655cb5804e` has the
same full tree as the starting checkout,
`8d1270f8fd161bd869db9984a7091c5d3b3018f1`.

After confirming a clean checkout, move canonical planning onto that
reconciled history. The two trees compare equal with `git diff --exit-code`.
The count against GitHub immediately after reconciliation is zero behind
and 40 ahead, without local merges. Retain both local recovery refs.
Subsequent Arc12 and concurrent Project09 commits are outside that count.
No publication. A later selective push must keep unrelated changes private.
