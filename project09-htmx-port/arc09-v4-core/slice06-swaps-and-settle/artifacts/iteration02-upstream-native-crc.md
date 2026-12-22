# S06 iteration02 upstream ESM native CRC

This native result applies to the source/protocol CRC at `/private/tmp/s06-iteration02-source-protocol-crc.md` (SHA `b18e650939cadf8257b2739bf7578e1105c1307b56c142c60cbd21474d75f3b6`) and its protocol/served-graph clarification at `/private/tmp/s06-iteration02-source-protocol-crc-addendum.md` (SHA `892bc7cbd993e2a4b5173e8676601cc6b4fa97d41c8caa1cc29bece0688c3116`).

## Native evidence

The original browser observation is retained as the actual MCP tool result, not a reconstructed trace: `/private/tmp/lykn-p09-s06-cc02/terminal8273/browser-trace-original-mcp-event.jsonl`, SHA `0acdabcf284431abfb9d770b610f80455432c4c02dff5b4fea44062b15cf080e`, one wrapped event/14849 bytes, call `call_610b65bcf076494f963c28fc54726845`, completed with `isError:false`. It contains the trace returned by the real browser invocation. The operator report is `/private/tmp/lykn-p09-s06-cc02/terminal8273/operator-primary.md`; it describes 46 rendered trace rows. These are not a separate standalone NDJSON export.

The two actual terminal HTTP captures are:

- `health.json`: 124 bytes, SHA `c16d9125386ccebc50c4f04499c9996cb2db04aa9a822a9e4f3f79dfc9de7e53`.
- `receipts.json`: 3951 bytes, SHA `032cec003e3fae808a01001e37a1ef53734aff7998bf2efef3fb455344e67e38`.

The actual receiver totals are one application attempt and arrival, three controls, three acknowledgements and three accepted acknowledgements, with no server errors. The sole GET is `/response/self-outerhtml?runId=response-upstream-esm`; it has empty body, null Content-Type, `Accept: text/html`, `HX-Request: true`, `HX-Request-Type: partial`, both HX source and target `button#self-outerhtml`, and the exact page URL with nonce `s06selfupstream00001`. The three accepted POST ACKs match the same run/case/nonce, stage/header/body, and progress 0/1/2.

The browser record and page-level observations support the source checks: two setup clicks and the one business click; the two-task vector and both before/after-settle extension-hook pairs; request context/request/native-signal/source-event/target identities; cleanup while the original button remained connected; a main replacement source after swap while retaining the old target; and the distinct request-finally channels. The extension finally callback observed the detached original issuance element. Separately, the real DOM `htmx@finally@request` listener observed `document` as target/currentTarget and the same request context, request, signal, rebound source and old target. The subsequent restored ACK proves the existing continuation passed its flag and restoration checks. No claim is made that extension hook observations and document event observations are one shared event batch.

The visible DOM retained the original before/after siblings and unchanged outside/secondary content, removed the original button and inert template, inserted the expected main result between siblings, and inserted the expected secondary result as the secondary target's only child. Browser diagnostics had zero warnings/errors. No reload or repeated business action occurred.

## Scope and disposition

This is one successful actual upstream ESM mode and one self-target case. It does not establish candidate-mode behavior, additional modes, the broader fixture matrix, or other swap/settle semantics. The applicable protocol run and copied seven-file browser graph have the exact-source disposition in the linked source receipt; the protocol driver itself is not a served graph asset. Receiver retirement was reported as owned process session exit 130 after stop, with no listener and unchanged seven-file root. No further HTTP/browser actions were taken for this CRC.
