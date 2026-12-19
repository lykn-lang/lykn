# CC fixture author return

Frozen fixture commit: `303aeb32227b6308715321a359160b843d88373a`
Parent: `8edc648ff7e5cd96415bf9278939ee06696bd52c`
Branch: `codex/project09-arc09-core`
Source worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`
Worktree was clean after commit. This receipt does not authorize or record edits to the frozen source.

## Committed paths and SHA-256

- `examples/htmx-v4-host/fixture/sync-server.lykn` — `876b95da438496ce3f443f951177d81161acc985cec81c3605216a3625863adb`
- `examples/htmx-v4-host/fixture/sync-host.lykn` — `ae41f7e55809d798341ba4cc2fe1465fd2dc9ff94b93466bae8de2360afbbd48`
- `examples/htmx-v4-host/fixture/sync-protocol.lykn` — `0215c776dde277679973eb4ad696b7c6ee9208a5e0203a8a3ca3a5e2c28f4de3`
- `examples/htmx-v4-host/fixture/sync-prelude.lykn` — `e2d796db89b19798e83767014999d492928edb10686006f804199fb669081ebd`
- `examples/htmx-v4-host/fixture/sync-index.html` — `5b70ca7d7d0910364b2af241fff3715baa897f9233ce587c27cdbc11e87c9527`
- `examples/htmx-v4-host/fixture/sync-upstream-esm-entry.lykn` — `a0a025daa2c3fadf117237617b555efd557d7c0f40bd54025f711145e8cff31f`
- `examples/htmx-v4-host/fixture/sync-candidate-esm-entry.lykn` — `83b964d52e44c76ee315ba58a3553c4454bf3f1cb9e910de81ef2150eaa92387`
- `examples/htmx-v4-host/fixture/sync-classic-entry.lykn` — `ea800a201b14e998651db8a141cedfb13f0f4f39211d26f4c43878a1610a50d7`

Commit contains exactly these eight paths and the required contiguous coauthor trailers.

## Actual validation commands

All following source/build commands ran from `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`, with inherited environment and no task-specific environment overrides:

- `../../bin/lykn check fixture/sync-server.lykn fixture/sync-host.lykn fixture/sync-protocol.lykn fixture/sync-prelude.lykn fixture/sync-upstream-esm-entry.lykn fixture/sync-candidate-esm-entry.lykn fixture/sync-classic-entry.lykn` — exit 0.
- `../../bin/lykn lint fixture/sync-server.lykn fixture/sync-host.lykn fixture/sync-protocol.lykn fixture/sync-prelude.lykn fixture/sync-upstream-esm-entry.lykn fixture/sync-candidate-esm-entry.lykn fixture/sync-classic-entry.lykn` — exit 0, no findings.
- `../../bin/lykn build` — exit 0; generated output remained under ignored `target/lykn/build/htmx-v4-host/`.
- Native emitted-JS diagnostic: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno lint --rules-include=no-undef target/lykn/build/htmx-v4-host/sync-server.js target/lykn/build/htmx-v4-host/sync-host.js target/lykn/build/htmx-v4-host/sync-protocol.js target/lykn/build/htmx-v4-host/sync-prelude.js target/lykn/build/htmx-v4-host/sync-upstream-esm-entry.js target/lykn/build/htmx-v4-host/sync-candidate-esm-entry.js target/lykn/build/htmx-v4-host/sync-classic-entry.js` — exit 1: 73 `document is not defined` browser-global diagnostics; zero unused-name findings. Raw output: `emitted-no-undef.stdout`, SHA-256 `dfe8de404556330a59ca70851da03c328f1167fde082ebb5a22df4e3a931d387`.

Actual backend argv:
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A target/lykn/build/htmx-v4-host/sync-server.js 8151 /private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist /private/tmp/lykn-p09-s04-stage.CBf9HG/candidate /private/tmp/lykn-p09-s04-stage.CBf9HG/classic.js`

Actual protocol argv:
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A target/lykn/build/htmx-v4-host/sync-protocol.js http://127.0.0.1:8151`

Both ran from the example cwd above, with inherited environment and no task-specific overrides. The protocol client exited 0. Latest retained stdout is `final-protocol.stdout`, SHA-256 `27b48eb3bd136618514fdec00682cdf412cd59b603543260fb67ea29d43bfb11`. It records strict route/stage negatives, actual held HTTP responses, replace A's client `AbortError` with server-created late A response and subsequent C/D 200s, abortable A retirement, cleanup A/B1 actual abort+retire/B2 actual 200, and 14 global attempts (including one counted unknown nonstatic route) versus 13 application arrivals. Latest backend was deliberately stopped with Ctrl-C, exit 130. Deno emitted its legacy `request.signal` shutdown note; signal is recorded separately from explicit retirement. The server's 120-second deadline is failure-only and clears when the held waiter resolves.

Earlier protocol stdout was overwritten during iterative runs and is not retained as separate raw files. The currently retained file is the corrected run only. Backend stdout was observed in the tool transcript (`Listening on http://127.0.0.1:8151/`); shutdown note was also observed there, not saved to a dedicated server log. No old attempt is reconstructed or claimed retained.

## Prospective browser action table

No browser or IAB action was performed by CC. Root owns browser verification and the frozen served candidate.

- `default-first`: click A, B, C; mutate after B is queued; release A then B.
- `all-fifo`: click A, B, C; release A, B, C in order.
- `last-drop`: click A, B, C, D, E; release A then C.
- `replace-owner`: click A, B, C (replace aborts A), D; release A while C is held, then C and D.
- `abortable-owner`: click A, B, C; after A's actual abort/finally choose `retire` with slot A and wait for stage-complete, then release C.
- `independent-counts`: click A and B; release A; click C; release B then C.
- `cleanup-abort`: click A and B; remove A; release A; reattach the same A; dispatch abort on A then B; choose `retire` with slot B and wait for actual 204 readback; click B again and release it; finalize.

Controls are source A-E, `sync-release-slot`, `sync-advance-kind` (`release` or `retire`), mutate, abort-slot/abort, cleanup, reattach, and finalize. The server retire ACK waits for the actual retirement response receipt before re-enabling that source.

## Open scope

All eight RF rows remain OPEN. No row closure is claimed. Product/browser/ESM/classic acceptance, all seven browser profiles, root IAB release, and final full `make test-suite` remain for the root/CDC workflow. No root persistent server on 8150 or browser process was started by CC.
