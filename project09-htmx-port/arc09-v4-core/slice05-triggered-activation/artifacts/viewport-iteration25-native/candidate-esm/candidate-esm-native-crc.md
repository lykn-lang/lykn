# Iteration 25 candidate ESM viewport native reconciliation

## Frozen lane and boundaries

The retained root primary is `root-native.md`, SHA-256 `10069ce926986e0a12f839847ebd561f93b02227f8e4d00a41011a4ead23cc4f`. It binds commit `39633627c12ca95f4f666c4eba7681ec9eaa33b1` and stage25 manifest `5e7a4305a7bbe684639bf0af668a2c7a7fb1c22ca2b230a1acb0219f51fbc51a`. Root records ten matching JavaScript asset responses, including the candidate ESM entry and six actual candidate modules.

This reconciliation reads the nine original health/view/full cutoffs and strict-prefix outputs under `v01/`–`v09/`. No browser action or HTTP request was repeated. The root primary contains compact visible observations, not an exported raw browser trace.

## Original server cutoffs and app wire

The nine exact views bind run IDs `s05vp25ce01` through `s05vp25ce09` to `candidate-esm`, nonce `s05vp25cenonce0001`, and their matching case. Every view has `failed:false` and `retired:false`.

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

Health cutoffs progress to 13 attempts, 13 arrivals, 97 controls and nine runs. The final full archive contains 13 attempt entries and 13 matching arrival entries; the archival read itself is a separate control. All 26 accepted/status entries in the final full file are HTTP 200, representing the 13 attempts and their 13 arrivals. Strict-prefix outputs pass `0→2`, `2→3`, `3→6`, `6→7`, `7→8`, `8→9`, `9→11`, `11→12`, and `12→13`; all nine prefix stderr files are empty.

The app records are GETs with empty bodies and null content type, `Accept:text/html`, `HX-Request:true`, `HX-Request-Type:partial`, and `eventType:intersect`. Paths and query identities match the nine cases. Sources and targets match each row: ordinary target `div#vp-result`; cleanup target `div#vp-cleanup-region`; signed-margin source buttons map to the positive/zero/negative observed targets; delegated source is owner with `vp-target` observed; first-entry source is owner with `vp-peer-a` accepted.

## Native observations retained by root

Root reports all nine cases Ready and PASS with 13 apps and no browser warnings/errors. Every document observed a single body-process-refresh-catchup path, prelude body event count one, and one actual distinct internal API initialization. Root recorded 78 passing phase-reference observations. The browser asset graph includes the plain prelude, candidate ESM entry, host, controls reader and six candidate modules.

Threshold observations were `0/false → 1/true → .25/false → 1/true`, with no quarter app. Signed-margin target tops were `220/175/100`. During delegated quiet, owner movement was `1174→488` while the target stayed at `418`, before the target entered. First-entry produced one product event/app for peer-a while the separate passive observer co-delivered both peers; product callback batch identity is unmeasured. Revealed, repeat and once record passive exit/re-entry with the expected event/app distinctions.

Cleanup records the original owner connected in before/after callbacks with same raw reference and power marker true→false. The old owner was then removed while target/root remained connected. Root records the cleanup region as source after swap and in finally, with actual finally DOM endpoint `document`. Passive target re-entry caused no second product event or app. Terminal DOM strings and unchanged outside text are in `root-native.md`.

## Result and limits

No discrepancy was found in original views, app paths/request fields, accepted status, target/stage vectors, health cutoffs or prefix boundaries. This is the candidate-ESM mode only. Server JSON is not browser-trace evidence; browser facts are limited to the root’s visible DOM, phase, geometry and console observations. No complete raw browser trace export is claimed, and other modes remain separate evidence.
