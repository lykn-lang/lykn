# @lykn/htmx (development subset)

This is a source-first Lykn implementation of the native click → GET → selected
response → `innerHTML` swap route. Import `@lykn/htmx` from a Lykn project with
its package mapped through the workspace. ESM import is safe without browser
globals and auto-processes the document when a browser is present. The separate
`browser.js` ESM entry sets the same runtime object as `globalThis.htmx`. To
load a classic script, bundle the staged browser entry with Deno's bundler using
`--format iife`; the resulting script assigns that same global object.

Implemented here: native `hx-get` and `data-hx-get` click processing,
asynchronous XHR GET, the HX request headers, `hx-target`/`hx-select`, mutable
and cancelable `beforeOnLoad`/`beforeSwap` events, normal `innerHTML` swap,
added/swapping/settling classes, and response completion events. `process(root)`
can activate inserted nodes and recheck changed attributes.

The event detail exposes this route's response-info fields and keeps their
nested host references live. `requestConfig` currently contains only the GET
route's credentials and timeout defaults; it is not the complete upstream
request-info or form/configuration surface.

This is not a complete htmx port. Form bodies, extended triggers, the full
configuration/extension API, complete swap strategies, SSE and published type
declarations are not implemented. Use the normal Lykn CLI workflow for project
operations; compiled JavaScript is generated output.

Upstream reference source and its notice are recorded in [`UPSTREAM.md`](UPSTREAM.md).
