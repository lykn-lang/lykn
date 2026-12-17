# Iteration07 CRC — C stalled-upload runtime reconciliation

Date: 2026-12-16. Independent CRC read of the CDC-owned real C protocol run.
No source, server, client, or browser operations were performed by CRC.

## Candidate preservation after run

The C candidate remained unchanged through the protocol run. Its 123-entry
manifest passed 123/123 checks again after protocol execution. CRC's captured
post-run check is `records/c-manifest-after-protocol.txt`, SHA-256
`94d1919ceeff8ad6078ca72458b484ecb822c5fb771509c683486c8d7b8e8dea`. The
source output tree inventory hash is `0e37f1fa9155331c97d6045e2f71f48716de6d8086376313c704d3b94197f283`;
CDC's before and after inventories both match it exactly (same SHA). The final
server receipt GET was made after the client finished; its full JSON response
is independently read below.

## Raw actual evidence reviewed

The client stdout is
`/private/tmp/lykn-p09-v4-s02-cdc-runs.iteration07.20261216/c-protocol/client.stdout`,
SHA-256 `1b8f45bea737ba3626cd5b65a72d74b4917314f4bb7a6c5de569e3e2f4418562`.
The independent actual server readback is
`/private/tmp/lykn-p09-v4-s02-cdc-runs.iteration07.20261216/c-protocol/receipts-after-client.json`,
SHA-256 `420c8ab5d7da111f924a473ea516f0f392a142661b691376df6bbb9bc34e6add`.
The native readback headers record HTTP 200 and JSON content type; health GET
was HTTP 200 with `handlers-ready`. `client.stderr` is empty. `server.stderr`
contains two actual Deno `TimeoutError` traces from the reader deadlines, one
for each route. No fake request/response or synthetic cleanup result is
involved.

The client uses one run ID `bd809135-91f0-46bb-89e8-af545295e5be` and makes the
actual stalled HTTP POSTs to `/streams/receipt` (`receipt-json-body`) and then
`/streams/ack` (`ack-json-body`). Both server receipts contain matching method,
full URL, path and run ID. For both, after the real 5-second body deadline and
awaited cancel, the recorded diagnostics are `TimeoutError`, cancel requested
and fulfilled, lock release attempted and released, body unlocked after cleanup,
and no cleanup errors. The actual receipt entries precede their corresponding
client-observed GET readback and connection cleanup. Thus this run independently
supports the demanded settled reader cleanup for both native route paths.

The client recorded all returned TCP bytes in one raw byte chunk per POST and
retained decoded response text, status line, read error fields and start/end
timestamps. Both actual responses are complete observed
`HTTP/1.1 500 Internal Server Error` responses with the actual 21-byte body
`Internal Server Error`; neither is an ACK. The TCP read loop then reached its
12-second bounded read timer. In the output, `timedOut:true` and `errorName:null`
are the actual evidence. The helper sets its internal `eof` stop flag for both
EOF and timeout, so its `eof:true` field must **not** be interpreted as a native
socket EOF. No TCP close/disconnect/EOF proof is claimed. This matches the
required bounded wire observation; the unexpected/negative outcome is retained
without filling in an expected server response.

Timing in actual stdout: the first read ran from `1797474608792` to
`1797474620805`, about 12.013 seconds; the second from `1797474620807` to
`1797474632808`, about 12.001 seconds. The server cleanup records arrive at
roughly the 5-second deadline in each window. `server.stderr` has only the
expected actual reader deadline traces. CDC reports the client command exited 0;
the copied C run directory contains stdout/stderr and before/after inventories
but no separate client exit-code file, so the exit status remains CDC-attested
unless its external command capture is preserved elsewhere. Raw stdout and
server receipts themselves establish the behavior above, not the client process
exit status.

## Command metadata correction

The frozen source-readiness reports retain a prose command using a relative
`--lock=records/deno.lock`, which would resolve inside the frozen candidate when
run from the recorded candidate cwd. That form must not be used. The actual CDC
runtime commands were run with dedicated `DENO_DIR` and **absolute external
lock paths** under
`/private/tmp/lykn-p09-v4-s02-cdc-runs.iteration07.20261216/c-protocol/`.
Keep source freeze records unchanged and preserve the exact server/client argv,
cwd, environment, lock path, stdout/stderr and process exit evidence in the
external run record. No rerun is implied by this qualification.

## Disposition

C source guard and both stalled-body route cleanup oracles are independently
supported at the observed strength. Actual wire status/body are preserved, and
the client timed out before native EOF; do not claim a disconnect. Finite
browser POST controls and all persistent C browser assertions are still open.
