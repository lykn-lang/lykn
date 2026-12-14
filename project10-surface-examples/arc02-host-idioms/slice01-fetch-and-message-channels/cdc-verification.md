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
