# Stage B request, race, and history candidate 01

This bounded candidate lives under the separate iteration03 Stage B root. It was
built from the frozen Stage A Lykn source/config inputs; Stage A remains
untouched. It does not close HF-01 or HF-04. Root must exercise the real browser
against this exact candidate; CRC must independently reconcile the exact source,
output, and receipts before any claim.

## Candidate source

The source is `source-workspace/fixture/server.lykn` plus
`source-workspace/fixture/browser-observer.lykn`. The server still serves the
native `/` fixture through the original native handler. Stage B adds `/upstream`
(classic global activation) and `/esm` (ES module activation), direct read-only
serving of the three pinned upstream distribution files, request/cancel/error
routes, two history resource routes, one held A / immediate B `replace` race,
and `/stageb/observer-receipt` plus `/stageb/receipts`.

The Lykn observer captures actual htmx event values, the raw response state,
request headers and method, target changes, browser DOM text/identity, visibility,
and user agent. It posts each observed entry to the real local server, which
records the actual parsed receipt. Its request probe mutates the live request
headers in `htmx:config:request` and changes the swap target in
`htmx:before:response`; its cancellation probe calls `preventDefault` before a
request. These are source intentions pending browser reproduction.

No SSE runtime probe is in this candidate. HF-01 request/status, race, history,
SSE, HF-04 activation, and composition remain open pending further source and
browser evidence. The candidate embeds only the exact unmodified upstream
controls, served from `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`.

## Tool identity and checks

Compiler: `/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`,
SHA-256 `0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`,
Lykn 0.6.0. Deno:
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`, Deno
2.9.6.

Passed on the candidate source: `lykn fmt --write fixture/server.lykn
fixture/browser-observer.lykn`; `lykn check` (36 and 19 top-level expressions);
`lykn lint` (no findings). After removing only the Stage B owned
`target/lykn/build` and `target/lykn/dist`, real `lykn build` and `lykn dist`
both exited 0. Deno checked the real generated server and observer outputs with
`DENO_DIR=/private/tmp/lykn-p09-v4-s02-cc.iteration03-stageB.20261216/source-workspace/target/native-deno-cache`
and `deno check --config ./project.json --no-npm --no-remote`; exit 0.

Pinned upstream asset hashes: classic `htmx.js`
`2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3`; ESM
`htmx.esm.js`
`de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`; SSE
extension `hx-sse.js`
`e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39`.

## Scope limits

The browser has not run against this candidate yet. Static Lykn checks and Deno
checking generated output do not establish event order, canceled-request
absence, HTTP error behavior, target/identity outcomes, race replacement,
history restoration, extension activation, package consumers, or runtime SSE
behavior. No browser success or acceptance is claimed here.

## Final manifest and emitted review

The exact candidate workspace manifest is
`stageb-candidate01-manifest.sha256`, SHA-256
`bb75cc8abb2080350b0aace46d966154d18dc07989a9a93769bffb6069fb3868` with 35
paths. `shasum -a 256 -c` reported all 35 entries OK. Manual inspection of the
final compiler-owned observer output confirmed direct `document.getElementById`
lookups, event source/request/target values, exact `X-Lykn-Probe` header mutation,
`ctx.target` assignment, and live DOM fields. The first unissued manifest was
invalidated after the same manual review caught an earlier malformed generated
observer; no browser action used that earlier output.
