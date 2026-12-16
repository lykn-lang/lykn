# D06 native runtime reconciliation — bounded observations

Review scope: independently reconcile the three iteration 06 delivery-mode browser/server observations against the immutable D06 candidate and the scoped source guard. This is a runtime reconciliation only; it does not revise the source guard or close D/HF04/Arc01.

## Frozen and observed evidence

- Candidate: `/private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/source-workspace`, 99-path manifest SHA-256 `d51d1f9cdf9e5afc395f024bbbb762e0cefbe7346abb27670d92a156cfb009e9`.
- Independent scoped source guard: `/private/tmp/lykn-p09-v4-s02-crc.20261216/bd-iteration06-review.md`, SHA-256 `e06606e52eaaf9c344fca6eaad688c388f2deab2e9206a71733fdcaa201b679b`.
- Operator aggregate: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf04-iteration06-delivery-iab-receipt.md`, SHA-256 `1f6e7b79f14dd8547227cdda9741878b207146bcb87fe329c2f2361b6f78ab8e`.
- Independent server readbacks and their verified SHA-256 values:
  - `delivery06-positive/classic-after-root-read.json` — `4215ffd198f9380a0ae70a1eb8634cd8c8c192f492db102ffc86c5b5da08ba0b`.
  - `delivery06-positive/negative-after-root-read.json` — `6f74766da6d76833b4e79971c99d793c7a355b6d4aa7d3a77c5459652a6a3dfd`.
  - `delivery06-positive/esm-after-root-read.json` — `a71c88b1e978e2e7e971e7bfe0f8c64ad96c845b7ec46d95e8a1647c26cb984d`.

The three readbacks preserve cumulative server records: classic action sequence 1, negative/recovery action sequence 2, and ESM/classic action sequence 3. Each action is a real `GET /delivery/action`, with `Accept: text/html, text/event-stream`, `HX-Request: true`, `HX-Target: div#delivery-result`, the corresponding page's `HX-Current-URL`, and the expected mode-specific `HX-Source`. Run IDs in the browser receipts match the corresponding actual server records.

## Mode outcomes

- **Classic, tab 127 / run `73cc35c5-84f3-4ddd-9665-a0600bfcb9cf`:** one actual classic-host registration returned `undefined`; the repeated registration returned `false`. The browser recorded `htmx:finally:request` for `delivery-request` and read the changed target text `real-htmx-request-complete`. Native window errors and console warnings/errors were empty. The four emitted-fixture cleanup fields were true, cleanup errors were empty, and the receipt records cleanup before acknowledgement.
- **Negative and recovery, tab 129 / run `342c3ad0-2dec-4b14-8a6e-dd368a6d75ad`:** the captured native error was exactly `ReferenceError: htmx is not defined` from `/upstream/hx-sse.js:370:5`, before that script's `load` and before core `load`. The same single error was captured in the browser console. A later real registration returned `undefined`, SSE loaded, and the actual request reached `htmx:finally:request` and the expected changed target. No later native or console errors were present. Cleanup flags were true with no cleanup errors before ACK.
- **ESM plus classic, tab 131 / run `8a2c344a-2fab-4077-9f56-11a8ce083f80`:** actual bridge references were strictly equal to each other and to natural `window.htmx` before classic assignment. Loading classic created a different current global; both registrations then targeted that real current classic global and returned `undefined` then `false`, distinct from the retained ESM object. The actual `delivery-request-classic` request reached `htmx:finally:request` and changed target text. The transient control count was zero after removal; native and console error collections were empty. Cleanup flags were true with no cleanup errors before ACK.

These observations agree with the receipt's fresh visible Chrome 158 tabs, one Start click per mode, and independent direct receipt reads after ACK. The three runs are positive bounded observations on the exact frozen candidate, not independent proof of every source predicate.

## Verdict and limits

The observed classic and ESM runs had no unexpected native or console errors; the negative run had the one expected early `ReferenceError` and no subsequent errors. Thus, these three actual runs satisfy the stricter error checks imposed by the operator for these individual observations.

The source-level terminal ErrorEvent predicate gap in the independent guard remains: the fixture records/receipts errors, but the classic and ESM completion predicates do not require an empty terminal error collection, and the negative predicate does not enforce exactly one expected error with zero later/unexpected errors. The successful captures do not repair that missing source predicate. D/HF04/Arc01 therefore remain open.

The runs exercised finite request payloads. They do not establish stalled or malformed request-body timeout, reader cancellation, or reader-release behavior at runtime. The browser-origin ESM graph did run in the browser in this bounded observation; the separate local Deno TS2307/file-URL check remains a distinct limitation. This evidence does not close the independent full-workspace package/build/dist reproduction. B had no browser run because of its separate static asset-serving blocker; C's failed stream observation is separate and is not contradicted by these D06 delivery observations.

The operator reports the server was stopped with Ctrl-C (exit 1), and all 99 candidate plus 45 record hashes and the 99-file workspace inventory were rechecked without change; I did not operate that server or browser. These are attributed to the aggregate receipt, not independently rerun here.
