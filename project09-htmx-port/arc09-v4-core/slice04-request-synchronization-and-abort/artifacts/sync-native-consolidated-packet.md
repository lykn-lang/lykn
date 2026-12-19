# Frozen queue/resource native packet

Source12135cc840ecf310322efacf2a979deb2fdb2e68; product8edc648f.
Root exclusively IAB. Same immutable197-file root
/private/tmp/lykn-p09-s04-sync-native03.kMrGYrNj, manifest
/private/tmp/lykn-p09-s04-stage.CBf9HG/sync-native03-run/root.manifest.sha256
SHA818ac70c6508d02f51077d1b28e51b77e0daa62df7596dfc721ce39d10163d04.
No source/asset changes between modes. One fresh owned process per mode;
CDC sends its actual PID/session/release. Upstream ESM7/7 already passed and
stopped. Remaining order upstream-classic, candidate-esm, candidate-classic.
Only the mode named by that release is authorized. Stop on any unexpected
predicate/console/ACK/ingress or missing expected stage; no repeat/reload/repair.

## Mode identity and guard

| Mode | Run/nonce prefix P | First exact page |
|---|---|---|
|upstream-classic|uclassic|http://127.0.0.1:8150/?mode=upstream-classic&runId=s04-uclassic-q01&nonce=s04-sync-uclassic-q01&case=default-first|
|candidate-esm|cesm|http://127.0.0.1:8150/?mode=candidate-esm&runId=s04-cesm-q01&nonce=s04-sync-cesm-q01&case=default-first|
|candidate-classic|cclassic|http://127.0.0.1:8150/?mode=candidate-classic&runId=s04-cclassic-q01&nonce=s04-sync-cclassic-q01&case=default-first|

For case qNN below use the same exact page shape with mode M, runId=s04-P-qNN,
nonce=s04-sync-P-qNN and its literal case ID. Both IDs satisfy actual safe-ID
validator; these are not the fixed controls/protocol IDs from the older fixture.
Native mode guard may GET only the five/nine actual assets, page, health,
registered view and full receipts. Pre-page health0attempts/0arrivals/0runs;
page idempotently registers first case so post guard0/0/1 is correct. Full
/sync/receipts has empty attempts/arrivals. First registered view has exact echo,
registered phase, appAttemptCount/arrivalCount0, heldOrdinals{}, activeTimers0,
failed/retiredfalse and no errors. Guard repeated GET must not reset a case.

Known asset SHA256:

- /assets/sync-prelude.js 1f7dc1fa3b40735b27520f7ca723616b9688229cc2093b80fbd69bbac440458c
- /assets/sync-host.js b7faabbc3435d8ab457929b33fea3ef9ac51455a7f532259f01cc3e39aa05da8
- /assets/controls-reader.js ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554
- /assets/sync-classic-entry.js 847d4858f912b22ac935a285b1ce35d0aa3afe326f2347a8c1312047990ecb02
- /assets/sync-candidate-esm-entry.js 8193abf6d9cdb78bdc018f1d891510ef18716a9c5622a135601e1b89069a0dd4
- /upstream/htmx.js 2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3
- /candidate/classic.js 8c56ceedc10cbac1f78677ccd8767df81648e812f7f747560f3e6b19dff6a301
- /candidate/mod.js 89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc
- /candidate/runtime.js fc8d13c312f10b291d9fbe8f11db534a18040c6082c3ee2a6a04fdffd9a97764
- /candidate/v4-runtime.js f732aef5cb21350bb251fa176f12a2ba5c69fc896326d240f0e88b14401c48b2
- /candidate/v4-hcon.js 1e698fdc7fa0227fb518c0d000ad78ab8f4ea3612d62fa8e439c0e78eaa252c7
- /candidate/v4-request-queue.js c20d91f045638615ab6077f47552f78796ceb3efe16fcfebe055f8a53f3fcd60

Classic modes load plain actual core plus module classic harness; no ESM core.
Candidate ESM loads actual five-module root graph and explicitly mounts that
object, not a natural-global claim. No vendor/SSE asset in this queue batch.
Require real body-process/handlers-ready marker before any application click.

## Existing controls and observations

Source buttons sync-a..sync-e. An ordinary release is: select sync-release-slot
A/B/C/D and sync-advance-kind=release, then click sync-release once; retirement
uses kind=retire. Browser reads/validates current held ordinal and real ACK echo.
Wait for actual response/finally/settled successor state, not merely POST ACK.
Finally is BEFORE resource decrement; post-finally may already show successor.
Measured shared-control/late-control start enabled and observers never write them.
Every case uses fresh page/run/nonce on the same mode process. Config/reference,
prepared body, queue owner, resources and exact counts must pass all host oracles.

|q|Case|Once-only native sequence|Actual app/HTML/retirement|Global cutoff|
|---|---|---|---|---|
|01|default-first|A held0; B,C configured; sync-mutate; release A then wait B held1/new resources/same prepared body; release B; finalize.|apps/HTML A,B; no C; no retirement|2/2/runs1|
|02|all-fifo|A held0; B,C queue; release A→wait B1; release B→wait C2; release C; finalize.|A,B,C all normal|5/5/runs2|
|03|last-drop|A held0; B,C,D,E once; only C survives pending, D/E drop; release A→wait C1; release C; finalize.|A,C only; no retirement|7/7/runs3|
|04|replace-owner|A held0; B queues; C replaces A; wait A AbortError/finally+C held1; D queues; late release A while C held and D unissued; read late view; release C→Dheld2; release D; finalize.|apps/HTML A,C,D; B absent; no retirement; only A client rejection|10/10/runs4|
|05|abortable-owner|A held0; B abort drops; C drop displaces A; wait A rejection/Cheld1; retire A0 and wait actual204 readback; release C1; finalize.|apps A,C; HTML C; retired A0|12/12/runs5|
|06|independent-counts|A0+B1 held rc2/dc1; release A→rc1/dc absent/control enabled; C2 starts with source C indicator/sharedcontrol; release B→shared indicator clear while C class/control held; release C; finalize.|A,B,C normal; final counters absent|15/15/runs6|
|07|cleanup-abort|A0held+Bqueued; sync-cleanup→wait actual A detached; normal release A→Bheld1 and real A document-finally witness; sync-reattach; abort-slotA/sync-abort; abort-slotB/sync-abort; retire B1/actual204; source B once more→Bheld2; release B2; finalize.|apps A,B,B; HTML A,B; retired B1; one actual B rejection|18/18/runs7|

Q4 late A must have created[A], held C ordinal1, D absent and unchanged initial
browser target text; record actual server response attempt, not successful
delivery. Root saves this while C held. Original A rejection is actual bound
Fetch error; signal and server observation are distinct, no TCP inference.

Q6 snapshots are actual scalar rc/dc/class/disabled values at all listed
transitions; HTTP totals alone do not establish resource behavior.

Q7 A's normal response may legitimately paint cleanup-abort:A while original A
is detached. The genuine htmx@finally@request then targets document, with saved
original A disconnected, same ctx/request and count1. Retained marker is not
retained active listener: after same-node/same-owner reattach WITHOUT process,
A's plain native witness increments1 but current B signal remains false before/
after wrong and literal events. On B, wrong leaves false and literal aborts true.
One same fixture abort-button click emits both actual events in that order.
Retire B1 before its ordinary second request. B native filtered listener count
is1 at both issuances; pairwise handler-function identity is not recorded by the
trace and must be labeled exact-source/marker-backed rather than native measured.
Upstream retains removed listener records; candidate clears its array (S05).
Do not impose a common post-cleanup array length. Final target cleanup-abort:B.

## Original point-in-time receipts and handback

After EVERY actual PASS, before opening next page, root may capture native
GET /health, /sync/receipts and the exact case view:

`/sync/view?runId=s04-P-qNN&mode=M&nonce=s04-sync-P-qNN&case=C`

to existing owned directory
`/private/tmp/lykn-p09-s04-stage.CBf9HG/sync-native03-run/M/C/`
as health.json/.headers, full.json/.headers, view.json/.headers. Keep full body
and headers, not a fabricated projection or later-query historical cutoff.
Before advancing also verify global cutoff in table, exact case echo/slot order,
empty held map/timers0, failed/retiredfalse/errors[], no unexpected console and
preserved strict prefix of earlier global arrays. Global health counts differ
from per-case appAttemptCount; never conflate them.

Meaningful intermediate native views are preserved before later actions: actual
held A0 in each case; Q4 late-A-created/C-still-held before C release; Q7 B1 held
after A finally and B2 held after B1 actual retirement. Name native-held-a.json,
native-late-a-while-c-held.json, native-held-b1.json/native-held-b2.json in that
case directory, with headers. Browser resource/ctx/event observations remain
root primary evidence, separate from incoming HTTP fields and server state.

Backend safety deadline120s fails/retire only, never proves success. Do not hand
an in-flight action back for idle waiting; complete each released case as a
bounded operator batch. On unexpected result stop all later clicks/profiles,
preserve actual state and alert CDC; no retry/refresh or source modification.
After q07 stop interacting and hand terminal/process to CDC for final capture,
owned shutdown and complete inventory comparison before next mode guard.
