# Upstream reference

The current compatibility baseline for the v4 development subset is htmx
`4.0.2`, source commit
`b3ad39a947fe6ee48dd5e9958959e24964dac430`. Its contract was read from
`src/htmx.js` and `src/htmx.d.ts`; the actual package comparison uses the
unchanged `dist/` assets from that checkout. This Lykn package does not copy
those compiled assets.

Upstream's extension guide describes fifteen API fields as available. This
package's current finite host cut implements four real init API fields:
`HCON`, `attributeValue`, `htmxProp`, and `triggerHtmxEvent`. The remaining
eleven fields are deferred to their assigned owners; their presence in the
upstream guide does not imply local availability. The selected
`registerExtension`, trigger, swap, and interval paths do not amount to the
full extension API.

## Request synchronization and lifecycle scope

The request path follows the pinned runtime source for its selected
`hx-sync`, confirmation, timeout, cancellation, and resource-lifecycle
behavior. The pinned upstream documentation describes `drop` as the default
synchronization strategy; the pinned runtime source actually selects
`queue first` when no recognized strategy is specified. The Lykn subset follows
that runtime default. It also uses the runtime's queue admission and shared
owner behavior for the selected strategies, rather than claiming complete
`hx-sync` selector or lifecycle parity. If an `hx-sync` selector finds no
owner, the local path falls back to the source element's queue and does not
emit the upstream unmatched-selector warning; the diagnostic remains outside
this slice.

Event names below use canonical colon spelling; request events use the
configured meta-character. Queue admission precedes confirmation. Once
admitted, a request can be decided through the real `htmx:confirm` event
callbacks, an async `js:` expression, or the browser's native confirmation
dialog. A listener that handles the event must cancel it and call
`issueRequest` or `dropRequest`; without cancellation, the normal guest or
native confirmation path still runs even if a callback was called. Cancelling
without calling a callback leaves the request pending. Timer selection and
indicator/disable acquisition follow confirmation. A queued request reuses its
prepared live context and request; it does not recollect form data when the
queue admits it.
The selected path preserves native timeout, abort and error values. It does not
normalize all abort errors, promise rejection names, transport disconnects, or
browser timing behavior.

`request.timeout` and the context's `requestTimeout` are different values. A
null or absent request timeout reads the live `config.defaultTimeout` after
confirmation; the package starts with a 60000 ms default. A non-null timeout
uses the selected interval parser, whose current source accepts numeric values
and selected strings with `ms`, `s`, or `m` units. A parser-rejected string does
not fall back to the default, and numeric zero starts no timer. `requestTimeout`
is the native timer handle: it is absent when no timer starts and remains on
the context after the timer is cleared. These statements describe the selected
source path, not every malformed Boolean or object input or a public timer API.

On completion, the runtime awaits any existing extension promise, clears the
timer, emits the configured form of `htmx:finally:request`, restores
request-owned indicator and disable resources unless `keepIndicators` applies,
then continues the queue.
The finally event therefore precedes resource restoration. Shared resource
ownership persists while another admitted request still owns the same node.
The literal `htmx:abort` listener is removed by cleanup; its one-time
initialization marker is retained separately. Reprocess/force lifecycle
behavior remains assigned to its later owner. A body-read failure after a real
response arrives is distinct from Fetch rejecting before a response exists;
this bounded behavior does not establish complete network-failure handling.

## Registration return and evidence boundary

Both the pinned upstream runtime and this finite Lykn host return `false` for
an unapproved name and for a duplicate, and `undefined` for successful
registration. Upstream `src/htmx.d.ts` types `registerExtension` as returning
`void`; the extension authoring guide does not promise a boolean rejection
result. The type and guide therefore do not express the runtime's rejection
value. Startup approval uses the configured extension-name allowlist snapshot,
and an approved extension's `init` receives the actual four-field internal
API object. This remains the S09/Arc05 owner alignment gap; it does not mean
the pinned upstream runtime rejects registration with a different value.

The browser fixture loads the unchanged original-vendor SSE extension from the
pinned upstream checkout as a finite consumer of the selected extension and
response ownership seams. The staged Lykn core package does not include or
bundle that extension, and the finite consumer is not persistent Lykn SSE
support. The Lykn package does not currently implement `hx-sse:connect`,
persistent trigger registration, stream decoding, cursor/reconnect/visibility
policy, or long-lived request ownership. These remain explicitly assigned
work before persistent behavior or the later Arc04 work can be claimed.

The finite response host has been observed in all four fixture modes: upstream
and candidate runtime, each in ESM and classic delivery. Each mode passed the
17 named controls with 15 application arrivals and 45 correlated control
acknowledgements. These results apply to the named finite fixture cases only.
Upstream unit-test declarations are source provenance; the selected 238
declarations are not represented as 238 executed assertions. The remaining
extension/public API, swap, persistent SSE and package distribution contracts
retain their named owners.

Pinned upstream notice, verbatim:

```
Zero-Clause BSD
=============

Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED “AS IS” AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE
FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY
DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT
OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

The previous v2 implementation referenced source commit
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. That pin remains historical
provenance only; no v2 result establishes v4 compatibility.
