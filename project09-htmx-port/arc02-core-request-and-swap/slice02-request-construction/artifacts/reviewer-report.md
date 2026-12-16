# Independent review — Slice02 request construction

## Verdict

**No blocking finding at final source `880cb7289aacf26875c759b7d074eeb075345b3d`. Recommend RQ-01–RQ-05 done for this slice, subject to CDC’s acceptance and close record.** This review is limited to Arc02 Slice02’s actual request-construction/status routes and the changed package. It does not claim full htmx or Arc02 acceptance.

I reviewed the frozen source delta from accepted predecessor `2be042c59ba734c06871f02f0596a1f307762fb7` through final `880cb7289aacf26875c759b7d074eeb075345b3d` on `codex/project09-arc02-core-request-swap`. The source worktree was clean at final handoff. Root owned the in-app browser actions and canonical full Make gate; I independently inspected the final source and reproduced the final package/build checks in an isolated `git archive` snapshot at `/private/tmp/lykn-s02-880-review.B76riD`. I did not operate CUA or claim those browser receipts as my own.

The review found and returned four concrete request-boundary defects during iteration: repeated-value `push` order, scalar parameter assignment order, incomplete repeated-array method forwarding, and submitter collision ordering. Those changes were corrected before final source. The successive failures and their actual reruns remain in [reproduction](reproduction.md) and [root receipts](root-ui-receipts.md).

## Row walk

| Row | Independent disposition |
| --- | --- |
| RQ-01 — Native form/input activation and successful controls | **Done for the selected matrix.** Root compared genuine native forms, checkbox change, and submitter overrides against pinned upstream. The final 880 collision cases cover the important same-name boundary: POST preserves ordered `intent=draft` before other fields and appends `intent=save`; GET removes the draft and appends the clicked submitter. Upstream/ESM/classic POST and upstream/ESM GET each made exactly one request with selected content and the six-event normal trace. FormData-backed submission retained repeated, checked, multiple-select and text values while omitting unchecked/disabled controls. |
| RQ-02 — Basic verb URL/body/header construction | **Done for the selected matrix.** Root’s upstream/ESM receipts covered POST, GET, DELETE, PUT and submitter-overridden PATCH. Exact URL/body ordering and percent encoding matched. GET/DELETE used URL parameters and no sent entity; POST/PUT/PATCH used URLencoded request bodies. The receiver’s empty DELETE body stream is preserved literally in the receipt. HX headers, original-verb-derived Content-Type/URL mode, mutated path and custom header were observed. |
| RQ-03 — Mutable request details and cancellation | **Done for the contracted fields and routes.** The real `configRequest` event mutates path, header and parameter values. Root at 5fe verified append-only repeated `push`, native `FormData.set`, scalar property replacement order, array `splice(start)`, variadic `splice(start, 0, …)` and upstream-compatible undefined mutator returns; the final 880 delta only changes submitter ordering and fixture placement, so this unaffected request-config evidence is retained. GET→POST mutation retained the source’s original URL-parameter/header derivation. `configRequest` and `beforeRequest` cancellation each made zero requests; `beforeSend.preventDefault()` still sent one. The implementation retains actual XHR/event objects. Broader parameter types/introspection and complete configuration parity remain Arc03 work. |
| RQ-04 — Selected status/no-swap/error outcomes | **Done for the selected statuses.** Root’s upstream/ESM/classic cases covered accepted 204, accepted 404, canceled 404, and accepted 200 with `shouldSwap=false`. Traces and final flags matched: 204 succeeds without swap; accepted 404 emits `responseError` and is failed; canceled 404 has no error event and leaves `successful`/`failed` absent; accepted no-swap 200 succeeds without swap, settle or error. The final 880 delta changes only submitter construction and its fixture order, so the earlier status evidence remains applicable. Network/abort/error policy outside these cases remains Arc03. |
| RQ-05 — Package/repository validation and independent review | **Done.** The final exact source has root-owned no-dist `make test-suite` and canonical `make check` passes, plus my separate build, dist, generated-workspace consumer, resolver graphs and IIFE reproduction below. Prior failed and corrected attempts are retained rather than counted as passes. |

## Source assessment

The last correction in `runtime.lykn:156–164` now follows the pinned submitter ordering: when the effective verb is GET it deletes ordinary form values with the submitter’s name before appending the clicked value; for non-GET it leaves the already ordered ordinary FormData entries in place and appends the submitter. The final fixture places the colliding ordinary input before other successful controls, so it checks interleaved wire order rather than only value preservation.

The repeated-value proxy at `runtime.lykn:200–231` now preserves the pinned behavior: `push` appends only the new FormData entry; other callable array methods apply all arguments to the backing array, resynchronize with `forEach` (skipping holes), and return `undefined`; direct index/length writes resynchronize. Root’s real wire cases verified tail deletion, multi-insert ordering and the projected mutator return value. Scalar parameter assignment uses delete-plus-append, matching the source’s replacement order. The earlier reviewer concerns at 1cc, 5fe and before are resolved in the final delta and retained as history.

Mutable `configRequest` path verification remains before XHR allocation/open. Response projection keeps XHR and nested references live, and the selected pre-send and post-response cancellation paths remain distinct. The implementation is candidly partial; this verdict does not promote it to full-core parity.

## Independently reproduced package checks at 880

Using the exact pinned CLI `/private/tmp/lykn-p09-a02-toolchain.MPvGlT/target/debug/lykn` and Deno 2.9.6 `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, I ran on the clean archive snapshot:

- `lykn build` — exit 0; `@lykn/lang`, `@lykn/browser`, `@lykn/testing` and `@lykn/htmx` built.
- `lykn dist` — exit 0; all four actual workspace members staged.
- Copied the staged `@lykn/htmx` into a fresh Deno workspace member using its generated `deno.json` name/exports. A Lykn consumer imported bare `@lykn/htmx`, checked default/named object identity, version/config and `process(null)`, compiled, and ran under Deno with exit 0. `deno info --config deno.json --json` resolved the consumer to copied `packages/htmx/mod.js` and `runtime.js`; redirects and npm packages were empty.
- A separate no-import Lykn consumer graph contained only its 35-byte entry module. The core graph contains the consumer entry plus staged `mod.js` and `runtime.js`; it has no stdlib, SSE or npm dependency.
- Generated `package.json` maps `.` to `./mod.js`; generated Deno metadata exports `./mod.js`. The stage contains the real modules, metadata, README and LICENSE. The staged declaration files remain forwarding shims, not useful signature proof; Slice02 makes no useful-typing claim.
- Bundled the staged `browser.js` with `deno bundle --no-config --no-remote --format iife --platform browser …`. Deno emitted its experimental-bundler warning and bundled two modules. The resulting classic asset has no top-level ESM import/export and assigns `globalThis.htmx`.

Final independently generated SHA-256 values: `mod.js` `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`; `runtime.js` `e1b8704343d7a1d2d52b793838b9aad4d82f7c339c2724a9c384d86d0813aa1c`; `browser.js` `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`; classic IIFE `c3940b7afe9e24014f61012aa2ec93b2ed16054b9909df728dca67b01aa311e1`. Root’s final 880 receipt independently reports served runtime/classic/observer bytes matching this freeze.

My first classic-bundle attempt used an empty task-scoped `DENO_DIR` and failed because that cache lacked esbuild and network DNS was unavailable. Repeating the same real Deno command with Deno’s existing cache succeeded. A preliminary import-map directory attempt failed with `ERR_UNSUPPORTED_DIR_IMPORT`; the required generated Deno workspace package-name export resolution above passed. These are retained verification attempts, not product failures.

## Root-owned browser and repository evidence

Root’s genuine in-app runs and direct counters are recorded in [root-ui-receipts](root-ui-receipts.md). They use real pinned upstream, staged ESM and an actual classic IIFE; no synthetic activation, fake DOM/XHR, fixture-side request engine or expected-outcome generator supplies the product behavior. The final interleaved submitter cases at 880 each made one request with the expected ordered body/query and selected response.

At exact 880, root’s detached clean checkout passed standalone no-dist `make test-suite`: 1,662 tests across 76 steps, 0 failures. Canonical `make check` passed Rust, build/lint/citations, the same 1,662/76 suite and 482 documentation examples; final “All checks passed”, exit 0, clean checkout. Logs:

- `/private/tmp/lykn-p09-a02-gate.QkgeMa/s02-880cb728-no-dist-test-suite.log`
- `/private/tmp/lykn-p09-a02-gate.QkgeMa/s02-880cb728-make-check.log`

I did not duplicate either canonical gate or claim root’s in-app browser session as my own.

## Limits and follow-up

This slice does not claim extended trigger grammar, include/params/vals/vars inheritance, full validation, multipart/files, synchronization/abort races, redirects/history, OOB/partials, full configuration/error/event/extension API parity, full request-parameter object coercion/introspection, or the complete last-focused/programmatic submitter tracking policy. Those remain under Arc03 as planned. SSE remains Arc04; useful staged typing, delivery adapters, licensing, release and downstream application acceptance remain Arc05/other owning plans. No license decision, remote CI, integration, publication or release is implied.
