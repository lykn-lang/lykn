# C06 classic native runtime reconciliation (CRC)

## Disposition

This is the one root-owned classic-mode run against frozen C06. It confirms the finite specimen's scoped native behavior, then fails the persistent specimen. The C06 persistent flow is not accepted, the native receipt/cursor sequence is not valid, and no Drain/Finish observation occurred. No source was changed and no rerun was performed. Preserve the prior C06 static review (`streams-iteration06-review.md`, SHA-256 `5cb8b909ff0ed49f625a72cb5208722757b8a07004cedccd430d1f855efe738a`): the independent server JSON body-reader timeout/cancellation cleanup gap remains open even though this run used ordinary finite bodies. No HF/HB or Arc01 closure follows.

## Exact records

- Frozen candidate manifest: SHA-256 `1d10a3baa92a56fd34a7e26911e039d83c064bbd0cf74e9ce41723c218aafd34` (61 entries). Root reports post-run hashes and full 49-file inventory were unchanged.
- Root IAB receipt: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration06-classic-streams-iab-receipt.md`, SHA-256 `6365c96a59535df67e8494ed056a6c77b70acce258514a326d1dc4a789f3567a`; tab 125; run `8ef356c5-2eec-4d34-ad04-5b53cba65aa0`.
- Server readback: `/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/streams06-positive/classic-after-cutoff76.json`, SHA-256 `6036f229dba78310dee03dbbbcb253b126aa357719401cd7055124831201f21c`. This saved readback includes events after the receipt page's sequence-76 cutoff; those later retry requests are separated below. Root reports the owned server was stopped by Ctrl-C with exit 1.

## Finite specimen: scoped positive observation

One finite click produced actual `finite-one` while the held control was disabled and request indicator active. The actual native `hx:release` event was targeted at the finite source with empty data/id at event order 2, before its matching generic SSE event at order 3. Request-finally count was one while held; controls/indicator settled before `finite-two` on the same response; EOF and terminal close were each observed once (`reason: ended`, `aborted: true`). Server sequence 13 opened the POST; release frame was sequence 20; receipt rows 23/25/27 recorded native release, correlated generic event and source-finally; release-observed ACK was 31; second frame 32; EOF 37; terminal close 39. No errors were recorded at the finite check. This run supports only the finite-path observation, not C as a whole or timeout/reader cleanup behavior.

## Persistent specimen: blocking failure

After one visible Connect click, server sequence 41 recorded persistent attempt 0 with `Accept: text/html, text/event-stream` and null Last-Event-ID. It wrote `id: base` (42) and `event: named-check` (43). Before any browser named-check receipt, a second persistent GET arrived: sequence 45, attempt 1, same Accept and null Last-Event-ID. That connection wrote the café prefix/C3/A9/suffix in 46–49. The browser then recorded the actual named-check DOM event against the original persistent source with `data: named`, `id: base`, and event order 5, but its native no-swap assertion failed because the target had already changed from `persistent-initial` to `café`; async failure was recorded at receipt 51. Generic named observation and café rendering receipts followed, but the named no-swap/original target criterion had already failed.

At the sequence-76 readback, seven persistent requests were present with attempt/Last-Event-ID pairs:

`0/null, 1/null, 2/base, 3/null, 4/only-2, 5/null, 6/null`.

Attempt 6 was already recorded as unexpected at sequence 75. Later entries in this same raw readback show further automatic requests, attempts 7–9 (sequences 78/81/84), all unexpected with null IDs. Those were subsequent server retries without another user stimulus, not part of the cutoff-76 receipt. Root later observed café mismatch, named-target-changed and async-failures-before-finish records; two SSE network errors followed. No Drain or ESM action occurred. Consequently this run does not establish the required six-connection cursor sequence, named no-swap, café behavior in the composed persistent case, or Finish/cleanup completion. The `[195]`/`[169]` server writes and rendered café do not prove browser read splitting or decoder behavior.

## Source-supported causal inference (not an independent runtime fact)

The runtime fact is two immediate attempt-0/attempt-1 GETs from one Connect click, both with null Last-Event-ID, before the first named receipt. A source-supported explanation is duplicate SSE trigger registration before the first response establishes an active SSE connection:

1. Pinned core constructor `src/htmx.js:176–180` registers `initialize()` for `DOMContentLoaded` while the document is loading; `initialize()` calls `process(document.body)` at `1250–1265`.
2. The classic fixture's body includes the synchronous core/SSE scripts followed by its module entry (`fixture/server-streams.lykn:82–85`). The observer module itself calls `htmx:process document:body` during `initialize` (`fixture/streams-observer.lykn:685`), before returning from the top-level awaited initialization in the classic entry. Thus there is a module-triggered process scan in addition to core's later DOMContentLoaded scan.
3. Pinned SSE code `dist/ext/hx-sse.js:400–406` rescans the root and descendants on every `htmx:after:process`. Its `processElement` (`336–345`) prevents adding a new trigger only when `element._htmx?.sse` already exists; that property is set inside response handling at line 145, after a request receives an SSE response. Before the first click/response, two process scans can therefore attach two trigger callbacks. Both callbacks can observe no active connection and issue a GET before either response assigns the SSE connection.

This causal chain is an inference from those exact source paths and is consistent with the two observed GETs and null cursor IDs. The receipt directly proves the duplicate requests; it does not by itself prove which of the two processing scans caused the duplicate callback registration.

## Limits and acceptance consequence

The persistent run stopped at its first named-target mismatch; no repair, retry, or Finish attempt is authorized by this evidence. Preserve the valid finite-only positive observation and the persistent failure separately. The final refinement cap remains in force: the duplicate-start behavior and the previously reported server body-reader cleanup gap return to CDC for explicit disposition. This report contains no independent CLI rerun, source edit, server action, or browser operation by CRC.
