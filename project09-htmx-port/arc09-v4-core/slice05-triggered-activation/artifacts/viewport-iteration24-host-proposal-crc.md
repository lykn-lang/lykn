# Iteration24 host finalizer proposal review

Reviewed proposal `/private/tmp/viewport-iteration24-host-finalizer-proposal.md`, SHA-256 `2ffd7fc70a85ecfe2fa694c63c564554aad0d70ebeb9b213b055f5e9f28f15df`.

The proposed branch is sufficient for all nine target-vector shapes. `threshold-crossing` accepts two or three stages on `vp-owner`; `intersect-repeat` accepts two stages on `vp-owner`. For those two cases only, require the actual `acceptedTargets` vector to be exactly one element, `vp-owner`, and use that element as the last target. The server’s Set/vector contract remains unchanged.

For the other seven cases, the existing ordinal selection remains coherent: `default-threshold`, `delegated-target`, `revealed`, and `intersect-once` each accept one target; `signed-root-margin` accepts three distinct targets in ordinal order; `first-entry` accepts one or two distinct targets because the server rejects a repeated target; `cleanup-connected-target` accepts one `vp-target`, while its expected HTML is the separate fixed cleanup replacement. Keep `acceptedStages[expected-1]`, all accepted counts, and all existing final DOM/source/phase assertions.

No additional actionable issue was found in this scoped proposal review. The three named protocol read-view bodies remain pending actual reconciliation; source reasoning is not a substitute for those observations. No source, receiver, or browser action was performed.
