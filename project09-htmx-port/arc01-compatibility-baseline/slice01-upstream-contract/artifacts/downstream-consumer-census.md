# Downstream consumer compatibility census

Scope: one downstream application using htmx 2.0.8 and SSE 2.2.4.
The observations come from static inspection of authored templates, server
rendering, client handlers and tests.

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
Absence is limited to scanned templates and selected server-rendered HTML.
The census covers authored requests. Request style is
mostly declarative GET fragments and POST write forms, with native `href` and
form fallbacks retained.

SSE attributes in use: `sse-connect`, `sse-close`, `sse-swap`; error/open/message
hooks named by extension source: `sse-error`, `sse-open`, `sse-message`.
Protected pages typically configure `hx-ext="sse"`, connect to a session stream,
and use `sse-close` and `sse-swap` for the same named session-ending message.
SSE startup loads the classic core, then the SSE extension. The stream page
loads its application-specific JavaScript as a module. Extension source hooks `afterProcessNode` to
establish a source and `beforeCleanupElement` to close it.

## Events and HTTP boundary

Application handlers subscribe to 17 named `htmx:*` event types and three
stream status events:

- Request/swap policy: `htmx:beforeRequest` (source checks
  request policy), `htmx:beforeSend`, `htmx:afterRequest`, `htmx:beforeOnLoad`,
  `htmx:beforeSwap`, `htmx:afterSwap`
- Error routing: `htmx:sendError`, `htmx:sendAbort`, `htmx:timeout`,
  `htmx:onLoadError`, `htmx:swapError`, `htmx:responseError`
- SSE: `htmx:sseBeforeMessage`, `htmx:sseMessage`, `htmx:sseOpen`,
  `htmx:sseError`, `htmx:sseClose`

Server code branches on incoming `HX-Request: true` to render fragments and
sometimes sends `HX-Redirect: /login`. Some routes also detect the presence of
`HX-Request`. A draft form checks a custom readiness header. Server tests
assert these strings and headers at the response boundary.

## Security, status and history profile

Page meta config disables `allowEval` and `allowScriptTags`, restricts requests
with `selfRequestsOnly`, uses `historyRestoreAsHxRequest:false` on protected
pages, and commonly sets `refreshOnHistoryMiss:true`. Custom `responseHandling`
varies across templates: 204 no swap; 2xx swap; selected 400/401/403/404/409/422
and gateway/service errors can swap into fragments while remaining errors;
other 4xx/5xx fail without swap. Exact per-page tables remain source at each
template's first `<meta name="htmx-config">` line.

Protected list and detail pages put `hx-history="false"` on their root element;
private history behavior is a deliberate consumer constraint. Dynamic evaluation
is disabled globally in those pages; replacement code must not assume eval or
inline response scripts. Request origin is self-only. These flags are existing
behavioral requirements, not an invitation to widen policy.

## Regression targets and comparison limits

The strongest source witnesses are the protected templates, asset routes,
stream handler, client event handlers and corresponding response tests.
Route checks for the downstream baseline include
fragment vs full-page response, auth redirect, form writes/synchronization,
selected fragment swaps, query filtering and empty params, URL push, private
history, SSE open/error/close/message and session-ending swap, same-origin-only and
eval/script disabled policy.

The downstream application uses htmx 2.0.8 while the
selected core baseline is 2.0.11. The SSE script is byte-identical to npm
2.2.4. No semantic patch delta between 2.0.8 and 2.0.11 has been established;
no source diff/runtime case comparison was performed. Do not label every
version delta a downstream application customization. A differential read of pinned source and
review of the exact prior baseline artifact should establish whether any local
patch was carried.

## Release-note version differences witnessed (not downstream application patches)

The pinned 2.0.11 CHANGELOG compared with its 2.0.8 section records the
following changes across 2.0.9–2.0.11. These are upstream release-note
witnesses, not source-diff verification or evidence of a local downstream application patch:

| Upstream difference | downstream application consumer intersection seen in static source | How to treat it |
|---|---|---|
| 2.0.9: history normalization for relative paths; `HX-Location` honors replace when push is false | downstream application uses history and `hx-push-url="true"`; server uses `HX-Redirect`, not a witnessed `HX-Location` response | History is relevant; false-push and HX-Location path appear outside witnessed usage. Add case for history routes. |
| 2.0.10: restored `.d.ts`; CSS.escape for tag/id in settle lookup | downstream application updates fragment DOM and exposes IDs in targets; not all selector edge cases are consumer-triggered | API declaration affects package contract. Selector escaping is potentially relevant; compare old/new source and exact regression. |
| 2.0.11: `<hx-partial>` support; ancestor `hx-push-url="false"`; header-name substring fix; OOB target resolution when context detached; internal object iteration change | downstream application uses `hx-push-url="true"`, selected fragments, response headers, and swaps; no `<hx-partial>`, `hx-push-url="false"`, or OOB swap was witnessed | Header matching and detached-target behavior may touch general runtime; partial and false-push are not observed in downstream application markup. Object iteration is internal absent an observable delta. Verify via source/diff and targeted tests. |

No `git diff` between the previous downstream application 2.0.8 minified artifact and the new
2.0.11 source was used as a patch census. downstream application customization remains
unsubstantiated; translation gaps and upstream release changes stay separate.
