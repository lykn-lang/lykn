# CRC backend proposal review 01

## Exact input

Reviewed frozen directory `/private/tmp/lykn-p09-s02-fixture.jIcyBD/frozen-backend-cases-01`. `inventory.sha256` digest: `80a1104ddfc4082e412c2c69aa00b7ffd81df0fcb0e00091cba10764d18873ea`; `sha256sum -c inventory.sha256` passed for all 36 entries. Four backend-source digests match the supplied handoff:

- `examples/htmx-v4/README.md`: `6857bdec87703a9715c1806d7e6fe0c1b6bbd49ac9af9e8172ed94ea435ea9fc`
- `fixture/main.lykn`: `cff93e85132b66fe5bd8991ff625ae5eeb1ff8417a791582772957b60e79b6c0`
- `fixture/protocol-check.lykn`: `4cbd5a2d226efda9284bf47814de49af479abbcf26cd4def5d80bf379f8074a0`
- `fixture/receipt-reader.lykn`: `d892ed7f0d7e96a59b103a5346f9b407605f5486fc7458ae66d08b3e64370cf6`

Upstream pin is `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream` HEAD `b3ad39a947fe6ee48dd5e9958959e24964dac430`; upstream htmx source SHA-256 `479f2bebbfaae2d6d20579b21adc38fdfcd21215842fa4faa78180764265095b`. Proposal-generated Deno build files and parser inputs are included in the verified 36-entry manifest.

## Review result

No blocking backend defect found in this frozen proposal. It is ready to compose with the corrected frontend and proceed to the assigned real loopback protocol check. This verdict does not claim that the protocol check has run or passed, and it does not accept browser/runtime behavior or any S2 RF.

Static review traced `handle-request` → traffic accounting/body read → `dispatch-response` → route response → completion receipt; `handle-ack` joins one run's expected request to the actual global-entry delta and source-owned response status/body; `multipart-receipt` reads actual request bytes with `bounded-body-bytes`, then reconstructs a native Request with the received boundary and parses with `Request.formData()`/`File.arrayBuffer()`. All executable Lykn callees are emitted as module-level functions in the real Lykn compiler output, including `compareRequest`, `multipartReceipt`, `handleAck`, `dispatchResponse`, and `handleRequest`; Deno.serve receives `handleRequest` directly. The eight `target/esbuild-parser/*.js` inputs are parser-only evidence and were not treated as reachability evidence.

The exact route surface has fixed static GET path allowlisting plus explicit route matches for upstream/candidate assets and `/request/*`; user-supplied asset names are not used, and unknown paths return 404. Method/query/body/header/status specifications are literal in `case-specs` and compared against actual Request/Response observations; no-request cases use a zero global-delta assertion. Startup profile meta is inserted by `profile-meta` before the HTML's runtime-script placeholder, with fresh-run metadata recording the selected profile. Multipart expectations check boundary presence and the two repeated `upload` files' names, types, sizes, and exact bytes. Reader limits are 65536 bytes, 5000 ms read deadline, 1000 ms awaited cancellation bound, lock release, and explicit cleanup-error propagation. `/ack` bodies use the same bounded text reader before JSON parsing.

The README says the loopback server and protocol checker must be run from the example directory; asset roots/classic bundle path are explicit args and Deno read/network permissions are explicit in the recipe. No fake service, DOM, or parser is used in this backend proposal.

## Evidence limits and preserved provenance

The frozen helper's `build.stdout` records the real Lykn build result; `main-check` and `main-lint` logs record focused source checks; `parser.stdout` records esbuild parsing all eight emitted JS entries. These are author-executed records, not independently reproduced here. This review only inspected source, emitted output, hashes, and logs. No server was started and no native HTTP was sent. The initial frontend `index.html`/`observer.lykn` bytes in this freeze are earlier handoff inputs, not final browser-readiness evidence. Previous initial fixture failures and the held-body checkpoint remain at the strengths and caveats recorded in canonical `fixture-checkpoint01/02`; none are replaced by this proposal review.
