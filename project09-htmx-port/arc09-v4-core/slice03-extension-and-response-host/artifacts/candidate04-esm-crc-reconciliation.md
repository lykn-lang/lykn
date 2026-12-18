# Candidate04 ESM finite run: CRC reconciliation

Date: 2026-12-18. Scope is root's one-click candidate ESM finite POST. This reconciles the literal browser trace and raw server receipt to the freeze04 candidate entry/host/server. It does not close the remaining S03 rows.

## Evidence identities

- Literal browser DOM trace `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-candidate-esm/iab-trace.ndjson`, SHA-256 `f8e55a0eed220bb408e64798a0c7ad8c9f7c086f937f14ec9d163cda21b01d30` (24 lines, 3619 bytes).
- Raw server JSON `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-candidate-esm/receipts.json`, SHA-256 `e16a9357b9090db1a04a6d7926eaa439ad5b7ddd8358cb872d3732c22b86fa80`.
- Candidate ESM entry `/private/tmp/lykn-p09-s03-cc/freeze-finite04/emitted/candidate-esm-entry.js`, SHA-256 `67b98ef5c86b631094f2102b672da6d580dac74fff44aad888811f69925975b6`.
- Host observer `/private/tmp/lykn-p09-s03-cc/freeze-finite04/emitted/activate-host.js`, SHA-256 `b828095c8299043eaad7554054a5f567dbda93194d9c491f499a6a5626abc63f`.
- Server `/private/tmp/lykn-p09-s03-cc/freeze-finite04/emitted/main.js`, SHA-256 `36a7814630242c6122ce443e5bf019a39b14ccfa09f6043c94d2701bfdea9ee9`.
- Independent clean static graph/zero guard `/private/tmp/candidate-live02-crc-guard.md`, SHA-256 `cf9ee4b48cf7d5756a73f488b5fc00bea81068f305d1b2e720d73a50246a3300`.

## Reconciled behavior

- Init reports the same API reference passed through activation and exactly the four finite fields `HCON`, `attributeValue`, `htmxProp`, and `triggerHtmxEvent`. Registry observations show version `4.0.2`, success `undefined`, duplicate result `false`, config extensions `probe,sse`, and numeric default timeout `500`. The host changed `config.extensions` after processing and observed a late registration denied. The candidate entry's actual behavior is explicit: import default and named root `htmx`, require reference identity, assign that object to `globalThis.htmx`, and then call `activateHost`. This confirms the documented consumer mount and not a naturally installed root ESM global or pre-mount global value.
- Exactly one POST reaches `/stream?runId=native`, with body `probe=finite-post`; content type `application/x-www-form-urlencoded;charset=UTF-8`; Accept `text/html, text/event-stream` (one event-stream token); HX-Request true, HX-Request-Type partial, HX-Source `form#stream-form`, HX-Target `div#stream-target`, exact candidate ESM page URL including nonce in HX-Current-URL, and X-Host-Probe `probe-v4`.
- Before response the raw body is unused and the observer records the same raw response and request context. `requestTimeout` is numeric handle `3` at both before-response and finally. First content is actually swapped to the first target while the button is disabled, indicator active and finally count zero. The measured hold is `767.6000003814697ms` for configured `500ms`; signal remains unaborted and controls remain held with finally zero.
- One real public `hx:release` DOM event is observed on the original `stream-form`, with empty-string data/id and count one. The release predicate consumes the actual event witness, the after-message observation, one finally and actual post-finally enabled/inactive controls before sending release ACK. Finally records the same request/raw objects, consumed body, handle presence and exact one-finally restoration.
- The second message updates the second target while the response stream is still open; the following empty frame leaves that content intact under the original extension's `swapEmpty:false`. The SSE close observation reports `reason="ended"` exactly once. The raw server says stream closed true, timedOut false, failed false, no errors, and four accepted ACKs in order: first, release, second, empty. There is no normal after-request and no before-response DOM event in the browser trace; root reports no console errors.

## Ordering and remaining limits

In this candidate trace the release ACK response observation precedes the second visual message; retain this actual candidate trace order. The raw receipt separately confirms server acceptance order, which remains first/release/second/empty. Do not normalize candidate and upstream trace interleavings to each other.

This is only one candidate ESM finite run. No claim follows for candidate classic startup, other registry/helper/header/status/custom-swap cells, before-header cancellation, genuine Fetch rejection, after-header promise rejection, global attempted-arrival accounting, S2 44-action candidate regressions, full exact-tree `make check`, all eight row close dispositions, persistent SSE, or Arc04. The fixed host observer's no-response safety/attempted-ingress limitations still hold for those disabled controls.
