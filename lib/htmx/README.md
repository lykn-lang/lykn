# @lykn/htmx (development subset)

This source-first Lykn package implements a bounded htmx 4.0.2 request and
selected response path. Import `@lykn/htmx` from a Lykn project with the
workspace mapping. Its ESM entry can be imported without browser globals; when
the document exists it processes the document after import. The separate
`browser.js` entry assigns the same runtime object to `globalThis.htmx`.
Contributors can create a classic bundle from the staged browser entry with
Deno's bundler. Lykn users build with `lykn build` and stage with `lykn dist`.

The current source subset handles native submit, change, and click triggers
for `hx-action`, `hx-method`, and the basic GET, DELETE, POST, PUT, and PATCH
attributes. It collects basic native form values and submitters, keeps the
mutable request context available to `htmx:config:request`, uses abortable
same-origin Fetch, and supports direct or explicitly inherited target/select
attributes. The response route provides selected `innerHTML` and `none` swaps,
including the default 204/304 no-swap behavior and ordinary error-status body
swaps. `process(root)` avoids duplicate listeners and activates inserted nodes.

The context and nested request object are live mutable objects. The request
body is a native `FormData` during `htmx:config:request`, before GET/DELETE
query encoding or URL-encoded body encoding. Request events use v4 names and
details; v2 `configRequest` and `beforeSwap` aliases are not provided.

This is a development subset, not a complete htmx port. Extended triggers,
`hx-include`, `hx-query`, `hx-vals`, multipart files, full configuration and
extension APIs, advanced swaps, history, SSE, and published type declarations
are outside this package increment. Use the normal Lykn CLI workflow; compiled
JavaScript is generated output.

Upstream reference source and its notice are recorded in [`UPSTREAM.md`](UPSTREAM.md).
