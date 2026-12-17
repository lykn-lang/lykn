# Native htmx v4 request and swap probe

This standalone Lykn example gives the Arc09 Slice02 browser acceptance packet a
real Deno HTTP server and one page for the four paired runtime modes. The source
tree contains Lykn and inert HTML; all server and browser observer logic is
`.lykn`. The server serves the exact pinned upstream distribution and the
branch CC's staged candidate files when those trees are supplied.

## User workflow

From this directory, build the standalone workspace and run its server with the
public Lykn CLI:

```sh
lykn build
lykn run --allow-net=127.0.0.1:8139 --allow-read=. --allow-read=/path/to/upstream/dist --allow-read=/path/to/candidate/dist --allow-read=/path/to/htmx-classic.js fixture/main.lykn 8139 /path/to/upstream/dist /path/to/candidate/dist /path/to/htmx-classic.js
```

Open one fresh URL per mode, changing only `mode`:

- `http://127.0.0.1:8139/?mode=upstream-classic`
- `http://127.0.0.1:8139/?mode=candidate-classic`
- `http://127.0.0.1:8139/?mode=upstream-esm`
- `http://127.0.0.1:8139/?mode=candidate-esm`

The exact upstream path must be the verified `htmx@4.0.2` dist from commit
`b3ad39a`. The candidate package path must be the actual package staged from
the current Slice02 source tree. The classic bundle path must be the actual
bundle produced from that staged `browser.js`. The
page enables controls only after the selected runtime and observer handlers are
installed. It never auto-runs an action. A native operator clicks the controls
in the order below and stops that mode on the first failure.

The candidate ESM chain is explicitly routed as `/candidate/mod.js` →
`/candidate/runtime.js` → `/candidate/v4-runtime.js` →
`/candidate/v4-hcon.js`. The classic mode's bundle is built from the staged
`browser.js` and served through `/candidate/classic.js`. The server uses a
literal allowlist and serves JavaScript with the checked module content type.

Before the browser packet, a contributor can exercise the server-owned literal
HTTP oracle with real loopback requests. Start the example server as above, then
run this in a second terminal from this directory:

```sh
lykn run --allow-net=127.0.0.1:8139 fixture/protocol-check.lykn
```

The held-body-only cleanup check can be run separately with:

```sh
lykn run --allow-net=127.0.0.1:8139 fixture/protocol-check.lykn -- held-partial-only
```

The checker uses native Fetch against the live Lykn server. It covers four
positive controls and five one-purpose rejects, including zero global ingress
for a cancellation, a real multipart body, and ingress on an unknown path. A
separate `held-partial-only` control sends an actual streamed request and checks
the 408 response plus awaited reader cancellation, released body lock, and empty
cleanup errors. It checks literal methods, paths, query, body, media type, HX
headers, status and server-owned ingress deltas. It does not simulate browser
events, DOM updates, or product runtime behavior; those remain in the native
browser packet.

## Native browser action packet

1. Wait for the runtime status to name the selected mode and version and report
   the process-twice handler installed. Confirm the ordinary controls are
   enabled; the multipart sends remain disabled until their real file values
   are prepared.
2. Click GET, POST, PUT, PATCH, and DELETE once each. Confirm actual server
   method/query/body/header receipts and the synchronous phase snapshots. GET
   must end with `tag=a,b,c` and no body; its fragment is stored on the request
   while the actual fetch URL has no fragment. POST must contain the changed
   field and repeated values even though the native form enctype conflicts with
   its explicit URL-encoded `hx-encoding`. PUT and PATCH collect their real
   enclosing form controls; PATCH keeps its named source value while the raw
   click event and request context have no native submitter.
3. Click “Prepare in-memory File values”, then click “Send native multipart
   body”, then click “Use native form enctype multipart fallback”. Confirm both
   server receipts report a multipart boundary and the same two
   repeated `upload` files: `s2-binary.bin` (`application/octet-stream`, bytes
   `00 C3 A9 FF`) and `s2-repeat.txt` (`text/plain`, bytes `6F 6B`). The fixture
   assigns real `File` values through native `DataTransfer` and `input.files`;
   it does not use an operating-system file picker. The server reads the actual
   request bytes with its bounded stream reader, then parses those same bytes
   with native `Request.formData()` and the received Content-Type boundary.
   Each parsed File is read with `arrayBuffer()`, so arbitrary file bytes never
   pass through `TextDecoder`.
4. Use the request/configuration fieldset for the method/action, QUERY,
   early/late config, validation, submitter, successful-control, inclusion,
   `ctx.values`, request mode, and malformed-HCON controls. The server-owned
   map checks each actual method, URL, body, header, and ingress delta. DIALOG,
   invalid native validation, explicit invalid `hx-validate`, and malformed
   leading JSON must each have zero ingress, with their separate event receipts.
   The values launcher supplies a real native click and the same named source
   form in both runtimes: upstream uses its actual `ajax` request path because
   the published distribution keeps the two handler functions private; the
   candidate calls its actual two-function request seam. Both use the real
   production request pipeline and the same body/header receipt oracle. This
   fixture setup does not claim public API or private-seam parity.
   Click each guest `js:` action once: its actual global assignment must be
   observed and then removed, each raw action gets its own ACK key, and neither
   action may reach the server.
5. Load fresh startup variants using `profile=prefix-meta`,
   `profile=no-inheritance`, and `profile=append-order`. These install any meta
   configuration before runtime initialization. The append control checks the
   exact inherited attribute order. The candidate's actual `htmx.__HCON` and
   the upstream distribution's real registered-extension `init(api).HCON`
   object are each checked against the frozen parse, split, merge, and
   empty/falsy input cases.
6. Click bare-parent, explicit inherited plus selected response, direct child
   override, and `data-hx` alias once each. Compare actual target, decoy, and
   outside-sibling nodes.
7. Click config-cancel and before-request-cancel. Check different cancellation
   event/finally/HTTP outcomes and post-finally control/indicator release.
8. Click HTTP 418 and 204. Check server statuses, the 418 response-error and
   body swap, and the unchanged 204 target.
9. Click “Process supported subtree twice”, then click the one-request control
   once. Verify exactly one actual request. Click the insert action, then the
   inserted control after it appears. Verify it works once; use the separately
   labeled programmatic detached-source check to check that its removed source
   no longer dispatches a request.
10. Continue only when each action displays its actual `/ack` status and the
   terminal state has no `window` error event, unhandled rejection, missing
   receipt, timeout, or cleanup failure. A browser may also report a network
   resource diagnostic for the intentional HTTP 418 response; the page still
   requires the fulfilled 418 response and its recorded body swap. The live
   `/receipts?runId=...` endpoint gives the server-side record for that page run.

The final candidate integration serves `/candidate/mod.js` and its real
`runtime.js`, `v4-runtime.js`, and `browser.js` dependencies from the staged
product, plus `/candidate/classic.js` from the actual classic bundle file.
Browser ESM entries use those same public HTTP paths. This README describes the
example procedure; it does not claim product, browser, or acceptance results.

## Contributor recipe

Contributors may build this standalone workspace from its own working
directory, with an absolute scratch Deno cache and generated output under its
`target/` directory:

```sh
DENO_DIR=/absolute/owned/cache lykn build
```

The full acceptance candidate also needs the product build/dist and the
repository `make check` from the assigned source branch. This example does not
add dependencies or introduce a Deno/npm application workflow.
