# Iteration 06 native five-case CRC

Bound to the reviewed clean source `393f91391e11e2a9820ca4656d641439f5d4ae16`, packet8279 and its seven-input manifest. Root alone operated IAB. The actual run used PID38436/session83313 and was retired after capture; the owner recorded SIGINT success, session exit 130, empty listener check and all seven input hashes still valid. No additional HTTP or browser action was used for this review.

The original text-content cutoff is HTTP 200 for both health and receipts. Health reports attempts/arrivals `1/1`, control/ACK attempts `3/3`, accepted `3`, errors `[]`; the one GET has empty body, null Content-Type, `Accept:text/html`, HX request/partial, source `button#text-content-action`, target `div#text-content-target`, exact run/nonce/current URL. Its three accepted POST ACKs use the same run/case/nonce, after-request/finally/restored, sequences 0/1/2. The original MCP wrapper `browser-trace-original-mcp-event.jsonl` is 68,991 bytes, SHA `a2bd58103abb3de5a5acac947dc1483be831011b909ef14c1b914f21dc3ac7c0`; it contains the 43 rendered trace records and metadata. Root’s primary records the target remaining connected, literal `<b>text-body</b>`, zero target element children/no live result ID, old child removal, retained incoming span in its original disconnected fragment, ordered same-raw cleanup while connected, request resources held then restored, target-based settle versus source-button aggregate events, zero CSS/custom handling and a clean four-script console.

The four subsequent original cutoffs are cumulative and all HTTP 200, with no server errors:

| Fresh document | Health attempts/arrivals | Controls/accepted ACKs | New GET sequence | Original trace wrapper SHA-256 |
| --- | ---: | ---: | ---: | --- |
| place-before | 2/2 | 6/6 | 1 | `0374e640fba6fd6d22d4771f620a3b3be9d2cfe21d06795fdc5855ded0efd83c` |
| place-prepend | 3/3 | 9/9 | 2 | `fa1c3882d7b123d1dc1633c638f8ea88f639d3b8b590559f89745317b519e245` |
| place-append | 4/4 | 12/12 | 3 | `054b72673de2bbcca68251d0eeb789003f72c4e004b343ec05b8d2c41fc6ccc2` |
| place-after | 5/5 | 15/15 | 4 | `8eab65cb98615805cc66cf3b7a59287c086ece947b5a784f0e5a0d80096e82d3` |

Each case added its one correctly sourced/targeted `/response/<case>` GET and three accepted matching ACKs at 0/1/2. Original case primaries and receipt snapshots record the expected native DOM order: before inserts before target, prepend and append bracket the retained child inside target, after inserts after target. The original child remains connected, powered, and bound to the same raw/listener. Each trace has 41 rendered records plus metadata; all four wrapper hashes above were independently recomputed. Each has the required final-request record, and Root’s primaries report one aggregate swap/finally, one target settle pair with zero CSS tasks, zero cleanup/custom calls, exact 200/swapped body, held/restored button/shared-indicator state, four scripts and no console warnings/errors.

The original receipt bodies are cumulative at the stated cutoffs; this review reconciled their named case/nonce, sequence and totals. I did not run a separate prefix-checking program, so the prefix claim is limited to those original snapshots and Root’s case records. No timing claim is made. These five cases are scoped native witnesses only; all eight S06 requirement rows remain OPEN.
