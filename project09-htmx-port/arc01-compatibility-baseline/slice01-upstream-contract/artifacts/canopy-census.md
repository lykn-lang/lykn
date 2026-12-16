# Canopy compatibility consumer census

Scope: Canopy local source at commit `8385f2888f60b9203c43b6b3a7e421941b679eac`,
branch `sse+htmx/finx-api-explorer`. All observations are from static source,
template, and test text; this is not a running application review.

## Observed client surface

The template/source scan found these 12 core attributes in use:

- Requests: `hx-get`, `hx-post`
- Selectors and targets: `hx-select`, `hx-target`, `hx-include`
- Swap policy: `hx-swap`
- URL/history: `hx-push-url`, `hx-history`
- Extension: `hx-ext`
- Synchronization: `hx-sync`
- Request headers/parameters: `hx-headers`, `hx-params`

The scan observed no `hx-boost`, `hx-trigger`, `hx-put`, `hx-patch`,
`hx-delete`, `hx-vals`, or `hx-vars` in authored templates/server-rendered HTML.
Absence is limited to scanned `services/canopy-web/templates` and selected
`src/web.rs`; generated bundled library files are excluded. Request style is
mostly declarative GET fragments and POST write forms, with native `href` and
form fallbacks retained.

SSE attributes in use: `sse-connect`, `sse-close`, `sse-swap`; error/open/message
hooks named by extension source: `sse-error`, `sse-open`, `sse-message`.
Protected pages typically configure `hx-ext="sse"`, connect to `/events`, and
use `sse-close="auth-end" sse-swap="auth-end"`; session stream renders
`session,auth-end`. SSE startup loads `/htmx.min.js`, then `/sse.js`; stream page
loads `/stream.js` as module. Extension source hooks `afterProcessNode` to
establish a source and `beforeCleanupElement` to close it.

## Events and HTTP boundary

Canopy-authored handlers subscribe to 17 named `htmx:*` event types in
`static/campaigns.lykn`, plus three stream status events in `static/stream.lykn`:

- Request/swap policy: `htmx:beforeRequest` (source checks
  request policy), `htmx:beforeSend`, `htmx:afterRequest`, `htmx:beforeOnLoad`,
  `htmx:beforeSwap`, `htmx:afterSwap`
- Error routing: `htmx:sendError`, `htmx:sendAbort`, `htmx:timeout`,
  `htmx:onLoadError`, `htmx:swapError`, `htmx:responseError`
- SSE: `htmx:sseBeforeMessage`, `htmx:sseMessage`, `htmx:sseOpen`,
  `htmx:sseError`, `htmx:sseClose`

Server code branches on incoming `HX-Request: true` to render fragments and
sometimes sends `HX-Redirect: /login`; webhooks also detect presence of
`HX-Request`. Discovery conditionally emits and checks
`X-Canopy-Draft-Form: ready`. Server tests assert these string/header contracts,
but these static unit test assertions do not exercise upstream browser behavior.

## Security, status and history profile

Page meta config disables `allowEval` and `allowScriptTags`, restricts requests
with `selfRequestsOnly`, uses `historyRestoreAsHxRequest:false` on protected
pages, and commonly sets `refreshOnHistoryMiss:true`. Custom `responseHandling`
varies across templates: 204 no swap; 2xx swap; selected 400/401/403/404/409/422
and gateway/service errors can swap into fragments while remaining errors;
other 4xx/5xx fail without swap. Exact per-page tables remain source at each
template's first `<meta name="htmx-config">` line.

Protected campaign/offer pages put `hx-history="false"` on their root element;
private history behavior is a deliberate consumer constraint. Dynamic evaluation
is disabled globally in those pages; replacement code must not assume eval or
inline response scripts. Request origin is self-only. These flags are existing
behavioral requirements, not an invitation to widen policy.

## Regression targets and comparison limits

The strongest source witnesses are `services/canopy-web/templates/*.html`,
`src/streaming.rs` (inline stream page), `src/web.rs` (asset routes, session
page, HX fragment/redirect), `src/discovery.rs` (custom draft header),
`static/campaigns.lykn`, `static/stream.lykn`, `static/sse.js`, and corresponding
Rust string/response tests. Good route checks for the downstream baseline:
fragment vs full-page response, auth redirect, form writes/synchronization,
selected fragment swaps, query filtering and empty params, URL push, private
history, SSE open/error/close/message and auth-end swap, same-origin-only and
eval/script disabled policy.

Observed divergence is version identity: Canopy uses htmx 2.0.8 while the
selected core baseline is 2.0.11. The SSE script is byte-identical to npm
2.2.4. No semantic patch delta between 2.0.8 and 2.0.11 has been established;
no source diff/runtime case comparison was performed. Do not label every
version delta a Canopy customization. A differential read of pinned source and
review of the exact prior baseline artifact should establish whether any local
patch was carried.

## Release-note version differences witnessed (not Canopy patches)

The pinned 2.0.11 CHANGELOG compared with its 2.0.8 section records the
following changes across 2.0.9–2.0.11. These are upstream release-note
witnesses, not source-diff verification or evidence of a local Canopy patch:

| Upstream difference | Canopy consumer intersection seen in static source | How to treat it |
|---|---|---|
| 2.0.9: history normalization for relative paths; `HX-Location` honors replace when push is false | Canopy uses history and `hx-push-url="true"`; server uses `HX-Redirect`, not a witnessed `HX-Location` response | History is relevant; false-push and HX-Location path appear outside witnessed usage. Add case for history routes. |
| 2.0.10: restored `.d.ts`; CSS.escape for tag/id in settle lookup | Canopy updates fragment DOM and exposes IDs in targets; not all selector edge cases are consumer-triggered | API declaration affects package contract. Selector escaping is potentially relevant; compare old/new source and exact regression. |
| 2.0.11: `<hx-partial>` support; ancestor `hx-push-url="false"`; header-name substring fix; OOB target resolution when context detached; internal object iteration change | Canopy uses `hx-push-url="true"`, selected fragments, response headers, and swaps; no `<hx-partial>`, `hx-push-url="false"`, or OOB swap was witnessed | Header matching and detached-target behavior may touch general runtime; partial and false-push are not observed in Canopy markup. Object iteration is internal absent an observable delta. Verify via source/diff and targeted tests. |

No `git diff` between the previous Canopy 2.0.8 minified artifact and the new
2.0.11 source was used as a patch census. Canopy customization remains
unsubstantiated; translation gaps and upstream release changes stay separate.
