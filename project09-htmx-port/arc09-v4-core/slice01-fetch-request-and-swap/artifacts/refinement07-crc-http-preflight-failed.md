# HTTP preflight addendum — 4bcdf3c1

This addendum supersedes the readiness report's statement that I had not accessed the service. After static/source/parser readiness was sent to CDC, CDC explicitly authorized read-only HTTP asset/hash and zero-receipt checks on its fresh frozen-copy process. The initial sandbox attempts to `127.0.0.1:8139` failed with curl exit7/HTTP000 and caused no requests. The elevated retry then used three guessed source-relative paths. The server routed these as application requests and returned 404s; this contaminated the process baseline. CDC stopped that process with actual exit130 and confirmed lsof exit1. Root had not started any browser action.

The captured `/receipts` body after those requests, SHA-256 `cf67571ac74eca6c86b0fb7c829912c5bc36d05e83ba9a0710dd3a483c523c49`, reports three entries and completions, zero ACKs, each a GET with no run id, paths:

- `/target/lykn/dist/htmx/v4-runtime.js` → 404
- `/target/lykn/arc09-s01/htmx-classic.js` → 404
- `/target/lykn/build/htmx-v4-example/observer.js` → 404

This is a failed zero-ingress preflight record, not a product failure or candidate browser action. Preserve it. CDC confirmed no listener after stopping and will restart the same immutable frozen copy with a fresh process/cache/lock/log. The correct read-only routes on the contaminated process did return HTTP200 and exact expected bytes: `/candidate/v4-runtime.js` SHA-256 `597d727aeb11710b30a68987004d7ce1fa190e53a75564c698f5f60925c8eb3a`, `/candidate/classic.js` `59e27007dcb9eac408079b847e89113403b0c835a0848ac714960a3d7d3d58d4`, and `/assets/observer.js` `e06b9c563424ec8d24747059a888db05b82c07828a3ca58ec9a3253b0ef6392f`. The same exact-route and hash check must be repeated only against CDC's newly started process, followed by an actual `/receipts` body showing zero application entries/completions/ACKs, before root's first GET. I made no requests after reading the three-entry receipt.

Raw response evidence is retained under `/private/tmp/lykn-p09-arc09-s01-scope-crc/http-{runtime,classic,observer,receipts}-final.{headers,body}`. No source or frozen bytes were changed. This preflight event does not alter the static/source/parser readiness result, but the contaminated process itself is not eligible for the candidate native gate.
