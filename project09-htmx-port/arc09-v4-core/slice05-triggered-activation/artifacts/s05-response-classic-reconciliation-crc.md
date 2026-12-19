# S05 response-classic regression reconciliation

## Frozen input and reader

The retained native primary is
`/private/tmp/lykn-p09-s05-response-run.FKeRZAFq/response-classic-iab-primary.md`,
SHA-256 `711b98da599c0ec555d17fa8bde0f62a364f4007efce7ec9a05c6a34e28d0635`.
The frozen root's 32-file manifest passed; fixture, target, upstream and
response server match the accepted S04 response root, and candidate19 plus
classic.js match the reviewed c7 stage02. The lane is bounded to that exact
candidate-classic graph and original response fixture.

For offline server receipt checks I copied the prior Surface Lykn response
reader into `/private/tmp/s05-response-classic-reconcile/`, changed its input
root and current nonce, and copied in the exact retained `final-health.json`
and `final-receipts.json`. The adapted source SHA-256 is
`66687f4d3fd0280ea097b2788d599abb12861df338ad675a4c7bb963cb79d5cd`;
normal emitted output SHA-256 is
`44394c77a8acea5082dba79c7631a8949c995091824189b7e752f99817c8c32e`.
It parsed the original receipt files; it did not generate data or contact a
service.

Actual commands, cwd `/private/tmp/s05-response-classic-reconcile`:

```text
./lykn check inspect-response.lykn
./lykn compile inspect-response.lykn -o target/inspect-response.js
./deno run --config deno.json --lock=inspection.lock --allow-read=/private/tmp/s05-response-classic-reconcile target/inspect-response.js
```

Check, compile and Deno run exited0. Compile had two unused-function warnings
(`require` and `read-json`); they are retained. The run emitted 61 lines /
3933 bytes with empty stderr; stdout SHA-256 is
`5ce4e337d6c529bf1a6ca05a7fb9a78efacb8399b306c1a6473597024ff192da`.
Actual final health SHA-256 is
`3360d65344fde624616cb837b7cf001e78f0b02acaed20ac7e52694d1a006300` and
final receipts SHA-256 is
`f42dee43242fd222ec006976170e0a1ddad6009a23208086aba515baa1dc809f`.

## Receipt findings

Health and receipts agree on 15 application attempts, 15 application
arrivals, 45 control attempts, 45 acknowledgements, 45 accepted ACKs and zero
server errors. All 15 attempts equal their corresponding arrivals. The
reader checked each sequence, method, route, run ID, case order, query,
request body, Accept and content-type, HX request type/source/target, and exact
current URL with nonce `s05-response-c7-0001`. It also checked all 45 ordered
ACKs for matching case/run/nonce/stage, progress and stage headers, accepted
status200, and exact equality to the accepted-ACK array.

The 15 rows are the expected ordered route matrix: header, mutable, exact
status, pattern status, broad no-swap, exact no-swap, 203, 204, reserved
outerHTML, raw trigger, comma trigger, completed, detached, custom and
returned-button. The exact unchanged server source maps application response
statuses to 200, 200, 200, 202, 201, 201, 203, 204, then 200 for the remaining
routes. These are source-derived route statuses correlated with the actual
arrival sequence and primary's browser effects; the final server receipts
store application request/arrival data and the separate 45 control ACKs, not
a per-response-status array. The primary records that the mutable raw200
response was observed as status418 by runtime, with one response-error and
the expected rendered body. Control ACK responseStatus200 is distinct from
application response status.

The native primary separately records the actual 17 actions, six API keys,
four one-time init callbacks, 15 HTTP application cases, 45 accepted ACKs,
15 finally/restoration observations, target effects and no unexpected browser
errors. These browser observations are not inferred from the server reader.
Post-action health reports 15 attempts/arrivals and 45 accepted control ACKs;
it is not expected to be pristine after the run.

This reconciles the bounded response-classic predecessor regression only.
It does not close an S05 RF row or establish broader trigger-family behavior.
