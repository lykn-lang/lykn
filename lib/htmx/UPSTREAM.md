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

The local runtime's `registerExtension` success result is `undefined`; the
upstream declaration uses `void` and the extension guide omits a return value.
This is recorded as an owner alignment gap for S09/Arc05, not a claim that the
upstream contract returns `false` or that the pinned third-party source was
edited.

The previous v2 implementation referenced source commit
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. That pin remains historical
provenance only; no v2 result establishes v4 compatibility.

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

## Registration return and evidence boundary

Both the pinned upstream runtime and this finite Lykn host return `false` for
an unapproved name and for a duplicate, and `undefined` for successful
registration. Upstream `src/htmx.d.ts` types `registerExtension` as returning
`void`; the extension authoring guide does not promise a boolean rejection
result. The type and guide therefore do not express the runtime's rejection
value. Startup approval uses the configured extension-name allowlist snapshot,
and an approved extension's `init` receives the actual four-field internal
API object.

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
