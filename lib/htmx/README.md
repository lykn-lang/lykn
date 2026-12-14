# @lykn/htmx (development subset)

This is a source-first Lykn implementation of a bounded native request and
response route. Import `@lykn/htmx` from a Lykn project with its package mapped
through the workspace. ESM import is safe without browser globals and
auto-processes the document when a browser is present. The separate
`browser.js` entry also assigns the runtime object to `globalThis.htmx`. To load
a classic script, contributors can bundle the staged browser entry with Deno's
bundler using `--format iife`; the bundled script assigns that same global
object. Normal Lykn users build with `lykn build` and stage with `lykn dist`.

Implemented here: native form submit, input change, and button click triggers
for basic GET, DELETE, POST, PUT, and PATCH requests; successful form controls
and repeated values; URL query and URLencoded body construction; basic submitter
overrides; mutable `configRequest` parameters and headers; request cancellation
events; and same-origin request checking. The response path includes HX
headers, `hx-target`/`hx-select`, mutable and cancelable `beforeOnLoad` and
`beforeSwap` events, ordinary `innerHTML`, `outerHTML`, adjacent-position,
`delete`, `none`, and `textContent` swaps, swap/settle delays, normal cleanup,
added/swapping/settling classes, and inserted-node activation during settle.
Completion events from a detached request element are also delivered to a
surviving ancestor. `process(root)` can activate inserted nodes and recheck
changed attributes.

The event detail exposes this route's response-info fields and keeps their
nested host references live. `requestConfig` exposes the implemented form and
request fields, but it is not the full upstream input filtering,
configuration, validation, event, or type surface.

This is not a complete htmx port. Extended trigger grammar and control
inheritance, multipart/files, the full configuration/extension API, advanced
swap options, SSE and published type declarations are not implemented.
Use the normal Lykn CLI workflow for project operations; compiled JavaScript is
generated output.

Upstream reference source and its notice are recorded in [`UPSTREAM.md`](UPSTREAM.md).
