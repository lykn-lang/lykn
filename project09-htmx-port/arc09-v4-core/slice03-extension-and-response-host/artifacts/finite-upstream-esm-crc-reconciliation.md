# Freeze04 upstream ESM finite run: CRC reconciliation

Date: 2026-12-18. Scope is the single native upstream ESM finite POST exercised by root in the in-app browser. This is a reconciliation of the literal browser trace and raw server receipt against the frozen freeze04 observer/server emissions, not a browser replay or general S03 acceptance.

## Frozen evidence identity

- Browser DOM trace: `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-upstream-esm/iab-trace.ndjson`, SHA-256 `b709b0c6e072422ca89b10cefb2186507b7e1a36180542e0bd91fe3a3b1b151f` (24 lines, 4007 bytes).
- Server receipt: `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-upstream-esm/receipts.json`, SHA-256 `f548346e8ab8afdc199932bb460a7c1e3a86625c9f96a956c7705ebfd3033a64`.
- Frozen observer: `/private/tmp/lykn-p09-s03-cc/freeze-finite04/emitted/activate-host.js`, SHA-256 `b828095c8299043eaad7554054a5f567dbda93194d9c491f499a6a5626abc63f`.
- Frozen server: `/private/tmp/lykn-p09-s03-cc/freeze-finite04/emitted/main.js`, SHA-256 `36a7814630242c6122ce443e5bf019a39b14ccfa09f6043c94d2701bfdea9ee9`.
- Frozen upstream ESM entry: `/private/tmp/lykn-p09-s03-cc/freeze-finite04/emitted/upstream-esm-entry.js`, SHA-256 `cb156c71508b04d2c172204c0de6bb0fe4797f219952bbada0f832a73bb15330`.

## Reconciled observations

- Exactly one finite `POST /stream?runId=native` is recorded. Raw request body is `probe=finite-post`; `Content-Type` is `application/x-www-form-urlencoded;charset=UTF-8`; `Accept` is `text/html, text/event-stream` (one event-stream token); `HX-Request=true`, `HX-Request-Type=partial`, `HX-Source=form#stream-form`, `HX-Target=div#stream-target`, `HX-Current-URL` equals the actual ESM page URL including nonce, and `X-Host-Probe=probe-v4`.
- The ESM page used the actual configured upstream module entry. Browser trace confirms the shared API identity and expected finite API key list; registry reports version `4.0.2`, successful registration as `undefined`, duplicate registration `false`, extensions `probe,sse`, and `defaultTimeout` is numeric `500`.
- Before response, the actual raw response is unread (`bodyUsed=false`); the observer records the same request context and raw response identity. Request timeout handle is present as numeric `4` at before-response and finally.
- The first message reached `#first` while the form button remained disabled, indicator active, and finally count zero. After a measured `767.2999992370605ms` for configured `500ms`, request signal remained unaborted and the stream remained held with the same active controls and no finally. The frozen observer branch records exactly these checks.
- One actual public `hx:release` DOM event was observed on the original `stream-form`, with empty `data`, empty `id`, and count one. The release ACK predicate consumed that witness together with finally count one and restored controls. Finally records the same request context and raw response, now body-used; the stream button is enabled and indicator inactive after exactly one finally.
- Subsequent messages update the second target, including the empty frame. Exactly one `sse-close` reports `reason="ended"`; raw server state is `closed=true`, `timedOut=false`, `failed=false`, `errors=[]`. No normal `after-request`, no DOM before-response event, and no observed console/unhandled error are present in the browser record.
- Raw server ACK receipts are accepted in sequence: `first` 0, `release` 1, `second` 2, `empty` 3. The request/ACK record and browser trace corroborate the finite sequence.

## Ordering and evidence limits

The browser trace's local observation order puts `release-gate-after-restoration` and the release DOM event before the recorded `gate-ack` for `first`; this reflects asynchronous browser receipt/trace timing and does not establish the server's ACK acceptance order. Use raw server receipts for accepted ACK order and the browser trace for DOM/control state. Do not merge these into a single synchronous ordering claim.

This is one successful upstream ESM finite request only. It does not prove the upstream classic run, candidate ESM bundle/module readiness, cancellation, pre-header rejection/no-response cleanup, broader error classification, or any of the other open RF rows. The server validator accepts an `Accept` containing the event-stream token rather than enforcing an exact single-token header, and only records accepted stream ingress; browser receipt is the evidence for this run's observed header values, not proof that the validator rejects every other variant.
