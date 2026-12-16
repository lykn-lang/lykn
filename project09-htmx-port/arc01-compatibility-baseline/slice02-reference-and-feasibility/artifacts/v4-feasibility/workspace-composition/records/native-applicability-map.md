# Native and generated module applicability map

This file maps retained native records to the exact source and emitted modules in
this composed candidate. It reports byte applicability only; it does not combine
servers or upgrade historical outcomes into a composed acceptance result.

## Workspace and package graph

The composed source/config input population is 29 files: 25 `.lykn` files (22
under `fixture/`, three under `lib/htmx/`), plus `project.json`, fixture
`deno.json`, fixture `deno.lock`, and library `deno.json`. The B/D fixture
descriptor is retained: package `@fixture/htmx-fixture` version `0.0.1`,
`lykn.kind=runtime`, `exports=./server-stageb.js`. C's descriptor had the same
name/version/kind but `exports=./server.js`; it was not copied. The native
server files remain independent entrypoints. No combined router/runtime is
claimed.

Each fixture source `fixture/<name>.lykn` maps to
`target/lykn/build/htmx-fixture/<name>.js` and, in dist,
`target/lykn/dist/htmx-fixture/<name>.js` plus `.d.ts`. Each marker source
`lib/htmx/{helper,mod,sse}.lykn` maps to build and dist members under
`htmx-feasibility/`. Actual input, build and dist names/hashes are in
`source-input-inventory.txt`, `build-dist-inventory.txt` and
`source-workspace-manifest.sha256` (115 rows: 29 inputs + 29 build files + 57
dist files). Per-source and per-emitted hashes are retained in
`current-source-and-build-hashes.sha256`.

`diff -qr` comparisons establish that every shared generated fixture build file
between the composed candidate and B/D is byte-identical; the only build-file
additions are the four C stream outputs. Compared with C, every shared build
file is byte-identical; the only additions are B/D's 18 fixture outputs and
`delivery-observer.d.ts`. Dist comparison with B/D adds the C stream JS and
`.d.ts` files and a new build stamp; dist comparison with C adds the B/D JS and
`.d.ts` files, the B/D fixture descriptor, and a new build stamp. Stamps differ
as generated metadata. The marker build member is byte-identical to B/D; the
marker dist member differs only in `.build-stamp`. The staged marker package
matches CRC's independently checked package byte-for-byte except `.build-stamp`.

## Exact module-to-native-record relationships

| Specimen | Source / emitted server | Browser modules and served paths | Native record and applicability |
|---|---|---|---|
| HF-01 A request/activation, candidate01 | `fixture/server-stageb.lykn` → `server-stageb.js` | `browser-observer.lykn`, `classic-entry.lykn`, `esm-entry.lykn` → same-named JS; routes `/classic`, `/esm`, `/probe`, `/error`, `/receipts`, `/browser/{browser-observer,classic-entry,esm-entry}.js`, and `/upstream/{htmx.js,htmx.esm.js,hx-sse.js}` | Current four Lykn sources and four built JS modules compare byte-for-byte with `/private/tmp/lykn-p09-v4-s02-cc.iteration04.20261216/source-workspace-candidate01`, the original 29-entry manifest `e120d8e9c68916a4d3556c7b9ab2e9a0633c08c9250bfe988627b3f43a13f9d5`. Actual classic and ESM once-per-control IAB receipts are retained at `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration04-classic-request-iab-receipt.md` and `hf01-iteration04-esm-request-iab-receipt.md`; their hashes are in `a-request-activation-identities.sha256`. Both record request, pre-request cancellation, and actual HTTP 418/error observations. The original A freeze had no inherited fixture lock; this composition's later B/D lock is a qualified metadata addition, not part of that A native snapshot. |
| Accepted HF-02 iteration03, A | `fixture/server.lykn` → `server.js`; `fixture/native-interop.lykn` → `native-interop.js` | `/interop/native-interop.js`; server serves `/` and `/interop/receipts` | The current two Lykn sources and generated JS compare byte-for-byte with candidate03. Their hashes match the candidate03 handoff. The retained receipt is `hf02-iteration03-candidate03-iab-receipt.md`, hash `cf86cb6b93246625e8caced5b8180ea93def922ce98d42269f65d524e816a650`; that receipt records all four probes and server events through sequence 30. This supports A-only applicability, not a combined router claim. |
| HF-01 iteration06 C, streams | `fixture/server-streams.lykn` → `server-streams.js` | `streams-classic-entry.js`, `streams-esm-entry.js`, `streams-observer.js`; actual route source maps `/assets/htmx.js`, `/assets/htmx.esm.js`, `/assets/ext/hx-sse.js`, `/browser/streams-{classic-entry,esm-entry,observer}.js`, and `/streams/{finite,persistent,receipt,ack,receipts}` | All four C-owned Lykn modules and generated outputs are byte-identical to C06. `hf01-iteration06-classic-streams-iab-receipt.md` hash `6365c96a59535df67e8494ed056a6c77b70acce258514a326d1dc4a789f3567a` and raw JSON hash `6036f229dba78310dee03dbbbcb253b126aa357719401cd7055124831201f21c` record one finite positive flow and a persistent failure: the single click created two initial GETs with null cursors, then unexpected attempts/cursor progression and client mismatch. No Drain/ESM run occurred. CRC also retains the C06 request-body reader cancellation/release gap. |
| HF-01 B, race/history | `fixture/racehistory-server.lykn` → `racehistory-server.js`; observer and classic/ESM entry sources map to same-named generated files | `/racehistory/{classic,esm,a,b,release-a,late-attempt,receipt,receipts}`, `/history/{one,two}`, `/browser/racehistory-{observer,classic-entry,esm-entry}.js`, `/upstream/{htmx.js,htmx.esm.js,hx-sse.js}` | No native B run is claimed here. The frozen B/D source has a concrete emitted blocker: `serve-file` is annotated `:returns :promise` in Lykn while its body constructs a Response. Emitted `racehistory-server.js` checks the returned Response with `instanceof lyknIntrinsicPromise0` and throws. Asset routes call this helper, so the current frozen B asset path cannot serve its browser files. The composed build preserves these exact bytes; no repair was made. |
| HF-04 iteration06 D, delivery | `fixture/delivery-server.lykn` → `delivery-server.js`; bounded reader in `receipt-body-reader.lykn` → `receipt-body-reader.js` | `delivery-{observer,classic-entry,negative-entry,esm-entry,esm-bridge-a,esm-bridge-b}.js`; server routes `/delivery/{classic,negative,esm,action,receipt,receipts}`, `/browser/delivery-*.js`, and `/upstream/{htmx.js,htmx.esm.js,hx-sse.js}` | The delivery IAB receipt names the same frozen B/D manifest `d51d1f9cdf9e5afc395f024bbbb762e0cefbe7346abb27670d92a156cfb009e9` and records three bounded native observations. Receipt hash `1f6e7b79f14dd8547227cdda9741878b207146bcb87fe329c2f2361b6f78ab8e`; direct readback hashes are listed in `native-applicability-inputs.sha256`. Those observations remain under independent CRC review and do not close HF-04 or full composition. |
| HF-02 B/D/C aggregate fixture package | The default package export is only `server-stageb.js`; separate files include `server.js`, `server-streams.js`, `racehistory-server.js`, and `delivery-server.js` | Each server reads only its own generated browser files and pinned upstream assets | The fixture package contains multiple separately built native entrypoints. Deno `check` success verifies supported generated module typing; it does not establish one multi-server process or route availability. No server was started for this composition. |

## Actual graph, runtime and package observations

Fresh good consumers compile from the retained Lykn inputs against the unchanged
staged `htmx-feasibility` package. Actual Deno graphs contain total modules
1/3/4 for no import/root/root+SSE, with package-subtree counts 0/2/3. Runtime
markers were `consumer:none`, `htmx-feasibility-root:real-sibling-helper`, and
that root marker plus `htmx-feasibility-sse:real-sibling-helper`. Actual browser
IIFE output bodies were inspected in full and contain respectively 72, 266 and
400 bytes; source maps are separate generated files.

The broken sibling package also genuinely builds, stages and compiles. Its
actual `deno info --json` exits 0 while including the missing `missing.js`
error node. Actual runtime and browser IIFE both exit 1 on that same missing
module. This preserves the distinction between info output production and a
fully resolved graph.

The staged marker Deno descriptor exposes `.` and `./sse`; generated npm
`package.json` exposes only `.`. The three declarations remain one-line
`export *` stubs. Their hashes match CRC's real `checkJs` positive root/root+SSE
and surface-Lykn negative consumer evidence; that bounded evidence proves only a
narrow inferred string export and TS2349 rejection when called. The full package
stage contains no README, LICENSE or NOTICE. The exact pinned upstream
`LICENSE` and `README.md` hashes are retained externally; neither was copied.
No legal or publication conclusion follows.

The fresh Deno check passed for 19 supported generated JS modules. Checking all
four browser-root ESM entries together exited 1 with actual TS2307 diagnostics
for `file:///upstream/htmx.esm.js` and `file:///assets/htmx.esm.js`. These are
browser-origin routes; no filesystem mirror was created. This is not an actual
browser module-graph failure.
