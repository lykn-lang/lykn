# Upstream reference

The current compatibility baseline for the v4 development subset is htmx
`4.0.2`, source commit
`b3ad39a947fe6ee48dd5e9958959e24964dac430`. Its contract was read from
`src/htmx.js` and `src/htmx.d.ts`. The actual package comparison uses the
unchanged `dist/` assets from that checkout. This Lykn package does not copy
those compiled assets.

The selected host supplies one shared six-field internal init API object:
`HCON`, `attributeValue`, `htmxProp`, `triggerHtmxEvent`, `parseTriggerSpecs`,
and `onTrigger`. Nine upstream internal fields remain with their assigned
owners. Selected public runtime methods are a separate surface from this
internal object.

## Request synchronization and lifecycle scope

The request path follows the pinned runtime source for its selected
`hx-sync`, confirmation, timeout, cancellation, and resource-lifecycle
behavior. The pinned upstream documentation describes `drop` as the default
synchronization strategy. The pinned runtime source selects `queue first` when
no recognized strategy is specified, and the Lykn subset follows that runtime
default. The selected strategies use the runtime's queue admission and shared
owner behavior. If an `hx-sync` selector finds no owner, the local path falls
back to the source element's queue and does not emit the upstream
unmatched-selector warning. S09 owns that diagnostic. S10 owns broader
shared-selector variants.

Event names below use canonical colon spelling. Request events use the
configured meta-character. Queue admission precedes confirmation. Once
admitted, a request can be decided through the real `htmx:confirm` event
callbacks, an async `js:` expression, or the browser's native confirmation
dialog. A listener that handles the event must cancel it and call
`issueRequest` or `dropRequest`. Without cancellation, the normal guest or
native confirmation path still runs even if a callback was called. Cancelling
without calling a callback leaves the request pending. Timer selection and
indicator/disable acquisition follow confirmation. A queued request reuses its
prepared live context and request. It does not recollect form data when the
queue admits it. The selected path preserves native timeout, abort and error
values. It does not normalize abort errors or promise rejection names, infer
transport disconnects, or assert browser-wide timing parity.

`request.timeout` and the context's `requestTimeout` are different values. A
null or absent request timeout reads the live `config.defaultTimeout` after
confirmation. The package starts with a 60000 ms default. A non-null timeout
uses the selected interval parser, whose current source accepts numeric values
and selected strings with `ms`, `s`, or `m` units. A parser-rejected string does
not fall back to the default, and numeric zero starts no timer. `requestTimeout`
is the native timer handle: it is absent when no timer starts and remains on
the context after the timer is cleared. These statements describe the selected
source path. S09 owns malformed Boolean/object timeout inputs and the public
`timeout()` API. `requestTimeout` exposes the native context handle.

On completion, the runtime awaits any existing extension promise, clears the
timer, emits the configured form of `htmx:finally:request`, restores
request-owned indicator and disable resources unless `keepIndicators` applies,
then continues the queue.
The finally event therefore precedes resource restoration. Shared resource
ownership persists while another admitted request still owns the same node.
Cleanup removes the literal `htmx:abort` listener while retaining its one-time
initialization marker. S05 covers ordinary process idempotence and force
reinitialization at its named cases. Force cleanup unregisters actual listeners
and trigger resources, emits its cleanup event before deleting the old trigger
record, and preserves the active request queue and resource owner. A later real
request issuance installs a missing abort listener lazily. A body-read failure
after a real response arrives is distinct from Fetch rejecting before a
response exists. S09 owns broader error-diagnostic and public-API scope.

## Registration return and evidence boundary

Both the pinned upstream runtime and this finite Lykn host return `false` for
an unapproved name and for a duplicate, and `undefined` for successful
registration. Upstream `src/htmx.d.ts` types `registerExtension` as returning
`void`. The extension authoring guide does not promise a boolean rejection
result. The type and guide therefore do not express the runtime's rejection
value. Startup approval uses the configured extension-name allowlist snapshot,
and an approved extension's `init` receives the actual six-field internal
API object. The return-value alignment remains assigned to S09/Arc05. The
pinned upstream runtime's `false` result is not expressed by its TypeScript
declaration.

The browser fixture loads the unchanged original-vendor SSE extension from the
pinned upstream checkout as a finite consumer of the selected extension and
response ownership seams. The staged Lykn core package does not include or
bundle that extension. Persistent `hx-sse:connect`, SSE-specific trigger
registration, stream decoding, cursor/reconnect/visibility policy and
long-lived request ownership remain assigned work before persistent behavior
or later Arc04 work can be claimed.

The finite response host has been observed in all four fixture modes: upstream
and candidate runtime, each in ESM and classic delivery. Each mode passed the
17 named controls with 15 application arrivals and 45 correlated control
acknowledgements. These results apply to those named finite fixture cases.
Upstream unit-test declarations remain source provenance. The browser records
do not claim execution of the complete upstream test suite. Remaining
extension/public API and swap contracts retain their named owners.

## Trigger and processing scope

The selected source uses one production parser and event engine for
`hx-trigger` and `hx-on`. Named cases exercise filters, `from`, `target`,
`once`, `changed`, capture, passive and default-action modifiers, delay,
throttle, polling, and load. Source-event identity is distinct from the logical
request owner and delegated listener `currentTarget`. Eligible events in a
declaration share delayed and trailing-throttle state. Filtered events, polling
and separate declarations retain their own timer state. `changed` uses the
actual event target within the request source, with the pinned checkbox/radio
exception. The targetless `load changed` combination retains the native
`TypeError` path. The guest cases retain actual async statement/detail/receiver
values, one emitted error for a genuine `Error`, and no error for a thrown
`Symbol`.

The real `onTrigger` consumer is a once/capture click spec on an Element. Two
actual clicks produce one callback, alongside separate real request positives.
The compound `hx-on=` case supplies a positive with the shared initialization
guard. The repeated-click compound-handler trial remains unmeasured.

The ordinary matrix passed 56 fresh programs across upstream ESM, upstream
classic, candidate ESM and candidate classic. The timed/load matrix separately
passed 56 programs, 116 applications and eight actual held advances across
those four modes. These are different batches and denominators. The selected
viewport matrix also passed all four modes and nine programs per mode. It
observed 13 requests per mode, a false 25%-visible threshold quarter with zero
request, two full-exposure positives, and one first-entry product request for
peer-a. An independent passive observer co-delivered both peer entries. The
quarter-positive and peer-b product branches remain unobserved. Signed-margin
tops measured 220, 175 and 100 pixels. Product callback-batch identity remains
unmeasured. These observations cover the named cases in the in-app browser.

S06 owns ordinary styles, task, settlement and transition orchestration. The
current S05 response case retains its pinned unsupported `outerHTML` error
sentinel. S06 owns its explicit expectation change. S07 owns morph, OOB and
partials. S08 owns history and navigation. S09 owns broad public API, scope,
security and diagnostics. S10 owns shared selector variants.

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
provenance only. No v2 result establishes v4 compatibility.
