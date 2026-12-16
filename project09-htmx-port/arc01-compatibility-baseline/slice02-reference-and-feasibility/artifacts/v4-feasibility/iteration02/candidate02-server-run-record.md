# HF-02 iteration02 candidate02 server record

Frozen native candidate manifest:
`/private/tmp/lykn-p09-v4-s02-cc.iteration02.20261216/native-candidate02-manifest.sha256`.
It was reverified after server start; all listed entries returned `OK`.

The candidate-owned Deno cache root is
`/private/tmp/lykn-p09-v4-s02-cc.iteration02.20261216/candidate02-deno-dir`.
The exact Deno binary is
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` (SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`).

## Exact server invocation

Working directory:
`/private/tmp/lykn-p09-v4-s02-cc.iteration02.20261216/source-workspace-candidate02`.

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-cc.iteration02.20261216/candidate02-deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config ./project.json --allow-net=127.0.0.1:8115 --allow-read=target/lykn/build/htmx-fixture/native-interop.js target/lykn/build/htmx-fixture/server.js
```

Port 8115 was checked immediately before start with
`lsof -nP -iTCP:8115 -sTCP:LISTEN`; it was free (exit 1, no output). The exact
command above was started with the already authorized narrow sandbox
escalation and is session `34098`. Deno reported
`Listening on http://127.0.0.1:8115/` (start command exit status remains
pending while the server is live). No browser action has been run by this
agent.

No extra Deno permissions were used. The page, module and receipts responses
include `Cache-Control: no-store, max-age=0`. The visible page labels itself
`iteration02` and displays actual `document.visibilityState` and
`navigator.userAgent`. It publishes `iteration02 handlers-ready` only after all
four real bound `addEventListener` registrations.

## Browser operator handoff

Use a fresh in-app browser tab at `http://127.0.0.1:8115/`. Wait until both the
visible `iteration02 handlers-ready` marker and diagnostics paragraph are
present; capture the displayed visibility state and user agent. Click the four
buttons once each, in this order, waiting for each case's appended trace entry
before continuing:

1. **Run references and mutation** — receipt should show same `Headers` and
   `FormData` identities through the Lykn helper, mutated values received by
   the actual server, then those values deleted client-side.
2. **Run bound callback** — receipt should show child as `target`, wrapper as
   `currentTarget`, one call after the first click, and still one after removal
   and the second click; both temporary nodes should be disconnected.
3. **Run pending fetch abort** — record the held-entry confirmation and exact
   client trace `reject:AbortError`, `finally`, `after-await`; inspect server
   `held-entry`, `held-gate-release`, `held-late-response-attempt`, and the
   separately captured `clientDisconnected` boolean.
4. **Run UTF-8 stream** — record client first bytes `[195]` before the ACK,
   server `stream-first-read-ack` before `stream-second-write` `[169]`, decoder
   outputs `""` then `"é"`, final flush `""`, code point 233, and body lock
   state false/true/false.

Every client and server trace entry carries `requestId`, monotonic sequence and
timestamp. Use each displayed case's actual `requestId` to correlate the
receipts; the server keeps full receipts at `/interop/receipts`. Each gate,
poll, pending-fetch observation, stream read and ACK has a 10-second boundary.
If any wait times out, preserve its inconclusive stage/error and stop that case;
do not retry a specimen in the same tab. For a reset, open another fresh tab at
the same URL and use its new request IDs. The server state is process-local, so
do not restart it during the browser run.

## Completed partial native run

The parent/root captured
`/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf02-iteration02-candidate02-iab-receipt.md`
(SHA-256
`1468c3c9dc9bd007fefdc19caf5dae19bcc67c36426ae8ca7557d2389dbdb0bb`). The
first three native specimens were exercised; the stream button was not clicked
after CRC found that the frozen generated loop never increments `index.value`.
The run is partial doer/operator evidence for the unchanged frozen candidate;
the stream case remains unrun and has a source-generation blocker.

After the parent/root released the server, session `34098` was stopped with
Ctrl-C (exit 130). Deno emitted this runtime warning during shutdown:

```text
Deno.serve: request.signal aborts on successful responses (legacy behavior). To detect when a request has been fully delivered use the `completed` promise on the handler's info argument. Move cleanup to the handler's return path, or opt in to the new behavior with --unstable-no-legacy-abort.
```

Therefore this frozen candidate's `request.signal.aborted` field cannot by
itself distinguish transport disconnect from successful response completion
under the actual server mode used. Preserve that as a limitation; no source,
generated file, or server flag was changed after freeze.
