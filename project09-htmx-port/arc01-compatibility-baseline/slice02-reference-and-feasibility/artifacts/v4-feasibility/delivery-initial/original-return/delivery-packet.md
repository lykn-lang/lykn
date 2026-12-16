# Slice02 delivery batch packet

**State: prepared for independent CRC; not runtime-executed.** This is the
original HF-04 order/repeat/instance batch. It does not close HF-04, any HB row,
full-workspace composition, Arc01 acceptance, or downstream human gates.

## Frozen candidate

- Source workspace:
  `/private/tmp/lykn-p09-v4-s02-delivery.20261216/source-workspace`
- Generated server:
  `target/lykn/build/htmx-fixture/delivery-server.js`
- Generated browser modules:
  `delivery-observer.js`, `delivery-classic-entry.js`,
  `delivery-negative-entry.js`, `delivery-esm-entry.js`,
  `delivery-esm-bridge-a.js`, `delivery-esm-bridge-b.js` under
  `target/lykn/build/htmx-fixture/`
- Full staged packages:
  `target/lykn/dist/htmx-feasibility/` and `target/lykn/dist/htmx-fixture/`.
- Routes are a native `Map` of exact named handlers. The server only binds
  `127.0.0.1:8115`; it serves the three unchanged upstream assets, the exact
  generated delivery modules, three probe pages, a genuine htmx request route,
  bounded receipt POST, receipt readback and health. No catchall asset mirror
  exists.
- Upstream files remain the exact pinned classic, ESM and SSE files and hashes
  recorded in `command-record.md`.

## Root-owned browser procedure

Only the root operator runs the server and IAB. After independent CRC and CDC
release, start from source-workspace with this narrow command:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-delivery.20261216/deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config ./project.json --lock=./fixture/deno.lock --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist,/private/tmp/lykn-p09-v4-s02-delivery.20261216/source-workspace/target/lykn/build/htmx-fixture target/lykn/build/htmx-fixture/delivery-server.js
```

Open each fresh page in a new tab:

| Mode | URL | Ready marker | One visible stimulus |
|---|---|---|---|
| Classic order/repeat | `http://127.0.0.1:8115/delivery/classic` | `ready:classic:<runId>` | `Start bounded delivery sequence` |
| SSE before core/recovery | `http://127.0.0.1:8115/delivery/negative` | `ready:negative:<runId>` | `Start bounded delivery sequence` |
| ESM cache/instance + classic global | `http://127.0.0.1:8115/delivery/esm` | `ready:esm:<runId>` | `Start bounded delivery sequence` |

The start button is disabled until its native listener is attached. One click
drives each bounded sequence. Wait for the mode's completion text only after
the server receipt is acknowledged. The server readback is
`http://127.0.0.1:8115/delivery/receipts`; health is
`http://127.0.0.1:8115/delivery/health`.

The genuine htmx action ends on the real `htmx:finally:request`, after the
actual target text changed from its initial value. Each receipt correlates
`runId`, real event source, final target text, registration return type/value,
version and strict object-equality observations with the server's actual
method, path, `Accept`, HX headers and sequence. Client receipt POSTs use native
`Headers`, literal `Content-Type: application/json`, abort on timeout/failure,
and require a successful status plus actual acknowledgement before the page
shows completion. Listeners, timers, receipt request and temporary element are
cleaned up on settlement. If the bounded final-event wait expires, the
controller sends the public `htmx:abort` event to that real source element and
waits, under a second bound, for its actual final event before reporting
failure; pinned core installs that public listener at `src/htmx.js:2015–2016`.

## Expected native discriminators (not observed yet)

- Classic: dynamic actual core load, then the unchanged SSE script twice. The
  transparent public `registerExtension` wrapper delegates the real arguments
  and exact return to the original receiver-bound method, records `undefined`
  distinctly from `false`, then restores the original method. Pinned core source
  predicts a first successful `undefined` and a duplicate `false`; the actual
  wrapper observations must be reported by the operator. The subsequent native
  htmx request lets the real SSE request hook affect the server-observed
  `Accept`.
- Negative: the first real SSE script is inserted on a fresh page before any
  core import/load. Record the actual script load result and real Window
  `ErrorEvent`; do not count an `onload` as absence of its runtime exception.
  Only afterward load the real classic core, SSE and issue the request to
  discriminate recovery. An unexpected error must remain a failure.
- ESM: two source-Lykn bridge modules import the same exact browser-root ESM
  URL and export that actual default reference. The entry records strict
  equality between both bridge references and the natural `window.htmx` adapter
  before fixture assignment (none is made). It then loads classic core and
  records the retained ESM reference versus the new actual global. SSE
  registration is observed on that actual classic host and compared by strict
  equality with both current global and retained ESM object. A new hidden real
  htmx button is explicitly processed through the classic host after the global
  changes; no request is in flight during the switch.

The wrapper only instruments public registration: `Reflect.apply(original,
host, [name, extension])`, exact result passed back, actual return type/value
recorded. It does not decide registration, create extension objects, synthesize
hosts/results, or alter upstream bytes. A positive request/header observation
does not establish safety for broader mixed-runtime behavior. Browser-origin
absolute import checks are limited by Deno's file URL resolution as recorded in
the command record. There has been no server start or browser action here.

## Stop and reset

Stop the owned Deno process with Ctrl-C. Do not kill another process or bind
while another batch owns port 8115. All receipt state is in server memory;
restart the owned process for an empty receipt set and use a fresh route/page
for every run. Any timeout, mismatch, unacknowledged receipt, or unexpected
error stops that mode; preserve the partial receipt and return it to CDC without
retrying this freeze.
