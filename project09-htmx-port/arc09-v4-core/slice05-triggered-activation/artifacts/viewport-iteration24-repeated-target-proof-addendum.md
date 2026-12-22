# Iteration24 repeated-target finalizer proposal evidence addendum

The corrected server’s three actual HTTP 200 diagnostic view bodies at `/private/tmp/lykn-p09-s05-viewport-run24.OW1CEKyV/protocol/diagnostic-views/` confirm the exact target-vector branch inputs:

- `threshold-three.json`: 3 accepted apps/arrivals, `acceptedTargets:["vp-owner"]`, stages `threshold-full-1`, `threshold-quarter`, `threshold-full-2`.
- `repeat-two.json`: 2 accepted apps/arrivals, `acceptedTargets:["vp-owner"]`, stages `repeat-first`, `repeat-second`.
- `threshold-two.json`: 3 app attempts, 2 accepted arrivals, `acceptedTargets:["vp-owner"]`, stages `threshold-full-1`, `threshold-full-2`; the duplicate full-2 attempt is rejected.

These observations confirm the prospective host-only branch is sufficient for the two repeated-target shapes: require the actual unique-target vector to have length one and contain `vp-owner`, and use that actual element. Keep `acceptedStages[expected-1]` and every count/stage/DOM check. The other seven cases retain ordinal selection: four one-target cases (`default-threshold`, `delegated-target`, `revealed`, `intersect-once`), three distinct signed-root-margin targets, one/two distinct first-entry targets, and cleanup’s one `vp-target` with its fixed replacement HTML. No source or native viewport change is established by these protocol views.

Evidence details and the independent 15-route/served-graph reconciliation are in `/private/tmp/s05-iteration24-real-server-proof-crc.md`, SHA-256 `ac5cca1bfe2820380ed182979b6bd0a35ee849fe083425b6ec653f55530b123e`.
