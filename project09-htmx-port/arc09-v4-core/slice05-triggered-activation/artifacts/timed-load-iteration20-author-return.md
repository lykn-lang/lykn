# S05 iteration20 CC return

## Frozen source and commit

- Prompt: planning `arc09-v4-core/slice05-triggered-activation/cc-prompt-iteration20.md`, planning commit `09c29fdcf96d0d9fcfac45b01a91e49540cd3c0a`, SHA-256 `3dab83675747514ce7dfce881641a12ef127542340f9d31ddf497f48e1a4b560`.
- Source worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`.
- Commit: `c326f663e8cb3af190bfaaa93cac6ccfbeadb29d`, parent `7f8330a18480c248eec6fdce1b81a1215f0e3c5f`, tree `a3d0706b76fdb74bd840ad41edb66810d48395b7`.
- Only committed path: `examples/htmx-v4-host/fixture/trigger-timed-host.lykn`, SHA-256 `bc3b2c037634a647d2ff3241f6cc683e994ffe02fa35eb9a161c324d588a2a9f`.
- Normal generated output: `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-host.js`, SHA-256 `5eb5266cbaae1fe28c761daa80f3a0007b430bf3fcb0e2dd72036307559f9930`.
- Both final bytes are saved and hash-matched at `/private/tmp/lykn-p09-s05-timed-cc20/final-pair-02/{source,target}/trigger-timed-host.*`. Post-commit status was clean.
- Required co-author trailers are contiguous in the commit message. No Git identity configuration was changed.

## Intake record and contract

The complete pre-edit readback is `/private/tmp/lykn-p09-s05-timed-cc20/pre-edit-intake.md`. It records exact planning/source state, full/section/data input coverage, tool pins, and the binding contract. Full current host source was loaded in contiguous ranges through line 1,632 before edits. The iteration19 author return supplied the actual gate recipe and unchanged-input identities.

The single shared transport now serves both existing paths. Poll-swap retains its fresh held view, ordinal-0 waiter/timer and consumed Release checks, then calls `send-held-advance` with `release-poll`. Pending-cleanup keeps the direct `send-held-advance` call after its current arming/setup and before its first await, with `release-cleanup`. The shared helper preserves URL/query order, headers, body, 2,500 ms `AbortSignal.timeout`, bounded JSON reader and raw successful ACK guard. It constructs options after existing active/permission guards, takes the call timestamp immediately before the sole Fetch, and has no trace or DOM operation between the timestamp and Fetch.

The Fetch/body-read catch records which operation rejected, actual available response status, actual error type and string name/message, call/fetch/return timestamps, request identity, and then-current failure state. It then throws the same rejection value. Fulfillment publishes actual status and own-presence/type/scalar projections for accepted, runId, mode, nonce, case, stage, ordinal, arrivalCount, globalAttempts, globalArrivals and reason before terminal and unchanged strict raw ACK guards. Malformed/null ACKs are safe to project; recorder/ACK/terminal work remains outside the transport catch. The first failure latch captures one browser-clock stamp, exposed in `case-failed` and subsequent advance outcome observations. An already-failed case can still observe a late result but cannot resume normal work.

## Final gates

Pinned compiler `target/release/lykn`, SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
Pinned Deno `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
For Deno/build commands, `DENO_DIR=/private/tmp/lykn-p09-s05-timed-cc20/deno-cache` and `PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin`.

| Gate | Exact argv | CWD | Exit and retained raw output |
| --- | --- | --- | --- |
| Final source check | `target/release/lykn check examples/htmx-v4-host/fixture/trigger-timed-host.lykn` | assigned source root | 0, 62 top-level expressions; `gates/check-04.{stdout,stderr,exit}` |
| Final source lint | `target/release/lykn lint examples/htmx-v4-host/fixture/trigger-timed-host.lykn` | assigned source root | 0, no findings; `gates/lint-04.{stdout,stderr,exit}` |
| Final normal build | `env DENO_DIR=/private/tmp/lykn-p09-s05-timed-cc20/deno-cache PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin /Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn build` | assigned `examples/htmx-v4-host` | 0; `gates/build-04.{stdout,stderr,exit}` |
| Final affected Deno check | `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/controls-reader.js` | assigned `examples/htmx-v4-host` | 0; `gates/deno-check-03.{stdout,stderr,exit}` |
| Final affected Deno lint | `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno lint target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/trigger-timed-upstream-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-candidate-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-classic-entry.js` | assigned `examples/htmx-v4-host` | 0, checked 7 files; `gates/deno-lint-03.{stdout,stderr,exit}` |

An earlier normal-build attempt (`gates/build-01`) exited 1 with `Operation not permitted (os error 1)` writing the compiler-owned host output under `target/`. The exact pinned command then succeeded with the assignment-authorized narrow escalation; successful intermediate build logs are retained as build-02/build-03, and build-04 is the final source/output pair above. The first full Deno checks after that first successful output were later superseded by final check/lint 03 after the final source edit. No source or generated output was hand-edited. `git diff --check` exited 0 before commit.

## Source-to-emission audit and preserved scope

The final normal output emits `releaseHeld` with the original wait/live-view/consumed-permission/held-ordinal/waiter/timer guards followed by one `await sendHeldAdvance`. `sendHeldAdvance` emits the original request construction, active and release guards, then timeout options, followed immediately by `performance.now()` and the sole `fetch(url, options)` call. Its only catch spans Fetch and the bounded reader. Rejection publication and identity-preserving rethrow are outside that catch. The fulfilled path projects actual ACK fields and stamps before `requireActive` and the prior strict response/ACK comparisons.

`continuePollSwap` still awaits `releaseHeld(..., "release-poll")` before its existing after/finally/swap and replacement work. `runPendingCleanupRelease` still invokes `sendHeldAdvance(..., "release-cleanup")` directly after its existing arm/setup and performs no intervening await before the helper’s Fetch. Its ACK, cleanup timestamp, DOM, settlement and quiet checks remain in their original order.

The source diff is confined to that delegation/helper and the failure-latch timestamp/state field. The 14 app counts remain `3,2,2,2,2,1,1,2,3,4,2,2,1,2` (29 total). The first-row C/D/E schedule, all row stimuli/effect boundaries, and common finalizer were untouched. The unchanged map is: delay-reset C/D/E; throttle-tail A/C; throttle-submit A/S; cross-default S/R; cross-replace S/R; cross-filter A; hx-on-independent A; every-preserves-delay every/input; poll-adjacent-direct poll1/poll2/restarted; poll-spaced-force poll1/poll2/click/restarted; poll-swap poll1/replacement; startup-load immediate/delayed; pending-force P; pending-cleanup cleanup-held/replacement.

Unchanged server/protocol/HTML/reader/entry/product inputs are retained by the exact identities listed in the iteration19 author return; no backend/protocol or browser run was repeated. No Fetch/body rejection was injected: late-failure behavior is static source/emission review only. No browser, receiver, native matrix, package or full suite was run by CC. Independent CRC review, CDC’s copied served graph and root’s four-mode matrix remain separate/pending evidence, not claims made by this author return.

## Historical mutable checkpoints

The earlier generated output `39b193b2117a3c794854ab3c944ffc3ed5e6b76ac413e142cfd734ea5b0d7d30` is retained at `/private/tmp/lykn-p09-s05-timed-cc20/output-before-final-order-change-39b193b2.js`. Its exact paired source was not separately saved before a later option-order adjustment; that intermediate output has no final-pair or acceptance applicability. The final pair above was separately copied and hash-checked before review. No source was changed after commit.
