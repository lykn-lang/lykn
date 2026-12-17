# B/D native-ready packet — iteration07 candidate

Candidate source root:
`/private/tmp/lykn-p09-v4-s02-bd.iteration07.20261216/source-workspace`
Baseline:
`/private/tmp/lykn-p09-v4-s02-final-workspace.20261216/source-workspace`
Use only after root records independent CRC release. Root owns native execution.
No reset, retries, extra clicks, or server/browser start before that release.

## Pinned launch recipes

Run from the candidate source root with explicit bounded permissions and pinned
Deno 2.9.6:

```sh
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist,/private/tmp/lykn-p09-v4-s02-bd.iteration07.20261216/source-workspace/target/lykn/build/htmx-fixture target/lykn/build/htmx-fixture/racehistory-server.js
```

For D, use the identical command with final script argument
`target/lykn/build/htmx-fixture/delivery-server.js`. Do not broaden permissions.
Capture actual server stdout/stderr/exit, startup ready line, and the final
`/delivery/receipts` snapshot as raw native evidence.

## B asset/module gate before IAB

Before opening either B page, GET each path from the running same-origin server.
For every GET record actual status, content type and SHA-256 of response bytes;
require status 200, JavaScript content type, and byte-for-byte SHA equality to
the exact file listed. Stop before IAB on any mismatch.

| GET path | Compare response bytes with | Expected SHA-256 |
| --- | --- | --- |
| `/upstream/htmx.js` | `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist/htmx.js` | `2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3` |
| `/upstream/htmx.esm.js` | `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist/htmx.esm.js` | `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83` |
| `/upstream/hx-sse.js` | `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist/ext/hx-sse.js` | `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39` |
| `/browser/racehistory-observer.js` | `target/lykn/build/htmx-fixture/racehistory-observer.js` | `7ab4883caeea3e405db462b141f8262ddaba9e74b303c24faf71375ef32e467c` |
| `/browser/racehistory-classic-entry.js` | `target/lykn/build/htmx-fixture/racehistory-classic-entry.js` | `d5db8fdade5062ee859897df930a7546263ce207914cdb77230ec78d5f039599` |
| `/browser/racehistory-esm-entry.js` | `target/lykn/build/htmx-fixture/racehistory-esm-entry.js` | `6878ee28a01edffffcba01ff250ad86eea0033f9b10438635c5bf391a637f489` |

Then run the original B protocol unchanged: fresh classic page and fresh ESM
page; preserve exact held-A, ACK, held-B, late-A, pane/sibling, Back/Forward
refetch ordering and every original receipt/identity oracle. Both swap observers
must receive the actual `htmx:after:swap` event from `document`. Use the original
recorded timeouts and stop on any wrong/missing ACK, identity, event, route, or
receipt. One click for each originally specified action only; no retries. Capture
full request/response and raw receipt data as prescribed in the parent packet.

## D ordered six-case protocol

Use one D server process and append-only server event/receipt arrays for the
following exact order. Each case uses one fresh tab/page and exactly one click
on `#delivery-start`. Record the fresh `runId`, terminal state, native
`window.error` count, receipt and action count immediately after each case. Also
record cumulative receipt/action totals; they must progress `1,2,3,4,5,6`, one
receipt and one action per page. Poll `/delivery/receipts` only for observation;
do not clear state or alter page source.

| Order | Fresh URL | Expected native window errors | Required terminal outcome |
| --- | --- | ---: | --- |
| 1 | `/delivery/classic` | 0 | clean classic completion; terminal policy passes |
| 2 | `/delivery/classic-unexpected` | 1 | request/finally/target/registration cleanup recorded; terminal rejection after actual stimulus |
| 3 | `/delivery/negative` | 1 | expected early SSE ReferenceError only; expected-negative policy passes |
| 4 | `/delivery/negative-unexpected` | 2 | expected early SSE ReferenceError plus later actual stimulus; terminal rejection after cleanup |
| 5 | `/delivery/esm` | 0 | clean ESM completion; terminal policy passes |
| 6 | `/delivery/esm-unexpected` | 1 | request/finally/target/registration cleanup recorded; terminal rejection after actual stimulus |

For rows 2, 4 and 6 require the actual `Window` event's `error.name === "Error"`,
`error.message === "delivery-unexpected-error-marker"`, and exact same-origin
`filename` for `/browser/delivery-error-stimulus.js`. Event ordering/source
evidence must identify the served stimulus module and its actual one-shot timer
callback; a timeout, wrong source, or marker mismatch is a failed terminal
diagnostic, never a clean pass. The timer handle must be cleared in `finally`
after its bounded wait and before observer disposal. The common terminal gate
must run while the actual observer remains installed. Receipts for these
deliberate negatives must retain the actual successful request result and full
cleanup terminal flags, separately from terminal failure/policy fields; no
success status may be painted.

For row 3 require the one expected native error to have
`error.name === "ReferenceError"`, `error.message === "htmx is not defined"`,
and exact same-origin `filename` `/upstream/hx-sse.js`, before core load. The
browser's top-level `event.message` can include the `Uncaught ReferenceError:`
wrapper; use native `event.error.name`/`event.error.message` for exact predicate
evidence. Every other native error is disallowed.

All six pages require a unique nonempty run ID, exactly one real `/delivery/action`
request, a posted receipt with matching run ID, observer disposal only after the
common gate, and consistent cumulative logs. Before serving D, root should GET
the health endpoint and verify every exact route expected by the case exists;
retain status, content type and SHA of fixture-served source/modules for the
native record. Stop immediately on an unlisted error, wrong/missing marker,
receipt/action mismatch, stale run ID, timeout, count mismatch, or unexpected
painted success. Do not continue to a later case after a failure. After row 6,
capture the complete final `/delivery/receipts` JSON and server logs without
resetting the process.

## Stop/return

The expected total event counts across the six pages are respectively
`0,1,1,2,0,1` (five total native `window.error` events across all pages). This
is a per-page oracle; never rely on the aggregate alone. Root records raw
intermediate data and strict stop decisions. Return any mismatch as a failed or
inconclusive native result; do not repair source or rerun within this packet.
