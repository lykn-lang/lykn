# Freeze04 upstream classic finite run: CRC reconciliation

Date: 2026-12-18. Scope is the single native upstream classic finite POST exercised by root in the in-app browser. This reconciles the literal browser trace and raw server receipt with frozen freeze04 emissions; it is not general S03 acceptance.

## Frozen evidence identity

- Browser DOM trace: `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-upstream-classic/iab-trace.ndjson`, SHA-256 `28ed9e2c924b2e5994248d183eca28aaed1c80adb1700984f4ec35e798418b45`.
- Raw server receipt: `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-upstream-classic/receipts.json`, SHA-256 `7dcdc16cfeb7efabd5a665cfeea2f079bc36977b57260c5833125bcbd7e8a39c`.
- Frozen observer: `/private/tmp/lykn-p09-s03-cc/freeze-finite04/emitted/activate-host.js`, SHA-256 `b828095c8299043eaad7554054a5f567dbda93194d9c491f499a6a5626abc63f`.
- Frozen server: `/private/tmp/lykn-p09-s03-cc/freeze-finite04/emitted/main.js`, SHA-256 `36a7814630242c6122ce443e5bf019a39b14ccfa09f6043c94d2701bfdea9ee9`.
- Classic activation entry: `/private/tmp/lykn-p09-s03-cc/freeze-finite04/emitted/classic-entry.js`, SHA-256 `4a8dab91cae1fb4369221e2d94850e5627e8c6d3aad708b26c7f7ec5f54e4469`.

## Reconciled observations

- The page selected `upstream-classic` and loaded the actual classic vendor core before the module activation entry. The frozen activation entry checks the already-installed `globalThis.htmx` and then calls `activateHost`; it does not import/reinstall the ESM core. The browser init/registry observations report one API identity, version `4.0.2`, expected finite API keys, `configExtensions="probe,sse"`, and numeric `defaultTimeout=500`.
- Exactly one finite `POST /stream?runId=native` is recorded. The raw body is `probe=finite-post`; `Content-Type` is `application/x-www-form-urlencoded;charset=UTF-8`; `Accept` is `text/html, text/event-stream` (one event-stream token); `HX-Request=true`, `HX-Request-Type=partial`, `HX-Source=form#stream-form`, `HX-Target=div#stream-target`, `HX-Current-URL` equals the actual classic page URL including nonce, and `X-Host-Probe=probe-v4`.
- Before response, raw response body is unread (`bodyUsed=false`), with same request context and raw response identity. Request timeout handle is present as numeric `3` at before-response and finally.
- The first message reached `#first` while the form button was disabled, the indicator active, and finally count zero. After `761.7999992370605ms` for configured `500ms`, signal remained unaborted and the stream remained held with those controls and no finally.
- One actual public `hx:release` DOM event was observed on the original `stream-form`, with empty `data`, empty `id`, and count one. The release ACK gate consumed this DOM witness with finally count one and restored controls. Finally saw the same context/raw response with `bodyUsed=true`; the button was enabled and the indicator inactive after exactly one finally.
- Subsequent messages updated the second target, including an empty frame. Exactly one `sse-close` reports `reason="ended"`; raw server state is `closed=true`, `timedOut=false`, `failed=false`, `errors=[]`. No normal `after-request`, no before-response DOM event, and no observed console/unhandled error are present in the browser record.
- Raw accepted ACKs are ordered `first` 0, `release` 1, `second` 2, `empty` 3. These receipts establish server acceptance order. Browser local trace order has the same async caveat as the ESM run: `gate-ack` response observations can appear after later local DOM/control observations, so do not infer ACK acceptance order from browser trace line order.

## Limits

This is one successful upstream classic finite request only. It does not prove the candidate classic consumer, candidate ESM bundle/module readiness, cancellation, pre-header rejection/no-response cleanup, broader error classification, or any other open RF row. The server validator accepts an `Accept` containing the event-stream token rather than enforcing an exact single-token header, and only records accepted stream ingress. The raw receipt records this run's actual header values; it does not prove rejection of every other variant.
