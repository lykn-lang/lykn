# Project09 Slice02 iteration04 — request/activation candidate01

State: immutable source/output candidate, pending independent CRC review and
CDC release. This record does not claim runtime acceptance.

## Candidate identity

- Owned root: /private/tmp/lykn-p09-v4-s02-cc.iteration04.20261216
- Source workspace: source-workspace-candidate01
- Manifest: request-activation-candidate01-manifest.sha256
- Manifest SHA-256: e120d8e9c68916a4d3556c7b9ab2e9a0633c08c9250bfe988627b3f43a13f9d5
- Manifest rows: 29, covering source/config, all Lykn build outputs, the
  three exact upstream assets, compiler and Deno binaries.
- Accepted native source retained byte-for-byte:
  fixture/native-interop.lykn SHA-256
  6bac298c92df4038b39b60d870cc4a83c17723a4f86f0dc09f6a66134b7280ef;
  fixture/server.lykn SHA-256
  af7679fd3044ff10b6ef5d70ea25fbf204deb438b3a9b14d73a7fd136632fa9c.
- Source home: /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x,
  branch release/0.6.x, commit c12e0da7373079be16b7f06a6cf45687a486242c
  (clean at intake).
- Upstream: /private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream,
  commit b3ad39a947fe6ee48dd5e9958959e24964dac430 (clean).
- Exact served assets:
  dist/htmx.js SHA-256
  2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3;
  dist/htmx.esm.js SHA-256
  de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83;
  dist/ext/hx-sse.js SHA-256
  e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39.
- Compiler: /private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn,
  Lykn 0.6.0, SHA-256
  0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc.
- Deno: /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno,
  Deno 2.9.6, SHA-256
  b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71.

## Scope and source shape

Pages are served at /classic and /esm. HTML uses external module scripts only.
The classic Lykn entrypoint imports the shared Lykn observer, sequentially
loads the exact classic core and SSE assets as external scripts, records
bounded load/error outcomes, checks the observed core version 4.0.2, and calls
the actual global htmx.process only after those checks. The ESM entrypoint
imports the exact upstream default and shared observer, checks
window.htmx === imported htmx and version 4.0.2 before processing, then loads
the exact SSE asset with bounded native load/error events. It does not assign
or shim the upstream global. A script load event alone is not treated as
extension-registration proof; the later real request records the actual
Accept value with SSE loaded.

The first request form starts with probe=initial. Its real
htmx:config:request event mutates the actual FormData body and existing
ordinary request-header object through Reflect.set with literal
X-Lykn-Probe. The server parses the actual URL-encoded body, records actual
Content-Type and request headers (including Accept and absent conditional
headers), and returns a full response with selected fragment and decoy.
Client receipts capture actual selection, decoy presence, target, sibling
identity, response status/bodyUsed and event order.

The cancellation form calls native event.preventDefault() in
htmx:before:request; the server-wide request log makes correlated /cancel
absence observable. The error form reaches a real 418 response and records
response/error/finally events. Both cases record upstream-managed button and
indicator state during before:request and again after finally:request plus a
settlement task. The observer posts actual event/DOM/environment values with
bounded, acknowledged JSON receipts. Its receipt fetch aborts on its own
deadline or body-read error. Missing awaited htmx events reject with a
stage-specific error; the affected case reports the error and must stop. That
observation deadline does not abort an outstanding htmx request.

The server records each received request with run ID, sequence, path, method,
Accept and conditional HX headers. HX-Select is retained as a server
observation and should be absent under the pinned core's actual request
header construction. The SSE extension may append , text/event-stream to
Accept even for ordinary requests; the recorded value is the oracle, not an
exact text/html assertion.

This candidate covers request/activation, cancellation and error only.
Race/history and streams remain separate batches. No HF-01/HF-04 or HB row is
claimed complete by source presence or generation.

## Checks and limits

Final commands ran from
/private/tmp/lykn-p09-v4-s02-cc.iteration04.20261216/source-workspace-candidate01:

- lykn fmt -w fixture/browser-observer.lykn fixture/classic-entry.lykn
  fixture/esm-entry.lykn fixture/server-stageb.lykn — exit 0; all formatted.
- lykn check fixture/browser-observer.lykn fixture/classic-entry.lykn
  fixture/esm-entry.lykn fixture/server-stageb.lykn — exit 0.
- lykn build — exit 0; both workspace packages built under target/lykn/build.
- lykn fmt --check on the four authored Lykn files — exit 0.
- lykn lint on the four authored Lykn files — exit 0; no findings.
- With candidate-owned
  DENO_DIR=/private/tmp/lykn-p09-v4-s02-cc.iteration04.20261216/target/deno-cache,
  deno check --config fixture/deno.json on generated browser-observer.js,
  classic-entry.js and server-stageb.js — exit 0.
- The ESM browser entry's /upstream/htmx.esm.js specifier is a real
  browser-origin route. It was reconciled to the server's exact upstream
  route; no local mirror was created and no direct-file Deno check result is
  claimed for that browser module.
- No tests, server start, or browser run occurred in this candidate. Root owns
  the browser. No runtime outcome is claimed.

Draft syntax errors during authoring were corrected before this freeze; those
failed draft outputs were not acceptance candidates. Iteration03 Stage B
overwrite/loss remains recorded separately and was not reconstructed or
modified here.

## Guard before runtime

CRC must independently review this exact manifest/source/output/upstream/tool
identity and report findings only. CDC must explicitly release the candidate
before any server starts. The planned narrow server invocation is Deno with
--config ./fixture/deno.json, --allow-net=127.0.0.1:8115 and --allow-read
limited to this candidate's target/lykn/build/htmx-fixture and pinned upstream
dist, using the candidate-owned DENO_DIR. No unstable or broad permission
flags are intended.
