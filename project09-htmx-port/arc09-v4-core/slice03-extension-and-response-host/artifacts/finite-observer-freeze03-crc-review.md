# Finite observer freeze03 CRC review

Date: 2026-12-18

## Exact reviewed inputs

This is the consolidated **upstream finite-only** snapshot. It does not establish candidate package readiness or acceptance of pending cleanup/cancellation/rejection cells.

| Frozen input | SHA-256 |
| --- | --- |
| Source server `source/fixture/main.lykn` | `df3ab506fc7533981d54d42e1c3d089d4332845819e1b413b8aca724a2acabe9` |
| Emitted server `emitted/main.js` | `36a7814630242c6122ce443e5bf019a39b14ccfa09f6043c94d2701bfdea9ee9` |
| Source protocol checker `source/fixture/protocol-check.lykn` | `2a0140207df08009048c31e73d9563aca16596983f199d823bb48be24548e8aa` |
| Emitted checker `emitted/protocol-check.js` | `f483666bb8fcbfcdbeea110b77708bafc474b34eb380692fe143d8aa14da9d79` |
| Source host `source/fixture/activate-host.lykn` | `4094766f3dafce86c33f2ff3aa2a7ad6fdce05e02119dcd45456cd230789ef70` |
| Emitted host `emitted/activate-host.js` | `5863f1c1e64b52d66f1adddf96dbfb0303053a939b02cb45b12242b96638fa9a` |
| HTML `source/fixture/index.html` | `62aa66df9a6ebb52ce6fd1a1289aeb045e6a449562a380124a8ba737c4043f33` |
| Upstream ESM entry Lykn / JS | `fe1b37e1e1e66458f43ef973a84b2b4636fadd362ba7f86843b033d10857f4a3` / `cb156c71508b04d2c172204c0de6bb0fe4797f219952bbada0f832a73bb15330` |
| Candidate ESM entry Lykn / JS | `871c4bd02096e666fd7b27243f3fc284cf10bedea8d3a93bc277d9fdc940494d` / `67b98ef5c86b631094f2102b672da6d580dac74fff44aad888811f69925975b6` |
| Classic entry Lykn / JS | `4e6d0d7463d205ce2c969a134becaa4006fee0f9743e8201fab2086e4b80394d` / `4a8dab91cae1fb4369221e2d94850e5627e8c6d3aad708b26c7f7ec5f54e4469` |
| Runtime frozen pair reviewed previously | `v4-runtime.lykn` `a445de4b05c0b2f6d7b36970592b76fe9bf00ee8276dd7154a06803568b2ac69`; emitted JS `4777917fadba289862dfe693e1b70c9467cd2830acde552508a9211167fbb7ad` |
| Upstream assets | `dist/htmx.js` `2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3`; `dist/htmx.esm.js` `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`; original `src/ext/hx-sse.js` `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39` |
| Execution packet | `/private/tmp/lykn-p09-s03-cc/freeze-finite03/execution.md`, SHA-256 `f502679e20e3f4c20883eb4f69bb15de106adca36c17bde217963bb2c2d04b06` |

## Corrected from earlier frozen drafts

This exact snapshot fixes the earlier HTML mode-to-entry mismatch, replaces all template tokens, checks the natural upstream ESM global before activation, adds the candidate ESM entry source, and applies the configured `@` character to internal DOM event listener names. The first actual response object is retained in a map and compared against the later finally context; it is not a store-then-immediate-self-compare. The finite release ACK now waits for `releaseSeen`, a request-restored receipt, and `finallyCount === 1`; the restored predicate reads the real stream button disabled state and indicator class. Unrelated cleanup/cancellation controls remain disabled for the finite-only action.

The freeze01 allegation that `config.extensions` lacked its empty-string default remains withdrawn: that default existed in the exact freeze01 source. No return in freeze03 revives that false observation. The earlier four runtime defects are repaired in the separately hash-reviewed freeze02 pair; freeze03's runtime consumer remains byte-bound to those hashes.

## Two bound source defects

1. **The timeout is configured as a string, not numeric milliseconds.** `index.html` sets meta config `"defaultTimeout":"500ms"`. Pinned upstream `HCON.parse` reads JSON string values as strings; `__initTimeout` uses `config.defaultTimeout` directly as the `setTimeout` delay when `ctx.request.timeout` is absent. It parses an interval only for `ctx.request.timeout`. Browser coercion of `"500ms"` is not a 500ms delay. The fixture must configure numeric `500` and then record/read back that actual numeric config, the real assigned `ctx.requestTimeout` handle, elapsed time past the window, and `signal.aborted === false` while controls remain held.
2. **The release ACK lacks the required public DOM event witness.** The current host sets `releaseSeen` from the original extension's internal `htmx_sse_after_message` callback by inspecting `detail.message.event`. It has no DOM listener for public `hx:release` and therefore does not record the actual dispatched event target/detail (`data` and `id`). The corrected release ACK must consume that real public-event receipt in the same action, along with the existing restored button/indicator and `finallyCount === 1` evidence.

## Review of finite path and emitted chain

- `main.lykn` routes upstream ESM to the actual ESM entry and upstream classic to the true classic script plus classic host entry. All `__MODE__`, `__RUN_ID__`, core-script, and entry-script placeholders use `replaceAll`. The fresh server and checker use loopback-only networking and narrow read roots in `execution.md`; the server is stopped and port 8139 was verified free. HTTP guards/`cmp` receipts cover upstream HTML, entries, core and SSE assets, but they do not constitute browser module execution.
- The upstream ESM entry imports the pinned `htmx.esm.js`, asserts its natural `globalThis.htmx` is the imported object, then calls the pure exported host function. The classic path loads the real classic core before its module host entry checks the global and activates. The candidate ESM entry imports both root exports, checks default/named identity, assigns its global and activates; candidate package staging/linkage is explicitly pending and not part of the upstream-only execution claim.
- The HTML starts all controls disabled. Host startup registers the probe before injecting the original SSE script, then processes the body; only the stream submit is enabled after vendor load. Cleanup and cancellation controls stay disabled in this finite-only action.
- `configured-event-name` maps internal `htmx:*` DOM event names through `config.metaCharacter`, so internal listeners use `htmx@...`. Public `host:header` and `hx:release` event names remain colon-delimited. The actual DOM `hx:release` listener is the missing piece above.
- The finite chain still uses the pinned original SSE source. A valid upstream response enters the probe `htmx_before_response` first, where the real `ctx`/raw Response identity and `bodyUsed:false` are recorded; the original SSE hook then takes over and returns false. Thus the DOM before-response and normal after-request hooks/events should be absent. The saved raw object is compared again in finally, after the actual body reader has started.
- On the first data message the host records active controls and schedules a 750ms native delay from the actual `htmx_before_request` timestamp. It checks elapsed `>=750`, request signal not aborted, stream button still disabled, indicator active, and no finally yet before ACKing `first`. This is the right predicate shape for the timeout handoff, but the current string config prevents a 500ms claim until corrected.
- After a real `hx:release` message, the corrected release ACK waits for the existing final event's queued restoration receipt: the button is enabled, indicator inactive, and exactly one finally event observed. That gate must also require the real DOM event/detail witness. It then permits the backend to send `second`; the observer records the actual target content. The empty data message is processed and gated, then the backend closes at EOF; `htmx_sse_close` records terminal reason/count. The source logs these observations, but no native browser execution has occurred, so none are accepted results yet.

## Evidence limits (not additional repair gates)

- The host's finally observer assumes `ctx.response` exists. Before-request cancellation and genuine fetch rejection have no response and could make this observer throw inside core finally. Those controls are disabled in this finite-only run. This is an explicit limitation; do not use this packet to close no-response cancellation, fetch-rejection or after-header rejection cells. Their later owner must make the observer safe before enabling those paths.
- The backend's valid Accept predicate is `includes("text/event-stream")`, not exact-token/count validation. It records `HX-Current-URL` but does not validate it. The browser receipt must independently check the exact actual Accept value with one SSE token and the expected current URL; do not claim the backend rejects all malformed variants.
- The backend ingress array contains only accepted `/stream` and `/cleanup-stream` requests. Its `/cancel-false` and `/cancel-detail` sentinels return 409 without recording an arrival, and unknown paths also fall through unrecorded. Thus the current `negativeDelta:0` proves no change in accepted-stream ingress, not zero attempted application HTTP for cancellation. Those later cells need the assigned authoritative attempted-arrival counter before their controls are enabled.
- The backend protocol receipt uses a fresh zero-ingress server. Its real client assertions check ordered frames, valid/negative gates, zero ingress delta and the 5-second missing-ACK timeout with a rejected reader and `closed:false`. It does not measure numeric elapsed time for that server timeout; this is separate from the browser's 500ms timeout handoff measurement.
- Although the candidate ESM entry compiles in the frozen source/emission packet, candidate `mod.js`/classic package assets were not staged or browser-loaded. No candidate syntax-mode readiness or cold import acceptance is claimed.

## Disposition

No source changes or browser actions were performed by CRC. The upstream finite packet is otherwise coherent and hash-bound, with the two repairs above required before its finite native acceptance. The browser/server evidence remains pending; source and emitted output alone do not prove observed hook order, actual headers, DOM state, timeout handoff or terminal close.
