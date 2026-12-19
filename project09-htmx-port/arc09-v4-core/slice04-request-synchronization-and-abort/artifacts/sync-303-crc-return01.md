# S04 sync fixture independent CRC review

Reviewed source commit `303aeb32227b6308715321a359160b843d88373a` (parent product `8edc648ff7e5cd96415bf9278939ee06696bd52c`), clean source worktree. Exactly eight owned fixture paths were present. Full source/emission/protocol review used the issued iteration02 prompt and frozen generated files. Root/IAB native run was not started by CRC.

## Pinned evidence

Source SHA-256:

- `sync-server.lykn` `876b95da438496ce3f443f951177d81161acc985cec81c3605216a3625863adb`
- `sync-host.lykn` `ae41f7e55809d798341ba4cc2fe1465fd2dc9ff94b93466bae8de2360afbbd48`
- `sync-protocol.lykn` `0215c776dde277679973eb4ad696b7c6ee9208a5e0203a8a3ca3a5e2c28f4de3`
- `sync-prelude.lykn` `e2d796db89b19798e83767014999d492928edb10686006f804199fb669081ebd`
- `sync-index.html` `5b70ca7d7d0910364b2af241fff3715baa897f9233ce587c27cdbc11e87c9527`
- `sync-upstream-esm-entry.lykn` `a0a025daa2c3fadf117237617b555efd557d7c0f40bd54025f711145e8cff31f`
- `sync-candidate-esm-entry.lykn` `83b964d52e44c76ee315ba58a3553c4454bf3f1cb9e910de81ef2150eaa92387`
- `sync-classic-entry.lykn` `ea800a201b14e998651db8a141cedfb13f0f4f39211d26f4c43878a1610a50d7`

The actual generated build lives under `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/`. `sync-host.js` SHA-256 `05d0d633d8d9ba18746845b42deac42edcb406b90e03d4b5b98145030ef1dff4`, `sync-server.js` `01c64e5920da717bb3769e505ee5025c2e99430103ac1ae16830e3e3c20a50d0`, `sync-protocol.js` `78d91275ab52a7e24d48d29dfea0b1ac8b9aa053f732cbf1b6cb68fd392b9528`, prelude `1f7dc1fa3b40735b27520f7ca723616b9688229cc2093b80fbd69bbac440458c`, candidate ESM entry `8193abf6d9cdb78bdc018f1d891510ef18716a9c5622a135601e1b89069a0dd4`, upstream ESM entry `8fa7d879e28babd46e65e4f6a35a8b5025e06b75c470865432ec589c351ec249`, classic entry `847d4858f912b22ac935a285b1ce35d0aa3afe326f2347a8c1312047990ecb02`. Root inventory `/private/tmp/lykn-p09-s04-stage.CBf9HG/sync-native-run/root.manifest.sha256` SHA-256 `9b14649aaf1b48ce937824d69a2985da3bce3d4c494eb334d5596567fecf3c27`.

Author-reported Lykn check/lint/build each exited 0. Emitted-JS Deno no-undef diagnostic exited 1 with 73 browser-global `document` reports and zero other undefined names; raw SHA-256 `dfe8de404556330a59ca70851da03c328f1167fde082ebb5a22df4e3a931d387`. Candidate entry imports root default/named and sync host, then explicitly mounts the candidate global; upstream ESM imports its own runtime and verifies actual global installation; classic entry uses global candidate. HTML loads the Lykn prelude before the host runtime and the module entry after core. No candidate five-module or classic-wrapper defect found in static emitted entry review.

Actual backend protocol raw stdout `/private/tmp/lykn-p09-s04-cc-sync-20261218/final-protocol.stdout`, SHA-256 `27b48eb3bd136618514fdec00682cdf412cd59b603543260fb67ea29d43bfb11`, is a retained real-Deno run with strict route/body/header negatives and ordinary release/abort/late-response positives. It verifies B1 abort + retire then B2 normal 200, but does not send a stale B1 retirement during B2. Earlier overwritten protocol run is not reconstructed. No fresh server/protocol rerun was performed.

## Findings

1. **[P1] Retirement gate accepts a stale repeated-slot retirement.** In `sync-server.lykn` lines 236–265, `/sync/advance` authorizes cleanup retirement by case `cleanup-abort` and slot `B`, tests only that some B waiter exists, then deletes the waiter and sets `abortedSlots` to B. Neither the request nor lookup is bound to arrival ordinal/generation. `sync-protocol.lykn` lines 197–213 retires B1, waits for B2, then sends `release-B`, so the passing 200 does not exercise stale replay. A second authenticated `retire-B` while B2 is held would consume B2's waiter and make app-request see `abortedSlots.includes("B")`, returning 204 for B2. The server records ordinals after the fact but does not use them as transition guards. This fails the prompt's exact repeated-B stale-retirement discriminator. Bind each gate to current expected ordinal/stage and echo/validate it; add the actual stale B1-retire-during-B2 rejection plus B2 normal200 check.

2. **[P1] Terminal failure disables manual controls but does not stop queued continuation or retire held backend work.** `sync-host.lykn` lines 41–63 sets `failed` and disables buttons (including release) on failure, but `failed` is never read elsewhere; no host hook or callback gates subsequent work on it. Product runtime's finally always calls queue continuation. If A fails while B is queued, B may still issue after A finally; if a stage/readback failure occurs while a server request is held, the disabled release control leaves it to the 120-second deadline. This contradicts the prompt's single terminal failure flag stopping later ACK/continuation and bounded failure retiring held resources. Native proof is pending, but the source control flow is definite.

Resource snapshots and context/body/reference checks are recorded with strict object comparisons and final counters/classes are checked; intermediate owner-aware counter snapshots are retained for root review. This receipt does not claim those snapshots have been observed in native runs. The two findings are fixture/protocol acceptance issues, not demonstrated product runtime defects. All eight RF rows remain OPEN; no source fix or RF close is requested by this CRC report.

