# Slice02 iteration06 B/D freeze packet

This records a frozen source/output candidate for independent CRC guard. It is
not runtime acceptance. The root agent owns all browser work; this candidate has
not started a server or opened a browser.

## Frozen inputs

- Owned candidate: `/private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/source-workspace`
- Sorted inventory: `records/bd06-file-inventory.txt`, 99 files,
  SHA-256 `99aed9431aa9e53756309b0a23e99d4e16cca9e06985949e9c471301009f6543`.
- Source + generated build/dist manifest:
  `records/bd06-freeze-manifest.sha256`, 99 entries,
  SHA-256 `d51d1f9cdf9e5afc395f024bbbb762e0cefbe7346abb27670d92a156cfb009e9`.
  `shasum -a 256 -c` from the candidate root returned exit 0; raw capture is in
  `records/bd06-freeze-manifest-check.{stdout,stderr,exit}`.
- External input hashes: `records/external-inputs.sha256`, SHA-256
  `affd0b5792a6a614934b4179d34fc40642cb967ca6943abce2f9b944ec5cba84`.
  It records the exact Lykn and Deno binaries, classic/ESM/SSE upstream assets,
  and both the historical candidate lock and the byte-identical owned external
  Deno lock. The mutable Deno cache is outside the candidate and inventory.
- The source workspace contains the B initial source/config only plus the seven
  delivery modules and the shared reader, with no prior target/cache. Its final
  full build/dist outputs are included in the 99-file inventory. The copied
  historical `fixture/deno.lock` remains byte-identical to the external lock.

## Source and output corrections

- B's timeout helper emits an actual `async function` and returns the resolved
  race result. Its A-late-attempt gate is correlated by `flowId`, verifies the
  real server-created response status and release state, and runs before final
  A-final/DOM sampling and the terminal race receipt. Request IDs are read from
  the actual `ctx.request.action` URL; retained context/request checks emit
  strict object identity comparisons. The server clears and records the held-A
  timeout after the gate settles.
- History events dispatched on `document` are observed there with a bound
  native listener. Both actual history pages contain separate
  `#racehistory-status` and `#observer-status` nodes. The two history controls
  select the complete `#history-pane` and replace it with `outerHTML`, avoiding
  nested duplicate IDs. The post-swap observer requires the actual URL, one
  pane, retained sibling identity and a server readback of the stored receipt.
- B and D use the same surface-Lykn request-body reader: a 5-second real
  `reader.read()` deadline, bounded 1-second `reader.cancel()` settlement, and
  unconditional timer/`releaseLock()` cleanup. B maps timeout/malformed body to
  bounded negative receipts; D records the actual error name/message and
  cleanup errors with a 408/400 response.
- D resolves the ESM dynamic button cell before calling its actual
  receiver-bound `remove`. Each mode stores its outcome separately, then its
  `finally` restores `registerExtension`, removes the request listener and
  dynamic node where applicable, disposes the native error listener, and
  records cleanup flags/errors. Only after that cleanup does it post its final
  receipt; completion is displayed only after the receipt ACK and successful
  cleanup checks. The negative mode retains and checks the actual early native
  `ReferenceError` separately from caught unexpected errors.

## Tool identity and command evidence

- Lykn: `/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`,
  `lykn 0.6.0`, SHA-256
  `0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`.
- Deno: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, `2.9.6`, SHA-256
  `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
- Upstream worktree is the unmodified pinned commit
  `b3ad39a947fe6ee48dd5e9958959e24964dac430`; exact asset hashes are in the
  external input record.
- Each command's exact stdout, stderr and exit are retained under `records/`.
  From the candidate working directory, the final Lykn argv were:
  - `lykn fmt --check fixture/receipt-body-reader.lykn fixture/racehistory-observer.lykn fixture/racehistory-server.lykn fixture/delivery-observer.lykn fixture/delivery-server.lykn fixture/delivery-classic-entry.lykn fixture/delivery-negative-entry.lykn fixture/delivery-esm-entry.lykn` — exit 0.
  - `lykn check fixture/receipt-body-reader.lykn fixture/racehistory-observer.lykn fixture/racehistory-server.lykn fixture/delivery-observer.lykn fixture/delivery-server.lykn fixture/delivery-classic-entry.lykn fixture/delivery-negative-entry.lykn fixture/delivery-esm-entry.lykn` — exit 0; per-file actual top-level counts are in `records/lykn-check.stdout`.
  - `lykn lint .` — exit 0, no findings across 21 source files.
  - `lykn build` — exit 0, both workspace members built.
  - `lykn dist` — exit 0, both workspace members staged.
- Deno local checks used explicit external `DENO_DIR` and
  `--lock=/private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/deno.lock`.
  The helper, both servers, both observers, race classic entry, and delivery
  classic/negative entries passed. Direct checks of the two browser ESM entry
  graphs fail with the expected `TS2307` for `file:///upstream/htmx.esm.js`.
  That is the actual browser-origin route and no fake mirror was made. The exact
  command output and exit 1 are retained separately for delivery ESM and race
  history ESM; neither is represented as an executed HTTP graph.

## Native handoff recipe (after CRC guard and CDC release only)

Run one server at a time from the candidate working directory. B's gate is
one-race-per-process; stop the owned process and start a fresh one for the next
mode. D also uses port 8115. CC did not start either server.

Use the real pinned Deno binary with the explicit external lock/cache and only
the local listener and actual asset/output read roots:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/deno-cache-final /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config=fixture/deno.json --lock=/private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/deno.lock --allow-net=127.0.0.1:8115 --allow-read=target/lykn/build/htmx-fixture,/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist target/lykn/build/htmx-fixture/racehistory-server.js
DENO_DIR=/private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/deno-cache-final /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config=fixture/deno.json --lock=/private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/deno.lock --allow-net=127.0.0.1:8115 --allow-read=target/lykn/build/htmx-fixture,/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist target/lykn/build/htmx-fixture/delivery-server.js
```

B modes: open `http://127.0.0.1:8115/racehistory/classic` or
`http://127.0.0.1:8115/racehistory/esm`. Before clicking, require
`#racehistory-status` = `racehistory-observer-ready` and `#observer-status` to
begin with `classic-active:` or `esm-active:` respectively. Click A, then B
while A is held. Wait for actual B target text, B-final, browser release ACK,
the correlated server A-late-attempt ACK, and then the actual A-final signal and
final B target check. On any timeout, error or discriminator mismatch, stop
that mode; no retry. The final server receipt is `/racehistory/receipts`.

For history, use the page's actual History link, then the actual “Open two” and
“Open one” controls to push entries. Use the browser's native Back and Forward
controls only. Wait for document-level history events, actual post-swap
`history:post-swap-server-readback`, one pane, and unchanged sibling identity.
The server readback records actual request headers including
`HX-History-Restore-Request` and `HX-Current-URL`.

D modes: open `/delivery/classic`, `/delivery/negative`, or `/delivery/esm`.
Require the corresponding ready status before clicking “Start bounded delivery
sequence”. The negative mode must preserve an actual early `ReferenceError`.
After activation, confirm the real server-observed action request and target
change, then wait for cleanup flags and the final receipt ACK. On any timeout,
missing native error, changed target failure, identity mismatch, cleanup error,
or negative ACK, stop the mode without retry. Read actual receipts and errors
from `/delivery/receipts`.

No B/D mode was served in this candidate, and no HF/HB criterion is accepted by
this freeze. CRC's independent source/output guard and root's real native runs
are pending.
