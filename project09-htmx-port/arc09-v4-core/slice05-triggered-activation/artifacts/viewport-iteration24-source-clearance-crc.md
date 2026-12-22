# Iteration24 viewport server source clearance

## Verdict

The one-line server correction is source/emission clear for the authorized follow-up real protocol and all-15 static-route check. This is not an HTTP, served-graph, protocol, or native browser result.

## Frozen pair and commit

- Commit `7abc072559251ad24559310695e30dd374902b58`, parent `fbe2be6e09368e6c81750d2d4548fc0f8f7d84ad`, tree `30e8ec1d569929122b3140ad4df7613a5a2c3eec`; assigned worktree is clean.
- Sole source path: `examples/htmx-v4-host/fixture/trigger-viewport-server.lykn`.
- Source SHA-256 `62cdba877adaef171b23ade8968eb9bf61bd8993c03cde92df52fee742c1d20b`.
- Normal emitted server SHA-256 `37f234af7f1961ef419b8273dd0ed2c22b55eb3788308799fb696caaa70653c4`.
- The only source change is `static-response` return annotation `:promise` → `:any`.

The generated function remains async, awaits the same text read, constructs the same native `Response`, and returns it without the invalid `instanceof Promise` guard. All nine literal routes and six allowlisted candidate modules still await this helper. The 39-file staged manifest passes. Its comparison with the pre-correction manifest has exactly the viewport server source/output changes; all other 37 entries are unchanged, including the accepted viewport host, prelude, package, and classic IIFE.

## Gates and retained history

The author-return at `/private/tmp/lykn-p09-s05-viewport-cc24/author-return.md` records source check 0, source lint 0, normal build first attempt EPERM/1 followed by the same narrow generated-target write retry 0, and generated Deno lint/check 0. Those original gate files remain retained in `gates01/`. The correction addresses the earlier observed static-route 500; it does not rewrite that failed observation or claim a successful route.

The retained protocol run was bound to the prior server source/output hashes, not this new pair. It remains historical evidence for its exact old inputs. A fresh protocol run on this corrected pair is authorized separately and is still required before any claim of current protocol behavior. The served route graph likewise remains unobserved by this reviewer. The separate repeated-target host finalizer finding is unchanged and still blocks native viewport release; this server-only clearance does not resolve it.
