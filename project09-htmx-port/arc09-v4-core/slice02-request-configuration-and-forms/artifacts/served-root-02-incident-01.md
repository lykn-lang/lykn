# Served-root-02 guard incident — 2026-12-17

During read-only verification of served-root-02, I incorrectly requested the local staged filesystem path as an HTTP route: `/target/lykn/build/htmx-v4-example/observer.js`. The server returned HTTP 404 and recorded it as application entry sequence 1 (runId null). The existing guard run then reported `ready:false`, `applicationEntryCount:1`, one 404 completion, and zero ACKs. This was my route-selection error; no browser or app control was activated.

The correct fixture observer HTTP route is `/assets/observer.js`; its subsequent known GET returned 200 `text/javascript; charset=utf-8`, 59,462 bytes. Health and candidate runtime GETs also returned 200. I stopped all requests after observing contamination. The original incident packet and receipts remain preserved by the operator.
