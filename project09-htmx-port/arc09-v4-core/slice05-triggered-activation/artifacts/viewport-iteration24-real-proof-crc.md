# Iteration24 independent real-server proof reconciliation

## Verdict and boundary

The approved server correction is independently supported by the real protocol and all-15-route/served-import-graph evidence below. This confirms the server static route and staged module graph. It is not native viewport acceptance. The separate host finalizer issue remains: repeated-target cases index a unique target Set by accepted-app ordinal.

## Staged bytes and server identity

Both processes used `/private/tmp/lykn-p09-s05-viewport-stage24.2jc5wUI1/root`. I rechecked the 39-entry staged manifest; all entries pass. The viewport server pair is source `62cdba877adaef171b23ade8968eb9bf61bd8993c03cde92df52fee742c1d20b` and generated output `37f234af7f1961ef419b8273dd0ed2c22b55eb3788308799fb696caaa70653c4`, matching the approved commit. The receiver’s actual cwd, Deno path and argv are retained in each run directory.

## Fresh protocol and three diagnostic views

The real protocol process on 8258 started with passive health `{attempts:0, arrivals:0, controls:0, runs:0}`. The pinned Deno driver completed with exit 0; its original output is 126 bytes and reports baseline 15 apps, 18 accepted including diagnostics, 18 arrivals, 15 app negatives, and 24 controls. Immediate health is 33 attempts, 18 arrivals, 24 controls, 12 runs. The driver did not issue a prior view/receipt read. Its full archived receipt is 34,392 bytes. Health confirms 33 attempts and 18 arrivals. Direct text searches of the archive find 15 `accepted:false`/422 occurrences and 36 `accepted:true`/200 occurrences; accepted rows appear in both the attempts and arrivals arrays. These counts agree with the 33/18 vector; the archive’s own receipt request accounts for control 25.

Three subsequent actual GET views each returned HTTP 200 JSON under the unchanged protocol nonce and candidate-esm mode:

- `viewport-run-0-0001`, `threshold-crossing`: 3 attempts/3 arrivals, `acceptedTargets:["vp-owner"]`, stages `threshold-full-1`, `threshold-quarter`, `threshold-full-2`.
- `viewport-run-6-0001`, `intersect-repeat`: 2 attempts/2 arrivals, `acceptedTargets:["vp-owner"]`, stages `repeat-first`, `repeat-second`.
- `viewport-threshold-skip-0001`, `threshold-crossing`: 3 attempts/2 arrivals, `acceptedTargets:["vp-owner"]`, stages `threshold-full-1`, `threshold-full-2`; the third duplicate attempt was rejected.

The final passive health remains 33/18/28/12 after the three views, after-health read, and archival receipt read. The archival full receipt is 34,952 bytes and records empty app/arrival changes from these diagnostics; its final control entry is the receipt read itself. These three real bodies directly confirm the Set/vector shape used by the repeated-target host-finalizer finding.

## All static routes and actual served import graph

The separate receiver on 8259 began with all-zero health. I read all 15 archived header/body pairs: every route returned HTTP 200 with `text/javascript; charset=utf-8`, and each response body SHA-256 matches its staged file. The covered set is the six entry/helper scripts, two upstream assets, candidate classic IIFE, and six candidate ESM modules. The served-graph command completed with exit 0; its stderr records the three actual entry requests and the fetched upstream, host, reader, and six-module candidate graph. A 1,554-byte Deno lock materialized. Post-graph health remains all-zero; final receipts contain no app or arrival rows and only the receipt self-read control.

## Process and limits

Both owned servers received one Ctrl-C and the recorded process exit was 1 (`^C`); later listener checks were empty and both 39-entry post-stop manifest checks passed. The protocol is a direct server-level client proof, not browser execution. No browser, native viewport action, source edit, or replay occurred in this review. The protocol result is bound to the corrected server pair above; the archived iteration23 protocol result remains bound to its old server bytes.
