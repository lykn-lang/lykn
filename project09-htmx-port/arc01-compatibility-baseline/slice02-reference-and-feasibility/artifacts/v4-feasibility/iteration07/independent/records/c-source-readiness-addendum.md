## C source-readiness review (2026-12-16)

Candidate C root is
`/private/tmp/lykn-p09-v4-s02-streams.iteration07.20261216/source-workspace`.
Its freeze record is
`/private/tmp/lykn-p09-v4-s02-streams.iteration07.20261216/records/candidate-freeze.md`
(SHA `8c8f009bd8e4217c74985c9982b7f3519e85a4bc0d8905c6bb3f04ed7aac5fa5`).
The complete 123-file manifest SHA is
`d3f890f30fbe849e0603ccb876b8c2e4271edb47c92d4fa787c50cf7226fd63e`; independent
verification returned 123/123 OK. The complete 135 file+directory path
inventory SHA is
`0e37f1fa9155331c97d6045e2f71f48716de6d8086376313c704d3b94197f283`; exact
inventory compare passed. CRC-owned complete check files are
`records/c-hash-check.txt` and `records/c-actual-tree.txt`. Candidate bytes were
not changed. The delta map shows four existing C Lykn sources modified and two
new Lykn modules; all listed paths and the unchanged shared reader were
compared. The C-only directory comparison records only the authorized C delta
and two package build stamps.

**Disposition: source-ready for CDC's real protocol execution; no C runtime
result is inferred.**

- `fixture/streams-body-reader.lykn:25–123` takes the actual native
`request.body` reader, loops native chunks through `TextDecoder`, races the
real read against a 5-second `TimeoutError`, awaits `reader.cancel(error)` under
a 1-second bound on failure, and attempts `releaseLock` in `finally`. It
retains original and cleanup errors and emits `errorName`, cancellation
requested/outcome, release attempted/outcome, cleanup errors, and
`bodyStream.locked` only after cleanup. Both real server paths call it through
`bounded-json` (`server-streams.lykn:57–71`, `125–162`). Emitted reader/client
were independently inspected: `target/lykn/build/htmx-fixture/streams-body-reader.js:19–104`
shows the actual awaited read/cancel/release/locked sequence and catch output.
- `fixture/streams-protocol-client.lykn:26–67, 84–183` uses real
`Deno.connect`, complete-write handling, HTTP POST headers with Content-Length
400 and only a shorter JSON prefix, then leaves its connection open. It starts
actual TCP collection before polling a distinct real GET receipt readback,
preserves all raw bytes as byte arrays and text plus status line, EOF/timeout,
read errors and timestamps, checks observed cancel/release/unlocked state, and
closes the connection in `finally` with a bounded wait. Emitted JS confirms
bound receiver calls and `await wireTask.value`. Both `/streams/receipt` and
`/streams/ack` are exercised sequentially by the one actual client entrypoint.
This protocol helper does not implement a simulated Request or server.
- `fixture/server-streams.lykn:124–163, 303–355` records cleanup from the real
request, method, URL, route and run ID; routes both JSON handlers through the
reader; records real persistent attempts; holds the first actual stream request
before any frame; and rejects duplicate initial GET or an initial-release ACK
unless the run has exactly one attempt plus the actual held marker. The emitted
server has the same hold and guard.
- `fixture/streams-observer.lykn:47–62` installs a bound document listener for
the real initial body `htmx:after:process` before core startup and requires one
body event. The initial connect attribute is absent from served HTML; all three
controls begin disabled (`server-streams.lykn:74–91`). Classic/ESM startup are
caught nonblocking async calls, not top-level-await module waits; ESM imports
the observer before the upstream module (`streams-classic-entry.lykn:1–17`,
`streams-esm-entry.lykn:1–48`). `wait-initial-process` awaits the actual event;
then handlers are installed, real SSE is loaded (classic via page order; ESM
via load event), exact connect/close/config are applied, only the persistent
node is processed once, and it is enabled after processing
(`streams-observer.lykn:655–686, 688–810`). Emission shows no body reprocessing.
- Event data, id, message, target text and node identity are captured before
any awaited receipt in the named check, finite release, finite message and
persistent message callbacks (`streams-observer.lykn:206–337, 355–432`). The
source and emitted `persistentMessage` branches match named versus unnamed
events. Existing actual native finite release order, named-event no-swap,
unnamed/café, cursor/Accept, close and Finish/drain oracles remain in source.

CDC concurrence qualifies the unchanged C native recipe with external isolated
`DENO_DIR` and explicit `--lock` for both Deno processes. CRC did not start the
server or client. The exact candidate `command-record.md` attests fmt/check/
lint/build/dist exit 0 and retains stdout/stderr, but the records directory has
no separate final exit-code files. Treat those statuses as author-attested;
independent affected generation remains required in CRC's later composed root.
The candidate's freeze packet contains the server/client routes and browser
sequence. Root exclusively owns IAB. No candidate, baseline, or canonical
planning paths were modified.
