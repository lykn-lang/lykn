# Iteration15 author return

## Binding and scope

The source cwd for every source gate and commit was
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`,
branch `codex/project09-arc09-core`. Baseline was clean
`62a7f808a2fdba12f5169fbc57071c6e9ca48589`. The session’s attached cwd
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-11-source-module-imports/lang`
was unrelated and was not used for implementation, gates, or source provenance.
The earlier timed proposal remains unissued and quarantined; none of its c7
bindings or timing-* ownership was reused.

Intake read the complete iteration15 prompt, current slice plan and ledger,
the complete iteration14 stopped handoff, native stop and CRC, startup observer
plan lines 10–25, and the exact assigned host source sections for installer,
ready scan and after-init call. The host and frozen normal preimage hashes were
bound in the assigned worktree before mutation.

Only `examples/htmx-v4-host/fixture/trigger-host.lykn` changed. The ready
catch-up iteration retains `instrument-trigger-sources` and calls the existing
idempotent E4 installer only when the actual powered node id is `e4-owner`.
This happens before ready/control exposure. The original after-init call and
installer guard remain unchanged. No protocol, browser, package or other gate
was run.

## Source, commit, and unchanged inputs

- Commit: `29588dc997c2eb29ca05ddcd6209f3852ad8ae8f`
- Parent: `62a7f808a2fdba12f5169fbc57071c6e9ca48589`
- Tree: `5f369acfda42901d61cc3aaefecae79cb23d96d0`
- Final source SHA-256:
  `7152ec40fc4eae684efa92ab9726a740ab2e60a3bba654f114ed2d79fabda132`
- Fresh normal host JS SHA-256:
  `c110a0d01c343800c15cbdae3a59165ad6ad3d3c535ae04e52ceb30a66ba3693`
- Final source status was clean. Commit included only the authorized host path.

The actual unchanged source and emitted input hashes are:

- `trigger-server.lykn`: `9fd4367cbaab1a68657f82ca6752549283ed426217027efc8811655ef0b79fc1`
- `trigger-protocol.lykn`: `d8006b5d7f4dda5845daa5a67eacd0bb57b3b0509c643b3d82e68bd7a18eaab9`
- `trigger-server.js`: `539f02a5fec36a9fb7f285be92aab5e905c74c9ccfa94c0a826291093794205e`
- `trigger-protocol.js`: `35c26018a8fda690e7ce0c7642ba36d71f8cad513a9a3f92d42a87598a783c18`
- `trigger-index.html`: `3ea253296aa93468c971c345b841c5a6598ac4df2bf44d7149a720346c91c9f6`
- `controls-reader.js`: `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`

These match iteration13’s retained protocol inputs. Its protocol result is
retained only with its original provenance limits; no protocol rerun occurred.

## Focused gate commands and results

Pinned CLI:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn`,
SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.

Pinned Deno:
`/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`,
SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

The exact PATH was
`/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin`.
Each command used
`DENO_DIR=/private/tmp/lykn-p09-s05-cc-iteration15/deno-dir`.
Exit values below are the actual command-tool returns; no separate .exit files
were created.

1. Cwd: assigned source root.
   Argv: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn check examples/htmx-v4-host/fixture/trigger-host.lykn`.
   Exit 0. Raw files: `host-check.stdout`, `host-check.stderr`.
2. Cwd: assigned source root.
   Argv: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn lint examples/htmx-v4-host/fixture/trigger-host.lykn`.
   Exit 0, no lint findings. Raw files: `host-lint.stdout`, `host-lint.stderr`.
3. Cwd:
   `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`.
   Argv: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn build`.
   Exit 0 using the authorized narrow target-write escalation. Raw files:
   `host-build.stdout`, `host-build.stderr`.
4. Same example cwd.
   Argv: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno lint target/lykn/build/htmx-v4-host/trigger-host.js`.
   Exit 0, one file checked. Raw files: `emitted-host-lint.stdout`,
   `emitted-host-lint.stderr`.
5. Same example cwd.
   Argv: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check target/lykn/build/htmx-v4-host/trigger-host.js`.
   Exit 0. Raw files: `emitted-host-check.stdout`,
   `emitted-host-check.stderr`.

The normal build stderr contained only the successful built line. Emitted
readback confirmed the ready loop’s E4 call is before ready/control exposure,
and the after-init call remains present. Full S05 `make check`, package gates,
the native matrix and final acceptance remain pending.
