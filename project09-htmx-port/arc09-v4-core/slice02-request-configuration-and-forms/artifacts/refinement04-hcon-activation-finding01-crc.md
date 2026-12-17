# Served S2 HCON activation finding — independent read-only CRC

Date: 2026-12-17. No fixes, source edits, rebuilds, new runtime probes, or browser interaction.

## Exact identity

- Current source branch/HEAD: `codex/project09-arc09-core` / `15d0c8114b6590bee7bac668f7650683db3014f1`; source worktree was clean during review.
- Lykn fixture source `examples/htmx-v4/fixture/observer.lykn` SHA-256: `f76aba472b923166dadc1ce8c05bc6c511540f91cc4ef8b8de99eae4afee16b5`.
- Exact freeze04 source at `/private/tmp/lykn-p09-s02-refinement04-static-review-04/source/examples/htmx-v4/fixture/observer.lykn` has the same SHA. Frozen emitted observer `/private/tmp/lykn-p09-s02-refinement04-static-review-04/emitted/fixture/observer.js` SHA-256 `5150223ec3e99abc6db8e167c52707f0650c6a359dd4d468ef4bb5f2933e701f`; current served-root observer bytes have the same SHA and compare byte-identically to the frozen output. Pinned compiler SHA remains `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
- Product HCON source is unchanged at `lib/htmx/v4-hcon.lykn` SHA-256 `9c3408e663feda67a0a8ad583ac5b92d9fd01ca4f7bf85669a0ea833b3b73cf4`; runtime source at `lib/htmx/v4-runtime.lykn` SHA-256 `19b8c65699f3f62864acbfe8c58370148a7a88221bb0f66c1d3cad6903deb4ee`.

## Confirmed root cause

In fixture `observer.lykn:82-85`, each of four assertions is written as `(= (Object:keys empty-<false|zero|null|string>):length 0)`. The compiler-emitted expression at `observer.js:56` for each is `(Object.keys(emptyFalse) === "length" && "length" === 0)` (and equivalent variables for the other three), not a read of the returned array's `.length`. This predicate is necessarily false: an array does not equal the string `"length"`, and `"length"` does not equal zero.

The failing check is in the shared fixture `assertRuntimeHcon(hcon)`, called by `activate-observer` before it installs runtime listeners or enables controls (`observer.lykn:993-1005`; emitted output has the same call at 692). Therefore this is an observer-fixture activation failure, matching the first native upstream-ESM stop with empty trace/disabled controls. It is not evidence that upstream HCON or the product HCON parser is wrong. No action click or application ingress was involved.

## Bounded scan and next review condition

A literal scan of the affected Lykn fixture/library source tree for the same close-call/colon-member form `\):[A-Za-z_][A-Za-z0-9_]*` returns only these four HCON assertions at observer lines 82-85. No other confirmed occurrence with the same receiver-position lowering exists in the affected browser chain. This was a read-only source scan, not a new compiler/runtime probe.

For a subsequent source-authorized iteration, the source guard should retain the four falsey-key cases and emitted JS must show an actual array-length access equivalent to `Object.keys(emptyFalse).length === 0` (likewise `emptyZero`, `emptyNull`, `emptyString`) rather than comparing the array to a member-name string. Preserve a native pre-click activation result proving the upstream HCON corpus and listener setup complete before any enabled control; then keep the normal root-controlled first native action path. This note does not authorize or perform that iteration or a rerun.
