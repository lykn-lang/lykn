# Prepared Slice02 feasibility handoff (v4.0.2)

**State: proposed, unissued, and unexecuted.** This is a bounded next-slice
design, not runtime evidence, approval to execute, or a feature claim. It is
based on the frozen identity and finite inventory in
`v4-release-manifest.md` and `v4-contract-matrix.md`. Proposed source home:
`release/0.6.x` at `c12e0da7373079be16b7f06a6cf45687a486242c`; v4.0.2 upstream
oracle: `b3ad39a947fe6ee48dd5e9958959e24964dac430`; package digest and full
file comparison are in the manifest.

## Shared evidence rules

Use the actual in-app browser, a real Lykn-authored loopback server, the exact
frozen upstream package assets, and freshly built Lykn outputs. Keep the same
server and endpoint model across upstream and candidate. Capture actual request
receipts, response bytes/headers, browser DOM/event observations, command
arguments/exits, tool/compiler identity and generated paths. Do not use a fake
server, test fetch mock, handwritten JavaScript, or Python for acceptance.
Mocks may be cited as upstream test provenance only. Every fixture source and
evidence file is Lykn or direct native command output; shell is limited to
simple lifecycle and invocation. No npm install is authorized or needed for
these sentinels.

Pin all outcomes to V4-* IDs. Keep the exact denominator distinctions:
1,846 lexical declarations (1,844 non-skipped plus two explicit skips), two
two-alternative trigger loop sites with possible dynamic registrations counted
separately, 88 runner files, 27 manual paths, three test/lib helpers, 128
versioned reference files, 28 docs/extension guide files, and all registry 73
files. Static counts do not mean executed outcomes. Preserve the complete
historical v2 outputs and HF rows unchanged; new candidate ledger rows are
V4-HF-01 through V4-HF-04 and must begin open.

## Sentinel A: native request, mutable context, selected fragment

Address V4-REQUEST-CONTEXT, V4-FORM-VALUES, V4-DOM-SWAP,
V4-HTTP-HEADERS-STATUS and V4-EVENTS. One real button submits to a loopback
endpoint returning a document with a selected fragment, a sibling that must
remain unchanged, and a receipt identifier. Record on the server actual method,
URL/query, content type, headers and decoded body. A real config-request handler
mutates a field through the live request context before request encoding; prove
both that the server sees the mutation and that the relevant event retains the
same live references at the documented phase. Compare the unconsumed raw
Response boundary and later body consumption against source order.

On the same route, cancellation must suppress the real request and preserve DOM;
a separately configured real error response must expose its status/body and
error/lifecycle events without a mocked fetch. Require successful response
selection to update only the target and retain sibling node identity. Record
event details and order, including which path runs when before:response is
cancelled. This is important because core `src/htmx.js:596` returns early when
that event is cancelled, bypassing response text and ordinary `after:request`,
then `:626` awaits `ctx.extensionPromise` before its final cleanup at `:626–638`.
Do not infer general event contracts from a single successful click.

## Sentinel B: aborted race and history re-fetch

Address V4-TRIGGERS, V4-HISTORY, V4-HTTP-HEADERS-STATUS and V4-DOM-SWAP. Use
real endpoints with server-controlled response timing: keep request A open,
start replacement request B, return B with a distinct target value, then release
A. Record server receipts and abort observation. The final DOM must retain B;
the old response must not overwrite it. Keep this separate from event cancellation
and from history restoration.

Using a browser-visible interaction, push two server-backed history states and
exercise back then forward. The server log must show the restore fetches and
their full/partial headers; the visible history element/body must match each
returned state. Compare status and cache behavior only from those receipts.
History restoration is not proven by writing history state or observing a
browser URL alone.

## Sentinel C: SSE cursor and early ownership release

Address V4-SSE-TAKEOVER, V4-SSE-PARSER, V4-SSE-CURSOR and
V4-SSE-ASYNC-CLEANUP. Preserve two distinct paths:

- For a finite POST response with `text/event-stream`, send one named event,
  keep the response open, and observe that the message arrives while the core
  request has released its ownership before EOF. Use request indicator removal,
  queue advancement, or another directly observed finally effect as release
  evidence; do not assume ordinary `after:request` fires. Source control flow
  shows the extension establishes `ctx.extensionPromise` and returns false
  (`src/ext/hx-sse.js:382–398`), and core waits for it after takeover.
- For persistent GET EventSource, independently observe one named event and
  one unnamed event that performs the documented swap; retain the connection
  until a controlled close. Have the real server record Last-Event-ID on
  reconnect for a normal ID, inherited ID, empty-ID reset, id-only field, and
  NULL-containing ignored ID. Empty ID must clear a stale reconnect header;
  NULL ID is ignored. Server replay/deduplication is server-owned and must not
  be claimed as client behavior. Upstream mock replay at
  `test/tests/ext/hx-sse.js:1440–1504` cannot prove this.

The upstream SSE parser updates cursor before dispatch (`src/ext/hx-sse.js:38–115`),
and ownership release is separate from stream completion (`:118–135`, `:290–327`).
Observe terminal cleanup, DOM removal, close/abort reasons and event/listener
order. Keep named-message timing, unnamed swap behavior, reconnect cursor, and
finite-stream ownership as separate assertions and evidence references. Do not
collapse them into one “SSE works” result.

## Sentinel D: Lykn runtime and actual staged package

Address V4-API, V4-EXT-HOST and V4-PACKAGE-FORMS. First build/stage from the
assigned clean Lykn source home using actual `lykn build` and `lykn dist`; retain
exact command output, failures, binary identity and paths under the source
home's ignored `target/lykn/build/` and `target/lykn/dist/`. Do not execute the
old v2 scratch binary or treat a copied source tree as output from the current
compiler. Package probes use a fresh isolated consumer with staged output.

Run four independently observed consumer cases: no import (zero retained
htmx contribution); root only; root plus same-release SSE; and a deliberately
broken sibling or unresolved import that must fail. Use actual resolver/build
output plus exact retained/bundled body evidence and runtime behavior; source-map
names alone are insufficient. Check cold ESM in a browser-global-free
environment, ESM with browser global adapter, classic IIFE global, SSE import
order/registration, duplicate registration result, repeated module loading and
distinct instances. The upstream ESM's appended `typeof window` adapter does
not show that initialization before it can import without document. Source
`registerExtension` returns false on denied/duplicate and undefined on success,
while declaration `src/htmx.d.ts:733` says void; retain that difference as an
observable/type obligation.

Use small Lykn specimens for live mutable host references, callback receiver,
Promise/finalization, ReadableStream and extension hooks. Real browser
observations own those claims. Core plus SSE are the target here. HxLive's
implementation remains Arc10-owned; its source/declaration inventory and
required core hooks remain visible. Do not claim that root source `deno.json`
currently exports SSE: at `c12e0da` it has only root `./mod.js`. Upstream
README's cold ESM, separate `browser.js` global and Deno `--format iife` recipes
are distinct delivery forms. The accepted v2 scratch had root and SSE in one
shape but its npm descriptor omitted SSE; its receipts are historical only.
A new bounded fixture/package surface is a proposed deliverable, not a source
home product feature.

## Explicit unresolved obligations and re-entry

These sentinels do not close full core parity, all 1,846 case declarations,
all package formats, arbitrary browser environments, CDN delivery, useful
declaration types, all extension consumers, HxLive, security completeness,
source-only helper replacement, application adoption, guide/book acceptance,
human acceptance or release. Browser native network timing and classic/ESM
format coverage remain to be proved in this bounded next slice. If a sentinel
cannot be made discriminating from the real substrate, retain the failed or
inconclusive artifact and leave its row open. Arc01 composition still requires
CDC/CRC review and the designated acceptance owner; this proposal alone is not
authorization to begin Slice02.
