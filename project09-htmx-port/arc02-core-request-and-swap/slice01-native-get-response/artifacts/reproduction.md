# S01 implementation intake and reproduction

## Intake state

- Assignment: `slice01-native-get-response/cc-prompt.md` (required-full), sibling `slice-plan.md` and `ledger.md` (required-full), assigned source `AGENTS.md`; reviewed before implementation.
- Source: `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc02-core`, branch `codex/project09-arc02-core-request-swap`, clean at `7c61da5c94f96a2a4323e43602ffdaa422357e1f` before edits. Planning home is the `planning` worktree; this file is CC-owned slice evidence, while CDC owns plans/status and planning index.
- Execution pins from the assignment: CLI `/private/tmp/lykn-p09-a02-toolchain.MPvGlT/target/debug/lykn`, SHA-256 `a925ff8b51e11e9d25a47af216f7f082d2941c9d16d6e84a0541cef8dfd749eb`; Deno 2.9.6 `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
- Requested CC dispatch is Luna 6/high; backend self-report remains unknown. No model substitution is inferred.
- Scope is the source allowlist in the slice plan and task-owned ignored outputs. No Python execution is permitted; no fake DOM/XHR/service, generated-byte edits, or unrelated compiler/other-arc implementation.

## Required-reading coverage

Required-full prompt, slice plan, ledger and source `AGENTS.md` were loaded from their named homes. The intake was completed in bounded section reads; outputs that were truncated at broad search boundaries were replaced with targeted complete section reads before implementation.

Required-section coverage:

- Collaboration Framework: Autonomous Mode authorization/ownership and execution preflight in `knowledge/engineering-methods/guides/01-engineering-methodology.md` and the matching `project-management/guides/README.md` section; CC intake contract in `knowledge/engineering-methods/guides/07-implementation-prompt-authoring.md`; evidence strength and independent-verification guidance in `work-verification/guides/02-evidence-strength.md` and `05-independent-verification.md`; Validation Gates in `testing/guides/03-validation-gates.md`.
- Lykn source guidance at the assigned source worktree/branch: `skills/lykn/SKILL.md` sections Bindings & Mutation, Functions, Types & Pattern Matching, Objects, Modules, project-local CLI/build and Kernel vs Surface; `docs/guides/01-core-idioms.md` ID-01 and ID-08; `10-project-structure.md` ID-03 and ID-08/09; `15-lykn-cli.md` compile/build/dist flow; `09-anti-patterns.md` surface-form, receiver-safe method, cell, typed boundary and `?`/statement-if entries; `00-lykn-surface-forms.md` binding, function, object, module and control-flow forms. The source guidance is from the assigned source worktree at the initial pin, not a planning checkout.
- Arc01 package preflight and the accepted Arc07 `slice02-htmx-caller-and-delivery-contract/artifacts/adoption-and-acceptance-contract.md` were read for package mapping, mutable/cancelable event semantics, projection protocol and observed outcomes. Arc07 HC-01 and HC-02 were independently reconciled at `e50f08dc` for bounded readiness only; HC-03–05 and product parity remain open until this real caller exists. The two projections are agreed candidate cases, not product acceptance.
- Pinned upstream was read using `git show fa978b24e75fb03c137bf2cdae4fef0e711cf8a1:src/htmx.js` from `/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core`, whose `HEAD` is that pin. Coverage: attribute target helpers (around 1300–1406); trigger specs, native cancellation and listener behavior (2381–2509, 2574–2584, 2723–2743); process and ready bootstrap (3033–3079, 5166–5203); event creation/dispatch (3095–3185); HX headers (3750–3767); request open/response info/onload/send (4450–4452, 4482–4508, 4590–4695); response handling (4855–5035); swap and settlement (1924–2114). The upstream simulated-XHR tests are static intent only and were not executed.

## Contract readback

This increment is the first real `lib/htmx` runtime package, not the Arc01 substrate fixture. The public product is `@lykn/htmx`, with package-root Lykn sources and a generated JS export target `./mod.js`; there is no SSE product entry or placeholder. ESM default/named exports and the classic browser global must share the same product runtime. Import must be safe without browser globals; browser bootstrap processes the body once. Explicit `process` must safely initialize root and descendants, avoid duplicate click handlers and discard stale activation when attributes change. Settlement processes newly inserted controls.

The vertical path is a native click on a supported `hx-get`/`data-hx-get` element, a real async `XMLHttpRequest`, uppercase GET with `text/html` MIME override, HX request headers and null body, then source-backed target/select resolution and real DOM swap. Native cancellation follows pinned `shouldCancel`: submit events/form submitters and navigable anchors cancel default browser action; a bare non-form button and a button/reset input do not. Supported `hx-` and `data-hx-` aliases must come through normal source helpers.

Response detail objects retain the live XHR, target, request config and path info references. `beforeOnLoad` precedes `beforeSwap`; events are bubbling, cancelable, composed `CustomEvent`s with live details. `beforeSwap` cancellation returns before rereading callback changes and before `failed`/`successful` are assigned, while the request still emits its completion events. On acceptance, callback mutations to target, server response, error, select/swap overrides and final `shouldSwap` are read back before the branch. That decision can remain an owner-local boolean; an ADT is not required. The selected 200 route uses real `innerHTML`, source default `added`/`swapping`/`settling` classes and zero/default-20ms swap settlement. For the two accepted Arc07 projections, the observable positive path is selected-fragment-only mutation with one GET and six canonical events; the fresh canceled path leaves both DOM regions intact, records one GET and has no swap/settle or success/failure flags.

Surface code uses typed Lykn `func`/`fn`, immutable `bind`, explicit `cell` only for state that truly changes, `obj`/`assoc` for object construction/update, `?` for expression choices and `if` for statement branches. Keep callback/host references mutable because the public event contract requires mutation. Type `:any` only at actual DOM/XHR boundaries. Local module imports include `.js`, package APIs use selective re-exports, and the compiler owns generated output. The deliverable is a useful partial core; forms, extended triggers, full configuration/body support, full htmx compatibility, SSE, typings proof, licensing choice, publication and release are not established here.

The source implementation must be followed by focused real CLI compile/lint and actual product build/dist checks, fresh consumer/API checks, zero-stdlib no-import/core graph inspection, and same-markup real HTTP/browser comparisons against the pinned core for ESM/classic candidate assets. Exact bytes and browser receipts are evidence; source presence or syntax checks alone are not. The committed candidate remains proposed-done until the independent reviewer reproduces the slice gates and root runs the canonical full Make gate on the exact committed candidate.

## Focused implementation checks (CC attested)

Exact pinned CLI and Deno from the intake were used against source branch
`codex/project09-arc02-core-request-swap`; no compiler/source Rust changes were
made.

- `lykn compile lib/htmx/runtime.lykn -o target/lykn/build/htmx/runtime.js`, plus the actual `mod.lykn` and `browser.lykn` entries: succeeded. Runtime compilation surfaced unused-binding warnings for host parameters and forward-referenced functions, retained as warnings; those functions/parameters are used by the generated module. An early compile attempt hit a missing target directory after source compilation; the authorized ignored directory was then created. A separate compile attempt found an incorrect `reset!` form and an intermediate `swap-response` delimiter error; both were corrected before final build.
- `/private/tmp/lykn-p09-a02-toolchain.MPvGlT/target/debug/lykn build`: exit 0; all four workspace members built, including `@lykn/htmx`. Fixture `.js` outputs were moved to `target/lykn/htmx-browser/`; final `target/lykn/build/htmx/` contains only product module output.
- `/private/tmp/lykn-p09-a02-toolchain.MPvGlT/target/debug/lykn dist`: exit 0; all four workspace members staged. Generated `deno.json` exports `./mod.js`; generated `package.json` exports `.` to `./mod.js`. The stage contains `mod.js`, `runtime.js`, `browser.js`, declarations, generated metadata, copied root README/LICENSE, and the separately generated `classic.js` IIFE. The root README contains the verbatim pinned notice. The generated package metadata carries the repository's existing `Apache-2.0` license field; CC did not add or select license metadata.
- Focused Lykn source lint: `lykn lint lib/htmx test/htmx test/fixtures/htmx-browser` reported no findings across 7 files.
- Focused real staged-package cold-import test: `env PATH="/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH" lykn test test/htmx/cold-import_test.lykn` passed 1/1. The test resolves `htmx-dist/mod.js` through the contributor import map to actual `target/lykn/dist/htmx/mod.js`; it observes matching default/named runtime identity, default settle delay 20, `process(null)`, and safe import without `document`.
- `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno info --json --no-config target/lykn/dist/htmx/mod.js` resolved an actual graph of two modules: staged `mod.js` and staged `runtime.js`; `redirects` and `npmPackages` were empty. There are no `@std`/SSE imports in this product core graph. This establishes resolver composition, not browser behavior.
- The classic browser entry was generated from the final staged `browser.js` by the real pinned Deno 2.9.6 `deno bundle --no-config --no-remote --format iife --platform browser -o target/lykn/dist/htmx/classic.js target/lykn/dist/htmx/browser.js`. Deno reported “Bundled 2 modules”; output SHA-256 is `6d90bc0ab0fd54bcab044cf289341a0320cd6d9e6c7266caead7eae8ebc33c86`. Inspection found no ESM import/export statements and the global assignment `globalThis.htmx = htmx`. Deno emitted its experimental-bundler warning and fetched its platform esbuild package `@esbuild/darwin-arm64@0.25.5`; no repository dependency/lockfile change was made.
- The loopback fixture `/health`, `/case`, `/upstream.js`, `/pkg/htmx/{mod,runtime,browser,classic}.js`, `/observer.js`, and `/candidate-esm.js` returned HTTP 200. Fragment counters were zero before the root-owned browser replay. The final server runs in session 38462 on `127.0.0.1:8116`, with explicit loopback networking and scoped read grants for `target/lykn/dist/htmx`, `target/lykn/htmx-browser`, and the pinned upstream asset.

Failed attempts retained: the first `lykn run` attempt put its network/read options after the Lykn source file, so the CLI treated them as script arguments and Deno denied loopback. Reordering the same narrowly scoped options before the source file started the server successfully. An early observer build omitted its initializer and returned an uninvoked async closure; both defects were corrected and the final compiled observer contains a top-level one-time `startObserver()` call and a direct async `finish()` function. The fixture source is Lykn; the server serves the pinned upstream and actual staged product over real HTTP.

The root reported that an independent clean exact-base `make check` at `7c61da5c94f96a2a4323e43602ffdaa422357e1f` passed before product changes: Rust suite, 1,661 Deno/Lykn tests (76 steps), and 482 documentation examples, exit 0. Its log is `/private/tmp/lykn-p09-a02-gate.QkgeMa/baseline-make-check.log`. This is baseline provenance only; the root's exact committed-candidate gate remains required.

## Root-owned browser attempt 01 (failed parity, retained)

Root observed fresh tabs 7–12 at the six upstream/candidate ESM/classic positive and canceled URLs; all reached `Complete`. Each fragment request was one bodyless GET with expected HX headers, live XHR identity, and `defaultPrevented=false` for the bare non-form button. Positive cases produced the mutated selected fragment only (one selected, zero decoys) and the six-event trace; cancellation cases retained initial target/sibling, made one request, emitted no swap/settle events, and omitted success/failure flags. The only mismatch was both candidate flavors dispatching `afterSwap` and `afterSettle` from `fragment-selected` (`event.target.id` and `detail.elt.id`), while pinned upstream dispatches each once from `swap-target`; `detail.target.id` was `swap-target` in all cases. This is retained as a failed product parity attempt, not corrected evidence. The repair changes candidate dispatch to target once and requires a fresh browser replay with new counters.

## Root-owned browser attempt 02 (post-fix parity pass)

The first post-fix server launch without `--allow-net` was denied by Deno; a
scoped `--allow-net=127.0.0.1:8116` retry found the listener already occupied.
The existing listener PID 82961 was confirmed on that exact loopback address and
`/health` returned `ready`; the server remained frozen for the replay. This is a
launch diagnostic, not a product failure. Root's fresh tabs 13–18 then completed
a clean six-case matrix on the existing server:

| Tab | Mode | Case | Result |
| --- | --- | --- | --- |
| 13 | pinned upstream | positive | Complete |
| 14 | staged ESM | positive, `data-hx-get`, duplicate `process` calls | Complete |
| 15 | generated classic global | positive | Complete |
| 16 | pinned upstream | canceled `beforeSwap` | Complete |
| 17 | staged ESM | canceled `beforeSwap` | Complete |
| 18 | generated classic global | canceled `beforeSwap` | Complete |

Independent `/counts` reads after the matrix showed exactly one request in each
case. All six were GET with no body, `HX-Request: true`, `HX-Trigger:
run-response`, null `HX-Trigger-Name`, `HX-Target: swap-target`, and the exact
current page URL (including `alias=data` for tab 14). Every `beforeOnLoad` and
`beforeSwap` retained the same actual XHR; the native bare-button click was not
canceled. The observer used a 150 ms quiet window before recording completion.

All three positive cases agreed: the selected fragment changed from the original
to `mutated-selected-v1`, target and sibling projections were correct, one
selected node and zero decoys remained, and the six events occurred in order:
`beforeOnLoad/run-response`, `beforeSwap/swap-target`,
`afterSwap/swap-target`, `afterSettle/swap-target`,
`afterRequest/run-response`, `afterOnLoad/run-response`. For lifecycle events,
`event.target.id` and `detail.elt.id` were `swap-target`, and `detail.target.id`
was also `swap-target`; final `successful=true`, `failed=false`.

All three canceled cases agreed: `beforeSwap` had status 200, `shouldSwap=true`
and `defaultPrevented=true`; initial target and sibling remained unchanged, with
zero selected nodes and zero decoys. Only `beforeOnLoad/run-response`,
`beforeSwap/swap-target`, `afterRequest/run-response`, and
`afterOnLoad/run-response` occurred. `successful` and `failed` were absent.

Root independently rehashed the exact served assets after the run; they match
the staged candidate frozen before UI: upstream minified source
`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`, observer
`d5aea2a583c42b4cdebf5ce29cf23d295a0110ac92aaf004010cf7399960ffb1`, ESM
click driver `ecc5ebffef86af8566e635dfb520675fb9d1e50426fef8d0b9607540e5716938`,
staged `mod.js` `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`,
`runtime.js` `df02c09738a811c459f78d9825cf85769611672730b61213173bdeb5d8b8193`, and
classic IIFE `48b0a92f3ac4566bb4c3626311e6abfb72c1f45d79d423704198a9a1f0ca48cb`.
The candidate source is now frozen pending exact-file commit and independent
review/full-gate reproduction.

## Corrections after candidate 98c32e61

Candidate `98c32e61800b6ae33f75bafeeebb48b41201bc9f` passed `make check` in
root's isolated checkout, but a clean standalone `make test-suite` failed because
the cold-import test resolved the staged `htmx-dist/mod.js` alias while the
fresh-artifact recipe had run `build` only. A `make check` in a dirty sequence
had passed because a prior Rust stage left `dist` behind. This is retained as a
failed gate attempt. The test now imports the normal `htmx/mod.js` build alias;
the unused `htmx-dist/` alias and generated deno.lock workspace links were
removed. A fresh build-only `lykn test test/htmx/cold-import_test.lykn` passed
1/1, without any staged `dist` present. Actual copied-stage consumer evidence
remains separately recorded by the earlier Deno graph and package inspection.

The first late-import implementation attempt exposed a real initialization bug:
compiled code put both the DOMContentLoaded listener and `process(document.body)`
inside the `readyState === "loading"` arm. The code now has the intended two
arms: loading registers the one-time listener; every later ready state processes
the body immediately. A real Lykn page appends the staged module only from a
DOMContentLoaded handler and waits for its load before showing Ready; no explicit
`process` call is made in that page. This exercises actual late browser import.
The repeated-process test remains separately represented by the ordinary ESM
positive page.

An intermediate browser/observer attempt also failed receipt generation on a
circular reference because it serialized live `etc`/`requestConfig` host
objects. Its class projection generated `classList.contains` without invoking
the method and reported a string instead of a boolean. The observer now binds
actual DOM references, invokes the native boolean class checks, projects only
scalars/presence/identity, writes the receipt JSON before setting Complete, and
records own-property/type results for exposed response fields. Candidate
`boosted` retains an own key with value `undefined`, matching the unboosted
upstream responseInfo shape. These failed observer attempts remain diagnostic,
not acceptance evidence.

## Root-owned browser attempt 03 (expanded real native matrix)

On fresh server counters, root observed:

| Tabs | Comparison | Case | Outcome |
| --- | --- | --- | --- |
| 24–25 | upstream / staged ESM | default 20 ms settle | matched classes and event order; 22.7 / 21.6 ms elapsed |
| 26–27 | upstream / staged ESM | navigable anchor | native click default prevented, URL unchanged, one GET, selected mutation |
| 28–29 | upstream / staged ESM | form submit button | native click default prevented, URL unchanged, one GET, selected mutation |
| 30–31 | upstream / staged ESM | changed `data-hx-get`, then process | exactly one GET to changed path |
| 32–33 | upstream / staged ESM | remove activation, then process | zero requests, unchanged DOM, no response events |
| 34 | staged ESM import after DOMContentLoaded | automatic activation | document ready state `interactive`, one real GET, no explicit process |
| 35–37 | upstream / staged ESM / classic global | positive, selected response | scoped path passed |
| 38–40 | upstream / staged ESM / classic global | canceled beforeSwap | scoped cancellation path passed |

Direct fresh `/counts` reads for changed/inactive showed changed=1, inactive=0,
stale=0 in both upstream and candidate. The observer's default-settle samples
reported target settling and child `htmx-added` during afterSwap, both removed
by afterSettle; the positive timing gap was about 22 ms. The first late-import
and anchor receipt attempts preceded the scalar-projection repair and failed to
write a receipt; they are not included in the successful rows above. The
expanded matrix used corrected class/timing projections and completed its
receipts for the successful rows.

## Root-owned selected-field replay before final response defaults

After fixing `responseInfo.select` to upstream's default `null`, while resolving
`hx-select` independently for the actual swap, root replayed fresh upstream,
ESM data-alias, and classic-global positive tabs 41–43. All three recorded
`select: null`, made one GET, selected the intended fragment, retained the
sibling, and matched the scoped mutation/lifecycle projection. This replay still
preceded the final own-undefined checks for `ignoreTitle`, `selectOverride`,
and `swapOverride`; the final candidate is committed as
`2be042c59ba734c06871f02f0596a1f307762fb7` and requires the last targeted replay
and exact-commit full gate before acceptance.

## Current candidate build and stage

Source commit: `2be042c59ba734c06871f02f0596a1f307762fb7`, branch
`codex/project09-arc02-core-request-swap`; source worktree was clean immediately
after commit. The final narrow diff changes the actual response-info defaults,
retains `select: null` while applying `hx-select` in the swap path, fixes the
cold-import alias, and adds Lykn-only real-browser fixtures for late import and
attribute reprocessing.

After final source build, focused source lint reported no findings across 10
Lykn files. The cold-import test passed 1/1 from fresh build output. `lykn dist`
staged all four actual workspace packages. Deno 2.9.6 bundled the real staged
browser entry into a classic IIFE (experimental-bundler warning; 2 modules).
`deno info --json --no-config target/lykn/dist/htmx/mod.js` resolved exactly the
staged `mod.js` and `runtime.js`, with empty redirects and npm packages. At the
last handoff, stage hashes were `mod.js`
`89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`,
`runtime.js`
`2caa5b6161c7eb266adbdbd27764926ce9b4f0335efb226dd274b0539391f3c6`,
`browser.js`
`8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`, and
`classic.js`
`8d0b89d82423b95c4b11bde2fbecacf9fd0bdc395cdc52c2bae958424fe90e26`.
`classic.js` is produced by the stated Deno bundle command after `lykn dist`; it
is a browser delivery artifact, not a member output from the CLI dist stage.
The exact final source candidate full gate and final field browser replay are
root-owned and pending at this record revision.

## Final response-detail replay (committed candidate 2be042c5)

Root restarted the fixture server as fresh session 65969 before the final replay;
independent `/counts` reads first showed upstream, ESM and global positive routes
all at zero. On this exact committed candidate, root then used fresh tabs 44–46:
pinned upstream, staged ESM with `data-hx-get`, and the generated classic global.
All reached completion with exactly one real GET each; request identity was shared
between beforeOnLoad/beforeSwap, `xhr.status` was 200, and the bare button's
native click was not prevented. The candidate's scalar beforeSwap receipt matched
upstream on the final exposed-field contract: direct `status` absent (status is
read from XHR), own `ignoreTitle`/`selectOverride`/`swapOverride` present with
`undefined` values, `select` null, own `boosted` present with `undefined` value,
and normalized `pathInfo.responsePath`. The hx-select response still produced
only the mutated selected fragment; target/sibling, lifecycle targets and six
event order, `successful=true`, and `failed=false` matched the pinned upstream.
The deliberately partial `requestConfig.verb` remains absent on the candidate;
full request-config/form semantics are owned by S02 and are not claimed here.

Root rechecked `/counts` after the run (one request per compared route) and
rehashed the consumed final assets: observer
`3d39bc593770b976294c1e313354f42802359b2c699a3491ab9302f785b7fa3e`, runtime
`2caa5b6161c7eb266adbdbd27764926ce9b4f0335efb226dd274b0539391f3c6`, and
classic IIFE
`8d0b89d82423b95c4b11bde2fbecacf9fd0bdc395cdc52c2bae958424fe90e26`.
These match the bytes built from source commit `2be042c59ba734c06871f02f0596a1f307762fb7`.
The server was released after this replay. Root's canonical exact-commit full gate
and the independent source reviewer remain outside CC attestation and are pending
at this evidence revision.

## Root exact-commit repository gates

Root ran both gates in a clean isolated checkout of exact source commit
`2be042c59ba734c06871f02f0596a1f307762fb7`. The standalone no-dist
`make test-suite` passed exit 0, establishing the cold-import test resolves the
fresh build alias without stale staged artifacts. Canonical `make check` also
passed exit 0: 1,662 Deno/Lykn tests across 76 steps and 482 documentation
examples, with the Rust suite included. Root retained logs at
`/private/tmp/lykn-p09-a02-gate.QkgeMa/s01-2be042c5-no-dist-test-suite.log` and
`/private/tmp/lykn-p09-a02-gate.QkgeMa/s01-2be042c5-make-check.log`. The earlier
`98c32e61` no-dist failure and its passing-but-stale make-check attempt remain
as separate historical evidence above. Independent reviewer disposition and
CDC row acceptance are still pending; CC does not mark these rows accepted.
