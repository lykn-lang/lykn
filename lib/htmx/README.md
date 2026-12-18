# @lykn/htmx (development subset)

This source-first Lykn package implements a bounded htmx 4.0.2 request and
selected response path. Import `@lykn/htmx` from a Lykn project with the
workspace mapping. Its ESM entry can be imported without browser globals; when
the document exists it processes the document after import. The separate
`browser.js` entry assigns the same runtime object to `globalThis.htmx`.
Contributors can create a classic bundle from the staged browser entry with
Deno's bundler. Lykn users build with `lykn build` and stage with `lykn dist`.

The current source subset handles native submit, change, and click triggers
for `hx-action`, `hx-method`, and GET, DELETE, POST, PUT, PATCH, and QUERY
attributes. It collects native successful controls, submitters, explicit
`hx-include` values, and `hx-vals`; GET/DELETE use query parameters while other
methods use a request body. `hx-headers`, request-relevant `hx-config`, mode,
attribute prefix/meta-character, explicit inheritance, and append behavior are
implemented in this request path. It uses abortable Fetch and keeps the live
request context available to `htmx:config:request`. The response route provides
selected `innerHTML` and `none` swaps, including the default 204/304 no-swap
behavior and ordinary error-status body swaps. `process(root)` avoids duplicate
listeners and activates inserted nodes.

The extension host is a finite four-field cut: `HCON`, `attributeValue`,
`htmxProp`, and `triggerHtmxEvent`. It also exposes `registerExtension`,
`trigger`, `swap`, and `parseInterval` on the actual `htmx` object for the
selected consumer path. The upstream extension guide inventories fifteen API
fields as available; this package currently implements four, with the other
eleven deferred to their assigned owners. The selected response path supports
`innerHTML`, `none`, and registered `handle_swap` callbacks. Other swap styles,
full task scheduling, persistent SSE connection handling, and the wider
extension API are not implemented here.

The context and nested request object are live mutable objects. The request
body is a native `FormData` during `htmx:config:request`, before GET/DELETE
query encoding or URL-encoded body encoding. Request events use v4 names and
details; v2 `configRequest` and `beforeSwap` aliases are not provided.
`ctx.request.submitter` retains the native source-event submitter value; when
the event has no submitter, a named submit control can still be included as a
successful form value without being written back into that request field.

This is a development subset, not a complete htmx port. Extended triggers,
full configuration and extension APIs, advanced swaps, history, SSE, broad
imperative APIs, CSP/security policy, and published type declarations remain
outside this package increment. Guest expressions are limited to the request
attribute/action behavior covered by the frozen v4 source cases; they do not
establish the complete guest host or security policy. Use the normal Lykn CLI
workflow; compiled JavaScript is generated output.

Upstream reference source and its notice are recorded in [`UPSTREAM.md`](UPSTREAM.md).

## Extension host and finite response consumer

The extension registration surface is intentionally narrow. At startup the
host snapshots the configured extension-name allowlist. Each approved extension
receives the same actual four-field internal API object during `init`; an
unapproved name or duplicate registration returns `false`, while successful
registration returns `undefined`. Both the pinned upstream runtime and this
finite Lykn host have those runtime results. The upstream TypeScript
declaration says `void` and its authoring guide states no result, so the
declaration does not express the runtime rejection value.

Internal extension hooks are separate from the public `htmx.trigger` method.
The internal `triggerHtmxEvent` resolves selector targets, adjusts the DOM event
name using the configured meta character, invokes registered hooks in order,
and then dispatches the adjusted DOM event. Public `trigger` dispatches its
public event without calling that internal hook registry. Only the four
implemented internal API fields are available; the remaining eleven upstream
extension fields and the wider public API retain their assigned owners.

The response host can hand a real Fetch `Response` to a registered finite
consumer before the core reads its text. Its fixture loads the unchanged
original-vendor SSE extension from the pinned upstream checkout for a finite
POST example using the ordinary extension seam, public swap/trigger calls and
`handle_swap`; the staged Lykn core package does not include or bundle that
extension. Lykn does not yet implement persistent `hx-sse:connect`, trigger
spec integration, decoder/cursor/reconnect/visibility policy, or long-lived
request ownership. Those remain prerequisites for any persistent SSE claim
and for later Arc04 work.

The finite response host has been observed in upstream and candidate runtime,
ESM and classic fixture modes. This covers only its named finite cases; it does
not establish the remaining extension/public APIs, swap styles, persistent SSE
behavior, package distribution matrix, or completion of the assigned slice.
