# Request/activation runtime reconciliation and HB replay

## HF-01 request/activation evidence

The exact 29-row candidate manifest remained unchanged at SHA-256
`e120d8e9c68916a4d3556c7b9ab2e9a0633c08c9250bfe988627b3f43a13f9d5`.
Root's IAB records are:

- Classic: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration04-classic-request-iab-receipt.md`, SHA-256
  `84f635a06382a221daba96777247d7e44ebea1c0cf93eb40c9349021d8fb0c2f`.
- ESM: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration04-esm-request-iab-receipt.md`, SHA-256
  `152053a3ce36357419cd776564c741b28963873492b8acf6ff622e1fb7d93fe3`.
- Independent raw server captures: classic cutoff15 JSON SHA-256
  `87872eeeeee38d07e22dea52f8aa9c8a475b47229f37de4f40da7f0b2e41cc74`;
  final ESM cutoff27 JSON SHA-256
  `3028b5b7bc3902e206826010598b238a3e9b1f97b71f572aeef8239f2683db57`.

Both browser runs observed actual classic/ESM activation and three distinct
native controls once each. The server records show the actual POST body
`probe=changed-by-config-event` and matching `X-Lykn-Probe` header, actual
URL-encoded content type, request source/current URL/target/request type,
`Accept: text/html, text/event-stream`, and absent `HX-Select`/`HX-Boosted`.
The `/probe` response selected `selected-response`, removed the decoy, and
retained the same sibling. `Response.bodyUsed` was false before response-body
consumption and true after. Browser receipts retain source/context-derived
fields and ordered config-request, request, response, swap and finally events.
The real cancellation was `defaultPrevented=true`, with no correlated `/cancel`
through the respective server cutoff. The error control reached actual HTTP
418, emitted `htmx:response:error`, swapped `actual-418-error`, retained the
sibling and completed the later control/indicator release. The browser
console/error queries were empty in the recorded runs.

This is adequate evidence for HF-01's bounded request-context mutation and
effect on the actual network request. The fixture did not record a direct
object-reference equality boolean for `ctx` or `ctx.request`; consequently,
this report makes no same-reference identity claim beyond the witnessed
mutation of the event's actual request object reaching the server. Both modes
record a later fixture `probe:settled` observation after a zero-delay task;
neither packet contains an observed `htmx:after:settle` event. The actual
post-finally enabled/hidden state is supported; no after-settle event claim is
made.

This closes only the request/activation portion of the HF-01 A witness. HF-01
still needs race/history and Sentinel C stream evidence. HF-04 and final HF-03
remain open.

## HB same-receipt discriminating replay

The comparator is one small surface-Lykn predicate over the immutable ESM
server receipt packet above. It selects `probeRequests[1]` (run ID
`23c597d9-150b-45be-a847-d3bc9811219b`) and tests only whether the actual
`probe` field equals the supplied expected value. The same compiled comparator
and same receipt bytes were used both times; the only changed input was the
expected string.

Comparator source SHA-256:
`2344de46f199a1da4a54810c0ee90ce9a0e74c62f3da6a1e0229f75cd40c5b92`.
Generated JS SHA-256:
`7e76e627e94b5f2ad095ccd46b0ce278bcc16c4aa11087a0c7725b01d7f889bf`.
Receipt SHA-256 for both runs:
`3028b5b7bc3902e206826010598b238a3e9b1f97b71f572aeef8239f2683db57`.
Compiler binary SHA-256:
`0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`.
Deno binary SHA-256:
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

Compile command, cwd `/private/tmp/lykn-p09-v4-s02-crc.20261216`:

```text
/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn compile hb-request-receipt-comparator.lykn -o target/hb-request-receipt-comparator.js
```

It exited 0. The two direct native Deno invocations from that same cwd were:

```text
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-read=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/request-candidate01/esm-receipts-cutoff27.json target/hb-request-receipt-comparator.js changed-by-config-event
```

Output: actual and expected were both `changed-by-config-event`, accepted
`true`, exit 0.

```text
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-read=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/request-candidate01/esm-receipts-cutoff27.json target/hb-request-receipt-comparator.js intentionally-different-expected-value
```

Output: receipt hash and actual value were identical; only expected changed,
accepted `false`, exit 1. This demonstrates a discriminating predicate over
the same actual receipt; it is not a general validator and does not close HB
composition or other HB rows.
