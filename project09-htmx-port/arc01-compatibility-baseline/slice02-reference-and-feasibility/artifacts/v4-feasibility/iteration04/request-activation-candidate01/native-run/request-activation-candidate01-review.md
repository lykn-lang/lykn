# Stage B request/activation candidate01 — CRC review

Review disposition: source/output guard passed for explicit CDC release to
runtime review. This is not runtime acceptance.

## Identity and scope

- Candidate root: `/private/tmp/lykn-p09-v4-s02-cc.iteration04.20261216`
- Source workspace: `source-workspace-candidate01`
- Manifest SHA-256: `e120d8e9c68916a4d3556c7b9ab2e9a0633c08c9250bfe988627b3f43a13f9d5`
- Freeze record SHA-256: `9489c1118a822b15581efbd78d3ece4da94b566f27c9c9bcd92da625892fed14`
- `shasum -a 256 -c request-activation-candidate01-manifest.sha256` from the
  candidate root: all 29 rows `OK`, exit 0.
- Inspected the four source drivers plus generated server-stageb,
  browser-observer, classic-entry and esm-entry. Did not edit, build, serve or
  operate a browser.

## Source-to-output guard

The generated module has its observer and DOM listeners bound before classic
or ESM activation. The emitted event listeners, button handlers and server
entry contain no unbound `each`, malformed DOM lookup or unexpected extra
arguments. The browser entrypoints are external modules; no inline handwritten
JavaScript, fake host, or `ctx.fetch` replacement appeared in the inspected
source/output.

The server maps `/browser/browser-observer.js`, `/browser/classic-entry.js`,
and `/browser/esm-entry.js` to the generated files in the candidate build
tree. `/upstream/htmx.js`, `/upstream/htmx.esm.js`, and `/upstream/hx-sse.js`
read the exact pinned upstream files covered by the manifest. The upstream ESM
asset has no additional static or dynamic module imports and exports its
default instance. The ESM entry imports the same-origin route and shared
observer, then checks imported/global identity and version before loading SSE
and calling `process`. The classic entry loads classic core and SSE in order,
checks global/version, then calls `process`.

The request handler mutates the actual `FormData` body and the request's
ordinary header object during `htmx:config:request`, then records the parsed
server body and actual request headers. It returns a full HTML response with
selected and decoy fragments. The observer captures the target, decoy and
sibling identity fields. Cancellation calls native `event.preventDefault()`;
the server exposes correlated request logs. The error path reaches a real
418 route. Bounded event waits and awaited receipt POSTs have explicit stage
timeouts, acknowledgment reads and `finally` listener cleanup in generated
output.

## Limits and follow-up

No runtime check occurred in this candidate. The recorded local Deno check did
not resolve the browser-origin `/upstream/htmx.esm.js` graph; root's actual
HTTP/browser run must verify it. Request mutation, selection, cancellation,
418/error behavior, indicator settlement, and receipt values remain unobserved
until that run. The candidate freeze record reports `lykn build` but no `lykn
dist`; dist remains unrun for this batch, and the final full-workspace build
and dist gate remains open. No source/runtime/browser result closes HF-03.

One bounded negative-path note: ESM `loadSse` removes its listeners after
load/error/timeout but does not remove the inserted script on error or timeout.
A script that loads after the timeout could still register the extension;
this is not evidence against the normal load path, but it should be retained
when interpreting a timeout result.

This review covers only the request/activation batch. It does not close HF-01,
HF-03, HF-04 or any HB row.
