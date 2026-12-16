# S03 ordinary swap and settlement — reproduction record

## Exact state and conditional intake

- S03 plan, ledger and issued prompt were read. Bounded intake began while S02 corrections were being reviewed; S02 was then accepted at `880cb7289aacf26875c759b7d074eeb075345b3d` before S03 implementation proceeded. The initial intake snapshot and its “no source edits yet” statement below are historical.
- Source home is `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc02-core`, branch `codex/project09-arc02-core-request-swap`; intake began at `5fe51453ab4f331346213474f062495091d86ed4`, but actual S03 implementation follows accepted S02 `880cb7289aacf26875c759b7d074eeb075345b3d`. The exact Lykn compiler pin remains `7c61da5c94f96a2a4323e43602ffdaa422357e1f`. Root owns actual browser actions and exact-commit gates; reviewer owns independent reproduction; CDC owns plans, ledger and planning index.
- Each native batch used fresh counters and held served bytes until root released them. Product source and browser assets remained distinct from ignored generated target outputs.
- Pinned source is htmx 2.0.11, commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`, `/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core/src/htmx.js`. I read the sibling S03 prompt/plan/ledger, S02 reviewer preparation per-style table and the swap request ancestry contract before any S03 product edit. Existing bounded Lykn source guidance was already used during S01/S02 intake; no broader corpus scan was started.

## Source-backed swap and settle behavior readback

### Superseded tool/startup attempts

The repository's `bin/lykn` wrapper was absent, so an initial release-profile
CLI was built as `target/release/lykn`, SHA
`855452c2c3f8129e1c641ef18e7e79c6cb6b8fa919426a3ac95de330f971d77b`. It was
used only for an early check/compile. CDC then identified the audited debug CLI
recorded below; all final checks/build/dist and final package bytes were
rerun with that selected CLI. A first Deno lookup via PATH failed before
launch because this shell had no `deno` command. A fixture run with only the
loopback `--allow-net` grant reached `/health` but returned HTTP500 for package
files with Deno `NotCapable` on `target/lykn/dist/htmx/runtime.js`. I stopped
it and restarted the actual Lykn-authored server with the audited Deno binary
and only these grants:
`--allow-net=127.0.0.1:8116 --allow-read=target/lykn/dist/htmx,target/lykn/htmx-browser,/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core/dist/htmx.min.js`.
No native click was performed against either failed startup.

- Defaults in pinned upstream are `defaultSwapStyle = innerHTML`, `defaultSwapDelay = 0`, `defaultSettleDelay = 20ms`, with `htmx-added`, `htmx-swapping` and `htmx-settling` classes (`src/htmx.js:96–112,132–148`). `getSwapSpecification` (`3818–3869`) starts from those config defaults and parses style plus `swap:` and `settle:` timing modifiers. A timer comparison must use event ordering and positive elapsed time/tolerance, not an exact 20.000 ms guarantee.
- `insertNodesBefore` (`1601–1610`) adds the added class and queues load tasks for top-level non-text/non-comment nodes. A task (`1575–1581`) removes the added class, runs `processNode` on the inserted subtree, restores focus behavior, then dispatches `htmx:load` on the inserted node. `processNode` (`3056–3079`) resolves the root, cleans disabled nodes, selects eligible nodes/descendants and initializes them. A real later native action after settlement must make a real request without fixture-side `process`.
- Built-in style dispatch (`1692–1843`) is `none`, `outerHTML`, `afterbegin`, `beforebegin`, `beforeend`, `afterend`, and `delete`; `innerHTML` uses the normal insertion path. Unhandled style falls back to configured default only after extension lookup. No extension host is in scope. `BODY` outerHTML delegates to innerHTML (`1692–1695`). `textContent` is handled directly in `swap` (`1953–1961`) and bypasses fragment insertion/load tasks.
- Settle info starts as `{tasks: [], elts: [target]}` (`3911–3913`). After `swap` inserts/sets content, it removes swapping, adds settling to current settle elements, and dispatches `afterSwap` (`2033–2040`). At settle time it runs tasks first, removes settling, then dispatches `afterSettle` (`2047–2057`). Positive settle delay uses a real timer (`2069–2073`). `none` still runs swap/settle phases; accepted `shouldSwap=false` does not.
- Per-style lifecycle targets: innerHTML/adjacent styles/none/textContent/default fallback retain the original target; outerHTML removes the original settle target and appends each inserted top-level Element (zero/multiple matter); delete cleans/removes but retains the detached target in settleInfo. Thus connected document/parent listeners see replacements, while delete requires a direct pre-attached target listener. For a self-target outerHTML removal, request completion events are also replayed on the nearest surviving ancestor from the pre-response saved hierarchy.
- `xhr.onload` snapshots `hierarchyForElt` before response handling; then afterRequest/afterOnLoad dispatch on the request element and, if detached, on the nearest surviving saved ancestor (`4620–4643`). This is distinct from detached delete lifecycle events, which stay on the detached settle target. Both event targets and `detail.elt` must be projected at callback time.
- The current request page already has real `beforeSwap`, responseInfo and `innerHTML` scheduling behavior, but it is not evidence for the full style engine, transient swapping class, adjacent insertion, detached targets, matching-id preservation or insertion processing. `attributesToSettle` preservation remains explicitly assigned to Arc03.

## S03 scope and evidence boundary

S03 implements only ordinary built-in swap styles and settle processing: innerHTML, outerHTML, beforebegin, afterbegin, beforeend, afterend, delete, none, textContent and configured-default fallback; source-backed default/timing modifiers; DOM cleanup; settling and load tasks; and process-on-settlement. Scope excludes OOB/partials, history, redirects, extensions, full title/focus/scroll policy, matching-ID attributesToSettle preservation, SSE, broad configuration and advanced modifiers unless an explicit slice correction authorizes them.

The required browser evidence is paired real pinned upstream/staged ESM on identical Lykn-authored markup and real HTTP responses; a genuine staged browser IIFE representative; one fresh case per implemented style/fallback; outerHTML multiple replacements and delete detached events; target identity/count and exact placement/text; MutationObserver observation of the transient swapping class; default/explicit/zero timing; and a response-inserted native control activated only by settlement, followed by a separate native action and exactly one server request. No synthetic lifecycle events or fixture process may supply product behavior.

## Implementation and evidence through final candidate b1c16c1c

The first source snapshot was `c1b9d87ead9bbd26aa33ca249a059fe2d6a7f510`, implementing ordinary style dispatch, timing and settlement in `lib/htmx/runtime.lykn`. It was Lykn-checked and compiled with the selected exact-pin CLI. Root's four-click upstream/ESM pilot passed innerHTML and outerHTML request/DOM behavior; its initial outer replacement class projection was explicitly not claimed. `5460bf82e42a041c93c8d2d2e3a1155146b4b1c3` added Lykn matrix routes and a native MutationObserver/event observer. `113e0e3f0b06841961cd0e2e6018da4a1f2bc7d2` separated real single/multiple outerHTML payloads. At that exact `113` freeze, root ran fifteen cases against upstream and ESM (30 fresh native clicks): innerHTML, outerHTML single/multiple, beforebegin, afterbegin, beforeend, afterend, delete, none, textContent, configured fallback, modifier-only delayed swap, explicit delay, default settle, and explicit zero settle. All 30 request counters were one and observed DOM placement, phase targets/identity/connectivity/counts, classes and native MutationObserver transitions matched. Explicit and modifier-only 30ms swaps measured about31–33ms; default settle about22ms; zero settle completed before request completion. Detailed root-attributed observations are in [`root-ui-receipts.md`](root-ui-receipts.md).

`599efb5e38f7b58a4d281a5eac925155bc82a44a` added empty outerHTML and a self-targeted native form POST whose outerHTML response inserts a real native GET form. Root passed six native interactions across upstream/ESM; each POST body was `tag=red&intent=save`, each inserted GET was bodyless, original form was removed, replacement settled, and the inter-stage marker appeared only after afterSettle. Empty outerHTML removed the original target, inserted no replacement and emitted no afterSwap/afterSettle phases; its swapping class still transitioned normally.

Final source `b1c16c1c27cc9656d3dd2fb7a31ed8cba28501ff` updated the package README and gave the saved ancestor a distinctive `fixture-main` identity. It passed the exact selected CLI checks. The selected CLI binary was `/private/tmp/lykn-p09-a02-toolchain.MPvGlT/target/debug/lykn`, SHA `a925ff8b51e11e9d25a47af216f7f082d2941c9d16d6e84a0541cef8dfd749eb`; Deno2.9.6 was `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. Normal Lykn `build` and `dist` completed. The staged runtime/mod/browser hashes were `5d38e7e30c124d46eeba8fd96f164e216cb38dbf4465af92fede942bf8e2a9ae`, `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, and `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`. The contributor-only Deno bundle command was `deno bundle --no-config --no-remote --format iife --platform browser -o target/lykn/htmx-browser/classic.js target/lykn/dist/htmx/browser.js`; it emitted the actual `(() => { ... })();` wrapper, no top-level import/export, global assignment, and an experimental-bundler warning. Local and HTTP-served classic SHA both equaled `1e53971428ed7a45d8b0b4547fb861b92b54fd8d38b3b4ddd10b30085bc1782f`; endpoint returned HTTP200 with `text/javascript; charset=utf-8`.

At final `b1`, root reran the three upstream/ESM/classic self-target composites after adding distinct main/body identity; nearest connected recipient was verified as `fixture-main`. The three POSTs and three inserted GETs each counted once. Root also verified the empty outer case, actual classic afterend and post-form, and ESM configured fallback/no-swap/canceled/200/204/404 cases. In its final HTTP read, root observed 15 positive requests and one canceled request with the expected served hashes. Root reports exact no-dist `make test-suite` and canonical `make check` passed at b1; full command logs and detailed case receipts are maintained in the root packet. Exact final source gate results remain root-attributed rather than CC-run.

The final producer-owned Deno fixture server was session 52624 on loopback
8116; after root released it I sent Ctrl-C and confirmed `lsof -nP
-iTCP:8116 -sTCP:LISTEN` returned no listener. The fixture was not left running.
Final gate logs recorded by root are
`/private/tmp/lykn-p09-a02-gate.QkgeMa/s03-b1c16c1c-no-dist-test-suite.log`
and `s03-b1c16c1c-make-check.log`. Fresh independent final package reproduction
passed actual build/dist, generated-name Deno workspace export consumption,
no-import/core graphs and true IIFE. Those facts are separate reviewer
reproduction, not a second claimed browser run. Lykn compile reported unused
bindings in runtime and fixture server; `lykn check` passed. Deno's actual IIFE
bundler emitted its experimental warning.

The current observer captures inserted `htmx:load` before `afterSettle`. Upstream's initial BODY-only `htmx:load` event is intentionally retained as a separate Arc03 startup-event parity follow-up; it is not represented as a failed inserted-load case. Matching-ID `attributesToSettle` preservation remains Arc03. Full title/focus/scroll policy, OOB/partials/history/redirects/extensions, broad configuration, SSE, published types/license/release and whole-core/downstream application/Arc07 acceptance remain outside this slice.
