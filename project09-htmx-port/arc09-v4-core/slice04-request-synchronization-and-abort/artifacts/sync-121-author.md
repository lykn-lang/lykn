# Slice04 CC return2 host receipt

Date: 2026-12-18. Scope: `examples/htmx-v4-host/fixture/sync-host.lykn` only.

## Source lineage and frozen identity

- Pre-companion iteration04 commit: `3da67c8fffe1b69bb9bcbd4daaaa765d91c409db`.
- Detached-finally witness companion commit: `12135cc840ecf310322efacf2a979deb2fdb2e68`; previous commit preserved, not amended. Commit contains exactly the one authorized path, 46 insertions; branch `codex/project09-arc09-core`, tree clean after commit.
- Final source SHA-256: `9e090259833bd40d31f9000f605693d5444f07c90e936b65f9dc223fc16142f4`.
- Final pinned-build host JS SHA-256: `b7faabbc3435d8ab457929b33fea3ef9ac51455a7f532259f01cc3e39aa05da8`.
- Pinned-build adjacent output hashes: sync server `7800e255cff29b958a445de4a30c93599c7f4c5f9531db40b6830b01c5514451`; protocol `05391fcf8a588034b1d3fd5febf698d7515c6813bfd920f7da51188b33c80e51`; prelude `1f7dc1fa3b40735b27520f7ca723616b9688229cc2093b80fbd69bbac440458c`; classic entry `847d4858f912b22ac935a285b1ce35d0aa3afe326f2347a8c1312047990ecb02`; candidate ESM entry `8193abf6d9cdb78bdc018f1d891510ef18716a9c5622a135601e1b89069a0dd4`; upstream ESM entry `8fa7d879e28babd46e65e4e6f35a8b5025e06b75c470865432ec589c351ec249`.

## Authored host behavior

Iteration04 added null-safe failure disabling and failure-only backend retirement; authoritative held-ordinal use and strict live-view/ACK identity echo across awaits; failure checks preventing PASS/resurrection; real `htmx@after@process` body readiness and one-time handlers-installed gating; and cleanup-abort listener reuse/resource predicates. The companion installs a real document `htmx@finally@request` listener before readiness. For cleanup-abort it correlates actual `event.detail.ctx` with saved original A/ctx/request, synchronously records scalar event type, document target identity, original source identity, strict context/request identity, original A disconnected state, and count. It does not serialize native objects or fabricate a witness. Finalization requires exactly one matching record and exposes it in trace. No backend protocol rerun occurred.

## Correct pinned gates

CWD: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`.

Environment: `PATH=/usr/bin:/bin:/usr/sbin:/sbin:/private/tmp/lykn-p09-s01-tools.ehSZ5Z`; `DENO_DIR=/private/tmp/lykn-p09-s04-cc-sync-iteration04/deno-cache`.

Compiler explicitly invoked by absolute path: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn`; SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.

Actual commands and exits:

- `'<absolute target/release/lykn>' check fixture/sync-host.lykn` — 0.
- `'<absolute target/release/lykn>' lint fixture/sync-host.lykn` — 0, no findings.
- `'<absolute target/release/lykn>' build` — 0.
- `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno lint target/lykn/build/htmx-v4-host/sync-host.js` — 0, checked one file.
- Same Deno command with `--rules-include=no-undef` — 1, 73 browser-global `document is not defined` findings. This is a separate diagnostic, not the regular lint result.
- `git diff --check` — 0 before commit.

Normal emitted inspection confirmed listener registration at generated line 70, saved-A lookup and synchronous scalar capture at lines 72–78, and the exactly-once final predicate at lines 471–479.

## Tool correction and retained evidence

The first successful companion gates used the debug binary through PATH: SHA-256 `8f257c42396d26cd66c34cbe79ecbb0244c2d99c9964d9eec7a8e1e85d4116ef`, contrary to the required release pin. Before correction, the actual output tree was copied to `/private/tmp/lykn-p09-s04-cc-sync-iteration04-companion/pin-correction/pre-pin-output/htmx-v4-host`. The exact absolute release compiler was then used for all affected focused gates and the example build. The complete generated `.js` and `.d.ts` manifest comparison returned diff exit 0; every output was byte-identical. Thus the pinned host and adjacent output hashes above match the corrected actual build.

Two preserved early invocation mistakes exited 127: initial reduced PATH did not resolve `lykn`; a second attempt used `./target/debug/lykn` from the example subdirectory. Corrected debug invocation then passed, but those results are superseded by the absolute pinned release results above. Original attempted outputs and all corrected stdout/stderr are retained without overwriting:

- Companion attempts/evidence: `/private/tmp/lykn-p09-s04-cc-sync-iteration04-companion/`.
- Pinned correction logs and pre/post manifests: `/private/tmp/lykn-p09-s04-cc-sync-iteration04-companion/pin-correction/`.
- Pre-correction generated graph snapshot: `/private/tmp/lykn-p09-s04-cc-sync-iteration04-companion/pin-correction/pre-pin-output/htmx-v4-host/`.
- Earlier return2 raw gates: `/private/tmp/lykn-p09-s04-cc-sync-iteration04/`.

The historical iteration03 inherited DENO/cache location was not recorded; no reconstruction or inference is claimed. No source changes, protocol run, browser action, cache cleanup, or global mutation occurred during the pin correction. All eight RF rows remain open.
