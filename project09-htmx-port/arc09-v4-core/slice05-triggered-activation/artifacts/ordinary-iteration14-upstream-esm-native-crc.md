# S05 iteration 14 upstream ESM native CRC

## Inputs and disposition

No blocker found in the retained upstream ESM run. This is an offline reconciliation of root's actual browser report and retained original cutoff files; no HTTP, browser, or server action was performed by this reviewer.

- Root: `/private/tmp/lykn-p09-s05-ordinary-root08.TmJ5xu46`, source commit `62a7f808a2fdba12f5169fbc57071c6e9ca48589`, host `bc3272db6833014d062513f5d8cdcf3605d352a7797572755bb07ce5bef8893c`.
- Run directory: `/private/tmp/lykn-p09-s05-ordinary-run08.NvR2qW83/upstream-esm/`.
- Root native report: `root-native-mode.md`, SHA-256 `dcbd25e85373d710dd98e650e582dc0144121882c7bf2e17037532842730d390`.
- `t14/full.json`, SHA-256 `09565bd7da67eb81f238685e6444a05619ec09c7ff03af25d337c6beca27a9e3`.

## Cutoffs and retained views

All 14 original case views were read. Their run ID, case, mode, nonce, scoped attempts/arrivals, ordinal sequence, and cumulative starts/counts agree with the native packet. The retained strict Surface Lykn prefix outputs all say `prefix-ok` at these boundaries:

`0→0, 0→1, 1→2, 2→5, 5→6, 6→8, 8→11, 11→12, 12→16, 16→18, 18→23, 23→24, 24→24, 24→27` for both attempts and arrivals.

The final t14 view reports run `s05-uesm-t14`, case `l3-force-held`, upstream-esm mode, nonce `s05-ordinary-uesm14`; slots A/B/A with ordinals 0/1/2; retired A ordinal 2 via 204; 27/27 cumulative attempts/arrivals; no held ordinals, timers, failures, or errors. Final health is 27 attempts, 27 arrivals, 67 control attempts, 14 runs.

## Specific behavior and limits

- The native primary reports all 14 upstream ESM cases PASS. Its actual browser actions and root's DOM/error observations are distinct from backend receipt data.
- t11 server receipts show two `GET /trigger/app/e3-radio` arrivals with `e3-radio=yes`, empty body, null content type, `Accept: text/html`, `HX-Request: true`, partial request type, `HX-Source: input#e3-radio`, target `div#trigger-result`, and the registered page URL. The native primary reports both radios checked and five accepted GET200s; t11 view reports five attempts/arrivals and ordinals 0–4.
- t12 view reports one request/arrival, ordinal 0, no failure. The native primary reports three trusted clicks, loser and later source without configuration/request, first winner with one accepted GET200, and the E4 final predicate PASS. Its six private phase rows and 15-row private array were not printed or inspected; this receipt does not claim direct native observation of those private values.
- t14 native primary reports the held A0/B1/A2 lifecycle, actual AbortError with no response/raw, restored resources before A2 retirement, and one 204 retirement. Backend t14 view confirms the ordinal and terminal counts above; the root browser trace remains the source for actual DOM/event observations.

This reconciles the first of four native modes only. It does not close S05 RF rows or imply results for classic or candidate modes.
