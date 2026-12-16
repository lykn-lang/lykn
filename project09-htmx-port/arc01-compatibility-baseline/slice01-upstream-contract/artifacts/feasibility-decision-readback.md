# Feasibility and decision readback

## Static findings

The selected core source is available from a shallow blobless Git checkout at
exact commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. The package manifest,
license, source, minified dist, and source/generated declarations in that
checkout match blob IDs from the complete pinned tree receipt. The first shared
core archive was truncated and is superseded by the verified checkout.

Core declares license `0BSD` and package delivery including browser UMD, ESM,
CJS, AMD, minified/gzip, extensions, README, and `dist/htmx.esm.d.ts`. The
inspected declaration exports `HttpVerb`, request/response, trigger, swap,
response-handling and extension types, defaults to ESM `htmx`, and describes
public methods including `onLoad`, `process`, `on`, `off`, `trigger`, `ajax`,
DOM helpers, `values`, class helpers, `swap`, extension registration/removal,
logging and config. Internal/source fields not represented by those declarations
still need an explicit public-surface reconciliation.

SSE package `htmx-ext-sse@2.2.4` has a shipped BSD Zero Clause LICENSE, but no
`license` metadata field. Its runtime source and `dist/sse.js` are byte-identical
to the downstream application's SSE file. Registry `gitHead`
`5f10b3bf036455162009df5394ba82837e034085` could not be fetched from the
reported official repositories; the available official source/test commit
`82db5bce51d2a255f0bcc6b93da5dd35130a296d` has byte-identical runtime code and
28 declared test cases. This supports runtime identity, not git ancestry.

The historical downstream application control loads classic deferred
`/htmx.min.js` then `/sse.js`, responds to `HX-Request`, sends `HX-Redirect`,
uses `hx-select`/targets/swap/history/sync and a custom request header, and
configures its protected pages with `allowEval:false`, `allowScriptTags:false`,
`selfRequestsOnly:true`, private history and per-page status handling. Its
htmx core is 2.0.8; no semantic source-diff of 2.0.8 vs 2.0.11 was completed.

Lykn guidance says the authored surface is Lykn, output is ESM-oriented and
there is no mandatory runtime library in generated user programs. The compiler
and package staging path are facts about the toolchain, not proof that it can
yet emit the required classic browser global or preserve htmx host behavior.
No compiler, package stage, browser, service, or test suite ran in this
inventory.

## Candidate package boundary (readback, not implementation approval)

Treat core and SSE as separately selectable packages, with SSE an opt-in
extension depending on the compatible core contract. Preserve classic script
delivery and a global `htmx` API plus extension registration as a downstream application
compatibility requirement. ESM may be a separate entrypoint if the real Lykn
dist gate proves it. Generate artifacts from Lykn source through Lykn's package
staging workflow; do not hand-author compiled JavaScript or generated
manifests. Carry the relevant license notice with each selected package shape.

These are candidate constraints inferred from the current consumer and the
approved package direction. Slice02 must prove mechanics using real Lykn CLI,
real `lykn dist` output and a real browser before public API/package decisions
are settled.

## Slice02 proof obligations

1. Compile a minimal DOM-facing Lykn module with host globals, typed callbacks,
   closures, exceptions, arrays/objects and async operations. Inspect generated
   JavaScript for semantic fidelity and unintended runtime helpers.
2. Stage from package-root Lykn source with the real `lykn dist` recipe; inspect
   emitted JavaScript, manifests, declarations and package contents.
3. Load real emitted classic core and SSE artifacts in a browser. Verify global
   API visibility, script order, extension registration and startup. Use a real
   browser/EventSource endpoint for behavior evidence; static case declarations
   and upstream tests' harness mocks are not evidence for this gate.
4. Exercise downstream application constraints with real emitted code: eval/scripts disabled,
   same-origin-only requests, history opt-out, custom status response handling,
   fragment routing, private history and SSE auth-end behavior.
5. Decide package entrypoints, generated typings, source maps, minified/gzip
   delivery and optional SSE packaging after observing real staging output.

## Held decisions and owners

| Question | Evidence now | Next owner/gate |
|---|---|---|
| Core artifact inventory completeness | Complete pinned checkout and tree; package/source/dist/declaration/LICENSE blob identities checked | Independent reviewer confirms source manifest, package forms and declaration/source API reconciliation agree. |
| SSE provenance | Published 2.2.4 tarball integrity/bytes; official byte-matching runtime/test commit 82db…; inaccessible registry gitHead 5f10… | Preserve the gitHead mismatch; decide whether matching bytes and tests are sufficient source provenance for this baseline. |
| Upstream test accounting | `case-index.tsv` has 862 ordinary core + 1 skipped core + 28 SSE declarations; `test-file-behavior-map.md` maps 50 core files + 1 SSE file to families | Independent reviewer checks counts, full case declaration index, family reverse mapping and remaining case-level claim limits. No tests ran. |
| Public API and declarations | Core API/config/types/attributes/headers/events cataloged in `api-contract-catalog.md`; `_` identified as internal | Independent reviewer checks catalog against exact source and `.d.ts`; downstream design decides supported API and extension notification contract. |
| License metadata/notices | Core 0BSD; SSE BSD Zero Clause notice shipped but no metadata license field | Carry notice in any distribution; owning package/release review sets metadata and scope. |
| Browser global vs ESM package shape | downstream application classic-script consumer; core upstream ships multiple forms; Lykn source workflow ESM-oriented | Slice02 real Lykn build/dist/browser gate; no package form selected here. |
| downstream application core version delta | Exact old artifact hash/version and selected v2.0.11 source pinned | Review old/new source changes and add consumer regression cases. No local semantic patch claimed. |
| Runtime/browser compatibility | Static inventory only | Slice02; no compatibility claim from this slice. |

## Exact source inputs and commands

Inputs:

- `/private/tmp/lykn-p09-inventory.oOHLoIhs/core-tree.json` and initial
  extracted core files; the initial `htmx-core.tar.gz` was incomplete.
- `/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core`, exact pinned
  `HEAD fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`.
- `/private/tmp/lykn-p09-inventory.oOHLoIhs/htmx-sse.tgz` and expanded package.
- `/private/tmp/lykn-htmx-baseline.nAtBUK1S/sse-registry.json`.
- `/private/tmp/lykn-htmx-baseline.nAtBUK1S/sse-compatible-tree.json` and
  `/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-sse-tests/{ext/sse.js,index.html,util.js}`.
- Historical downstream htmx 2.0.8 and SSE 2.2.4 assets, identified in the manifest.
- Lykn `release/0.6.x` at `2d0470ea3ecddfe63bad77eeb062815021bf7314`,
  `skills/lykn/SKILL.md`.

Static commands included `cat`, `find`, `ls`, `wc`, `file`, `tar -tzf`,
`gzip -t`, `curl` (bounded read of the immutable pinned commit), `sha256sum`,
`shasum -a 256`, `git status --short --branch`, `git rev-parse`,
`git hash-object`, `git ls-tree`, `jq`, `rg`, `sed`, `sort`, `uniq`, and `cut`.
The downloaded codeload tar did not extract cleanly; the exact shallow pinned
checkout is the evidence source used for recovered docs, declarations and
cases. No test, compiler, browser, package manager, application, or custom
harness was executed. Upstream test declarations and test-fixture dependencies
were inspected only as source.
