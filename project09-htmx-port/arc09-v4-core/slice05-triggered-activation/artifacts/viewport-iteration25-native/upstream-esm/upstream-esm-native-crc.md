# Iteration 25 upstream ESM viewport native reconciliation

## Frozen lane and boundaries

The retained root primary is `root-native.md`, SHA-256 `58f3b748431195d7b046bbdba327bfd76c640a340436bfb69e4eff47dca2c009`. It binds source commit `39633627c12ca95f4f666c4eba7681ec9eaa33b1` and stage25 manifest `5e7a4305a7bbe684639bf0af668a2c7a7fb1c22ca2b230a1acb0219f51fbc51a`. Root reports the five-asset graph and hashes matched before native navigation.

This CRC uses only the nine original health/view/full cutoffs and retained strict-prefix outputs under `v01/` through `v09/`; no HTTP request or browser action was repeated. The root primary is a compact observation record. It does not claim export of a complete raw browser trace.

## Original server cutoffs

The nine exact case views report run IDs `s05vp25ue01` through `s05vp25ue09`, mode `upstream-esm`, nonce `s05vp25uenonce0001`, and their matching case names. Every view has `failed:false` and `retired:false`.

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

The passive health cutoffs progress to 13 attempts, 13 arrivals, 97 controls and nine runs. The later archive read itself is a control; do not conflate its self-read with an app request. The final full receipt contains 13 attempt entries and 13 matching arrival entries. Direct inspection of that archive found all 26 records accepted with HTTP 200 and ordinal values, and the nine prefix outputs show exact monotone attempt/arrival boundaries: `0→2`, `2→3`, `3→6`, `6→7`, `7→8`, `8→9`, `9→11`, `11→12`, `12→13`. All nine prefix stderr files are empty.

The app records use GET and empty bodies, `contentType:null`, `Accept:text/html`, `HX-Request:true`, `HX-Request-Type:partial`, and `eventType:intersect`. Paths, ordered query fields, source/target IDs, observed targets, stages and ordinals match the case-specific original records: ordinary target `div#vp-result`; cleanup target `div#vp-cleanup-region`; source is `button#vp-owner` except the three signed-margin sources `vp-positive`, `vp-zero`, and `vp-negative`. The delegated case uses owner as source and `vp-target` as observed target; first-entry uses owner as source and `vp-peer-a` as the sole accepted target. The raw full archive contains both attempts and arrivals, explaining the 26 accepted/status records without implying 26 app requests.

## Native observations retained by root

Root reports nine case passes and 13 app attempts/accepted responses, with no console warnings or errors. The primary records threshold behavior `0/false → 1/true → .25/false → 1/true`, with no quarter-threshold app; signed-margin relative tops `220/175/100`; delegated target top `418` and owner movement `1212→488` during the zero-app quiet interval; and first-entry passive observations for both peers while only `vp-peer-a` produced a product event/app. Product callback batch identity remains unmeasured.

For cleanup, the original root and observed target remained connected while the original owner was replaced. Root records the phase-specific source becoming the stable cleanup region at after-swap/finally and the request-finally endpoint as `document`. The passive target re-entered without a second product event or app. Terminal DOM strings and unchanged outside text are recorded in `root-native.md`.

## Result and limits

No discrepancy was found in the nine original views, route/request fields, accepted stages, response statuses, prefix boundaries or root-observed final DOM/phase facts. This is an upstream-ESM mode result only. Other modes remain separate obligations. Browser observations are those recorded in the root primary; the retained health/view/full JSONs are server records, not an exported browser trace. The root’s private geometry/event rows and browser-internal state were not independently re-read from an additional trace export.
