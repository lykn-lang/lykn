# @lykn/htmx (development subset)

This source-first Lykn package implements a bounded htmx 4.0.2 request and
selected response path. Import `@lykn/htmx` from a Lykn project with the
workspace mapping. Its ESM entry can be imported without browser globals. When
the document exists it processes the document after import. The package
descriptor remains `0.0.0-dev` while the compatibility baseline is htmx
`4.0.2`. The separate
`browser.js` entry assigns the same runtime object to `globalThis.htmx`.
Contributors can create a classic bundle from the staged browser entry with
Deno's bundler. Lykn users build with `lykn build` and stage with `lykn dist`.

The current source subset handles native submit, change, and click triggers
for `hx-action`, `hx-method`, and GET, DELETE, POST, PUT, PATCH, and QUERY
attributes. It collects native successful controls, submitters, explicit
`hx-include` values and `hx-vals`. GET/DELETE use query parameters while other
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
details. V2 `configRequest` and `beforeSwap` aliases are not provided.
`ctx.request.submitter` retains the native source-event submitter value. When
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

The shared internal init API has six fields: `HCON`, `attributeValue`,
`htmxProp`, `triggerHtmxEvent`, `parseTriggerSpecs`, and `onTrigger`. Nine
upstream internal fields remain with their assigned owners. The selected
consumer also uses public `registerExtension`, `trigger`, `swap`, and
`parseInterval` methods on the actual `htmx` object. These public methods are
separate from the shared internal API. The selected response path supports
`innerHTML`, `none`, and registered `handle_swap` callbacks. S06 owns ordinary
swap styles, tasks, settlement and transition orchestration. S07 owns morph,
OOB and partial swaps. Persistent SSE behavior and the wider extension API
retain their assigned owners.

This development subset covers its selected request, response, extension and
trigger paths. S08 owns history and navigation. S09 owns the broader public
API, scope, security and diagnostics. S10 owns shared selector variants.
Published type declarations remain with their assigned owner. Guest expressions
are limited to the request attribute/action behavior covered by the frozen v4
source cases and the named native guest cases below. That evidence does not
describe the complete guest host or security policy. Use the normal Lykn CLI
workflow. Compiled JavaScript is generated output.

## Event triggers and processing

`hx-trigger` and `hx-on` share the selected production parser and event engine.
The exercised grammar includes filters, `from`, `target`, `once`, `changed`,
`capture`, `passive`, `prevent`, `stop`, `consume`, `halt`, `delay`, and
`throttle`. Eligible events in a declaration share pending delay and trailing
throttle state. Filtered events, polling and separate declarations retain their
own state. `changed` tracks values by the actual event target within the request
source. Checkbox and radio events follow the pinned exception to value
suppression. The targetless `load changed` combination follows the pinned
native `TypeError` path.

The real `onTrigger` consumer uses a once/capture click spec on an Element. Two
native clicks produce one callback, and a separate request positive exercises
the request path. Ordinary root processing preserves the tested shorthand
guest and click registrations. The compound `hx-on=` case is a positive with
the shared initialization guard. The repeated-click compound-handler trial
remains unmeasured.

`load` and `every` use real initialization and browser timers. Reprocessing an
already powered element without force preserves its registrations. Supported
`process(root, true)` cleanup removes actual listeners, trigger timers and
observers before it rebuilds registrations. It preserves the live request
queue and resource owner while replacing raw initialization state. The old
abort listener is removed during force cleanup. A later real request issuance
installs the missing literal `htmx:abort` listener lazily.

The browser owns native `intersect` and `revealed` delivery through
`IntersectionObserver` with the selected root, root margin and threshold.
Values containing spaces need HCON quoting, such as
`rootMargin:'0px 0px 60px 0px'`. `revealed` disconnects after its first
positive delivery. `intersect once` removes its handler after its first
eligible event. Native scheduling and callback batching remain browser
behavior.

All four named viewport modes passed nine fresh programs each. Each mode
accepted 13 requests. The threshold quarter was 25% visible and false in every
mode, with no request. Full exposure produced the two observed positives.
First-entry produced one product event/request for peer-a while the independent
passive observer co-delivered both peer entries. The quarter-positive and
peer-b product branches were not observed. Signed-margin target tops measured
220, 175 and 100 pixels. The separate passive arrays, product events and
requests remain distinct observations. Product callback-batch identity was not
measured. Cleanup removed the original owner while its observed target and
root remained connected, then the request source rebound to the cleanup region
after swap. These observations cover the named cases in the in-app browser.

Upstream reference source and its notice are recorded in [`UPSTREAM.md`](UPSTREAM.md).

## Extension host and finite response consumer

The extension registration surface is intentionally narrow. At startup the
host snapshots the configured extension-name allowlist. Each approved extension
receives the same actual six-field internal API object during `init`. An
unapproved name or duplicate registration returns `false`, while successful
registration returns `undefined`. Both the pinned upstream runtime and this
finite Lykn host have those runtime results. The upstream TypeScript
declaration says `void` and its authoring guide states no result, so the
declaration does not express the runtime rejection value.

Internal extension hooks are separate from the public `htmx.trigger` method.
The internal `triggerHtmxEvent` resolves selector targets, adjusts the DOM event
name using the configured meta character, invokes registered hooks in order,
and then dispatches the adjusted DOM event. Public `trigger` dispatches its
public event without calling that internal hook registry. The six implemented
internal API fields are available. The remaining nine upstream internal fields
and the wider public API retain their assigned owners.

The response host can hand a real Fetch `Response` to a registered finite
consumer before the core reads its text. Its fixture loads the unchanged
original-vendor SSE extension from the pinned upstream checkout for a finite
POST example using the ordinary extension seam, public swap/trigger calls and
`handle_swap`. The staged Lykn core package does not include or bundle that
extension. The core package does not implement persistent `hx-sse:connect`,
SSE-specific trigger registration, stream decoding, cursor/reconnect/visibility
policy, or long-lived request ownership. Those remain prerequisites for any
persistent SSE claim and for later Arc04 work.

The finite response host has been observed in upstream and candidate runtime,
ESM and classic fixture modes. This covers its named finite cases. The
remaining extension/public API, swap, persistent SSE and package distribution
work retains its assigned owner.

The staged package uses the repository-root `README.md` and `LICENSE`. It has
no `UPSTREAM.md`. These library source documents describe the source package
and remain separate from staged package contents.
