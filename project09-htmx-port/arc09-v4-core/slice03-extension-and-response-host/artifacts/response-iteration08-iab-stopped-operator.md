# Upstream ESM response fixture browser stop

The in-app browser opened one fresh upstream ESM tab, 260, at the CRC-released URL with run `response-upstream-esm` and nonce `s03-response-b01-001`. The release identified source `8a9126a62034cfd6aa81215bec5a78d1c769ce97`, its 26-file served manifest `b3ba69932006e07e61d8905f36bd8b00f9a302f563ddf26d562a7713100d6e4e`, and the fresh process PID 26321 / session 36173. The opening view confirmed the actual automatic body process and only the two non-HTTP controls enabled.

The registry and helper were clicked once each. All four approved init callbacks ran once with the same API, and the denied callback ran zero times. The connected public event reached its target and document, the detached event reached document alone, all recorded flags and identities were true, and the already-cancelled detail returned false. The trap hook count remained zero and the browser console was clear. The actual fixture then enabled the response buttons.

The 11 application clicks from header through comma trigger each produced three matching HTTP 200 acknowledgements with sequence 0, 1, 2 and exact run/case/nonce echoes. The operator checked the actual DOM, request lifecycle and no-error expectations between actions. Counts are in the complete literal browser trace and separately captured server receipts. The 12th application click, completed-action, got the after-request acknowledgement alone. The JSON trigger reached the actual completed sentinel. The visible DOM still showed the original completed target and sentinel text, and there was no completed-case swap entry. The expected finally/restored acknowledgement failed to appear within the 10-second case bound.

The browser recorded one error at the stop. It came from the fixture's finally callback. The exact captured console message and stack were:

```text
htmx: htmx:error: completed-status guard changed context/DOM or lost its independent trigger Error: completed-status guard changed context/DOM or lost its independent trigger
    at htmx_finally_request (http://127.0.0.1:8141/assets/response-host.js:499:15)
    at #triggerExtensions (http://127.0.0.1:8141/upstream/htmx.esm.js:1535:25)
    at #trigger (http://127.0.0.1:8141/upstream/htmx.esm.js:1526:36)
    at #issueRequest (http://127.0.0.1:8141/upstream/htmx.esm.js:631:30)
    at async #handleTriggerEvent (http://127.0.0.1:8141/upstream/htmx.esm.js:544:13)
    at async http://127.0.0.1:8141/upstream/htmx.esm.js:379:21 Object
```

Console timestamp `2026-12-18T13:39:45.522Z`, URL `http://127.0.0.1:8141/upstream/htmx.esm.js`. The DOM fixture's corresponding `htmx-error-event` preserved the message, with null action and no ctx. There was no detached, custom or returned action and no browser retry, reload or second mode. The operator held the browser state while the CDC captured raw server views and then stopped the server. No browser replay was necessary for evidence extraction.

The tool printed the original stopped DOM trace from the retained browser snapshot in four slices. The checked literal transfer, `iab-trace-stopped.ndjson`, contains 127 lines and 29,605 bytes, matching the snapshot. SHA-256 `fb96bd58228cb9442ae4a3292c8ac69d49e97c1cab33d8a1e321d1a1a1db9975`. This browser observation preserves the stop, with subsequent cause attribution in the independent source audit.
