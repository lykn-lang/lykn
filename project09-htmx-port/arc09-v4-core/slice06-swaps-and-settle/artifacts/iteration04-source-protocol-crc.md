# Iteration 04 independent source/protocol CRC

## Frozen binding

Clean source commit `1ff9c095c3d4b102fcc208dacf3a8340aa13d8bb`, tree `5a4a9929b4f3269713ffb8aa9967484f24edf54e`, has exactly the four authorized fixture paths and contiguous trailers. The reviewed pair02 bytes remain unchanged:

- `response-index.html` source: `5e8185e557a162e0d208eb4989fd2f47b14c1eca1284d71ce85c09ccd80d04ff`
- `response-host.lykn`: `2669c88ff6cc816f164f050c6125a7d039b3d00276c116ae7f4e5439be2d6398`
- `response-server.lykn`: `857b7d9b1ec25460e4ca6e56455e99bb12942169b0d3c93cb7e20b75b9cab3b2`
- `response-protocol.lykn`: `444ed5cc87d407ed5b2ed7ae99057d203eb4be78b4644aac5cbfb12bb42bc4ad`
- emitted host/server/protocol: `a26c3ad47884a2df1f326ae99dc0a3c5dc3eb3c89c606f142a0c00a38fd137e0`, `40fbbfa33375caa112763b105ab72122317b20e5a0251b029750004daddf3fda`, `025363568b352e22a7df93e86553d44c4d518a227f86a41fb47d28f82482381c`
- unchanged emitted reader: `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`

The final source check/lint and real example build are recorded; the build’s literal native event binds process 31970 to exit 0. A fresh Deno check of the host/server/protocol pair also exited 0. No claim is made here about broader generated lint diagnostics.

## Source and emission review

I found no deterministic source/emission blocker in the bounded delete-cleanup row. The fixture has a powered compound `hx-on` child within an otherwise unpowered delete target, with siblings and an outside source retained for identity checks. Registration is joined only after actual body processing and checks one callable native listener whose `fromElt` is that child and whose event name is `delete-probe`; readiness depends on the existing body, registry, helper, and registration states.

The emitted host checks the before/after cleanup order, connected child and target at both callbacks, retained raw/listener/context identity, powered-marker true then false, disabled source and owned indicator, and later detached target/child with the retained raw object. It also preserves sibling/outside identities and text, requires no before/after settle callbacks, one request/swap/finally path, and restoration of the original button and indicator. The `deleteStyleCallCount` final expectation is zero: pinned upstream built-in delete handling returns before extension `handle_swap` dispatch. The three guarded custom-style counters therefore should not increment for this path.

The server maps the row to `/response/delete-cleanup`, source `button#delete-action`, target `div#delete-target`, and an empty HTTP 200 response. The protocol checks wrong target and wrong source as 422, then the valid empty-body GET as 200 and `after-request`, `finally`, and `restored` acknowledgements as 200 at sequences 0, 1, and 2. Earlier cumulative cutoffs remain asserted.

## Original protocol evidence

The original protocol client event `protocol8275-retry-original-native-event.jsonl` (SHA `6291a7d63e9a0a9bd80ce8cbd60d78788e5269746399c2d7e0bfd04a3cf01c75`) records actual process 20284, exit 0. Its 4,822-byte stdout is `protocol8275-retry.stdout` (SHA `df43916c13c6ede040e75bc038bb77599628c11d627f137f0b0d06fb8fa893ff`); stderr is empty. The original server event `server8275-original-native-event.jsonl` (SHA `6bc827e24cbd0046371d09b286002e6dda6c64513340265233ba9eb6992c52f8`) records process 40389, exit 130. A contemporaneous `lsof` check found no listener on 8275.

The protocol result reports cumulative final counts of 11 application attempts and arrivals, 18 control and ACK attempts, 9 accepted and 9 rejected ACKs, with no server errors. The retained receipt shows the delete row’s actual valid request was GET `/response/delete-cleanup?runId=response`, empty body, `Accept: text/html`, `HX-Request: true`, `HX-Request-Type: partial`, `HX-Source: button#delete-action`, and `HX-Target: div#delete-target`; wrong-target/source requests were rejected. All three delete ACKs were accepted in the expected order. This is protocol evidence, not browser/IAB execution evidence.

## Tool and provenance limits

The Deno pair-check event `5b6aae14b388ea51ea656a5aad6149d8a90aa8c64a4ecda5d845be12a23dc4b5` records exit 0. The actual example-cwd protocol invocation used source-root paths in its declared read grant, while the executed example server, protocol, and reader bytes were independently hashed equal to the reviewed pair/grant copies (`40fbbf…`, `025363…`, `ace8ee…`). The grant entries were unused for those already-present example-cwd files; no distinct execution or byte variant is inferred. The initial TCP permission-denied attempt is preserved and is not described as connection refused.

This receipt clears source/emission and the real protocol component only. It contains no browser/native acceptance claim for the delete row or the wider S06 slice.
