# Native htmx v4 request and swap probe

This standalone Lykn example gives the Arc09 Slice01 browser acceptance packet a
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
`b3ad39a`. The candidate package path must be the actual Slice01 staged package
directory. The classic bundle path must be the actual bundle produced from its
staged `browser.js`. The
page enables controls only after the selected runtime and observer handlers are
installed. It never auto-runs an action. A native operator clicks the controls
in the order below and stops that mode on the first failure.

Before the browser packet, a contributor can exercise the server-owned literal
HTTP oracle with real loopback requests. Start the example server as above, then
run this in a second terminal from this directory:

```sh
lykn run --allow-net=127.0.0.1:8139 fixture/protocol-check.lykn
```

The checker uses native Fetch against the live Lykn server. It covers three
positive controls and five one-purpose rejects, including zero global ingress
for a cancellation and ingress on an unknown path. It checks literal methods,
paths, query, body, media type, HX headers, status and server-owned ingress
deltas. It does not simulate browser events, DOM updates, or product runtime
behavior; those remain in the native browser packet.

## Native browser action packet

1. Wait for the runtime status to name the selected mode and version and report
   the process-twice handler installed. Confirm all controls are enabled.
2. Click GET, POST, PUT, PATCH, and DELETE once each. Confirm actual server
   method/query/body/header receipts and the synchronous phase snapshots. GET
   must end with `tag=a,b,c` and no body; POST must contain the changed field
   and repeated values.
3. Click bare-parent, explicit inherited plus selected response, direct child
   override, and `data-hx` alias once each. Compare actual target, decoy, and
   outside-sibling nodes.
4. Click config-cancel and before-request-cancel. Check different cancellation
   event/finally/HTTP outcomes and post-finally control/indicator release.
5. Click HTTP 418 and 204. Check server statuses, the 418 response-error and
   body swap, and the unchanged 204 target.
6. Click “Process supported subtree twice”, then click the one-request control
   once. Verify exactly one actual request. Click the insert action, then the
   inserted control after it appears. Verify it works once; use the separately
   labeled programmatic detached-source check to check that its removed source
   no longer dispatches a request.
7. Continue only when each action displays its actual `/ack` status and the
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
