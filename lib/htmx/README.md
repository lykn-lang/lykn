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

The context and nested request object are live mutable objects. The request
body is a native `FormData` during `htmx:config:request`, before GET/DELETE
query encoding or URL-encoded body encoding. Request events use v4 names and
details; v2 `configRequest` and `beforeSwap` aliases are not provided.
`ctx.request.submitter` retains the native source-event submitter value; when
the event has no submitter, a named submit control can still be included as a
successful form value without being written back into that request field.

## Request synchronization, confirmation and cleanup

`hx-sync` lets requests that resolve to the same owner share an admission
queue. The current source defaults to `queue first`: one request runs and the
first later request waits. The pinned upstream reference documentation
describes `drop` as its default. This source selects `queue first` when no
recognized strategy is specified. The selected strategies
are `queue first`, `queue all`, `queue last`, `drop`, `abort`, and `replace`.
`queue all` keeps each waiting request. `queue last` replaces the waiting
request with the newest one. `drop` and `abort` do not admit a new request while
an ordinary request owns the queue. `replace` clears waiting requests, aborts
the current owner, and starts the replacement. If the current owner uses
`abort`, a later non-`abort` strategy can also displace it, including `drop`.
An unmatched `hx-sync` selector falls back to a queue on the request source.
This source does not emit the upstream unmatched-selector warning. S09 owns
that diagnostic boundary.

The event names below use `:` as their canonical spelling. Request events use
the configured meta-character. Queue admission happens before confirmation. A
waiting request keeps its prepared live request context and does not collect
form data a second time when it is admitted. The context and request remain
mutable objects. Once admitted,
`hx-confirm` dispatches the real confirmation event with `issueRequest` and
`dropRequest` callbacks. To decide the request from a listener, call
`preventDefault()` on the event and then call one of those callbacks. Without
cancelling the event, the source continues with its normal confirmation path
even if a listener called a callback. If a listener cancels without calling a
callback, the request remains pending. Otherwise a `js:` confirmation
expression is evaluated as an async expression, or the browser's native
`window.confirm` is used. Calling `dropRequest` resolves that confirmation as
false. If the listener leaves the event uncancelled, the guest or native
fallback still runs, but its later result cannot replace the callback's first
resolution. A false guest result also prevents Fetch.
The admitted request still runs its finally path and releases its queue
position. No timer or request indicator is acquired before confirmation. The
selected `js:` expression path uses async guest handling. S09 owns broader
guest-expression and security policy.

After confirmation, a null or absent `request.timeout` uses the current
`config.defaultTimeout` (60000 ms by default). A non-null value goes through the
selected interval parser. A rejected string does not fall back to the default.
A numeric zero disables the timer. The runtime stores the native timer handle
on the request context as `requestTimeout`: that field is absent when no timer
starts, and its value remains after the timer is cleared. When a timer expires,
the runtime aborts the current request with the `timeout` reason. The runtime
exposes the caught error and signal reason and does not normalize them to one
error name.

Indicator and disable selectors are resolved when an admitted request is
issued, after confirmation. The request context records the elements it
acquires. Overlapping requests that use a shared indicator or control keep it
active until the final owner releases it. `keepIndicators` can retain these
resources. The configured form of `htmx:finally:request` fires before the
runtime restores those resources and advances the queue. Its listener sees
the pre-restoration state.

A Fetch rejection before a `Response` exists is distinct from a response-body
read failure after headers and the raw `Response` have arrived. The selected
path reports caught non-`AbortError` failures and timeout aborts through
`htmx:error`. A caught `AbortError` with another signal reason is suppressed.
These events preserve the actual caught error. S09 owns broader error
diagnostic coverage.

The literal `htmx:abort` event is not changed by the configured event
meta-character. Cleanup removes the actual listener. Its one-time initialization
marker is separate retained state. S05 owns reprocess/force lifecycle behavior.

The extension host is a finite four-field cut: `HCON`, `attributeValue`,
`htmxProp`, and `triggerHtmxEvent`. It also exposes `registerExtension`,
`trigger`, `swap`, and `parseInterval` on the actual `htmx` object for the
selected consumer path. The upstream extension guide inventories fifteen API
fields as available; this package currently implements four, with the other
eleven deferred to their assigned owners. The selected response path supports
`innerHTML`, `none`, and registered `handle_swap` callbacks. Other swap styles,
full task scheduling, persistent SSE connection handling, and the wider
extension API are not implemented here.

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
