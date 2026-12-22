# Iteration 04 upstream native CRC

## Scope and binding

This is the upstream editable delete-cleanup case only. It is not a candidate-runtime or full S06 acceptance. The run used clean source commit `1ff9c095c3d4b102fcc208dacf3a8340aa13d8bb`, tree `5a4a9929b4f3269713ffb8aa9967484f24edf54e`, and the seven-file manifest `f3aa6cf8ad2310485b7b8b7d78db81b363e6f717b51af1e36aeb4fca0127571e`. Root’s primary is `terminal8276/operator-primary.md`, SHA `27b29874a6dbe602ed4db8f7ccbca146f44994cea81d08e0d29377708ec7352d`.

## Native observation and wire

Root’s original native trace event is `browser-trace-original-mcp-event.jsonl`, SHA `556c5e1935d128aa5a4f8c3520a61b133d905dc98f11ce2e38e638d209587c4b`; the primary reports 34 trace rows. The observed sequence had one actual body process and one retained callable `delete-probe` compound listener on the powered child. Registry and helper were clicked once each; the child event was not dispatched. One delete action produced one empty native fragment with `delete` and `swapEmpty:false`.

The trace and live DOM observations report the ordered before/after child cleanup callbacks while connected, retained child raw/listener identity, powered marker true then false, and disabled requester plus owned indicator at both callbacks. The request’s original target was detached while the original requester stayed connected as source. The later DOM showed target and child absent, original siblings adjacent with their text preserved, outside text unchanged, and requester/indicator restored. There was one request/swap/finally path, zero custom `handle_swap` calls, and zero settle callbacks. The response was empty, raw and mutable 200, status swapped. Three accepted ACKs completed at sequences 0, 1, and 2. Console warning/error counts were zero.

The original terminal health body (124 B, SHA `c16d9125386ccebc50c4f04499c9996cb2db04aa9a822a9e4f3f79dfc9de7e53`) reports one attempt/arrival, three control/ACK attempts, three accepted ACKs, and no server errors. The original receipts body (3941 B, SHA `36255a2286616976defaaf6317c1b965734c7307e55fb83764abe3af2d1d79ac`) records the actual GET `/response/delete-cleanup?runId=response-upstream-esm`, empty body, null request Content-Type, `Accept: text/html`, `HX-Request: true`, partial request type, source `button#delete-action`, target `div#delete-target`, and exact current URL/nonce. The three actual control POSTs used the expected run/case/nonce, header and body; each was accepted with HTTP 200 in the expected order.

## Limits and shutdown

The cleanup callbacks do not receive `detail.ctx`. The host assertions use the context saved from before-swap and measure same raw/listener identity and the real resource flags; this receipt does not claim an independently passed cleanup-context identity argument. No post-cleanup event dispatch was attempted, so listener behavior after removal remains unmeasured. Root performed no reload, replay, or extra business action.

The original server process event records PID 12009, session 3359, and exit 130 after the controlled stop. The post-stop listener check found no listener on 8276; staged hashes remained valid. This receipt records only the upstream case and the observed evidence above.
