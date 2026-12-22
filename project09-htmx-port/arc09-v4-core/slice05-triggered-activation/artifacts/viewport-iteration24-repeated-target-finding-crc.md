# Iteration23 repeated-target finalizer finding

The frozen viewport server accepts repeated positive requests for the same target in two cases. In `trigger-viewport-server.lykn`, `stage-valid?` requires every accepted `threshold-crossing` request (ordinals 0–2, two or three accepted apps) and both `intersect-repeat` requests (ordinals 0–1) to use `vp-owner`. Acceptance adds each target to `state.seenTargets` (a Set) and each stage to `state.acceptedStages`; `state-view` exposes `acceptedTargets` as `Array.from(state.seenTargets)` and `acceptedStages` as the ordered list. The generated server preserves this behavior.

The frozen host finalizer indexes `view.acceptedTargets[expected - 1]` at source line 947 and emitted line 955, then uses that value in its expected output text. For the repeated-target cases the target set has length one while `expected` is two or three, so the indexed target is `undefined`. The actual response HTML uses the accepted entry’s actual `vp-owner` target and ordinal/stage. The final DOM equality assertion therefore deterministically fails for valid two/three-app threshold-positive runs and two-app repeat runs.

Minimal host-only correction: select the known `vp-owner` as the last target for `threshold-crossing` and `intersect-repeat`, retaining the existing accepted stage, app/arrival count, request, and DOM assertions. The server’s Set behavior need not change.

Evidence is static source/emission. The retained protocol transcript contains actual positive app attempts for repeated targets but does not archive the corresponding read-view response bodies; no viewport native browser case was run. Do not label this as an observed native failure. No receiver, source, or browser action was performed by this reviewer.
