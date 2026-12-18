# Candidate04 classic finite run: CRC reconciliation

Date: 2026-12-18. Scope is root's one-click candidate classic finite POST. This reconciles the literal browser trace and raw server receipt to freeze04 classic inputs; it does not close the remaining S03 rows.

## Evidence identities

- Literal browser DOM trace `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-candidate-classic/iab-trace.ndjson`, SHA-256 `10174134087aefc4d777f6ac4303ad70bb2b5aab54732c03d3e8dd4d11e4909a` (24 lines, 3605 bytes).
- Raw server JSON `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-candidate-classic/receipts.json`, SHA-256 `faa560c89dd4b5af5456bfe88bea90ac39a771ab45371184b25ebbc108b726b0`.
- Candidate IIFE `/private/tmp/lykn-p09-s03-cc/candidate-package04/htmx-classic.js`, SHA-256 `6d4ce7cf8a8b9b6a9ede3ae998f4f3801818ac221a14113006dab242e7f49c61`.
- Classic entry `.../freeze-finite04/emitted/classic-entry.js`, SHA-256 `4a8dab91cae1fb4369221e2d94850e5627e8c6d3aad708b26c7f7ec5f54e4469`; host `.../freeze-finite04/emitted/activate-host.js`, SHA-256 `b828095c8299043eaad7554054a5f567dbda93194d9c491f499a6a5626abc63f`; server `.../freeze-finite04/emitted/main.js`, SHA-256 `36a7814630242c6122ce443e5bf019a39b14ccfa09f6043c94d2701bfdea9ee9`.
- Independent candidate classic GET guard `/private/tmp/candidate-classic02-crc-guard.md`, SHA-256 `8bf55e884df20d6b859e8b164e69d5e34c72cc221562188215ad2edfca17ab27`.

## Reconciled behavior

- Init reports one API identity and exactly the four finite fields `HCON`, `attributeValue`, `htmxProp`, and `triggerHtmxEvent`. Registry reports version `4.0.2`, successful registration as `undefined`, duplicate false, `probe,sse` extension config, and numeric timeout 500. After processing, changing the config extension string does not permit late registration. In this mode the classic IIFE installs the actual global object; the following module entry checks `globalThis.htmx` exists and passes that same reference to the host.
- Exactly one POST reaches `/stream?runId=native`: body `probe=finite-post`; `Content-Type=application/x-www-form-urlencoded;charset=UTF-8`; `Accept=text/html, text/event-stream` (one SSE token); `HX-Request=true`, `HX-Request-Type=partial`, source `form#stream-form`, target `div#stream-target`, current URL exactly the classic page URL including nonce, and custom probe `probe-v4`.
- Before response the raw body is unread and the observer sees same context/raw response identity; numeric request timeout handle 3 is present at interception and finally. First message updates the first target while button is disabled, indicator active and finally count zero. At `764ms` elapsed from the real start for numeric timeout 500, signal is not aborted and the request remains held with controls/finally unchanged.
- One actual public `hx:release` DOM event is observed on the original stream form with empty data/id and count one. The release predicate consumes this actual event, the original SSE after-message observation, one finally and settled button/indicator restoration before ACK. Finally sees same context/raw response with body consumed and one completed cleanup.
- The second message updates the second target; the empty data frame does not clear it. Exactly one close reports `ended`. Raw server state has `closed=true`, `timedOut=false`, `failed=false`, no errors. Four accepted ACKs are ordered first, release, second, empty. No normal after-request or DOM before-response is in the browser trace; root reports no console errors.

## Limits

This is one candidate classic finite run only. It does not prove cancellation/rejection cleanup, other registry/helper/header/status/custom-swap cells, S2's 44-action candidate regression matrix, full exact-tree make check, all eight row dispositions, persistent SSE, or Arc04. No broader acceptance follows from matching ESM behavior; this trace and its raw receipts are independent classic evidence.
