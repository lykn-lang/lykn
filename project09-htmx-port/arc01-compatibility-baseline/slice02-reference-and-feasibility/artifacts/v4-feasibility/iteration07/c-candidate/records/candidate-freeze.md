# C iteration07 candidate freeze

Frozen 2026-12-16 before independent review. No C server or browser was started.

## Candidate identity

- Isolated root: `/private/tmp/lykn-p09-v4-s02-streams.iteration07.20261216`
- Candidate source/output root: `/private/tmp/lykn-p09-v4-s02-streams.iteration07.20261216/source-workspace`
- Immutable source/output tree inventory: `records/source-output-tree-inventory.txt` (135 paths; SHA-256 `0e37f1fa9155331c97d6045e2f71f48716de6d8086376313c704d3b94197f283`)
- Complete source/output file manifest: `records/source-output-manifest.sha256` (123 files; SHA-256 `d3f890f30fbe849e0603ccb876b8c2e4271edb47c92d4fa787c50cf7226fd63e`)
- Complete recursive baseline delta: `records/baseline-to-candidate-diff.txt` (expected diff exit 1; SHA-256 `b3f90ccf9e6dbbff429e1ef822b39de8adc6d31451a0a20d57fbd8e4c299043c`)
- Source delta summary: `records/candidate-delta-map.md`
- Original baseline manifest: `dd631bd62ec686a8ca0939b60c5b9db58016af0ed764683140a85580cf2a3ec8`, 115/115 files verified from its recorded base directory. The original baseline remains untouched.

## Tool and input identity

Exact pinned tool/upstream hashes and paths are in `records/tool-asset-identities.sha256`: Lykn CLI SHA `0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`; Deno 2.9.6 SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`; upstream HEAD `b3ad39a947fe6ee48dd5e9958959e24964dac430` and the three pinned htmx asset hashes. No package install or external source modification occurred.

## Captured source gates

Final raw argv/cwd/stdout/stderr/exit captures are `records/iteration07-{fmt,check,lint,build,dist}.{stdout,stderr}` and the exact invocations/results are summarized in `records/command-record.md`. All final source gates exited 0; generated startup, reader cleanup, event snapshots and server guards were inspected. These are generation/static readiness claims only. No HTTP protocol or browser behavior is claimed.

## Native-ready packet (only after independent release)

Run from `/private/tmp/lykn-p09-v4-s02-streams.iteration07.20261216/source-workspace`:

- Server: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-s02-streams.iteration07.20261216/source-workspace/target/lykn/build/htmx-fixture,/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist target/lykn/build/htmx-fixture/server-streams.js`
- Stalled protocol client, after server readiness: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-net=127.0.0.1:8115 target/lykn/build/htmx-fixture/streams-protocol-client.js`
- Native browser routes: `http://127.0.0.1:8115/?mode=classic&run=<unique-run-id>` and `http://127.0.0.1:8115/?mode=esm&run=<unique-run-id>`.
- C routes: GET `/`, `/health`, `/streams/receipts?run=<id>`, `/streams/persistent?run=<id>`; POST `/streams/receipt`, `/streams/ack`, `/streams/finite`; pinned upstream and built browser asset routes are listed in `fixture/server-streams.lykn`.
- Browser sequence: one fresh page per mode/run; wait for the observed readiness marker and enabled controls; exercise the preserved finite scenario; for persistent C click `Connect persistent GET` exactly once, read back exactly one actual initial GET plus `persistent-initial-held`, then click `Release held first connection` once. Continue the existing native frame/cursor/DOM/close/Finish oracles only after the initial release. Stop without retry if readiness, actual receipts, guard, timeout, protocol cleanup, or wire evidence is absent, duplicated, negative, or inconsistent. Root owns all IAB operation.

No command above was run. Before startup and after shutdown, the operator must compare the frozen manifest and complete tree inventory; no server may remain running after release. The browser and HTTP steps require independent release and are not authorized by this freeze itself.

## Freeze boundary

The candidate source/output tree and this return packet are immutable now. Any discovered source defect must be reported as a blocker for this candidate; this owner will not mutate, rebuild, or rewrite evidence after freeze.
