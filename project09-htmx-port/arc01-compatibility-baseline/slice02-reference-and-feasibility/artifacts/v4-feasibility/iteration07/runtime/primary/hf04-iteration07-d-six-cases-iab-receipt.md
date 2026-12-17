# HF04 iteration 07 delivery browser receipt

Observed in the in-app browser on 2026-12-16 America/Chicago, using the frozen B/D specimen against its owned native loopback server on port 8115. Workspace manifest SHA-256 `8cfb494a758011cc5d575e2b6798ce8ea550b8b6c72857b376409efa3eb067b2`; packet SHA-256 `9a9b31f9a3775281f4d11d79574a93407908b2c398891210682783a5a3547143`. The native preflight found an empty receipt baseline. All six cases used a fresh visible Chrome 158 in-app tab and exactly one Start action. Each cutoff had one more action and one more accepted receipt, zero receipt errors, and identical prior receipt prefixes. The final totals were six actions, six receipts, and zero receipt errors.

| Route | Tab | Run ID | Native errors and terminal verdict |
| --- | --- | --- | --- |
| `/delivery/classic` | 140 | `6912075b-6818-4b65-990b-cb32a10d8d79` | Zero errors, cleanup at trace 7, `classic complete` |
| `/delivery/classic-unexpected` | 141 | `b9898f7e-dd4e-4e9e-97dd-74c3e2f9fdf8` | Marker `Error` at trace 8 after cleanup 7, `TerminalErrorPredicateRejected` |
| `/delivery/negative` | 142 | `d75f9e6c-af4a-4760-b8ad-98c576ab8fed` | One expected `ReferenceError` at trace 2 before SSE script load 3 and core 4, cleanup 7, `negative/recovery complete` |
| `/delivery/negative-unexpected` | 143 | `472ec654-58f2-43ea-a9d8-f9771ac2c3d8` | Expected early `ReferenceError` at trace 2 and marker `Error` at trace 8 after cleanup 7, `TerminalErrorPredicateRejected` |
| `/delivery/esm` | 144 | `fe3bc2e2-4060-422c-adee-94be9def365b` | Zero errors, cleanup 8, `esm/classic identity complete` |
| `/delivery/esm-unexpected` | 145 | `75641e18-11b7-4e4c-9954-e119c4fd4413` | Marker `Error` at trace 9 after cleanup 8, `TerminalErrorPredicateRejected` |

The genuine early `ReferenceError` was `htmx is not defined`, from the full same-origin `/upstream/hx-sse.js` URL at line 370, column 5. The marker `Error` was `delivery-unexpected-error-marker` from the full same-origin `/browser/delivery-error-stimulus.js` URL at line 4, column 11. Each expected-error tab reported exactly the matching console entries. The two clean tabs reported none. Each stimulated case recorded `stimulusOutcome: native-error-event-captured`. The three success gates passed with null failure, and the three stimulated gates failed with the expected error counts and no success marker.

Each variant retained its successful real htmx request result, actual `htmx:finally:request`, and rendered `real-htmx-request-complete`. All four cleanup flags were true, both cleanup error arrays were empty, and the observer was disposed after evaluation of the terminal gate. The actual ACK preceded the terminal UI marker. The native request recorded a single `Accept: text/html, text/event-stream`, `HX-Request: true`, and the expected source, target and current URL. Classic registration returned undefined; the persistence probe returned false. Both ESM variants demonstrated same-URL bridge identity and natural ESM window identity, a different subsequent classic host, registration against the current classic host, and absence of the temporary request element after cleanup. No case page was reloaded or retried.
