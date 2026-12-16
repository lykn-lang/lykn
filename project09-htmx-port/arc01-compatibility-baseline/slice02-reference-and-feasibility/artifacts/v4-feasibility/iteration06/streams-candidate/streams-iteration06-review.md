# C06 streams independent source/output guard (CRC)

## Disposition

C06 is **not acceptable for closure** under the final iteration06 criteria. One definite blocking gap remains in the server JSON body-reader deadline/cleanup: emitted `boundedJson` races `request.json()` against a timer, throws on the timeout sentinel, and clears the timer, but it never obtains or cancels/releases a `ReadableStream` reader. This leaves an in-flight body read without the explicitly required reader cleanup. The same helper serves `/streams/receipt` and `/streams/ack`. This timeout-path defect does not itself block a narrowly scoped positive native observation using the fixture's ordinary finite JSON receipt/ACK bodies. Based on the source/output review, the root operator may run the finite specimen and the persistent-plus-Finish specimen as positive observations, stopping on any timeout/error/mismatch; the full C criterion remains blocked and no timeout/cancellation behavior may be claimed. No repair or further refinement is authorized; return the unresolved C06 finding for CDC disposition at the five-refinement cap.

The rest of the scoped C06 event/order/close/cursor/cleanup paths inspected as source and emitted output match the final criteria. This positive static assessment does not waive the body-reader blocker or establish runtime behavior.

## Scoped native eligibility

- **Finite-only specimen:** source paths for finite frame one, native `hx:release` DOM dispatch, release-before-second-frame, same-response second swap, EOF/finally/terminal counts, and actual finite receipt/ACK sequencing are bounded and have no further static blocker. Root may run this specimen with the documented one-click procedure and ordinary finite JSON payloads. A successful run supports only those finite-path observations; it does not establish timeout body-reader cleanup, persistent behavior, or whole C acceptance.
- **Persistent plus Finish specimen:** the named-check/native no-swap path, unnamed swap/UTF-8 render path, six server-recorded cursor requests, persistent close-before-arm, actual Finish click, receipt drain, seven explicit listener removals, source disconnection check, and final acknowledged completion are source/output coherent and gated without operator-timing dependence. Root may run this specimen under the documented flow, again stopping at the first failure. It can provide positive-path evidence only; the same server `boundedJson` timeout cancellation gap remains open for all POST receipt/ACK routes.
- CRC does not start the server or operate IAB. The author command record is an attestation, not independent command-output reproduction. Full merged build/dist remains a later gate.

## Frozen identity and inventory

- Workspace: `/private/tmp/lykn-p09-v4-s02-streams.iteration06.20261216/source-workspace`.
- Candidate manifest: parent `manifest.sha256`, SHA-256 `1d10a3baa92a56fd34a7e26911e039d83c064bbd0cf74e9ce41723c218aafd34` (61 entries including named external inputs/evidence). `shasum -a 256 -c ../manifest.sha256` from the exact source-workspace succeeded for all listed entries.
- Workspace inventory: parent `inventory.txt`, SHA-256 `cd079065352c2f97e8dfce63d23585cb0aaf62c66bbf4de0ba9198865fe1e250`; it lists 49 workspace files. A sorted native `find . -type f` inventory comparison from the workspace matched exactly. The 49 files comprise 12 source/config inputs and 37 generated build/dist files. No candidate lock/cache is in this workspace; the command record names an external lock path.
- Command record: parent `command-record.txt`, SHA-256 `6e8d9bca490b9d1b56278700ca3136dcd738f6b406e0c742ab6eb976b35d28f5`. It attests real fmt/check/lint/build/dist and Deno results. The packet retains no separate raw stdout/stderr/exit captures for those commands; therefore these are author-recorded results, not independently reproduced CLI evidence or complete raw transcripts. No generation was run by CRC.
- Comparing C05 to C06: among source fixture files only `fixture/streams-observer.lykn` differs. The generated build/dist `streams-observer.js` and the expected package build stamps differ; other compared build/dist contents are unchanged. The C05 post-freeze `source-workspace/deno.lock` remains in its old root and was not copied into C06; C06 uses its recorded external lock path. This scoped comparison does not claim the C05 root was unmodified or the final merged workspace was built.

## Source/emission checks

- The emitted `boundedAwait` is an actual async function and returns/throws the resolved timeout race value correctly, without a Promise-instance check on an awaited value. Server gate sentinels are checked and converted to stream errors. The earlier `releaseAfterOrder` cell dereference is now emitted as `releaseAfterOrder.value`.
- Finite release path installs an actual `hx:release` DOM listener on the finite source. Its synchronous body captures actual target/detail/order and count before its first async receipt; the generic SSE after-message path then requires one matching native event, the same actual data/ID, empty finite payload fields, and native DOM event order before acknowledging generic release. Finite request-finally requires one source-finally and one matching release witness, unsettled first state, then waits for controls/indicator to settle, marks released, and ACKs before server emits the second frame on the same response. EOF and terminal close have separate counts.
- Persistent named path installs a native `named-check` event listener on the original persistent button. Its observation captures actual target, detail data/id, order, text and original-node identity. Generic after-message requires that actual witness and count, `named` data, `base` id, unchanged target text/node, and ACKs the no-swap named event. Named `close-me` remains a separate named close and does not increment the unnamed counter.
- Persistent cursor readback selects actual server `persistent-request` receipts for the run, requires exactly six, preserves attempts 0–5, checks actual `Accept` contains `text/event-stream`, and validates Last-Event-ID progression `null`, `base`, `base`, `only-2`, `only-2`, `null`. This includes the server's actual `id: only-2`, NUL-containing `id: bad\\u0000id` frame and empty-ID reset paths. Server code records actual request headers and ordered sequence; emitted frame encoder receives the NUL-bearing JavaScript string and records bytes from `TextEncoder`.
- Café is written as UTF-8 prefix, byte `195`, byte `169`, and suffix; the client checks rendered `café` on the second unnamed persistent swap. This tests split server writes and rendered text only, not a guarantee about browser network read boundaries or decoder behavior.
- Persistent close listener validates actual source target, reason `message`, aborted signal and exactly one close. It drains earlier pending receipts, checks failures, fetches/validates six cursor records, obtains the persistent-close receipt ACK, and only then sets `finishArmed` and enables the Finish button with a marker derived from the observed reason/abort/count/cursor values. The finish path waits on close and finite-terminal promises, checks reason/count/state, drains all tracked promises, checks failures, removes seven owned listeners, removes the persistent node and checks `isConnected === false`, ACKs cleanup, then sends/awaits the final receipt before showing completion.
- `track` excludes only `close-stream` from its own pending array, avoiding self-drain; close observation snapshots pending before it tracks itself. Bounded waits clear timers. The server uses exact method/path route keys and explicit 404 behavior. The emitted JS contains async functions for awaited observer/server helpers and the route handlers reviewed.

## Definite blocker: body reader cleanup

The issued final C criterion calls for an independent bounded server receipt body-read helper with actual timeout rejection **and timer/reader cleanup**. In source, `bounded-json` invokes `(request:json)` inside `Promise:race`; on timeout it throws the sentinel as an `Error` and runs `clearTimeout`, but retains no `request.body` reader and calls neither reader cancellation nor release. Emitted `server-streams.js::boundedJson` confirms:

```js
const value = await Promise.race([request.json(), timeout]);
if (value === `timeout:${stage}`) throw new Error(value);
...
finally { clearTimeout(timer.value); }
```

Thus timeout rejection and timer cleanup are present, but server body-reader cleanup is absent. A client-side abort is not a substitute for server cancellation. This affects both JSON POST routes that use this helper. It is a source criterion gap even though no stalled body was exercised and the happy-path receipt payloads are finite.

## Verification limits and remaining work

The recorded local Deno checks for generated ESM entry files fail with TS2307 because the browser-root `/assets/htmx.esm.js` is resolved as `file:///assets/htmx.esm.js`. This is a real local check failure and remains a browser HTTP graph question; no mirror or rewrite was used. The command record reports clean Lykn checks/build/dist and generated classic/server checks, but raw command output/exit files are absent, so preserve that as attestation. No server/browser run exists for C06. Actual runtime evidence, full-workspace/package reproduction, and separate Arc01 composition/HB review remain necessary; this report does not close HF01/03/04 or HB.
