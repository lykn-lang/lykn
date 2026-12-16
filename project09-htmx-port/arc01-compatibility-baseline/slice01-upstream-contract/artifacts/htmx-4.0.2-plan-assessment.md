# htmx 4.0.2 planning assessment

2026-12-15. Planning collaborator source inspection and direct byte checks.
This assessment updates the work plan. Slice01 still owns the full inventory,
and its independent acceptance remains open.

## What the assessment verified

- The public release resolves to `b3ad39a947fe6ee48dd5e9958959e24964dac430`.
  The exact `htmx.org@4.0.2` registry tarball contains 73 regular files.
  Its computed SHA-512 SRI matches the registry value. Tarball SHA-256 is
  `4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae`.
  Direct `cmp` found byte equality for 14 selected files: package metadata,
  LICENSE, both core browser formats in unminified and minified builds,
  both core source maps, core declarations, and the unminified, minified and
  map files for each of SSE and live. Other tarball entries and CDN delivery
  have no comparison result in this assessment. [Release](https://github.com/bigskysoftware/htmx/releases/tag/v4.0.2) · [Registry metadata](https://registry.npmjs.org/htmx.org/4.0.2)
- The published metadata names `dist/htmx.js`, `dist/htmx.esm.js` and
  `dist/htmx.d.ts` as `main`, `module` and `types`, with no `exports` map.
  The core ESM build adds a default export and sets `window.htmx` in the
  browser. The released extension scripts register with the browser host.
  The Lykn package must explicitly design how named exports, cold import and
  extension registration share an instance. A filename or manifest field
  alone supplies no interoperability proof. [Pinned metadata](https://github.com/bigskysoftware/htmx/blob/b3ad39a947fe6ee48dd5e9958959e24964dac430/package.json)
- The pinned runner's glob covers 88 JavaScript files under `test/tests`.
  The manual subtree has 27 tracked files, including support inputs.
  The configured runner loads source, a Fetch mock, helpers and a pinned
  Chai URL. Package recipes expose Chromium, Firefox and WebKit. The pinned
  GitHub workflow installs Chromium for its primary test job. These are
  observed file populations and recipes. Case counts, execution results and
  a Lykn browser support commitment remain separate. [Runner](https://github.com/bigskysoftware/htmx/blob/b3ad39a947fe6ee48dd5e9958959e24964dac430/test/web-test-runner.config.mjs) · [CI recipe](https://github.com/bigskysoftware/htmx/blob/b3ad39a947fe6ee48dd5e9958959e24964dac430/.github/workflows/ci.yml)
- The existing v2 close reports establish a real historical inventory and
  feasibility result. Their denominators and outcomes belong to their v2
  pins. The earlier [retarget research](htmx-4.0.2-retarget-research.md)
  retains its original arc numbers as provenance. Current execution ownership
  is Arc09 for v4 core, Arc04 for SSE, Arc05 for their package composition
  and Arc10 for live. Arc03 is historical v2, Arc07 owns exported ADT
  evidence and Arc08 owns console-library evidence.

Reproduce this byte spot check by acquiring the exact-tag checkout and the
registry tarball from the URLs above, comparing `git rev-parse HEAD` and the
tarball SHA-256, and checking its SHA-512 against `dist.integrity`. Compare
`LICENSE`, `package.json`, `dist/htmx.d.ts`, and the selected asset paths
under the release tree and extracted `package/`. The exact paths are
`dist/htmx{,.esm}.js`, `dist/htmx{,.esm}.min.js{,.map}` and
`dist/ext/hx-{sse,live}{,.min}.js` plus both extension minified source maps.
No package install, upstream build or runtime test was needed for this check.

## Research gaps and where they land

| Gap | Answer needed | Owner and decision |
| --- | --- | --- |
| Complete release and distribution identity | Reconcile required tree, registry, dist, build, docs, test and notice inputs. Track CDN evidence only for delivery channels actually proposed. Record transforms and content differences separately. | Slice01 freezes oracle bytes and distribution boundaries. Arc05 owns delivery, notice placement and reproduction. |
| Finite test denominator and public oracle | Account for each configured file, manual scenario and relevant support input, with explicit skipped, generated, conditional and uncounted cases. Map requirements to tests in both directions. Resolve source/dist/types/docs disagreements by authority and observable behavior. | Slice01 freezes the population and open decisions. Slice02 exercises genuine controls. Arc09/04/10 discharge applicable behavior rows. |
| Browser reproducibility and v2 reuse | Establish what the in-app surface can drive and observe. Identify engine-sensitive cases and supported future routes. Retained v2 fixtures need new expected outputs, asset pins and discriminating checks for 4.0.2. | Slice01 defines routes and unresolved questions. Slice02 captures actual browser/toolchain identity and proves representative raw and staged behavior. |
| Hard-to-reverse core seams | Decide the observable contract for mutable context, HCON/inheritance, response takeover, request release and finalization, morph cleanup and refetch. Make status defaults, event timing, shadow-root collection and expression/script policy explicit. | Slice01 names requirements and owners. Slice02 proves the risky host boundaries. Arc09's first and later increments preserve those interfaces. |
| Same-release SSE integration | Separate finite request streams and persistent connections. Map response consumption, async listener ordering, early release, retry/replay, visibility and terminal cleanup to exact core requirements before translation. | Slice01 supplies the dependency map. Arc04 begins once the core hooks it uses have accepted executable proofs. |
| Package shape and native interop | Distinguish root named exports, public declaration use, classic global, potential default ESM adapter and optional extension activation. Determine load order, duplicate registration/instance behavior and actual graph/effects. | Slice01 makes the design questions explicit. Slice02 exercises the real `lib/htmx` build/dist gate. Arc05 composes core and SSE, Arc10 adds live. |
| Scope and downstream readiness | Separate core host compatibility, actual translated extensions and external migration. Identify earlier ADT/logging dependencies only where a concrete v4 caller needs them. | Arc09 owns host hooks. Arc07/08 keep their evidence and re-pin where needed. Arc05 owns the generic standalone example and migration contract. |

## Planning consequence

The next increment is the v4 upstream contract in [Arc01 Slice01](../slice-plan.md).
Freeze the inputs and traceability first. Select a small set of core/SSE
sentinels with real HTTP/DOM observations for Slice02. A finding that blocks an
oracle, supported browser claim or package form should name the affected rows,
the owner and the evidence that allows work to resume. Retain unresolved rows
through later arcs so a convenient subset cannot become the full denominator.
