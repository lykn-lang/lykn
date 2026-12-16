# Canopy consumer oracles and upstream patch differences

Source census of Canopy `8385f2888f60b9203c43b6b3a7e421941b679eac` and the
[pinned 2.0.11 changelog](https://github.com/bigskysoftware/htmx/blob/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1/CHANGELOG.md).
File paths below are under Canopy `services/canopy-web/` unless explicitly
named as upstream. Sources settle which oracle to use. Outcomes below are
acceptance conditions for the later comparison.

| Consumer and source | Applicable upstream inventory | Required Canopy witness |
| --- | --- | --- |
| Campaign list and detail apply/sort/refresh in `templates/campaigns.html` and `templates/campaign-detail.html`; offer and discovery equivalents | `hx-get.js`, `hx-select.js`, `hx-target.js`, `hx-swap.js`, core AJAX | Browser sends the GET with its query and HX-Request. Rust returns the complete document and matching view marker. Only the selected region changes. An unmarked response keeps the current view and sets stale-data feedback. Native action without enhancement still navigates. |
| Filtering races, history and discovery Clear in `templates/campaigns.html`, `templates/offer-discovery.html`, `static/campaigns.lykn` | `hx-sync.js`, `hx-push-url.js`, `hx-history.js`, `hx-include.js`, core config/events | A superseded response cannot overwrite current UI or URL. Clear removes the applied filters. Back restores the expected authenticated view and its URL. Private view content stays out of htmx history cache. |
| Protected create, edit, duplicate and activation forms in `templates/*form.html` and `templates/offer-{duplicate,activation-create,activation-append}.html` | `hx-post.js`, `hx-select.js`, `hx-headers.js`, `hx-sync.js`, core AJAX/headers/events | Exercise native and enhanced submissions on the authorized local fixture recipe. Compare form payload, target, response marker and retry/redirect behavior. Require the protected after-send experience. Verify lifecycle hooks do not cause a second submit. |
| Status handling and auth redirect in meta config, `src/web.rs`, `src/campaigns.rs`, `src/campaigns/manage.rs`, `static/campaigns.lykn` | core `config.js`, `headers.js`, `events.js`, `ajax.js` | Compare the per-page configs directly. 204 keeps the view; default success selects the marked view. The explicit error swaps differ by template, with stable 400/403 examples and conditional 404/409/422/502/503. The relevant write templates suppress 401 swaps. `HX-Redirect: /login` navigates without inserting an error fragment. |
| Protected session stream in `templates/{campaigns,api-explorer,webhook_enable}.html`, `src/streaming.rs`, `static/{campaigns,stream}.lykn` | SSE subscription, canceled before-message, swap, reconnect and named close cases in `src/sse/test/ext/sse.js` | Observe the running stream, disconnection/reconnect indication where implemented, and named `auth-end`. Clear protected content, close the stream and block late campaign swaps. Session revocation remains an app-level contract. |
| Native Explorer, Webhooks and discovery recovery forms | Native browser form navigation, plus the same SSE and policy cases | Resolve the native form and links with the library disabled while an applicable session is valid, then use the library to prove auth-end handling. The normal GET Explorer form submits through browser navigation. |
| Configuration and same-origin restrictions in protected templates and `src/web.rs` | core `security.js`, `config.js`, `events.js` | Preserve `allowEval=false`, `allowScriptTags=false`, `selfRequestsOnly=true`, and restrictive CSP. Use harmless inert sentinels to establish response-script suppression and a real local origin boundary. |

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

Canopy reads and writes HX-Request and HX-Redirect in the inspected Rust
paths and uses protected history and explicit selected-region swaps.
Prioritize relative navigation, header/status behavior and settle/class
observations at the consumer gate. The upstream changelog records changes
for boosting, OOB, disabled attributes and partials even when this Canopy
census provides no positive call site. Keep those in the full-port oracle.
The public contract compares the port to 2.0.11. At consumer acceptance,
compare the two official releases first so any upstream differences are
kept distinct from a new port discrepancy. The actual SSE script bytes
already match between the two control pairs.
