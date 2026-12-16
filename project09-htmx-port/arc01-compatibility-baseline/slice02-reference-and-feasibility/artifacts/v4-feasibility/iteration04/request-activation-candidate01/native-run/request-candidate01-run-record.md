# CDC-operated request candidate01 native run

Date: 2026-12-16. Exact candidate manifest SHA-256
`e120d8e9c68916a4d3556c7b9ab2e9a0633c08c9250bfe988627b3f43a13f9d5`.
Independent source guard is CRC report SHA-256
`2b2bed922131e5201a36eab1d140f664e1645fb0cc4c48a813699b7a41ac8d25`.
CDC released only a positive native run; any loader timeout/error or identity
mismatch was a failed mode, without a negative startup cancellation guarantee.

## Server and actual HTTP graph check

Native lsof before start found no listener on 127.0.0.1:8115 (exit 1).
CDC started the unchanged frozen server from
`/private/tmp/lykn-p09-v4-s02-cc.iteration04.20261216/source-workspace-candidate01`:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/request-candidate01/deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config ./fixture/deno.json --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist,/private/tmp/lykn-p09-v4-s02-cc.iteration04.20261216/source-workspace-candidate01/target/lykn/build/htmx-fixture target/lykn/build/htmx-fixture/server-stageb.js
```

Unified session 24206, actual Deno PID 20919; output was
`Listening on http://127.0.0.1:8115/`. No exact launch wall-clock timestamp was
separately captured. Server cache is CDC-owned, outside frozen source/output.

From that same source cwd, the actual served graph check was:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/request-candidate01/http-check-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config ./fixture/deno.json --allow-import=127.0.0.1:8115 --no-npm http://127.0.0.1:8115/browser/esm-entry.js
```

Exit 0, stdout empty, stderr three actual loopback downloads: ESM entry,
upstream ESM and browser observer. This checks real served import resolution;
it does not execute the browser program, prove useful JS types, or substitute
for IAB. There was no filesystem mirror or external dependency retrieval.

## Root-owned IAB and capture cutoffs

Root alone used fresh visible in-app-browser tabs, reported Chrome 158, and
clicked each control once per mode, without reload/retry. The exact frozen
operator receipts are authoritative for UI observations:

- Classic tab 111: runId 42cbd276-83e6-4efb-bd34-cc730a2f7fe5;
  classic-active:core=4.0.2:sse-script=loaded. Send request, Cancel before
  request, Request HTTP 418. Direct separate IAB receipt cutoff 14.
  Operator receipt SHA-256 84f635a06382a221daba96777247d7e44ebea1c0cf93eb40c9349021d8fb0c2f.
- ESM tab 113: runId 23c597d9-150b-45be-a847-d3bc9811219b;
  esm-active:version=4.0.2:global-identity=true:sse-loaded. Same three controls
  once. Direct separate IAB receipt cutoff 26.
  Operator receipt SHA-256 152053a3ce36357419cd776564c741b28963873492b8acf6ff622e1fb7d93fe3.

Both modes reported real changed request body/header, selected-response without
decoy and unchanged sibling; cancelled request absent with preventDefault and
finally cleanup; and actual 418 response/error/swap. Actual before-response
bodyUsed=false and after-request=true, in-flight disabled/request class and
post-finally released controls/indicator were observed. No error/warn console
entry was returned. There was no observed native after:settle event: the
fixture's own post-finally settled capture is a separate observation. The first
packet has no explicit cross-event ctx/request identity boolean; do not infer
identity from matching IDs/values. Planned B retains actual references for a
separate strict comparison, subject to independent criterion reconciliation.

CDC captured raw subsequent read-only HTTP receipts with native curl
--silent --show-error --max-time 5, --dump-header and --output to this owned
run directory. Each command exited0 and returned HTTP 200:

| Capture | Relationship to operator cutoff | Raw JSON SHA-256 |
| --- | --- | --- |
| classic-receipts-cutoff15.json | Additional GET after exact IAB cutoff 14; not a relabeled original cutoff | 87872eeeeee38d07e22dea52f8aa9c8a475b47229f37de4f40da7f0b2e41cc74 |
| esm-receipts-cutoff27.json | Additional GET after exact IAB cutoff 26; both modes retained, no case repeat | 3028b5b7bc3902e206826010598b238a3e9b1f97b71f572aeef8239f2683db57 |

The original root receipts and raw subsequent captures remain separate.
After root release, CDC stopped its owned session with Ctrl-C, exit 130.
Native lsof then found no listener (exit 1). Every one of the 29 candidate
manifest entries still matched afterward, exit 0. No frozen source/output or
upstream byte was changed. Independent runtime reconciliation, remaining B/C,
final full-workspace dist and HF/HB closure remain due.
