# Viewport design preflight CRC

This is a read-only design reconciliation of `/private/tmp/lykn-p09-s05-viewport-intake22.md` (SHA-256 `7295fa70c5e522c8b60aa5e799fae9e3f4ffc73001eee65465b99645baa1df64`) against the pinned upstream source at `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/upstream`.

## First-entry profile

At pinned `src/htmx.js:829–836`, the product observer scans its own `entries`, dispatches `intersect` for the first entry whose `isIntersecting` is true, then breaks. This supports the criterion “at most the first positive entry in each actual product callback.” The independent passive observer cannot identify the product observer’s callback batch, so it must remain a separate geometric witness. The current draft’s requirement that the simultaneous-two-target profile accept exactly one product event/app, with two as a hard stop, is too strong: two real positive targets may reach the product callback in distinct native callbacks, and the source correctly permits one event in each callback.

Design correction: accept one or two observed direct product events/apps for this profile, with each event and app bound to its actual distinct target ID and exact receiver/wire fields. Preserve all passive callback batches and entry arrays separately. Retain the source proof of the `break` and state explicitly that native passive batches do not establish product callback grouping. Do not claim an exact single-batch native result. This preserves the first-positive-per-product-callback criterion rather than weakening it.

The existing upstream unit tests at `test/tests/unit/__initializeTriggers.js:237–253` cover repeated `revealed` versus `intersect` event semantics; `:272–322` cover observer option and `from` target wiring. They do not exercise native two-target batching. The attribute scroll examples around `test/tests/attributes/hx-trigger.js:1252–1282` are commented/conditional. The first-entry native result therefore needs the real browser observations described above alongside the direct source proof; no mocked observer or synthetic entry should be added.

## Threshold profile

The current draft permits a total of 1–3 accepted apps. With an outside-to-full move and a later full return after the clipped/quarter phase, the case requires two full-entry positives. Keep the quarter phase branch-dependent, but require the initial full-entry and final full-entry direct event/app witnesses. Its total accepted count is therefore 2 or 3, not 1–3. The quarter reading must retain its actual passive `isIntersecting` value (true, false, or absent) and its own product event/app delta; it must not be preselected from geometry or used as a proxy for product callback identity.

This preflight is static/design-only. It authorizes no fixture, browser, server, or source action and makes no viewport acceptance claim.
