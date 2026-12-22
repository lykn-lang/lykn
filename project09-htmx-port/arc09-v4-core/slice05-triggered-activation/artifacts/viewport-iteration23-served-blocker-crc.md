# Iteration 23 served-graph blocker: independent source diagnosis

## Finding

The frozen viewport server cannot serve any of the 15 static JavaScript asset routes. `trigger-viewport-server.lykn:241–249` declares `static-response` async with `:returns :promise`, but its body awaits `Deno:readTextFile` and constructs a `Response`. The normal generated function at `trigger-viewport-server.js:242–255` is async, yet the return guard tests the constructed `Response` object itself with `instanceof Promise` and throws at line 254 (`staticResponse: return value expected promise, got object`). The awaited caller therefore rejects and Deno serves HTTP 500.

All 15 static asset routes use this same helper and await it: nine literal routes at source lines 286–302 (prelude, host, reader, three entry scripts, two upstream assets, classic candidate) and six candidate-module names in the allowlisted route at lines 304–308. The typed return guard runs after the file read and `Response` construction on each route. The real failing entry request is one such route; no app route was reached.

The accepted sibling `trigger-timed-server.lykn:357–365` uses the same async helper/body/call pattern with `:returns :any`; its emitted helper returns the constructed `Response` without the erroneous Promise instance guard. The smallest source correction is to change the viewport helper’s return annotation from `:promise` to `:any`. Existing callers already `await` the helper, so the emitted async `Promise<Response>` behavior remains intact. No host, product, compiler, or route change is indicated by this evidence.

## Observed failure and scope

The retained served-entry check reports the three entry module downloads failing with HTTP 500; the captured focused GET is `HTTP/1.1 500`, body `Internal Server Error` (21 bytes). Health is unchanged at zero attempts, arrivals, controls, and runs before and after. The final receipts read increments controls only for its own archival GET and contains no app entries or arrivals. The isolated process was stopped; the 39-entry staged manifest was rechecked with no post-run changes.

Direct inspection covered the generated helper and every route call site above, plus the accepted timed-server precedent. This confirms the generated failure mechanism and reachable route scope; it does not prove the proposed correction or successful served graph because no repair or rerun was authorized.

## Evidence boundary

The viewport server source/output are unchanged iteration22 inputs at SHA-256 `996389ef4672a9277ccbb80f5c7f9616b31fa5ce17b81bfae7decb7661efc822` / `7d903a106351233d43428a8fe87a47179b2b64a62bcdcd38c6fd5bea9ff43b24`. The host review remains separately clear at source `046c80091c1c070c52636801027b32b658694a0463730535f5ccc4e365f84302` and generated output `5a2bfa97edf49bfdf4950df185a0d8c3de273b0f8751333bca17d040e8372c0e`.

The retained viewport protocol run was bound to the pre-correction six-input set, including the server source/output above. A server source change would change that exact input identity. Its existing protocol result remains evidence for the old server bytes; this review does not claim protocol rerun or determine whether a later protocol run is required. The correct viewport HTML identity remains `9658952eb06be0db5422088efac2e29b426486995c9c1e4b5bac59679574b6b4`.

No source edit, test, server, browser action, or replay was performed by this reviewer.
