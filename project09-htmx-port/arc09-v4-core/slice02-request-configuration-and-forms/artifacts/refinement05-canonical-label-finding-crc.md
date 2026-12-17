# S2 final05 amendment review — 2026-12-17

Read-only independent review of `/private/tmp/lykn-p09-s02-r05-amendment-static-review-02`.

## Frozen inputs and evidence

- External inventory SHA-256: `d722508c1f06f972625f33c5b0b727ffa5004dabf36b21af8682e5d2ea8b69de`; inventory hash matched and all 21 listed files verified `OK` with `shasum -c`.
- Frozen Lykn source: runtime `4fd7ca1ee0b545b0a535404a19329870c4095c7bbe231009406cd9a8b7202845`; observer `38286eba5104e063a897bdb67d8430cc2cc70b6a7c8fa828cb24dabbc7b30688`.
- Frozen emitted JS: runtime `207a1b4971b3712e26f623d7fbe27be8ef152b4c785a64bb639111092d8de236`; observer `702b4ea7804c33ee6ff25a04b66bc2fcc7d950cb6c3c8ae13ee2f1c440f488c3`.
- Kernel hashes: runtime `97a9d9a557ecec32525b78fdb6776da2475859643716ddc828e5bfeee2ad6c50`; observer `d5d108d9f6b0bafa9abed2af59e0fa57cd81818986bb7e2ec5c4822e09a2139f`.
- Author logs record focused check/lint, two source compiles, two kernel outputs and two pinned esbuild parses as successful. I inspected the frozen artifacts and logs; I did not rerun tests or browser/runtime activity. No native result or source acceptance is inferred.

## Confirmed blocker

The four HCON falsey checks are corrected: observer lines 71–89 binds each `Object.keys(...)` result and compares its `.length` to numeric zero. Emitted JS lowers these to `Object.keys(value).length === 0`.

The product event amendment is internally consistent: runtime lines 151–158 dispatch `CustomEvent(maybe-adjust-meta-character(name), ...)`, retaining connected-target/document fallback, detail, bubbles, cancelable, composed, and boolean `dispatchEvent` result. Emitted JS confirms the same.

The observer subscribes using the configured meta character while passing the canonical event name to its handler (observer lines 972–982). However, `ref-snapshot` stores `event:type` as `eventType` (line 626); for the `prefix-meta` profile this is `htmx@...`. `phase-count`, `phase-snapshot`, and `phase-contract` compare stored `eventType` against canonical `htmx:...` values (lines 241–340), and the prefix-meta witness requires the phase contract and canonical phase counts (lines 389–402). Therefore the profile deterministically fails its phase oracle despite receiving the transformed lifecycle events. This is an observer-oracle blocker, separate from `sourceEventType`, which correctly records the native click/submit type at line 644. `ref-snapshot` also retains direct `event:type` comparisons for config/error semantics (lines 575–588); for the current successful non-form prefix-meta action those branches do not close the primary blocker.

## Readiness

Not ready for the two-path commit/full gate/staging until the observer preserves canonical lifecycle labels for phase accounting while retaining actual source-event type evidence. No fix was authored.
