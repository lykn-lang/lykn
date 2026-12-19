# Slice05 startup load observation in both delivery formats

Read-only design. This supplements the later timed packet’s case oracles.
Source and generated code remain unchanged here. Use the pinned upstream
b3ad39a947fe6ee48dd5e9958959e24964dac430 and the selected S05 product pin
c7c7064e8c9e46f604854c210be465c3cc801176 unless the actual release changes.

## Four real initialization paths

Pinned upstream src/htmx.js:152–183 installs a DOMContentLoaded listener
when readyState is loading, and otherwise schedules initialize with a native
setTimeout. src/htmx.js:1265 actually processes document.body. The S05
candidate lib/htmx/v4-runtime.lykn:1377–1385 also waits for
DOMContentLoaded when loading, but otherwise processes the body
synchronously. Its v4-runtime module calls initialize at module evaluation
after creating the root object and reading startup configuration.
lib/htmx/runtime.lykn and mod.lykn statically import that runtime;
browser.lykn additionally sets the window global for classic delivery.

| Mode | Literal delivery and expected seam |
| --- | --- |
| Upstream ESM | A plain prelude precedes the deferred module entry. Its original htmx.esm.js dependency ordinarily evaluates after parsing, queues initialize, then the entry can attach its fixture host before the later native initialize callback. Measure actual trace order. |
| Upstream classic | Plain prelude, plain original htmx.js, module entry. The parser normally evaluates the original core while loading so startup is driven by DOMContentLoaded. Use the actual body witness even if the host readiness order varies. |
| Candidate ESM | Plain prelude precedes module entry. The actual package mod.js dependency loads v4-runtime.js. Its synchronous non-loading initialization may run before the entry body's explicit global mount and fixture-host activation. Native startup requests and hx-on effects therefore cannot be measured exclusively through an extension registered in that entry. |
| Candidate classic | Plain prelude, plain actual IIFE built from browser.js, module entry. While parsing the candidate waits for DOMContentLoaded. Observe the native body process and original load effects without requiring one particular fixture-host callback arrival order. |

Freeze actual script src/type/order, emitted graphs and bytes. Avoid async,
defer, top-level await or dynamically relocating the core entry in this
fixture. Assert the chosen four delivery modes and actual package identity.
Capture the observed readyState and browser-relative order where visible.
No claim that every browser guarantees matching times or that candidate ESM
installs a global before the entry explicitly mounts it.

## Plain before-core witness

Use the accepted examples/htmx-v4-host/fixture/response-prelude.lykn
approach as a precedent. Parse the entire small startup subtree, explicit
source/target IDs, mode/run/case data, and a hidden prestate node before
loading one plain script. Compile an import-free and export-free Surface
Lykn prelude and check its emitted classic grammar. Execute it before any
core or entry. Store the bridge on the fixture prestate element. Capture
preexisting global presence, document.readyState, browser clock and body
identity before core. Register plain listeners at document for written
`htmx@before@process`, `htmx@before@on@init`, `htmx@before@init`,
`htmx@after@init`, `htmx@after@process`, `htmx@config@request`,
`htmx@before@request`, `htmx@before@response`, actual swap when
applicable, `htmx@finally@request` and async errors. Use the actual meta
configuration in HTML rather than translating names inside the observer.
Capture the exact one body after-process event by target===document.body,
keeping other process/settle events separately identified. Do not write
any would-be observed product flags, fake readiness or invoke product APIs
from this observer.

For a marked request source, use the first observed config event to save
actual source node, ctx, ctx.request, ctx.sourceEvent and, when present,
signal. On each subsequent event compare actual current refs with the
saved refs before serializing scalars. At actual before-response save the
first raw Response and compare it independently at finally, with raw status
and bodyUsed where applicable. Never serialize native objects or seed a
reference immediately before comparing itself. Keep a monotonic append
sequence and performance.now observed in this browser. Retain request event
type, target/currentTarget nullness and logical owner as distinct fields.
The sourceEvent for a plain load is the actual product-created undispatched
CustomEvent. It is neither a browser Window load nor a fabricated fixture
event. Read its real identity and properties through the real request ctx.

The separately marked hx-on load lane uses a direct statement guest input
on its parsed node, with actual this and event. Since the product calls
the handler directly and does not dispatch the original load event, a
document load listener cannot observe it. An allowed deliberately literal
guest statement may use `this.dispatchEvent(new CustomEvent(...))` once
to send a private, clearly named diagnostic event containing the actual
`this` node and original guest `event` references. The plain prelude
captures that diagnostic using a plain listener registered before core.
Compare detail source identity against the parsed hx-on node, and inspect
the original supplied load object, type/trust/target/currentTarget. Keep
the diagnostic's event properties separate from the original load's.
Do not emit any diagnostic on an htmx lifecycle name, supply a replacement
guest API, or report the diagnostic as a second native load. Alternatively
use direct DOM data mutations from the tested statement and label the
observable boundary when its original event identity is not retained.

Separate immediate request, delayed request and statement cases ideally in
fresh documents. In the delayed case capture prelude-before-core, initial
body process, real config timestamp, actual event identity and receiver
arrival. The browser can show body-ready before delay dispatch. Measure
that useful distinction without subtracting server time from browser
time or requiring an exact wall-clock firing time. Use a known quiet
stage ahead of the delayed dispatch and settle after the real expected
response, where actual mode scheduling supports it. No extra default
load action is introduced by fixture scripts.

## One readiness and ACK handoff

The same plain prelude owns the early records and continues recording
until terminal. The later host reads that same append-only evidence and
installs one idempotent readiness callback for either order between body
after-process and host installation. It can observe both even when the
body has already auto-processed. It must not redispatch events, copy a
known expected sequence into the trace, or call process(document.body).
Use startup-load sources already parsed and already connected before the
runtime, with actual automatic ingress during browser document startup.
A later dynamic load/force case is separate evidence.

Register backend run/case/nonce in the actual HTTP page handler before it
responds. CLI page/byte guard remains GET-only and yields zero app attempts.
Real browser navigation is the sole bounded stimulus for startup traffic,
which may arrive before the host is ready. Hold the earliest protocol ACK
until the relevant early capture and actual registered application receipt
match. If later processing finishes before host activation, retain that
fact and validate the same saved records, then send its single required
ACK with exact stage/run/case/ordinal echo. Use fixture mode readiness
only to join actual observed events and backend state, never to create
the business request. Wait both early body processing and appropriate
request/statement terminal evidence before exposing PASS. Use one genuine
later no-load ordinary reprocess only if separately named in the fixture.
