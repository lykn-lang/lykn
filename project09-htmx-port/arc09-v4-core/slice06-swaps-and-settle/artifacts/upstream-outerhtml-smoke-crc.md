# Independent CRC — S06 upstream outerHTML smoke

Read-only reconciliation of the one released S06 smoke. Source is
`356a84cc7efdb9ee8179733b6f200df32013d3e8` / tree
`62c516b59eed0a01b1287f3de09cc295ad14c374`; the staged32-input manifest is
`8313ddd4f6a46d45b99af85e7cc6306cba5fcc29248772d96f1a6f66abc9d0cf`. Root
guard and full staged-input/source bindings are recorded in
`crc-root-guard-review.md` and `crc-review-addendum.md`.

## Browser and receiver result

The root primary `terminal/root-native.md` (SHA-256
`b14c13a380ea0e82f7f931d449bc5f3086a52ade02fcfa770a75fb35dcbac93f`) reports
one fresh upstream-ESM document, tab247. The prelude and actual imported
upstream module/host ran in the intended order. Root observed body-process
readiness, the two setup controls, registry/helper completion and ready state,
then exactly one enabled native business click on `#status-reserved`. The
button's source-identity check passed; this fixture does not serialize an
`isTrusted` value. No additional business control was exercised.

The terminal receipt (`terminal/receipts.json`, SHA-256
`02015047bceba24c3507342e12f9ee0e7625a56147d9c073f39361dc27302437`) contains
exactly one GET application and three accepted ACKs. The GET is
`/response/status-reserved?runId=response-upstream-esm`, empty body, no content
type, `Accept: text/html`, `HX-Request: true`, partial request type, exact
`HX-Source: button#status-reserved`, `HX-Target: div#reserved-target`, and the
exact materialized current page URL/run/nonce. Its stages are accepted in
order: `after-request` sequence0, `finally` sequence1, and `restored` sequence2,
each HTTP200 with matching run/case/stage/nonce echo.

Terminal health (`terminal/health.json`, SHA-256
`c16d9125386ccebc50c4f04499c9996cb2db04aa9a822a9e4f3f79dfc9de7e53`) is
1 attempt / 1 application arrival / 3 control attempts / 3 acknowledgements /
3 accepted ACKs / zero server errors. The scoped nine-line trace
(`terminal/browser-action-trace.jsonl`, SHA-256
`a53de443723f49f3b7b711620adea178a9e0750ba92134073ea9fddfa1870412`) records
the business click, before/after/finally swap, request finalizer, restoration,
and all three ACKs. Setup-control details are recorded in Root's primary and
their successful completion is also the host readiness prerequisite; they are
not present as individual records in this scoped nine-line excerpt.

The primary reports the original target removed and connected
`#reserved-result` containing `reserved-style-body`. The finalizer reports
`swapped`, raw/mutable200, zero response errors and no custom reserved-style
interception; the upstream host predicate also checks zero htmx errors. Source
restored enabled with request class absent, the visible indicator hidden, and
console had no errors or warnings. Health, receipt and host predicate agree;
no unrelated case or fallback was exercised.

## Boundaries

This is one connected-source, upstream-ESM `outerHTML` observation before S06
fixture freeze. It does not establish candidate behavior, disconnected-source
fallback, any other swap style/task/settlement branch, or complete S06
acceptance. It supplies an actual editable-fixture smoke only. The current
S06 ledger remains OPEN for all eight rows.

Post-stop root manifest output reports all32 staged inputs `OK`. Parent reports
owned PID91505 was interrupted and listener8270 absent; this CRC made no
HTTP request and no IAB action.
