# S02 · Local acceptance

[Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Sol CDC independently accepted the Luna implementation on 2026-12-26
at `2400fa8b30ce7d982b92d8d1e2cc87526c248128` on
`codex/p03-a22-constructors` in `lang/.worktrees/p03-a22-constructors`.
Lead and CDC verified tree `d2b0b30968b85e8643cc88b4cc252f541a1f5aca`.
The [test correction](cc-prompt-iteration01.md) changed only names.
The [packet](artifacts/modules.tar.gz) has SHA-256
`9b91c8e2ad8727cd3b6e4162bb2c85b11b91f133e18c1d0fb1b9fbb312781534`.

- MG-01 and MG-02 passed. Independent native suites passed 7 and 5,
  Deno passed 62, and four fresh module routes preserved metadata and
  values with 12 negative checks and the expected default refusals.
  Both receipt example manifests ran from fresh outputs. Introducing
  Cancelled invalidated a stale barrel. After rebuilding, the consumer
  correctly required a new arm. Adding that arm restored output `paid`.
- MG-03 passed. Compiled quasiquote retains keyword nodes, including
  nested entries. CDC checked literal, unquoted and spliced declarations
  plus twelve malformed controls. Lead isolated each macro in its own
  process after shared registration caused duplicate-definition errors.
  The optimized CLI and fresh JS compilers passed 12 executions and
  four string-impostor refusals. The D-2612-QKEY replay passed 12/12.
  DD-37 measured 117,270 bytes under pinned Deno 2.7.7.
- MG-04 independent decision received. Keep D-2612-IBDG separate.
  Standalone quasiquoted string expansion also failed before the change.
  No broader macro or release claim. S03 and S04 await discussion.

To inspect, extract the packet into an empty directory. Compare
`target/a22-s02-lead/original.log` and `release.log` using the captured
`data` folders. Use `control/old.log` and `qkey-fixed.log` for the older
issue. The corresponding compiler inputs and observer sources are
included. Caches, compiler binaries and package builds are excluded.
