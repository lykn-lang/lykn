# Downstream consumer oracles and upstream patch differences

Static census of one downstream application and the
[pinned 2.0.11 changelog](https://github.com/bigskysoftware/htmx/blob/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1/CHANGELOG.md).
The rows describe comparison scenarios for the historical v2 consumer.

| Consumer scenario | Applicable upstream inventory | Expected observation |
| --- | --- | --- |
| Filter, sort and refresh list and detail views | `hx-get.js`, `hx-select.js`, `hx-target.js`, `hx-swap.js`, core AJAX | Browser sends the GET with its query and HX-Request. The server returns the complete document and matching view marker. Only the selected region changes. An unmarked response keeps the current view and sets stale-data feedback. Native navigation still works. |
| Filtering races, history and clearing filters | `hx-sync.js`, `hx-push-url.js`, `hx-history.js`, `hx-include.js`, core config/events | A superseded response cannot overwrite current UI or URL. Clear removes the applied filters. Back restores the expected authenticated view and its URL. Private view content stays out of the htmx history cache. |
| Authenticated write forms | `hx-post.js`, `hx-select.js`, `hx-headers.js`, `hx-sync.js`, core AJAX/headers/events | Exercise native and enhanced submissions. Compare form payload, target, response marker and retry/redirect behavior. Verify lifecycle hooks do not cause a second submit. |
| Status handling and sign-in redirect | core `config.js`, `headers.js`, `events.js`, `ajax.js` | 204 keeps the view. Default success selects the marked view. Explicit error swaps may vary by template. Relevant write forms suppress 401 swaps. `HX-Redirect` navigates without inserting an error fragment. |
| Protected session stream | SSE subscription, canceled before-message, swap, reconnect and named close cases in `src/sse/test/ext/sse.js` | Observe the running stream, disconnection/reconnect indication where implemented, and the session-end event. Clear protected content, close the stream and block late swaps. The application owns session revocation. |
| Native navigation and recovery forms | Native browser navigation plus the SSE and policy cases above | Exercise forms and links with enhancement disabled in a valid session. Then enable the library to check session-end handling. The ordinary GET form navigates through the browser. |
| Configuration and same-origin restrictions | core `security.js`, `config.js`, `events.js` | Preserve `allowEval=false`, `allowScriptTags=false`, `selfRequestsOnly=true`, and restrictive CSP. Check script suppression and the local origin boundary. |

## 2.0.8 → 2.0.11 documented patch changes

- 2.0.9 changes HX-Location replace behavior, relative history paths, request
  utility class cleanup, preservation of controls already disabled, and
  missing-target OOB diagnostics.
- 2.0.10 restores the declaration file following its absence in 2.0.9 and
  improves identifier escaping in settle lookups.
- 2.0.11 adds `hx-partial` response markup, fixes boosted ancestor
  `hx-push-url=false`, header-name matching and OOB lookups in detached contexts,
  changes object key iteration, and corrects the documented
  `selfRequestsOnly` default.

The consumer uses HX-Request, HX-Redirect, protected history and explicit
selected-region swaps.
Prioritize relative navigation, header/status behavior and settle/class
observations at the consumer gate. The upstream changelog records changes
for boosting, OOB, disabled attributes and partials even when this consumer
census provides no positive call site. Keep those in the full-port oracle.
The public contract compares the port to 2.0.11. At consumer acceptance,
compare the two official releases first so any upstream differences are
kept distinct from a new port discrepancy. The actual SSE script bytes
already match between the two control pairs.
