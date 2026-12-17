# CRC native protocol reproduction 01

## Exact bytes and toolchain

- Input: `/private/tmp/lykn-p09-s02-fixture.jIcyBD/frozen-backend-cases-01`; `inventory.sha256` SHA-256 `80a1104ddfc4082e412c2c69aa00b7ffd81df0fcb0e00091cba10764d18873ea`.
- Original frozen manifest passed all 36 entries before and after. A distinct copy at `/private/tmp/lykn-p09-s02-crc-review/backend-protocol-run01` matched the frozen tree with `diff -qr` before server startup and after stop. Post-run relative file inventories were byte-identical, both SHA-256 `5da629691a7783b1fb18d8a574bc92dc4ca8ced0b4bb9c6ed47c18a708998e44`. Cache and run logs are outside the frozen inventory.
- Pinned Lykn CLI: SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`, `lykn 0.6.0`.
- Pinned Deno: SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`, Deno 2.9.6 / V8 15.0.245.2-rusty / TypeScript 6.0.3.
- DENO_DIR: `/private/tmp/lykn-p09-s02-crc-review/backend-protocol-run01-cache`.
- CWD for both processes: `/private/tmp/lykn-p09-s02-crc-review/backend-protocol-run01/examples/htmx-v4`.
- Before startup `lsof -nP -iTCP:8139 -sTCP:LISTEN` showed no listener.

## Exact invocations and process results

After the initial host sandbox socket EPERM (retained separately), CDC authorized narrow host sandbox escalation. Deno permissions remained limited to `--allow-net=127.0.0.1:8139` and `--allow-read=/private/tmp/lykn-p09-s02-crc-review/backend-protocol-run01/examples/htmx-v4`; PATH was `/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin`.

Server: `DENO_DIR=... PATH=... /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-net=127.0.0.1:8139 --allow-read=/private/tmp/lykn-p09-s02-crc-review/backend-protocol-run01/examples/htmx-v4 target/lykn/build/htmx-v4-example/main.js 8139`. Server PID 68725 listened at `http://127.0.0.1:8139/`. Captured tool session 31420. Startup log in `backend-protocol-run01-logs/server-escalated.stderr`; server stdout empty. Server was stopped with Ctrl-C after checker completion; session exited 1 due the explicit interrupt. A post-stop `lsof` showed no listener.

Client: `DENO_DIR=... PATH=... /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-net=127.0.0.1:8139 --allow-read=/private/tmp/lykn-p09-s02-crc-review/backend-protocol-run01/examples/htmx-v4 target/lykn/build/htmx-v4-example/protocol-check.js`. Captured tool session 39035; process completed exit 0. Raw stdout receipt log `backend-protocol-run01-logs/protocol-escalated.stdout`, SHA-256 `f13dc70e9e5bad50a5e6bf20e15e12facb7031bbf04520166c4fb0445e84a2fe`; stderr empty (`e3b0c442…b855`). Server stderr SHA-256 `8197776b4f21999f542aa4c3e778edbd8e5061fde5b1be974d7eed1b74123d49`; it contains only the expected Listening line. Server stdout is empty.

## Observed real loopback controls

The client received server ACK JSON, not only a printed pass count. The four positive ACKs returned status 200, `httpMatched:true`, expected deltas (GET 1, POST 1, multipart 1, cancellation 0), and empty mismatches. The five one-purpose negative ACKs returned status 409 with exactly the intended mismatches: wrong GET method; extra legacy query tag; wrong POST body field; wrong `X-Probe`; and unknown `/protocol/unknown` ingress during cancelled-case check. Their actual request entries in the captured ACKs include method, URL/query, media type and HX headers.

The real held-partial control returned wire status 408 in 5007 ms, with `sourceCloseError:null`, `readerCancelSettled:true`, `readerReleased:true`, `requestBodyLocked:false`, and empty cleanup errors. Server receipt named `TimeoutError` and the held-partial body deadline. The checker completed all 10 literal controls and exited 0.

Multipart ACK `httpMatched:true` is backed by the server comparator: it read the actual request byte stream (cap 65536), recreated a native Request using the received Content-Type boundary, called native `formData()`, then `File.arrayBuffer()`, and checked both repeated `upload` files' exact name/type/size/byte arrays. The ACK delta does not expose the parsed file arrays themselves; therefore the preserved raw evidence is the actual ACK response plus the executed server comparator result, not a separately fetched `/receipts` JSON dump.

## Evidence limits and retained failures

This reproduces only the backend literal protocol and reader cleanup controls for the exact frozen helper. It does not exercise the product runtime, a browser, the current moving frontend, or any S2 RF. It does not establish browser CSP, native form/UI behavior, or htmx request behavior.

Preserved earlier setup outcomes: `/private/tmp/lykn-p09-s02-crc-review/protocol-run01-intake.md` records the first shell redirection failure before Deno; `protocol-run01-startup-failure.md` records the sandbox socket EPERM before any HTTP. CDC then authorized a narrow host escalation. A postinventory command initially diffed absolute-path lists rooted at different directories; the corrected relative path lists were identical, and `diff -qr` passed. No application or protocol failure occurred, and no test/control retry or source change was made.
