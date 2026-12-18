# S03 A host18 final CRC receipt

Date: 2026-12-18

## Bounded verdict

The corrected host18 A evidence reconciles across the two upstream cancellation retests and the full candidate ESM and candidate IIFE/classic runs. I found no discrepancy in this bounded A evidence and no further source correction is indicated. This does not accept or close the full Slice03 criteria: all eight RF rows remain open, B work remains, and the absent-promise and eager-initialization scheduling handoffs remain unresolved outside this A checkpoint.

## Reviewed source and root

Source commit `34188f6648e46e8a0dc637eec4585d187b1be29c`, tree `e128feda2ec9db9fe9abc7c33524bc3d958c3eaf`; only `controls-host.lykn` changed from host17. Reviewed source SHA256 `f8e1b630951ea885bf00a4d99cc450de82c93f37dbb11b4a3301f752e19f73f9`, emitted and built host SHA256 `ddb55bb071fd7ca2b9773c5dd8db04172e5aa94d270e8e70fbcb8365f6af7deb`. The four intended successful-path writes are absent. Startup and failure-only disables, cancellation predicates, event counting, and all abort/rejection/cleanup host functions remain. The source diff is recorded in `/private/tmp/controls-a-host18-crc-review.md` (SHA256 `6fe0cf355c3e41b37d3973cb44db2a494b60d25b5ef669f6dd4b3e471e816f3b`).

The guarded root03 manifest has 27 entries, SHA256 `5a19bf289041a31ee87b119041b452722915c3b28682a90f585342c3fa70dc94`; all entries passed post-run checks. Root02/root03 differ only in the corrected host source and emitted host. The four independent GET guards are recorded in `/private/tmp/controls-a-host18-live-guard-crc06.md`, `...crc07.md`, `...crc08.md`, and `...crc09.md`; each verified the applicable real mode graph/bytes and pre/post zero state. CDC’s compact lifecycle/index record is `/private/tmp/lykn-p09-s03-cdc.caBBlG/controls-a-host18-native-index.md`, SHA256 `4ada2d1cbf0580894b0280720930eb1ffaa86074730fef8658c4f9519ae90ed4`.

## Native evidence reconciled

### Upstream cancellation pairs, rerun on host18

- ESM trace `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-cancel-retest-upstream-esm/iab-trace.ndjson`, SHA256 `e494f1e6904acbc007098d9dc46ab1170808c9ec9ce6f7ee74f5be13b646deec`: cancel-false settled valid/restored after 758.1 ms with numeric handle 5; cancel-detail settled valid/restored after 757.6 ms with numeric handle 9.
- Classic trace `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-cancel-retest-upstream-classic/iab-trace.ndjson`, SHA256 `a4d36ffbbeeb28d307404f8b091ba8efad01cd87de2562d05a110177e3532430`: both valid/restored after 753.3/758.3 ms with numeric handles 4/8.

Across both pairs: same request context, one finally for each action, zero request-tail delta and DOM before/after events, no Response/raw body, no aborted signal, zero app attempts, and clean console. The old host17 cancellation sections are superseded by these fresh host18 pairs.

### Full candidate ESM A

Verified literal primary only: `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-host18-candidate-esm/iab-trace-verified.ndjson`, SHA256 `731f0fc2e6ca1e17aecc3b7d61fc1ec46a05eea563da80ef70397bf21e0711eb` (60 lines). Ignore sibling stale/unverified `iab-trace.ndjson`, `.orig`, and `.rej` files. The five actual raw views are `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-passive-candidate-esm/`; `health.json` SHA256 `8ac3d270c3a7b8e21c6e6c03fd8852381ee958a51770666c91fc672aede321e8`, `receipts.json` SHA256 `fc5fc104bcb609942688797919ff81c1a92034079b992f24fa8e426b3ae689c0`. The five captured views returned HTTP 200.

### Full candidate IIFE/classic A

Verified literal primary: `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-host18-candidate-classic/iab-trace-verified.ndjson`, SHA256 `c48d262728b485ed38b446b2fa90b7e688d2421fc2a576ecb64f100b39ef10f4` (60 lines). The five actual raw views are `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-passive-candidate-classic/`; `health.json` SHA256 `8ac3d270c3a7b8e21c6e6c03fd8852381ee958a51770666c91fc672aede321e8`, `receipts.json` SHA256 `d9e9511033798031c8818f85fa093091ff11887750c87536c678b90df2e2fe92`. The five captured views returned HTTP 200.

### Cross-run behavior and wire evidence

Both candidate traces show both cancellations valid/restored after >=750 ms, with one finally, no tail/DOM request events, no response/raw, no abort and zero app ingress for those actions. Both full candidate runs then recorded three app attempts/arrivals in order: pre-header abort, after-header extension rejection, and cleanup SSE. The final health counters in each raw receipt are exactly `attempts=3`, `arrivals=3`, `controlAttempts=4`, `controls=2`, `acknowledgements=4`. The four ACKs are the ordered abort-retired, cleanup-first-seen, cleanup-done and cleanup-retire stages. Actual request receipts show the expected methods, route/query, form bodies, htmx headers and mode-specific current URL; the source-provided Accept was `text/html, text/event-stream`. All body reads succeeded.

For pre-header abort, the real held request was aborted through its actual context; Fetch rejected with `AbortError`, the terminal snapshot before retirement had no Response or raw body, the single finally restored state, and the abort-retired ACK followed. That pre-retirement `responseCreated:false` observation is distinct from the later server final state showing the bodyless retirement response; it is not a contradiction.

For after-header ownership, the trace captures the actual unread status-200 raw Response, an actual extension Promise rejection, unchanged raw identity and `bodyUsed:false` through finally, one finally, and the unchanged rejection target. No ordinary successful response swap is claimed.

For cleanup, the trace captures the first real SSE message and exact source/connection references before the cleanup ACK; one vendor close; removal through the real swap; finally on the original detached source with preserved `_htmx` identity, deleted SSE connection and powered marker, document-target fallback, and settled restoration; then reattachment and a native click with delta 1 and app-attempt delta 0. The final target remained the same node/text across the measured ~501.2 ms ESM / ~502.5 ms classic window. The server reports the genuine late write attempt against the canceled stream: `streamCancelled:true`, `streamClosed:false`, and the expected enqueue/close TypeError. This is a cancellation path, not clean EOF, TCP-disconnect, or reader-lock evidence.

Root reports no browser console errors for either full candidate run. CDC records the five HTTP captures, exact server processes, Ctrl-C exit 130/port free, post-stop 27-file manifest checks, and transfer history in its native index. Candidate classic’s first curl capture failed with exit 23 because its output directory did not exist; after directory creation the five read-only captures succeeded with HTTP 200. No browser or gate was repeated because of that file-capture error. Candidate ESM’s earlier partial and incorrect trace copies are excluded; no browser action was repeated to recover the literal verified primary.

## Bounded retention and handoffs

The earlier full upstream ESM/classic host17 traces remain applicable only to their abort, after-header rejection and cleanup sections. The host18 source/emitted diff is confined to the cancellation click handlers and cancellation-only verifier success path; those changed writes are not called by the other three actions. The unaffected source path comparison and old trace identities are documented in `/private/tmp/controls-a-host18-upstream-evidence-reconciliation.md`, SHA256 `9f04b8168499684994eacf00bc3b171bd90e596ec2f7a8892e99b51b3aeb01cf`. Do not claim whole-host/observer byte identity; the affected old cancellation evidence is superseded.

Candidate ESM and classic display a listener-order difference from upstream: candidate `native-cancel-click` is recorded after core finally restoration; upstream records it before config/before-request. The fixture no longer mutates the measured property, and all candidate settled reads are valid/restored. Candidate finally's conditional await of an absent `extensionPromise` versus upstream's optional-chain await, and candidate synchronous non-loading initialization versus upstream `setTimeout` initialization, remain possible but unisolated schedule influences. Absent-promise yield remains an S04/S10 handoff; initialization scheduling remains S09/S10. No timing parity claim or runtime defect attribution follows.

This A receipt does not review B registry/helper/header/status/custom-swap cases, the full RF06 API census, final README/UPSTREAM alignment, the full final tree, or `make check`. All eight Slice03 RFs remain open pending those assignments and their complete evidence.
