# Independent CRC review — Project09 Arc09 Slice03 A controls

**Review date:** 2026-12-18
**Scope:** final A source boundary and emitted host, retained protocol receipt, source-driven lifecycle/async paths, and one authorized GET-only live guard. No browser behavior was exercised by CRC. This review does not close any RF.

## Disposition

**Return required; do not release the A browser run yet.** The `cleanup-first` async callback is emitted but never invoked, and the cleanup action is enabled prematurely from the `firstSent` poll. This prevents the intended connection/source capture, first-seen ACK, and cleanup terminal path. The unobserved async failure paths in this same host also need an explicit visible failure route before native interaction.

## Frozen source and emitted input reviewed

- Source worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`, final A source commit `ac5bc7d85509976d24ddab8225b6de697f2c6fc0`, tree `740a123b62d5a407981532ad0e172aa7dbf71eac`, clean at review.
- Nine-control-path source boundary: controls HTML plus eight Lykn files. The only final change after initial boundary `8a65b80ba16651da96c722ea70ef88b04f06e1bd` was CDC-authorized removal of an unreferenced GET branch for nonexistent `controls-observer.js` from `controls-server.lykn`. Final server source emits `/private/tmp/lykn-p09-s03-cc/server-protocol-run11.js`, SHA `547f806608c5ec9ec2b3b154c4a3b46df43e514209ba2e8f51268c5453da6d0f`.
- A host Lykn source is the committed `examples/htmx-v4-host/fixture/controls-host.lykn`; its reviewed generated host is `/private/tmp/lykn-p09-s03-cc/controlsA-final/controls-host.js`, SHA `d87aaaa451084cea002405d2fef237c93b56a6d199bc3267be380064fd150e71`. The served copy compared equal in the independent GET guard.
- Runtime remains freeze02 Lykn SHA `a445de4b05c0b2f6d7b36970592b76fe9bf00ee8276dd7154a06803568b2ac69`, emitted runtime JS SHA `4777917fadba289862dfe693e1b70c9467cd2830acde552508a9211167fbb7ad`. Pinned upstream ESM and `hx-sse.js` remain unchanged and matched the served copies.

## Confirmed source defect and exact path

1. In `controls-host.lykn` lines 310–323, the `htmx_sse_after_message` branch for data `cleanup-first` constructs `(async (fn () ...))` but does not call the resulting function. The exact emitted host lines 313–321 contain `(async () => { ... });` with no invocation. Consequently, the async body never:
   - waits and captures the actual source `_htmx` object and `detail.connection`;
   - emits `cleanup-connection-captured`;
   - submits the real `cleanup-first-seen` ACK; or
   - enables the cleanup action after that ACK.

2. The shared `wait-for-control-state` helper at source lines 178–200 enables `cleanup-action` as soon as state `firstSent` is observed (lines 192–196). That server state precedes the first-seen ACK. It is also called from the synchronous before-request extension branch for `cleanup-source`, so the button becomes available before the required ACK. Remove this cleanup-button side effect from the shared poll; preserve the separate abort-control enablement after its actual held-before-headers state.

3. The finally path at source lines 440–470 requires one settled finally, one SSE close, retained `_htmx` identity, deleted `sse`, removed powered marker, detached source, and public target fallback to document. Because the saved original `_htmx` remains null, `cleanupValid` fails. Its queued async observer then throws rather than calling `complete-cleanup`; the intended late-attempt and retire sequence cannot finish. The failure is a control-flow blocker, not merely a missing trace label.

4. Other same-file fire-and-forget async paths need explicit failure handling: `verify-cancellation` from both cancel click listeners; bounded `wait-for-control-state` calls from before-request hooks; the queued async finally observer; the cleanup-first async task; and the cleanup click's public `htmx.swap`. Public `htmx.swap(ctx)` is asynchronous and returns a native Promise. Attach rejection handling at each async boundary and guard synchronous call errors, using one small local failure recorder that paints terminal `FAILED`, records the actual error, and disables dependent actions. Do not swallow errors or let a rejected task appear successful. Keep the accepted success predicates unchanged.

5. `complete-cleanup` records late-attempt outcome but does not snapshot and compare the surviving `#cleanup-target` around the late ACK. This is not a separate source correction: root's native packet must read that real surviving target before and after the late write and require identical content, as the issued A recipe requires.

## Retained positive source/oracle review

- `metaCharacter:"@"` is configured before registration; extension internal methods use the actual configured event names while public host custom events retain their written names.
- Cancellation source has separate return-false and `detail.cancelled=true` paths. Its settlement predicate checks one finally, no tail hook, no before/after DOM request event, no response/raw, no server application-attempt delta, no aborted signal, elapsed >=750ms, and restored controls/indicator.
- Pre-header abort wraps and forwards the actual original bound `ctx.fetch`, waits for the matching real held server state, invokes actual `ctx.request.abort()` without a reason, and checks AbortError/no response/no raw/one finally/restoration before ACK.
- After-header ownership rejection uses a real finite 200 response, saves the actual raw response/context, installs a real native extension Promise and exposes the reject action only after before-response. The finally trace carries raw identity/body-used/target-unchanged/restoration fields. Native acceptance must inspect those actual fields plus absence of ordinary after-request and second DOM write; a terminal label alone is insufficient.
- Cleanup final predicate correctly distinguishes retained `_htmx` identity from deletion of only its `sse` property, removal of powered marker, one vendor close, detached internal-finally source, and public document fallback. Its current capture path defect prevents this predicate from being reached successfully.

## Protocol receipt and independent count check

Final server/protocol run11 output is `/private/tmp/controls-a-protocol-checker01.stdout`, SHA `a050a1d75b16edf81fd884ce3baaa509510153ed513f410329eafe3899465293`. The checker itself asserts positive attempts/control-attempts and compares receipt lengths to health counters; its predicates do **not** enforce exact 6/10 totals. A targeted independent surface-Lykn reader parsed that exact retained JSON with pinned Deno and asserted:

- health and arrays: 6 application attempts, 6 arrivals, 10 control attempts, 3 states, 4 accepted ACKs;
- attempts and arrivals have identical serialized contents;
- ACK sequence and order: `abort-retired`, `cleanup-first-seen`, `cleanup-done`, `cleanup-retire`;
- actual wrong-method app arrival, actual wrong-probe header with a valid `HX-Current-URL`, actual accepted abort request, and cleanup missing-ACK attempt;
- abort held-before-headers/retired/204 state, ordered cleanup first/late/EOF state, and withheld-ACK timedOut/failed/unretired/zero-stage state;
- actual missing-ACK reader rejection is `TypeError` at `5003.519375ms`.

Reader source: `/private/tmp/controls-a-protocol-crc01/inspect-protocol.lykn`, SHA `90fb90f06aec3e75a4929642f0404d900dc3f2f14bc3b8d2dba2900a6092f8dc`; emitted JS SHA `2a147b05c32aae25ea7c56194392abe684dc54e2b785f9369fd39b33d91b757a`; `lykn check` and `lykn compile` exit 0. Pinned Deno invocation: `deno run --config deno.json --lock=inspection.lock --allow-read=/private/tmp/controls-a-protocol-checker01.stdout inspect-protocol.js`, from `/private/tmp/controls-a-protocol-crc01`; exit 0, stdout SHA `b2030e9a808076117b6157c59a91fb2fe7180190d17d3fb86507dac153f84d4d`, stderr empty. Empty config SHA `ca3d163bab055381827226140568f3bef7eaac187cebd76878e0b63e9e442356`; owned lock did not materialize. Initial reader parse/compile errors were corrected before successful run; the failed attempts were recorded in the working transcript, not retained as separate output files.

The protocol result label `app-wrong-current-url-state` is inaccurate: the actual negative is a `POST` with `X-Host-Probe: wrong-probe`, and the retained receipt shows a valid current URL. The prompt requires a wrong-header negative, which this actually exercises; I found no mandatory wrong-`HX-Current-URL` rejection in iteration03. Do not describe this as a bad-current-URL test or rerun solely to fix the label. The exact 6/6/10/3/4 totals above are independently checked from raw JSON; they are not enforced by the server checker's weaker `>0` predicates.

## Independent live GET-only guard (historical bytes)

Authorized process was `127.0.0.1:8140`, PID `69616`, session `45966`, root `/private/tmp/controls-a-live-root01`, fresh safe URL `/?mode=upstream-esm&runId=controls&nonce=s03-controls-a01-001`. CRC sent only GETs; no app route, ACK POST, or browser request.

- Pre and post `GET /health` were 200 and all five numeric counters were 0 (`ok:true`); pre body SHA `55bec08aaee4485124192a58903adf732721c2b36562520846064be3154e0267`.
- Pre and post `/controls/receipts` were 200 with empty arrays; pre body SHA `5e2f72698378f2e4136811372a6a23cef74d57c385679e0af0d26053ce5dce36`.
- Pre and post cleanup `/controls/state` were 200 with no state and zero attempts/arrivals; body SHA `f65e5d071e89f4b9c2dfcdd1ff5ce82497a4cc375a3c6022dbb9ad5bfe2dd709`.
- Page was 200; favicon was 204 empty. Exact served graph was prelude `392baa56146d107155a9f008d55283a7fce4389d86f13a1df32472084865bbe9`, upstream ESM entry `f68a33ef0803ba15fbdbea9e0a96230c8bbebabe536916cc61e3e328a24cbab4`, controls host `d87aaaa451084cea002405d2fef237c93b56a6d199bc3267be380064fd150e71`, upstream ESM `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`, and upstream SSE `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39`. Served bodies compared byte-for-byte with the parked files and pinned upstream assets.
- Owner stopped the process with exit 130; port was released. Stop receipt: `/private/tmp/controls-a-live-stop-receipt.txt`, SHA `c1479dd88599b339f1d2c6ad133fafa7b116da2d74e8fd8eb6b82e3ceb65a62b`. The matching pre/post root manifest hashes were `e485931b574a8b411d43520943784f30132b9efcbe65aa96eacc99fc25edfe85`.

This guard establishes only route/asset identity and zero initial/final server state for the historical frozen host bytes. It is not browser execution evidence and cannot clear the cleanup blocker. After correction, use a fresh served copy, repeat the bounded known-asset and zero GET guard, and have root perform A browser actions only after CRC clears that exact pair.

## Retained vs. invalidated claims

| Evidence | Status after this finding |
| --- | --- |
| Final server source/emission and run11 protocol checker | Retained for unchanged server/protocol behavior; exact raw totals independently checked as above |
| Pinned upstream assets, finite modes, staged package/cold workspace/IIFE, S2 regression | Unaffected; no rerun requested |
| A source check/compile of unchanged files and source audit | Retained as evidence for unchanged paths; host compile/build must be repeated after correction |
| A live known-asset/zero guard | Valid only for its historical host hash; not the corrected served pair |
| A native cancellation/abort/rejection controls | Source design remains reviewable; no A browser run was performed by CRC |
| A cleanup lifecycle/late-write/retirement | Not accepted until callback actually runs, ACK gate is correct, and fresh native cleanup sequence passes |
| All eight S03 RFs | Remain open |
