# S05 finite classic frozen-root readiness

## Identity checks

The frozen root is `/private/tmp/lykn-p09-s05-finite-classic.NGWMrrFF` and its
32-entry `pre-manifest.sha256` validates completely. It is byte-identical to
the accepted S04 finite classic root for `fixture/`, `target/`, `upstream/`,
and `main.js`; all four direct comparisons exited 0. Its `candidate/` tree
and `classic.js` are exact copies of the independently reviewed c7 stage02
candidate and bundle; both comparisons exited 0.

Key serving inputs match the packet: `main.js` and generated host `main.js`
SHA-256 `36a7814630242c6122ce443e5bf019a39b14ccfa09f6043c94d2701bfdea9ee9`;
classic bundle `1fe717fb31a862946855f5f55af7e3f338d87b5cb311f3f5947467f4078f7296`;
classic entry `4a8dab91cae1fb4369221e2d94850e5627e8c6d3aad708b26c7f7ec5f54e4469`;
activation host `b828095c8299043eaad7554054a5f567dbda93194d9c491f499a6a5626abc63f`;
original upstream SSE consumer `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39`.
The HTML is the same accepted fixture (`bbf98495522faa9594bd8a8a51b1a696f048811e35a6e6ea97e39943474c1160`).

## Reachable classic graph

The server's real page handler inserts `<script src="/candidate/classic.js">`
for `candidate-classic`, followed by the fixture's `<script type="module">`
entry. That entry imports `/assets/activate-host.js`; the bundle is a genuine
classic IIFE and initializes `globalThis.htmx` before the module entry runs.
The entry validates the global and activates the host. The original extension
is then loaded by a real script element from `/upstream/hx-sse.js`, after which
the host calls `htmx.process(document.body)`. Thus the loaded classic graph
does not depend on the new ESM-only trigger/parser routes.

The current classic candidate contains the six API member names used by the
unchanged original extension: `HCON`, `attributeValue`, `htmxProp`,
`triggerHtmxEvent`, `parseTriggerSpecs`, and `onTrigger`. The original extension
calls these members. The unchanged probe's `init` records the actual API keys
and its registry record records `Object.keys(apiReference.value)`; the browser
must still supply that native observation before any claim that the six fields
were observed in this run.

## Readiness disposition

No static source, emitted graph, classic startup route, or backend-input
applicability blocker was found. Parent/root reports its independent live GET
guard passed all32 manifest checks, exact known assets, and fresh zero health
and receipts before/after. This clears only the bounded one-action IAB lane
specified by the packet. It does not assert that the click occurred or that
the native six-key, SSE, timing, receipt and shutdown witnesses passed; root
owns those observations. No S05 RF is closed by this clearance.
