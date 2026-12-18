# Project09 Arc09 Slice03 — finite observer correction 02

2026-12-18. Proposed canonical path: `project09-htmx-port/arc09-v4-core/slice03-extension-and-response-host/cc-prompt-iteration02.md`. Predecessor: `cc-prompt-iteration01.md`, which follows the original `cc-prompt.md`; do not rewrite either predecessor. This is the second actual correction return of five. It applies only to the upstream finite POST observer inputs named below; it does not broaden the slice or reset the review count. Preserve freeze01, freeze02, freeze03 and every pass/failure as immutable history.

## Required readback

This assignment itself is required-full. Resolve the CRC artifact basenames
below under this slice's canonical `artifacts/` directory.

Before editing, read required-full the original prompt, iteration01, slice plan, all8-row ledger, and CRC artifacts `runtime-freeze01-crc-review.md`, `runtime-freeze02-crc-review.md`, `finite-backend01-crc-review.md`, `finite-observer01-preparation-crc-review.md`, and the new `finite-observer-freeze03-crc-review.md`. Reuse unchanged source/skill intake only from your existing `/private/tmp/lykn-p09-s03-cc/intake.md`; record changed-input coverage, the exact current freeze hashes, and a brief behavior/owner readback there before edits. Re-read affected current source runtime/host entry inputs, the pinned upstream original full `hx-sse.js`, htmx `__initTimeout` and trigger dispatch callers, and the source/JS-Deno/testing/work-verification/code-review guidance as required by the predecessors. CDC owns canonical planning and root owns IAB.

Assigned source remains `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`. Inspect status/HEAD before writing. The reviewed runtime stays the exact freeze02 pair: Lykn `a445de4b05c0b2f6d7b36970592b76fe9bf00ee8276dd7154a06803568b2ac69`, emitted JS `4777917fadba289862dfe693e1b70c9467cd2830acde552508a9211167fbb7ad`. Do not alter it in this return.

Reviewed browser/backend snapshot is `/private/tmp/lykn-p09-s03-cc/freeze-finite03`; its exact source/emission and execution packet are recorded in the CRC freeze03 report. New source/emission freeze goes in a distinct `freeze-finite04` directory. Never overwrite or relabel any prior freeze, report or run history.

## Binding fixture-only corrections

Only these two source paths may change in this return:

1. `examples/htmx-v4-host/fixture/index.html`
2. `examples/htmx-v4-host/fixture/activate-host.lykn`

No product runtime, server, protocol checker, docs, source lock, package manifest or unrelated control changes are authorized here.

### 1. Use a real numeric timeout config

In the page meta configuration set `defaultTimeout` to JSON number `500`, not string `"500ms"`. Pinned upstream `HCON.parse` preserves JSON strings; its `__initTimeout` passes `config.defaultTimeout` directly to `setTimeout` when `ctx.request.timeout` is absent. The interval parser only applies to the request-level timeout field. The string does not mean 500 milliseconds.

Read back the actual config as a number exactly equal to 500 in the host trace/native predicate; do not manufacture it with `Number(...)`, a label, or a hard-coded result. Through the actual request hooks, record that the real browser `ctx.requestTimeout` handle is present (and its native type) at response interception/finally. Keep the actual request start timestamp from `performance.now()`. After the first real SSE data message, wait with the real browser clock for at least 750ms from that start and record/assert: elapsed >=750ms, request signal is not aborted, stream submit remains disabled, indicator remains active, and finally count remains zero. This proves the actual numeric 500ms core timer was handed to the extension after headers and cleared; it does not replace full S04 timeout coverage.

### 2. Require a real public `hx:release` DOM witness before the release ACK

Install a real DOM listener for the written event name `hx:release` before any request or vendor-triggered event. Public `hx:release` remains colon-delimited despite `metaCharacter:"@"`; retain configured `htmx@...` names for internal DOM request events. Record the actual event target and actual `event.detail.data` and `event.detail.id` values. For the real wire frame `event: hx:release\ndata:\nid:\n\n`, require the listener to observe the stream form as target with empty-string data and id; do not derive this witness from `detail.message.event` in the extension callback.

The existing `maybe-release-gate` may send the backend `release` ACK only after it consumes all of: (a) exactly one real DOM event witness, whose actual target is strictly the original stream form and whose actual data/id are empty strings; (b) the original extension's after-message observation for that event; (c) the actual `finally:request` count is exactly one; and (d) the queued post-finally restoration receipt confirms the actual stream button is enabled and the actual indicator is inactive. Record the ACK decision and the consumed values, and retain the named-event count through terminal observation. This holds the second frame behind observed release and restoration. Never ACK on action-string/message-match alone.

Preserve the rest of this finite path: first fragment remains held until its real ACK; it is actually swapped and recorded; then `hx:release` releases the core request while the response stream remains open; only after the conditions above may the second frame arrive; the second target content is recorded; the empty data frame must not clear it under original hx-sse's `swapEmpty:false`; actual EOF and exactly one vendor close/finally are recorded. The existing real raw Response identity check and unread-at-interception observation remain intact. Keep the non-stream cleanup and cancellation controls disabled in this upstream finite-only action.

## Do not expand this return

No no-response cancellation/fetch-rejection/after-header rejection claim is made from this packet. The current observer reads `ctx.response.raw` unguarded in its finally hook; those controls remain disabled. That later owner must make the observer safe and add authoritative attempted-application-arrival visibility before enabling them. The server's accepted-ingress counter is not a cancellation global request counter.

Do not claim backend exact Accept-token validation: its validator uses `includes("text/event-stream")`; `HX-Current-URL` is recorded but not validated. The actual browser receipt for the positive request must independently check the real Accept field has one SSE token and the expected current URL. Do not claim the checker rejects all malformed variants. Do not rerun the immutable backend protocol checker solely to add a timing value; its prior raw check already proves the configured five-second timeout branch and errored held stream. Do not infer browser output from HTTP/curl/source.

Candidate ESM package/staged asset and browser linkage are still pending; their entries are unchanged in this two-path return. Do not manufacture another host instance or replace the actual import with an invented global object. Preserve the initial prompt's documented candidate ESM same-reference global setup. Do not use a fake fetch/server/service/callback, or claim full SSE parser/cursor/reconnect/persistent `hx-sse:connect`, public `onTrigger`/`ajax`, S05/S06/S09 completion, or Arc04 entrance.

## Changed-input checks and immutable review packet

Check/compile the changed Lykn file with the pinned toolchain and inspect the actual HTML numeric payload; build only the actual source-owned host/fixture artifacts needed to inspect emitted output, and record exact argv/cwd/exit/warnings. Produce source and emitted bytes in a new freeze directory; independently compare/copy only after review. Recheck that `/` replaces every mode/runId token and preserves four mode routes; recheck the actual upstream ESM/classic entry bytes and original pinned SSE bytes. Reuse already accepted backend protocol receipt and HTTP route/copy evidence where inputs are unchanged; list their exact hashes and applicability. The changed HTML/host bytes require a new HTTP served-byte guard for the affected page/host assets. Do not mutate any bytes after freezing.

Do not reuse the stopped freeze03 process or perform any browser action. The assigned server owner (CC unless explicitly transferred) may start one fresh frozen upstream process for CRC's known-asset/zero-state HTTP guard, recording literal argv/cwd, owned output paths and session/PID. Root alone operates IAB after independent CRC clears the bounded asset/source guard and receives a short exact URL/action/ACK/stop packet. Preserve all native-browser positive/negative values and raw receipts. On any unexpected result, stop and preserve it; no automatic retries or acceptance weakening.

The two changed inputs are only fixture-side, so do not rerun unrelated product checks or the backend protocol checker. Keep the one required `make check` at the exact final source tree for S03; it is still required before slice close and must not be counted as passed by freeze03. Retain compiler identity/locks and all previous runs. No silent generated snapshot acceptance.

All helper, validator, protocol, trace and command-construction logic must be surface Lykn. Direct native CLI/filesystem/Git inspection/lifecycle is allowed. No Python execution or parity exception is permitted; do not write handwritten JS/Node, Ruby, Fennel or shell program logic. No mocks/fake CLIs/services/harnesses, second implementations, tests that fake upstream behavior, broad permission grant, skipped checks or source/runtime changes.

## Required return packet

Return exact source/emission hashes and files, a focused changed-input validation receipt, and a concrete native packet for root. It must name: fresh upstream URL/mode; stream submit action; exact run ID; fresh-zero server baseline; expected route/request fields; first held receipt; 500 numeric config and real handle readback; 750ms elapsed/no-abort/held-control fields; actual public `hx:release` target/data/id; release-ACK predicate values; second/empty frame content; EOF, close count and final/restored state; expected absence of DOM `htmx@before@response` and ordinary `htmx@after@request`; finite stop/timeout and server stop action. Candidate package remains explicitly pending.

Provide proposed dispositions and exact evidence applicability for all8 S03 rows, owner handoff and persistent prerequisites, artifact inventory, and a Bubble-up comparing delivered finite behavior to the issued slice. RF01–RF08 remain open; this finite-only upstream packet cannot close the registry/helper/header/status/custom swap/cancellation/rejection/full packaging/candidate distribution/persistent rows. No source edit or compile is CRC acceptance. CDC copies/commits canonical material; this scratch prompt itself is not issued until CDC review.
