# S05 iteration 14 upstream classic native CRC

## Inputs and disposition

No blocker found in the retained upstream classic run. This is an offline read of the root's browser report and saved cutoffs; I did not perform HTTP or browser actions.

- Root: `/private/tmp/lykn-p09-s05-ordinary-root08.TmJ5xu46`, source commit `62a7f808a2fdba12f5169fbc57071c6e9ca48589`; the root08 32-file manifest had already passed.
- Run directory: `/private/tmp/lykn-p09-s05-ordinary-run08.NvR2qW83/upstream-classic/`.
- Root native report `root-native-mode.md`, SHA-256 `86c7286ec83a753e3e6206c62e59da2d00687ae5044b3cdfd69f7f08cd161e4b`.
- Final `t14/full.json`, SHA-256 `72851eea52d1e1ae93017cde009ca526feaf2abbf5d7d1d52e97e99a2087e8a2`.

## Cutoffs and views

All 14 original views were read. Their case/run IDs, mode `upstream-classic`, nonce `s05-ordinary-uclassic14`, scoped attempts/arrivals, ordinal sequences, and cumulative boundaries match the case packet. All 14 retained strict-prefix outputs report `prefix-ok` at these attempt/arrival boundaries:

`0→0, 0→1, 1→2, 2→5, 5→6, 6→8, 8→11, 11→12, 12→16, 16→18, 18→23, 23→24, 24→24, 24→27`.

The final t14 view reports A/B/A ordinals 0/1/2, A ordinal 2 retired with status 204, cumulative 27/27, empty held map, and zero active timers, failures, or errors. Root's report says all 14 fresh classic documents reached terminal PASS; final health is 27 attempts, 27 arrivals, 67 control attempts, 14 runs.

## Specific evidence and limits

- t11 retained receipts contain two `GET /trigger/app/e3-radio` records with `e3-radio=yes`, empty body, null content type, `Accept: text/html`, `HX-Request: true`, partial request type, source `input#e3-radio`, target `div#trigger-result`, and the actual registered page URL. The root reports both named radios checked with value `yes` and all five GETs settled as HTTP 200; the t11 view has five attempts/arrivals and ordinals 0–4.
- t12 has one request/arrival and ordinal 0. Root reports the three trusted click outcomes and the E4 predicate PASS. Private capture rows were not printed, so this is not direct observation of their contents.
- t14's root browser report covers the held A0/B1/A2 sequence, actual AbortError and signal, no response/raw for A2, resource restoration before the exact ordinal-2 retirement response 204. The backend view independently confirms ordinal and retirement counts; browser event/DOM observations remain attributed to the root report.
- Root retained two operational read incidents: an initial helper request to retired port 8171 was refused before any stimulus, then the actual classic document opened once at 8172; a local helper initially misclassified the expected `l1-guest-error` after t03 PASS, and a read-only console/trace check confirmed it was the sole expected diagnostic. No stimulus or cutoff was repeated.
- `server.stderr` contains the Deno legacy `request.signal` warning after the listening line. It is retained as a runtime diagnostic; no flag change is implied.

This covers only the upstream classic mode. It does not close S05 acceptance or imply candidate-mode results.
