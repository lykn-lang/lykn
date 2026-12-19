# Slice04 sync fixture iteration03 — author return 1/5

Date: 2026-12-18. Source base `303aeb32227b6308715321a359160b843d88373a`; parent product remains `8edc648ff7e5cd96415bf9278939ee06696bd52c`. Final source commit `918b3204ebaa11dc0fd04beb28767badda41e5d4`, tree `05964ff37dfc638154fc6e5683931324b335eabb`; source worktree was clean after commit on `codex/project09-arc09-core`.

Only the three assigned files changed:

- `examples/htmx-v4-host/fixture/sync-server.lykn` SHA-256 `9821d975981663bd6c5a4980ada497f6427eb40ad8fa31ba52a6534def52a28a`
- `examples/htmx-v4-host/fixture/sync-host.lykn` SHA-256 `16cfb77200f812395a1effdd3ecf4244b309bfc00cec05fb1bd4223cb58ae0e8`
- `examples/htmx-v4-host/fixture/sync-protocol.lykn` SHA-256 `e87d49918d2457b30a24e5cd03f973fac5f7ba037cbc6290269d43846369820f`

Generated example output (ignored target files; source remains authoritative):

- `target/lykn/build/htmx-v4-host/sync-server.js` SHA-256 `7800e255cff29b958a445de4a30c93599c7f4c5f9531db40b6830b01c5514451`
- `target/lykn/build/htmx-v4-host/sync-host.js` SHA-256 `672240cbcb99daa1d7b3be88721b77c8f32ad18ca7f4027906f6d869af4e25d1`
- `target/lykn/build/htmx-v4-host/sync-protocol.js` SHA-256 `05391fcf8a588034b1d3fd5febf698d7515c6813bfd920f7da51188b33c80e51`

## Change and protocol evidence

`/sync/advance` requires exact ordinal in ordered query and body, validates it against the actual currently held occurrence for the slot, echoes it, and consumes only a matching waiter. The waiter settles with a per-occurrence release/retire/failure outcome; active held ordinals and timer records are cleared on settlement. Host advance reads the server's live occurrence view and checks the echoed ordinal. The cleanup protocol preserves the actual A→B1 abort/retire204→B2 held sequence, replays the B1 retire with ordinal1 while B2 ordinal2 is held, requires 409 and live held B2/timer state, then releases B2 for HTML200. A failure-only `/sync/fail` control validates method, ordered query, body, gate header, run/mode/nonce/case, marks only that registered run failed and settles all its current waiters with actual503 responses. Host `fail` is idempotent, disables controls, tries genuine saved request abort methods, makes a bounded failure-retirement request using the shared bounded JSON reader, and records cleanup failures. `htmx_before_request`, advance, finalization, and release action check the terminal flag.

Final actual protocol exited 0 and printed `protocol-pass` at `/private/tmp/lykn-p09-s04-cc-sync-iteration03/protocol-success3.stdout` (SHA-256 `9063cd407dd646a625afb1d0f3f6369a508d8b6d710e5174bf7929226d7e5ed3`); stderr is empty (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). It exercised the strict route/header/body/current URL negatives, held A release200, replace A abort plus actual late response attempt followed by C/D200, abortable A AbortError+retire204, cleanup B1 AbortError+retire204, stale B1 replay409 with B2 ordinal2 still held, B2 release200, and separate failure case: wrong-nonce failure400 leaves A0/B1 held with two timers; valid failure gate200 settles A/B to503, clears held/timers, and post-failure C is rejected422. This is backend real-HTTP evidence; it is not browser/IAB evidence.

Actual final protocol commands, both from cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`, inherited environment with no explicit variable override:

- Server: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A target/lykn/build/htmx-v4-host/sync-server.js 8151 /private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist /private/tmp/lykn-p09-s04-stage.CBf9HG/candidate /private/tmp/lykn-p09-s04-stage.CBf9HG/classic.js` (owned session stopped with Ctrl-C after protocol).
- Protocol: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A target/lykn/build/htmx-v4-host/sync-protocol.js http://127.0.0.1:8151` (exit0).

## Final gates

All final commands used the same example cwd noted above. `../../bin/lykn check fixture/sync-server.lykn fixture/sync-host.lykn fixture/sync-protocol.lykn` exited0; output is in `check-final3.stderr` SHA-256 `357a6fb85e286db2aff9ea98c6ad6f1b2aaca642f810678f6ec23fc36c2c6f01` (wrapper directs Lykn stdout through stderr). `../../bin/lykn lint fixture/sync-server.lykn fixture/sync-host.lykn fixture/sync-protocol.lykn` exited0, no findings; `lint-final3.stderr` SHA-256 `5fcd0667fc8ad8858e9188833d9d31aa2d5c8a2f781b578386082000b2044855`. `../../bin/lykn build` exited0; `build-final3.stderr` SHA-256 `136812b36e7885101be2d8e5db72f7799eeb8996480043ba6a0121253a34861c`. Emitted module lint `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno lint target/lykn/build/htmx-v4-host/sync-server.js target/lykn/build/htmx-v4-host/sync-host.js target/lykn/build/htmx-v4-host/sync-protocol.js` exited0, “Checked 3 files”; `deno-lint-final3.stderr` SHA-256 `f1ceb13c7c95afab86ef305e6680ede5175e5cebb631874e9595f77b66cca5ca`. This is the regular Deno lint invocation, distinct from historical no-undef browser-global diagnostics. `git diff --check` exited0.

## Retained failures and limitations

Earlier actual runs are preserved with distinct names, not overwritten: initial parser failure in `focused-check.*`; initial stale replay diagnosis in `protocol-diagnosis.*`; the 409/B2-held run whose assertion failed because the view's Map projection was `{}` is preserved in those files; `protocol-final2.*` records the first terminal failure case that passed but failed only its then-wrong receipt denominator; `protocol-final.*` is the preceding pass of stale logic but before the full failure case. These were corrected in the final source and followed by a fresh successful protocol. A normal sandbox server bind attempt on8151 returned `PermissionDenied`; the authorized escalated native Deno run succeeded. No source/product/package/full-suite/native-browser re-run was made beyond the assigned gates. The old303 protocol stdout overwrite history remains as disclosed in `sync-303-crc-return01.md`; it was not reconstructed.

All eight Slice04 RF rows and all ten Arc09 VC rows remain OPEN. The seven existing browser profile sequences and action mappings are unchanged; this fixture protocol only establishes actual backend/control behavior. No native UI or RF closure is claimed.
