# Iteration 25 upstream classic viewport native reconciliation

## Frozen lane and boundaries

The retained root primary is `root-native.md`, SHA-256 `16bf333af990d98536613d9dabbf9e7c066b942a9b97a695d228d85602097e5b`. It binds commit `39633627c12ca95f4f666c4eba7681ec9eaa33b1` and stage25 manifest `5e7a4305a7bbe684639bf0af668a2c7a7fb1c22ca2b230a1acb0219f51fbc51a`. It records the guarded classic route order and five actual script responses as HTTP 200 with expected MIME and hashes.

This reconciliation reads the nine original health/view/full cutoffs and strict-prefix outputs in `v01/`–`v09/`. No requests or browser actions were repeated. The root primary is a compact observed record, not an exported raw browser trace.

## Original server cutoffs and app wire

Each original view binds `s05vp25uc01` through `s05vp25uc09` to `upstream-classic`, nonce `s05vp25ucnonce0001`, and its matching case. Every view reports `failed:false` and `retired:false`.

| Case | Scoped attempts/arrivals | Accepted target(s) | Accepted stage(s) |
|---|---:|---|---|
| threshold-crossing | 2/2 | `vp-owner` | `threshold-full-1`, `threshold-full-2` |
| default-threshold | 1/1 | `vp-owner` | `default-full-1` |
| signed-root-margin | 3/3 | `vp-positive`, `vp-zero`, `vp-negative` | `margin-positive`, `margin-zero`, `margin-negative` |
| delegated-target | 1/1 | `vp-target` | `delegated-target-in` |
| first-entry | 1/1 | `vp-peer-a` | `first-entry` |
| revealed | 1/1 | `vp-owner` | `revealed-first` |
| intersect-repeat | 2/2 | `vp-owner` | `repeat-first`, `repeat-second` |
| intersect-once | 1/1 | `vp-owner` | `once-first` |
| cleanup-connected-target | 1/1 | `vp-target` | `cleanup-first` |

Passive health progresses to 13 attempts, 13 arrivals, 97 controls and nine runs. The final full archive has 13 attempt records and 13 matching arrival records; each archive is a separate control read, so later controls are not app activity. Direct inspection of the final full file found 26 accepted/status entries: all 13 attempts plus their 13 arrivals, each accepted with HTTP 200. Prefix outputs pass at `0→2`, `2→3`, `3→6`, `6→7`, `7→8`, `8→9`, `9→11`, `11→12`, and `12→13`; all nine prefix stderr files are empty.

The retained app records are GETs with empty bodies and `contentType:null`, `Accept:text/html`, `HX-Request:true`, `HX-Request-Type:partial`, and `eventType:intersect`. The nine app paths and case queries match their run/case identities; request source and target IDs match the records. Ordinary requests target `div#vp-result`; cleanup targets `div#vp-cleanup-region`. The three signed-margin rows use their matching positive/zero/negative source buttons. Delegation records owner as source and `vp-target` as observed target; first-entry records owner as source and `vp-peer-a` as the sole accepted target.

## Native observations retained by root

Root records all nine cases passing with 13 app arrivals and no console warnings/errors. Threshold observations are `0/false → 1/true → .25/false → 1/true`, with no app for the quarter threshold. Signed margin tops are `220/175/100`. For delegation, owner movement is `1212→488` while the target remains at `418`, with no request until the target enters. First-entry passive observation co-delivered both peers; only peer-a produced a product event/app. Product callback batch identity is unmeasured.

Revealed, repeat and once record passive exit/re-entry with the expected distinct event/app counts. During cleanup, before/after callbacks observe the same connected original owner and the power marker transition true→false. The owner then detaches while the root and target remain connected; passive target re-entry produces no second product event or app. Root records the cleanup region as source after swap and in finally, with the actual finally endpoint `document`. The terminal DOM and unchanged outside text are in the root primary.

## Result and limits

No mismatch was found in original views, case identities, app route and request fields, accepted target/stage vectors, statuses, or strict prefixes. This is the upstream-classic mode only. The health/view/full files are server observations; browser-native facts are limited to the visible primary’s DOM, event/phase, geometry and console observations. No exported complete raw browser trace is claimed. The other modes remain separate evidence.
