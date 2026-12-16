# B/D iteration06 independent source/output guard (CRC)

## Frozen identity

- Candidate: /private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/source-workspace.
- Source/build/dist manifest: records/bd06-freeze-manifest.sha256, SHA-256 d51d1f9cdf9e5afc395f024bbbb762e0cefbe7346abb27670d92a156cfb009e9, 99 entries. Verified successfully from the candidate root.
- Sorted inventory: records/bd06-file-inventory.txt, SHA-256 99aed9431aa9e53756309b0a23e99d4e16cca9e06985949e9c471301009f6543, 99 files. find . -type f | sort matched the inventory exactly from the candidate root.
- Freeze packet: records/bd06-freeze-packet.md, SHA-256 dbb2836b099bdff61e825a3908ce41bbeaf53e19398721674284417a6fa94137.
- Captured command/evidence records: records/bd06-records-manifest.sha256, SHA-256 d7d58f449c3ab1fe4afba50b14bb0488b91777c6724dae1428ec4bf26e86edf4; its entries verify. This batch contains actual captured stdout/stderr/exit records. CRC did not rerun generation or Deno commands.
- No server or browser run occurred in this frozen B/D root before this review.

## B: blocker, no native release

A definite emitted return-type guard prevents B's asset routes from working:

- fixture/racehistory-server.lykn:120–125 declares serve-file as async with :returns :promise, but its body resolves Deno:readTextFile and constructs/returns a Response.
- Emitted target/lykn/build/htmx-fixture/racehistory-server.js has async function serveFile(...); after constructing that Response, it checks that the resolved value is instanceof Promise. The response is an object, so the helper throws serveFile: return value expected promise, got object.
- The route asset branches await serveFile for the pinned upstream scripts and generated B entry/observer modules. Both classic and ESM race/history pages require these routes; the B entry cannot load the core/SSE code and its module graph cannot become active. The recorded Deno check does not catch this runtime return guard.

Therefore B is not eligible for native release from this frozen candidate. Its authored A/B event, retained context/request identity, late-attempt gate, history selectors and server receipt paths are otherwise source/output coherent, but they cannot be credited without served modules. No server/browser action is authorized for B; the browser-origin ESM TS2307 check remains a separate documented local-Deno limitation.

If a separately authorized future run is ever performed on a valid candidate, the A/B clicks must be issued back-to-back in one browser automation batch, with no tool wait or human pause between them. The server holds A for only 8 seconds. Wait for the actual B DOM event and the correlated server late-attempt ACK/readback afterward; a client-side release request alone is not the late-attempt witness. This is operational guidance, not permission to retry this freeze.

## D: terminal native ErrorEvent gap and scoped observation eligibility

The D source/emitted paths correctly implement the actual registration wrapper (receiver-bound Reflect.apply with unchanged original arguments/result), same-URL ESM bridges and natural pre-assignment global comparison, later distinct classic host, real processed request/target/server headers, and cleanup after the mode outcome. The shared bounded-json-body is emitted as an actual body reader with a 5-second reader.read() deadline, bounded 1-second cancel settlement, timer clear and releaseLock() cleanup. D's server maps timeout/malformed receipt bodies to negative ACK responses. All three entry modes separate resultCell/failureCell, run cleanupDelivery in finally, append cleanup evidence before the final receipt, wait for receipt ACK, and only then set a terminal status. ESM resolves the cell to the actual button and binds its native .remove() receiver; classic/negative/ESM remove the exact request listener and restore the original registration method.

One source-level terminal predicate gap remains: errorEvents is populated by a real global window ErrorEvent listener and included in the final receipt, but classic and ESM completion conditions do not require errorEvents.length === 0. loadScript resolves load on a native script load event even if that script also raised a runtime ErrorEvent. Thus an unhandled native runtime error can be recorded while the source still displays classic complete or esm/classic identity complete if the later request and cleanup predicates pass. Negative mode checks only that the first captured native event has errorName === ReferenceError; it does not require that it is the genuine early /upstream/hx-sse.js htmx is not defined event, exactly one expected pre-recovery error, or no subsequent native errors. Its failureCell catches thrown fixture errors, not unhandled native Window ErrorEvents. This leaves the issued keep the genuine early SSE ReferenceError separate from unexpected errors terminal criterion incomplete.

This does not prevent a scoped root-owned observational run of D from producing useful actual browser evidence, but it cannot close D by source terminal status alone. The root operator must independently require all of the following from actual receipts, DOM and console before crediting a mode:

- Classic and ESM: errorEvents is empty and there are no unexpected browser console errors, in addition to actual registration/identity/request/header/target checks and all cleanup flags/errors.
- Negative: exactly one genuine native early ReferenceError from the upstream SSE script before core recovery, with the actual htmx is not defined source/message correlation; no further native ErrorEvents or unexpected console errors after that; actual recovery/request checks and all cleanup flags/errors.
- Every mode: cleanup completed without errors, final receipt was acknowledged after cleanup, and the page's complete marker agrees with the receipt. If any criterion differs, the mode fails even if the page displays completion. No retry on this frozen candidate.

Those manual checks are a bounded evidence-protection condition for an observation, not a claim that the source terminal predicate is correct. Full D acceptance/closure remains open at the final refinement cap.

## Shared reader and package/local-check limits

The emitted shared reader's successful and timeout branches were inspected: reader acquisition, read() deadline race, cancellation bounded to 1 second, timer clear and reader lock release occur; cleanup failures are preserved and rethrown. This closes the earlier client-timeout-versus-server-body-read gap for source shape, but CRC has not exercised a stalled/malformed HTTP body.

Local Deno checks of both browser ESM entry graphs retain the recorded TS2307 file-URL failure for /upstream/htmx.esm.js; no generated mirror/rewrite was used. This is not evidence that the browser HTTP graph fails. Actual browser module routing remains unobserved. The full merged workspace build/dist, root-owned runtime receipts, and separate Arc01 composition/HB review remain mandatory. The unrelated C06 classic persistent failure and C06 body-reader cleanup blocker are not B/D evidence and remain separately recorded.
