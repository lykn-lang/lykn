# HF-01 / HF-04 iteration04 classic request and activation receipt

Observed 2026-12-16 America/Chicago in IAB scratch tab 111, one click per
released control. The immutable request/activation fixture was identified
before run by 29-entry manifest SHA-256
`e120d8e9c68916a4d3556c7b9ab2e9a0633c08c9250bfe988627b3f43a13f9d5`.
Exact route `http://127.0.0.1:8115/classic`, CDC-owned server session 24206.
Page showed `mode=classic`, `visibility=visible`,
`classic-active:core=4.0.2:sse-script=loaded`, and UA
`Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36`.

Actual run ID `42cbd276-83e6-4efb-bd34-cc730a2f7fe5`.

| Browser action | Acknowledged observation and resulting DOM |
| --- | --- |
| **Send request** | `request observer complete:` HTTP 200 receipt ACK true, count 2. Target became `selected-response`, decoy absent, sibling text `sibling-before`. |
| **Cancel before request** | `cancel observation acknowledged:` HTTP 200 receipt ACK true, count 3. Target remained `selected-response`. Browser `defaultPrevented=true`, then `htmx:finally:request`. No response or swap occurred for this form and the observation after finally showed the enabled control and hidden indicator. |
| **Request HTTP 418** | `error observation acknowledged:` HTTP 200 receipt ACK true, count 4. The actual target response was HTTP 418, and the targeted DOM became `actual-418-error`. Sibling text remained `sibling-before`. |

The current tab's error and warning log queries returned no entries after
the three actions. Those queries are separate from the observed HTTP 418
response. No reload, duplicate action or ESM action occurred in this run.

## Direct server receipt cutoff

In a separate in-app scratch tab, one direct read of
`http://127.0.0.1:8115/receipts` returned `sequence=14`, four request /
observer records and one actual probe POST record. Connection/module
preflight GETs are distinct from the browser's business-shaped fixture actions.

| Server sequence | Actual route/action |
| --- | --- |
| 1–3 | Preflight GETs for generated ESM entry, pinned upstream ESM and generated observer |
| 4–8 | Classic document and four browser script GETs |
| 9 | POST `/probe`, exact run ID |
| 10–11 | POSTs acknowledging ordinary and cancellation observer results |
| 12 | POST `/error`, exact run ID with `-error` suffix |
| 13 | POST acknowledging error observer result |
| 14 | The direct `/receipts` read |

There is no `/cancel` request in the actual server log through sequence 14.
Ordinary POST decoded body `probe=changed-by-config-event`, header
`X-Lykn-Probe=changed-by-config-event`, content type
`application/x-www-form-urlencoded;charset=UTF-8`,
`HX-Request=true`, `HX-Source=form#probe-form`,
`HX-Current-URL=http://127.0.0.1:8115/classic`, `HX-Target=div#target`,
`HX-Request-Type=full`, `Accept=text/html, text/event-stream`;
`HX-Boosted` and `HX-Select` were absent. Error POST had source
`form#error-form`, type `partial`, and targeted `div#target`.

The acknowledged ordinary browser receipt recorded ordered
`config:request`, `before:request`, `before:response`, `after:request`,
`before:swap`, `after:swap`, and `finally:request` htmx events.
The actual Response's `bodyUsed` was false at before-response and true at
after-request. The indicator carried `htmx-request` and was visible while
the relevant button was disabled. The final request event still observed
ownership. A later observation showed the button enabled and the indicator
hidden without `htmx-request`. The later observation is a fixture
post-finally observation, with no captured upstream `htmx:after:settle`
event in this receipt.

The selected fragment's text appeared after the ordinary swap with
`decoyPresent=false` and `siblingSame=true`. The error receipt captured
HTTP 418, body-used transition, actual `htmx:response:error`, swap to
`actual-418-error`, same sibling identity and post-finally control cleanup.
Request and cancellation evidence are scoped to this run and native cutoff.
