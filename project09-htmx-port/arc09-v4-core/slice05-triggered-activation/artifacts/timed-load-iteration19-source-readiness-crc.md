# S05 iteration19 independent source and staged readiness CRC

## Exact reviewed inputs

- Assigned worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`.
- Commit `7f8330a18480c248eec6fdce1b81a1215f0e3c5f`, parent `256e3599672d53e5084a5dfca39818e5f193ebc4`, tree `fd3e02c84510e0f33535bc88442a7b10c8837d67`; independently read clean status and matching `HEAD`/tree.
- Only changed source path is `examples/htmx-v4-host/fixture/trigger-timed-host.lykn`, SHA-256 `d2c23adbe07fb12a1cfabbbe43293d0cb62d944c9c85ff0fdab701dbcf9febf3`.
- Actual normal TIMED host output is `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-host.js`, 1606 lines, SHA-256 `5b82c4b84668aec22d5ffcc0c7b42189a552dbc2475c74a40e50866618c59048`.
- The pair matches the fully reviewed source/output and the two-field control-state delta against preserved cbbf/25d8 snapshots. The new control predicate requires Start present, connected, disabled for the 13 manual-start cases and absent for startup-load; Release is present, connected, hidden, disabled only for poll-swap and pending-cleanup, and absent for the other rows. No other source/output diff is present against those snapshots.

## Readiness review

The full current Lykn source and generated TIMED module were reviewed across all 14 programs, the 29-app case map, source/config/original-event map, lifecycle phases, finalizer, actual internal and selected public API references, submit-signal phases, delay bracket, poll retirement, force generation, held ordinal-zero advances, cleanup and terminal handling. I found no deterministic source/output blocker. The earlier three-site-only characterization of the await-guard update was corrected after a complete reread; the actual guard pass is broader and the complete pair was re-reviewed.

The current focused source check/lint, normal example build, and affected emitted-module Deno check/lint all exited 0 according to the exact author-return at `/private/tmp/lykn-p09-s05-timed-cc19/author-return.md` (SHA-256 `b002f1825d5c73c591142a8f50320e493227c80ce37e5d8c7e54c007e317ec5d`). The frozen metadata companion is `/private/tmp/lykn-p09-s05-timed-cc19/frozen-return.md` (SHA-256 `a4d22d37...60151`). Both required contiguous commit trailers are present as recorded there.

## Copied root and served module graph

- Frozen root: `/private/tmp/lykn-p09-s05-timed-root04.cNfqPUkA`.
- Run evidence: `/private/tmp/lykn-p09-s05-timed-run04.5TS15Fur`.
- Root manifest: `root-tree.sha256`, SHA-256 `1a831e8db5d30532e3347a216923770117ab812565c5abdc29cd07d11eae6617`; independently ran `shasum -a 256 -c` from the frozen root and all 32 entries passed. This includes the exact reviewed host output. The copied predecessor manifest and the new manifest differ only at that host output.
- Served graph check used the pinned Deno binary `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`, from the frozen root cwd. The recorded actual argv is in `served-entry-check/process-argv-approved.txt`; it served/checked the exact three entries through loopback port 8201. The check completed with tool exit 0 and fetched 12 modules including all entries, upstream ESM, timed host, controls reader, and the six candidate ESM modules. It establishes served module resolution/syntax for that graph; it does not execute browser behavior, the plain prelude, or the classic IIFE.
- The sandbox process-argv probe exited 126 and is preserved; a narrowly scoped same-PID metadata read succeeded and recorded the argv/cwd. The owned process was stopped; listener check was empty and the post-stop 32-file manifest check exited 0.

## Retained backend input applicability and limits

The current copied HTML is the corrected committed HTML SHA-256 `e9a79d595da2de789989ed04660386be1d804a6d7d53f323e0f5eda7a8d8d566`. The actual validation-only backend follow-up is `/private/tmp/lykn-p09-s05-timed-cc16/backend-final-html/author-return.md`; its pre/post six-input records match, protocol client exited 0, and it preserves 14 cases, 29 normal apps plus the held failure-retirement probe, and nine rejected app-oracle cases. The external health capture raced the receipts request (49 controls); the protocol's own internal 48-control assertion passed. The earlier backend component receipt using HTML `ac732...` is not the current HTML proof and is not relied on here. Server, protocol, HTML, reader, prelude, entries, upstream assets, candidate package and classic IIFE retain exact copied-root identities recorded in the author receipts and verified by the 32-file manifest.

No native/browser mode has run. This receipt is source/output and copied served-graph readiness only; native release and results remain the root operator's separate lane.
