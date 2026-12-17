# Project09 Arc09 Slice02 final pass 05 and amendment return

## Source and authorization

- Canonical source worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`
- Branch: `codex/project09-arc09-core`
- Final source commit: `408960e46dad9e581111b71e3e63e7fc42b248ab`
- Parent: `15d0c8114b6590bee7bac668f7650683db3014f1`
- Tree: `13ea24c38d6818facc5698ab8bdfaff0fd07dcf1`; source status clean.
- Only the two authorized files changed in final pass/amendment: `lib/htmx/v4-runtime.lykn` and `examples/htmx-v4/fixture/observer.lykn`.
- All eight RFs remain open. No source integration, push, publication, or release was performed.

## Focused source evidence

- CRC cleared corrected static review03: `/private/tmp/lykn-p09-s02-r05-amendment-static-review-03`; exact 23-file inventory SHA-256 `b01949d35ee9709136f275665dfeb205b0d653898f05f4943a939e2ca095ed16`.
- The reviewed source/kernel/emitted JS and pinned parser results are included in the evidence archive. CRC found no source fix needed after correcting lifecycle event meta-character dispatch/listening and separating canonical lifecycle labels from actual wire event.type.
- Pinned native parser: esbuild 0.25.5 binary SHA-256 `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`; final affected 16-JS parse exit 0.
- Preserved final run gate records and exact inputs are in attempt25; cache contents are excluded from the archive.

## Full gate and affected package evidence

- Canonical full gate command: `make check`; cwd is the source worktree above; actual exit 0. It ran on commit 498eefc393b694f067ad8ea7b7e91012dcb6eb9e at tree `13ea24c38d6818facc5698ab8bdfaff0fd07dcf1`. The later commit `408960e...` amended only the message to make the required two trailers contiguous; parent and tree are identical. No full-gate rerun was performed.
- Full gate log: `target/lykn/arc09-s02/attempt24/logs/make-check-01.log`, SHA-256 `52fd2c448aa8650392df1676f54f050cb4710664fa39608cdc258b9be72fa83f`. It records 1775 suite tests passed, 486 docs tests passed, and all checks passed.
- Affected build, dist, example build, staged consumer info/test with owned resolved lock and frozen lockfile, and pinned Deno classic bundle each exited 0. Individual logs and their source/input hashes are preserved.
- Source Deno lock SHA remained `89a16852b41ef458c283c0ec88d49f82b9a158f61f9c88df9d83692754afc8dc`. The staged owned lock was resolved from the retained source-lock copy and used frozen for test; both pre-test resolved lock and post-test lock are included.
- Compiler target/release SHA `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`; Deno 2.9.6 binary SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

## Served root and native outcome

- Frozen served root: `target/lykn/arc09-s02/served-root-02`, exactly 27 files. Relative manifest SHA-256 `2dc52163610b0dde31e0bd463e8cb6787dfff65272f76d9ed028ac3d19ea8834`; all entries verified after the native run.
- Fresh guard PID 65883/session 39989, URL `http://127.0.0.1:8139/?mode=upstream-esm`, runId `8e4b5922-6fd4-4ddd-9692-902e4a74dcc3`: health/page and all 14 mapped assets returned 200, all asset bodies matched the frozen root, baseline and receipts had zero application entries/completions/ACKs. Independent CRC cleared this fresh guard.
- Root-operated IAB runId `b94382b8-df16-4dae-b445-efafd3c9a8b2`: after 8 application entries, 8 completions and 8 ACK records, control 9 (truthy-action DELETE) returned HTTP 200 but ACK failed only on HX-Target. Actual header was `button#truthy-action-button`; fixture expected `div#advanced-result`. Seven prior ACKs matched. The exact receipt body/headers are preserved in attempt25/served-guard-02.
- The initial preflight server had an accidental CRC GET to unmapped `/target/lykn/build/htmx-v4-example/observer.js`, recorded as a 404, null runId application entry. Its baseline/receipt and restart provenance are preserved in attempt25/served-guard-01. That server was stopped (session returned exit 130); same frozen root was restarted for the clean CRC-cleared guard and native run.
- Final server PID 65883/session 39989 was stopped with Ctrl-C; `write_stdin` returned exit 1 (not 130), and lsof confirmed port 8139 free. The 27-file root inventory remained valid.
- No code fix or browser rerun was made after the target mismatch.
