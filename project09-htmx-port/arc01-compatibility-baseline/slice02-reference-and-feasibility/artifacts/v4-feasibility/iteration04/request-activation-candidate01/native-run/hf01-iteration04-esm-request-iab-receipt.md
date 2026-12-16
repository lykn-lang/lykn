# HF-01 / HF-04 iteration04 ESM request and activation receipt

Observed 2026-12-16 America/Chicago in fresh IAB tab 113 after the classic
cutoff was captured. Exact immutable 29-entry request/activation fixture
manifest SHA-256
`e120d8e9c68916a4d3556c7b9ab2e9a0633c08c9250bfe988627b3f43a13f9d5`,
same server session 24206. Page `http://127.0.0.1:8115/esm` displayed the
exact marker `esm-active:version=4.0.2:global-identity=true:sse-loaded`,
`mode=esm` and `visibility=visible`. UA:
`Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36`.
This is the browser-loaded module and same-instance witness. It does not
claim cold import without browser globals.

Actual ESM run ID `23c597d9-150b-45be-a847-d3bc9811219b`.

| Once-only browser action | Actual receipt and resulting DOM |
| --- | --- |
| **Send request** | `request observer complete:` HTTP 200 ACK true, cumulative count 6. Selected target became `selected-response`, decoy absent, sibling `sibling-before`. |
| **Cancel before request** | `cancel observation acknowledged:` HTTP 200 ACK true, count 7. The selected target stayed `selected-response`. |
| **Request HTTP 418** | `error observation acknowledged:` HTTP 200 ACK true, count 8. The target response was HTTP 418 and yielded `actual-418-error` in the target, sibling unchanged. |

All three console error/warning observations were empty. No reload or second
click on any control.

## Separate direct receipt read after ESM

In-app tab 114 read `/receipts` directly, cutoff server sequence `26`.
The native data was cumulative from the classic run and its archival read.
The ESM actions were identified by exact run ID and sequences 16–26:

| Server sequence | Actual route |
| --- | --- |
| 16–20 | GET ESM document, generated ESM entry, pinned upstream ESM, generated observer, pinned SSE asset |
| 21 | One POST `/probe` with the ESM run ID |
| 22–23 | Two POST `/receipt` acknowledgements for ordinary and cancelled requests |
| 24 | One POST `/error` with same run ID and `-error` suffix |
| 25 | POST acknowledgement for error observation |
| 26 | Direct `GET /receipts` |

There was no `/cancel` in the server log through this cutoff. The ordinary
POST recorded body `probe=changed-by-config-event`, matching
`X-Lykn-Probe`, content type `application/x-www-form-urlencoded;charset=UTF-8`,
`HX-Request=true`, `HX-Source=form#probe-form`,
`HX-Current-URL=http://127.0.0.1:8115/esm`, `HX-Target=div#target`,
`HX-Request-Type=full`, `Accept=text/html, text/event-stream`, and absent
`HX-Select` and `HX-Boosted`. The error POST had source `form#error-form`,
type `partial` and the same target.

The ordinary acknowledged observer record ordered `config:request`,
`before:request`, `before:response`, `after:request`, `before:swap`,
`after:swap` and `finally:request` in sequences 1–7. Response body-used
changed from false at before-response to true at after-request. Before
the request and at finally, the relevant button was disabled and the
indicator carried `htmx-request` and was visible. The later post-finally
observation showed the button enabled and no request class, with the
indicator hidden. The swap record showed `siblingSame=true`,
`decoyPresent=false` and selected text. `probe:settled` was a fixture
observation. There was no upstream `htmx:after:settle` in the cutoff.

The cancellation observer showed `before:request` sequence 8,
`defaultPrevented=true`, then finally sequence 9 with no response or swap,
followed by released controls. The error observer showed actual HTTP 418
before-response sequence 11 and `htmx:response:error` sequence 13 after
body consumption. Its swap sequence 15 inserted `actual-418-error`, kept
the sibling node, and was followed by finally sequence 16 and the
post-finally cleanup observation.
