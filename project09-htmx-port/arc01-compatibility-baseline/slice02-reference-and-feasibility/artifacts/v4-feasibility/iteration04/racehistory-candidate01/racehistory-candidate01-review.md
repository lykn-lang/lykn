# Race/history candidate01 — CRC source/output review

Disposition: **not ready for a positive race acceptance run**. The frozen
candidate has a source-level ordering gap in the final race discriminator. The
history source shape is ready for released runtime observation. This review
does not authorize server startup.

## Identity and check

- Exact dated root: `/private/tmp/lykn-p09-v4-s02-cc.iteration04-racehistory.20261216`
- Candidate source workspace is the root itself.
- Manifest SHA-256: `07bcf955e648e83bd90d397fbd14dcfc470c29f45035ff0e6f5dadf1a2058fdb`.
- Freeze record SHA-256: `bafb7964f2e07c8feffb98f0eb296f089296e427fab183354f04971c7bf7555d`.
- From this root, `shasum -a 256 -c racehistory-candidate01-manifest.sha256`
  verified all 26 rows, exit 0.
- Read-only inspection covered race/history Lykn sources and generated server,
  observer and entrypoints, the exact pinned upstream assets and freeze
  record. No files were changed; no commands rebuilt, served or exercised the
  candidate.

## Source/output guard findings

The served routes map the generated classic/ESM entries and observer, plus
the exact upstream core/ESM/SSE files listed in the manifest. The ESM entry's
`/upstream/htmx.esm.js` is explicitly served from the pinned asset; the local
file-URL Deno-check failure is disclosed in the freeze record and does not
exercise this browser-origin graph. A real HTTP/browser check remains due.

The race page has two enabled buttons with distinct request IDs that both set
`hx-sync="#race:replace"` and target the same result node
(`fixture/racehistory-server.lykn:53-65`; generated server output line 92).
The server holds A behind an eight-second bounded gate and records an A-entered
event. The observer retains the actual context and request objects from
request events, checks they are non-null objects, and emits actual `===`
equality comparisons across phases (`fixture/racehistory-observer.lykn:32-58`,
generated observer lines 32-58). After actual B DOM becomes `B-response`, the
observer waits for B's finally event and posts a real release for A. No driver
calls History APIs or substitutes behavior.

The history response is a full HTML document containing `hx-history-elt`;
controls, observer and sibling are outside its pane
(`fixture/racehistory-server.lykn:18-48`). Navigation uses actual GET
controls with `hx-target`, `hx-select`, and `hx-push-url="true"`; the observer
contains no programmatic `history.back`, `history.forward`, or state mutation.
Server receipts capture actual request path/query, method, `Accept`, HX
headers, request type and response status. The observer captures current URL,
pane text and retained sibling identity. The pinned upstream restore path uses
real `ajax` with `HX-History-Restore-Request: true`; root must use native
Back/Forward and verify actual refetches and the resulting headers/status/DOM.

## Blocking race ordering gap

In `fixture/racehistory-observer.lykn:80-105` (generated output lines 67-103),
the final `race:final-discriminator` is recorded after awaiting the A-final
promise, but it does not wait for the server's `A-late-response-attempt` event.
The A-final promise is resolved by the ordinary `htmx:finally:request`
listener (`racehistory-observer.lykn:50-58`), which can already have resolved
when B replaces A. The `/racehistory/release-a` route immediately resolves A
and returns its ACK; the A handler records the late attempt only after that
resolution (`fixture/racehistory-server.lykn:173-203` and `:212-220`; generated
output `racehistory-server.js:156-175` and `:185-194`). There is no server
acknowledgment that the late attempt has
occurred before the browser samples `race-result`.

Therefore the fixture's final DOM sample can precede the actual late A
response attempt. A later direct `/receipts` read may show that the server
attempted A, but the candidate has no timestamp/order link proving the already
captured DOM discriminator came after that attempt. The required “late A
attempt, then retained B DOM” oracle is not established by this source path.

There is a separate bounded-wait emission defect: `bounded-await` is authored
as a plain `(func ...)` with return annotation `:promise`, rather than an async
function returning the awaited value (`fixture/racehistory-observer.lykn:111-122`).
Generated output is ordinary `function boundedAwait` at lines 98-127, contains
`await Promise.race` at line 109, and applies a Promise return-value guard to
the awaited result at lines 130-131. The freeze record's Deno check exit 0 is
not runtime evidence for invoking this function. The browser callback uses it
immediately after B's DOM swap before posting A's release
(`fixture/racehistory-observer.lykn:84-90`), so this output cannot establish
the automatic bounded release path. This finding is limited to the exact
source/output mismatch; CRC did not run browser code or claim a particular
browser exception.

The race gate is also single-use per server process: `held-a` and its resolver
are allocated once at module startup (`fixture/racehistory-server.lykn:5-10`)
and are not recreated per `flowId`. A second race in the same server process
will observe the already-settled promise. If the released review runs race
coverage in both classic and ESM modes, the second mode cannot be treated as a
fresh hold with this candidate. This does not affect a single-run specimen.

## Boundedness and remaining evidence

Client-side receipt and event waits are bounded and have cleanup, but the
server receipt route awaits `request.json()` directly without a deadline
(`fixture/racehistory-server.lykn:222-230`; generated output
`racehistory-server.js:196-204`). A timed-out/aborted client post does not
itself establish that this server-side body read has settled. This conflicts
with the issued directive's bound on receipt/read waits.

History request/status/restore behavior has not run. The ESM browser-origin
graph has not run. The freeze record reports no full package build or dist;
final full-workspace build/dist remains open for HF-03. No HF-01 or HF-04
acceptance follows from source presence or generation, and no HB row closes.

No additional generated startup-binding, inline-code, fake-host, route-map,
history-driver or equality-emission defect was found in this bounded static
review.
