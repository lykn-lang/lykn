# Race/history candidate01 freeze record

Date: 2026-12-16

## Identity and disposition

This is the separate iteration04 race/history batch root:
`/private/tmp/lykn-p09-v4-s02-cc.iteration04-racehistory.20261216`.
Candidate01 was frozen after source generation and source/output inspection.
Manifest: `racehistory-candidate01-manifest.sha256`, SHA-256
`07bcf955e648e83bd90d397fbd14dcfc470c29f45035ff0e6f5dadf1a2058fdb`, 26
entries; all entries passed `sha256sum -c` at freeze. This is a static-source
candidate only. CRC findings-only review and CDC release are pending. No server
was started and no browser action was performed. No runtime behavior or
acceptance is claimed.

The request/activation candidate01 root remains unchanged. This batch copied
its source/config inputs only, with no target output:
`/private/tmp/lykn-p09-v4-s02-cc.iteration04.20261216/source-workspace-candidate01`.
New Lykn files are `fixture/racehistory-server.lykn`,
`fixture/racehistory-observer.lykn`, `fixture/racehistory-classic-entry.lykn`,
and `fixture/racehistory-esm-entry.lykn`. All generated JS is under
`target/lykn/build/htmx-fixture/`. The three upstream assets and exact compiler
and Deno binaries are included by hash in the manifest.

## Source and generated witnesses

The named route table serves race, history, receipts, browser entries, and the
three pinned upstream assets. A and B are distinct enabled buttons using
`hx-sync="#race:replace"` and the same result target. A's server handler holds
its response; the bounded server-side timeout produces a recorded 504 cleanup
outcome. The Lykn observer waits for B's actual final event after seeing B's
actual DOM swap, then posts the release to the real server. It awaits the
release acknowledgement and A's actual finally event, and records A's native
request signal plus the final B DOM discriminator. Client ctx/request object
references are retained from actual request events and emitted comparisons
are `===`, guarded by non-null object checks.

History routes return full HTML pages with a matching `hx-history-elt` pane.
The controls and observer are siblings outside the pane. Genuine GET requests
use `hx-target`, `hx-select`, and `hx-push-url`; the driver contains no History
API calls. Server records actual request path, query, method, HX headers,
sequence, and response status. Browser receipts capture URL, pane text, and
sibling identity. Root owns native Back/Forward actions and must reconcile
their actual receipts; no such action has yet occurred.

Static source anchors in the pinned upstream checkout
`/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`, commit
`b3ad39a947fe6ee48dd5e9958959e24964dac430`: `src/htmx.js:90-115` performs
replace by aborting the current request; `:547-559` supplies the request abort
callback; `:695-704` selects the shared queue. History restore is implemented
at `:1643-1663`, with the full-page selected pane and restore header; normal
history update is at `:1700-1719`. Public source references are
`www/src/content/reference/01-attributes/22-hx-sync.md:20-27`,
`16-hx-push-url.md:6-9,34`, and
`34-hx-history-elt.md:6-12,26-46`.

## Commands and outcomes

Compiler: `/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`, Lykn 0.6.0, SHA-256
`0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`.
Deno: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, Deno 2.9.6, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

- `lykn fmt -w` on the four new Lykn files completed; later `lykn fmt --check`
  passed.
- `lykn check` on the four new Lykn files passed (29, 34, 4, and 9 top-level
  expressions respectively).
- `lykn lint` on the four new Lykn files passed with no findings.
- `lykn compile` emitted all four final generated files under the owned target.
  Compiler warnings about unused parameters/closure-visible bindings were
  preserved in command output; no warning was suppressed.
- With candidate-owned `DENO_DIR`, Deno 2.9.6 `deno check --config
  fixture/deno.json` passed for generated server, observer, and classic entry.
- The local-file `deno check` for the generated ESM entry failed as expected
  for its browser-origin absolute import:
  `TS2307 Cannot find module 'file:///upstream/htmx.esm.js'`. This is not
  silently skipped or treated as an ESM success. Static server routing maps
  `/upstream/htmx.esm.js` to the exact pinned asset; CRC must inspect that
  graph. A real HTTP-module check can only follow CRC guard and CDC release.
- During authoring, early direct compiles exposed unterminated source forms,
  and the first generated Deno check exposed malformed async `serve-file` and
  catch output. Those drafts were corrected before freeze and are not acceptance
  candidates; this record retains their outcomes.
- No tests, server start, browser run, package build/dist, source integration,
  or product acceptance occurred in this candidate.

## Guard and required next evidence

CRC must independently review this exact 26-entry manifest, source-to-output
bindings, route graph, request/context references, gate deadlines/cleanup,
receipt acknowledgement, and history selectors/headers. Findings only; no
reviewer fixes. CDC must explicitly release before any server start. Root alone
owns in-app-browser actions. Root should verify server `A-entered` and
`A-late-response-attempt` receipts, the native A abort signal, B retained DOM,
and actual history refetch headers/status/URL/pane/sibling through native
Back/Forward. Any timeout or nonmatching observation is inconclusive/failure.
