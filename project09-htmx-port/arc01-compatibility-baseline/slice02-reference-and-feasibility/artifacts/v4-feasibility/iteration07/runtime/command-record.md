# Iteration07 CDC real native execution record

2026-12-16. CDC owned servers/protocol commands. `/root` exclusively operated
the in-app browser; primary IAB receipts are separate operator observations.
All commands below used pinned Deno2.9.6 at
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA
b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71.
Actual source/tool asset pins are in tool-pins/. No fixture/code was changed.

## Exact invocation policy

Every Deno command used DENO_NO_UPDATE_CHECK=1 and an **absolute external**
DENO_DIR and --lock path under this run root:
`/private/tmp/lykn-p09-v4-s02-cdc-runs.iteration07.20261216`.
Do not copy the omitted/relative lock recipe in original frozen author or CRC
packets. Those originals are preserved; actual commands below supersede only
their runtime metadata spelling. No --no-lock or permission bypass was used.

B and D server cwd:
`/private/tmp/lykn-p09-v4-s02-bd.iteration07.20261216/source-workspace`.
Server argv suffix:
`run --lock=<absolute path below> --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist,/private/tmp/lykn-p09-v4-s02-bd.iteration07.20261216/source-workspace/target/lykn/build/htmx-fixture <script>`.

| Run | External cache and lock under run root | Script | Native session / stop |
| --- | --- | --- | --- |
| B classic | b-classic/deno-cache; b-classic/deno.lock | target/lykn/build/htmx-fixture/racehistory-server.js |10998; observed SIGINT exit130 |
| B ESM | b-esm/deno-cache; b-esm/deno.lock | same script, FRESH process |59851; observed SIGINT exit130 |
| D six cases | delivery/deno-cache; delivery/deno.lock | target/lykn/build/htmx-fixture/delivery-server.js |48123; observed SIGINT exit130 |

C server/client cwd:
`/private/tmp/lykn-p09-v4-s02-streams.iteration07.20261216/source-workspace`.
C server argv suffix:
`run --lock=<absolute path> --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-s02-streams.iteration07.20261216/source-workspace/target/lykn/build/htmx-fixture,/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist target/lykn/build/htmx-fixture/server-streams.js`.

| Run | External cache and lock under run root | Native session / result |
| --- | --- | --- |
| C real partial-body server | c-protocol/server-cache; c-protocol/server.lock |7925; SIGINT130 |
| C actual protocol client | c-protocol/client-cache; c-protocol/client.lock |25937; native API observed0 |
| C classic | c-classic/deno-cache; c-classic/deno.lock |40296; SIGINT130 |
| C ESM | c-esm/deno-cache; c-esm/deno.lock |75353; SIGINT130 |

Client argv suffix:
`run --lock=/private/tmp/lykn-p09-v4-s02-cdc-runs.iteration07.20261216/c-protocol/client.lock --allow-net=127.0.0.1:8115 target/lykn/build/htmx-fixture/streams-protocol-client.js`.
It sent actual Content-Length400 partial requests to both receipt/ACK routes.
No browser streaming-upload substitute or fake Request was used.

stdout/stderr are actual separate files in each run folder. Exit statuses above
were observed in the native execution API (client completion result chunk
6ff3e1); they are CDC-observed execution facts, not independently manufactured
raw *.exit files. Independent CRC reconciled actual raw payloads and source.
Owned listening PIDs were identified using native lsof and stopped by SIGINT;
paired native sessions returned130. Final lsof had no listener on8115.
An optional ps read was denied by the OS sandbox and supplied no process proof.

The first B classic launch under the default OS sandbox exited1 on Deno.serve
with Operation not permitted before accepting a request. Its original logs
are server-sandbox-denied.*. The exact narrow-grant command was then started
through the approved native escalation. No Deno permission was broadened.
No failed browser action or fixture rerun followed that environment denial.

## Real HTTP gates and preserved bytes

Native curl GETs used --max-time10, --dump-header, --output and actual status/
content-type reporting. B each process: all6 selected JS routes returned200
JavaScript, native cmp6/6 matched pinned/control or compiled files. D: health,
10 JS assets and6 HTML routes returned200 with correct types; cmp10/10 JS exact.
The six D page preflights did not submit actions or receipts: actual baseline
was events[],receipts[],receiptErrors[]. C each browser process:6 selected JS
assets returned200 and cmp6/6 exact. Health is only server readiness, never a
browser-handler assertion. Raw headers/bodies remain with each run.

B primary receipts capture actual held-state observations before B. The full
held response body was not exported from browser tool state; the operator's
actual parsed projection and timing are retained. Later server A-entry fields
are mutable, so final raw prefixes cannot reconstruct the earlier held state.
Late-A evidence is an attempted server Response, not client delivery/disconnect.

C protocol wire bytes actually contain HTTP500/21-byte Internal Server Error
on both routes, no accepted ACK. The server reports actual TimeoutError,
awaited cancel fulfilled, reader release and unlocked body before client close.
The collector timed out after12s; its eof:true is a stop flag, NOT native EOF.
Actual finite browser JSON receipt/ACKs are separate successful controls.
C server writes195 then169 and renders café; this is NOT browser split-read
proof. Async waitUntil-specific ordering remains a downstream assertion.

D cases ran in one process, fresh tabs/one Start each, counts0/1/1/2/0/1,
actions/receipts1..6, receiptErrors0. Root independently checked actual Error
class, marker, exact source and order for each injected variant; the source
waiter itself does not enforce class. The shared terminal policy rejects any
extra Window error; the three injected cases preserve successful request and
cleanup while rejecting terminal success.

All B/D120 hashes/full file inventories and C123 hashes/135-path inventories
matched before/after each native batch. C/D and B modes use distinct processes
where specified. All owned servers are stopped; no browser retry/reset or new
source refinement is inferred by this record.
