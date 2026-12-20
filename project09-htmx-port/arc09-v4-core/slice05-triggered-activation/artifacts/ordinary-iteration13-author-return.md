# Iteration 13 author return

## Frozen source

- Commit: `82eb5c2f980b84b47c85ca4801a0cb6b8f1ba927`
- Parent: `cf1637e2cde360b3d09f1746888879071ca635e8`
- Tree: `d9579dba2df87047d51315ada2b5bfdb1d2f382f`
- Worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`, clean after commit.
- Only committed paths: `examples/htmx-v4-host/fixture/trigger-server.lykn` SHA-256 `9fd4367cbaab1a68657f82ca6752549283ed426217027efc8811655ef0b79fc1`; `examples/htmx-v4-host/fixture/trigger-protocol.lykn` SHA-256 `d8006b5d7f4dda5845daa5a67eacd0bb57b3b0509c643b3d82e68bd7a18eaab9`.
- Fresh normal output: `trigger-server.js` SHA-256 `539f02a5fec36a9fb7f285be92aab5e905c74c9ccfa94c0a826291093794205e`; `trigger-protocol.js` SHA-256 `35c26018a8fda690e7ce0c7642ba36d71f8cad513a9a3f92d42a87598a783c18`.

## Gates

- Source server focused check and lint: exit 0, retained as `server-check.*` and `server-lint.*`.
- Source protocol final focused check and lint: exit 0, retained as `protocol-check-final.*` and `protocol-lint-final.*`.
- Example build: `build.exit` is `0`; `build.stderr` contains the successful “built” line. `build-final.exit` is also `0`. There was no iteration-13 build EPERM; that belongs to the preceding iteration and is not attributed here.
- Fresh emitted server and protocol Deno check/lint: all exit 0, retained under `deno-{server,protocol}-{check,lint}-final.*`. Lint outputs each say `Checked 1 file`.
- Pinned CLI SHA-256: `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`. Pinned Deno: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. PATH was `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin`; DENO_DIR was `/private/tmp/lykn-p09-s05-cc-iteration13/deno-dir`.
- Exact argv for each earlier focused check/build was not separately retained in this receipt directory. No command line is inferred from output names.

## Real protocol and server

- Protocol run command, cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`:
  `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno run --allow-net=127.0.0.1:8170 target/lykn/build/htmx-v4-host/trigger-protocol.js http://127.0.0.1:8170`
- The tool reported protocol exit 0. Raw stdout is `protocol-run03.stdout` and contains `status=protocol-pass`; raw stderr `protocol-run03.stderr` is empty. There is no separate original numeric exit file for this run, so exit 0 is tool-transcript-backed.
- Fresh pre-protocol `/health` was HTTP 200 with `attempts=0, arrivals=0, controlAttempts=0, runs=0`, retained as `health-before-run03.{headers,body}`.
- Radio positive: actual GET returned 200 for `/trigger/app/e3-radio`, exact case/source and ordinal 0, case/global attempt and arrival deltas 1/1. Radio negative: actual wrong value returned 422 with `accepted=false`, `reason=request-oracle`; case counts 2 attempts/1 arrival, global deltas 2/1, created slot `R0`, ordinal 0.
- Full protocol summary: `attempts=12, arrivals=6, controlAttempts=39, runs=5`. The authoritative receipt response is HTTP 200, full captured body `receipts-after-run03.body`; post-receipt `/health` reports controlAttempts 40 because reading receipts itself is a control request. Headers and bodies are retained in corresponding `receipts-after-run03.*` and `health-after-run03.*` files.
- First protocol attempt was an actual failure before app requests because Deno lacked read access to the source example’s `fixture/trigger-index.html`. Its `protocol.*` and `server-run02.stderr` evidence is preserved. Corrected server read grant included the exact cwd-resolved file `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/fixture/trigger-index.html`, in addition to prior approved read roots. Server-run03 stderr contains startup and Deno’s legacy request-signal warning; no behavior flags were changed.
- Server PID observed listening on 127.0.0.1:8170 was 59817. `kill -TERM 59817` command exited 0 and a subsequent `lsof` found no listener. The server launch session ID and server process exit status are unavailable; only the PID, TERM-command result, and listener disappearance are recorded.
