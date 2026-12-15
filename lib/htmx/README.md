# @lykn/htmx (development subset)

This is a source-first Lykn implementation of a bounded native request and
response route. Import `@lykn/htmx` from a Lykn project with its package mapped
through the workspace. ESM import is safe without browser globals and
processes the document after DOMContentLoaded when a browser is present, then
dispatches the initial BODY `htmx:load` asynchronously. The separate
`browser.js` entry also assigns the runtime object to `globalThis.htmx`. To load
a classic script, contributors can bundle the staged browser entry with Deno's
bundler using `--format iife`; the bundled script assigns that same global
object. Normal Lykn users build with `lykn build` and stage with `lykn dist`.

Implemented here: the plain mutable `htmx.config` object, the upstream default
configuration values, and the first `meta[name=htmx-config]` shallow merge
before initial processing. The runtime reads the current public config object;
an internal metadata merge also refreshes the Lykn named `config` export, while
a later external whole-object assignment to `htmx.config` does not change that
separate named export. The initial indicator stylesheet uses the current class
names and optional style nonce. Declarative `hx-on:*`, `hx-on-*`, and their
`data-hx-on` forms are processed with guarded native handlers; setting
`allowEval` to false disables their bodies and emits
`htmx:evalDisallowedError`.

Also implemented here: native form submit, input change, and button click triggers
for basic GET, DELETE, POST, PUT, and PATCH requests; successful form controls
and repeated values; URL query and URLencoded body construction; basic submitter
overrides; related-form collection for non-GET requests; `hx-include` selector
expansion and `hx-params` filtering; and the public `htmx.values()` collector
proxy. When `config.getCacheBusterParam` is enabled, GET requests add the
`org.htmx.cache-buster` parameter after value collection and filtering, using
the target's id or `true`. Empty request paths fall back to the current URL
after value collection. `hx-vars`, `hx-vals`, and `hx-headers` use nearest-owner values, with
`hx-vals` taking precedence over `hx-vars` and request values. JavaScript
expressions use the actual owner element and triggering event when
`allowEval` permits them; JSON attributes do not require evaluation. Base HX
request headers are available before value collection; `hx-headers` fills
missing/null keys without replacing populated base HX fields. Mutable
`configRequest` parameters and headers,
request cancellation events, and same-origin request checking are also
implemented. The response path includes HX
headers, `hx-target`/`hx-select`, mutable and cancelable `beforeOnLoad` and
`beforeSwap` events, ordinary `innerHTML`, `outerHTML`, adjacent-position,
`delete`, `none`, and `textContent` swaps, swap/settle delays, normal cleanup,
added/swapping/settling classes, and inserted-node activation during settle.
Completion events from a detached request element are also delivered to a
surviving ancestor. `process(root)` accepts an element, selector, or queryable
root; it ignores non-Element roots safely, emits process lifecycle events for
newly initialized or changed nodes, and replaces handlers when nonempty
attributes change. `hx-disable` and `data-hx-disable` suppress processing and
are checked again when an action runs; after cleanup, explicitly call
`process(root)` to re-enable the node. Ordinary selector and `this` targets are
supported, including target errors for missing selectors.

Native constraint validation runs through the same collector used by requests
and `htmx.values()`. Direct forms honor `novalidate`, submitters honor
`formnovalidate`, and `hx-validate="true"` enables validation for an owner.
Validation lifecycle events carry the browser's actual validity information;
invalid request values emit `htmx:validation:halted` before any send. The
`hx-request` JSON options set XHR credentials and timeout, while `noHeaders`
suppresses htmx-authored request headers. Multipart requests selected by
`hx-encoding` or a form's `enctype` send a native `FormData` body, including
selected files, without authoring the multipart content-type boundary.

The event detail exposes this route's response-info fields and keeps their
nested host references live. `requestConfig` exposes the implemented form and
request fields. Requests support native `hx-confirm` and `hx-prompt` dialogs,
cancelable `htmx:confirm` and `htmx:prompt` events, and the `HX-Prompt` request
header. Complete timeout/error coordination and the remaining upstream input,
configuration, event, and type surface are incomplete.

This is not a complete htmx port. The config object has the upstream default
shape, but history, response handling, scripts, transitions, extension hooks,
and other policy consumers remain incomplete. Ordinary trigger parsing and
activation include comma-separated specs, once/changed/consume modifiers,
event filters, `from` selectors, target filters, and the public trigger-spec
cache. Timed delivery includes source-ordered delay and leading throttle, initial
`load` triggers with filters and delays, positive-interval polling with
status-286 cancellation and polling-timeout cleanup, `revealed` delivery from
native scroll/resize geometry, and `intersect` delivery through the native
IntersectionObserver API with root and threshold options. Zero-interval `every`
remains an ordinary event trigger. These capabilities form a bounded slice and
do not imply full htmx lifecycle or API parity. Advanced swap options, SSE,
custom extension encoding, and published type declarations are also not
implemented.
Use the normal Lykn CLI workflow for project operations; compiled JavaScript is
generated output.

Upstream reference source and its notice are recorded in [`UPSTREAM.md`](UPSTREAM.md).
