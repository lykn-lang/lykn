# htmx 4.0.2 retarget research

Date: 2026-12-15. Author: Codex, current planning collaborator. Evidence:
attested read-only source/doc/test inspection and local identity/hash checks;
no upstream tests, compiler specimens or browser migration trials executed.
Purpose: support the Operator's selected retarget, the amended Project09
roadmap and subsequent implementation design. This record seeds HC-01/02/04/05;
it does not independently accept them.

## Decision and research boundary

The Operator selected 4.0.2 core/SSE first, with hx-live as a separate later
arc, then confirmed that application maintainers own their migrations. This research covers that
release's architecture, migration contracts, tests/distributions and Lykn
implications. It ends with a revised plan and named remaining proofs. It does
not expand into implementing the port, migrating downstream applications, benchmarking competing
frameworks or translating other extensions.

Framework routes used: project-management's canonical layout, top-down/late
planning and tracked plan-change discipline; work-verification's ledger,
evidence-strength and explicit no-op/deferral rules; engineering posture's
distinction between source observations and runtime conclusions. No new agent
workflow or independent verification is claimed. Existing Arc02 prompts and
acceptance records are preserved.

## Release identity and reproduced hashes

`gh repo clone bigskysoftware/htmx <scratch> -- --depth 1 --branch v4.0.2`
succeeded after network escalation; `git rev-parse HEAD` returned
`b3ad39a947fe6ee48dd5e9958959e24964dac430`, and `git status --short` was empty.
The scratch checkout is disposable; reproduce from the
[exact tree](https://github.com/bigskysoftware/htmx/tree/b3ad39a947fe6ee48dd5e9958959e24964dac430),
not from a saved temporary path. The earlier codeload/curl attempt failed to
resolve in the sandbox and stalled after escalation; it was stopped. It is
not an alternate acquired artifact or hash source.

The [4.0.0 announcement](https://four.htmx.org/announcements/2026-08-28-htmx-4.0.0-is-released/)
is dated August 28, 2026. GitHub published 4.0.2 on November 18 UTC; its
release-tree changelog labels it November 17. Keep those publication/changelog
dates distinct; the target is the exact commit, not the date label.

Reproduced with native `shasum -a 256` in the clean checkout:

| Release-relative file | SHA-256 |
| --- | --- |
| `src/htmx.js` | `479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b` |
| `src/ext/hx-sse.js` | `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39` |
| `src/ext/hx-live.js` | `25491fc81fe8a96bfc1e66cc6e9f7fa6194429ca3463973e6fcdd5935511dfef` |
| `src/htmx.d.ts` and `dist/htmx.d.ts` (each) | `e7329086bb7fb273e6e631fb0272285a56bb1a7d6432eef38b5a4a6d06a19916` |
| `dist/htmx.js` | `2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3` |
| `dist/htmx.esm.js` | `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83` |
| `dist/ext/hx-sse.js` | `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39` |
| `dist/ext/hx-live.js` | `25491fc81fe8a96bfc1e66cc6e9f7fa6194429ca3463973e6fcdd5935511dfef` |
| `LICENSE` | `d3d2456f76414f2456104660ebd65aff1c04cd7966b942bdabd63f3cdb316a38` |
| `package.json` | `c5e71b6267fe94b3ee05b902a727291a82e33a57cf9fd7c361463cdc3831546b` |
| `test/web-test-runner.config.mjs` | `f002d52cf058730abd77526bf52cfb71e5ec4700cad44154d5551ab860fafa49` |
| `test/tests/ext/hx-sse.js` | `bc34804ba0b3d32baf91eb723ba8b5a61357832f084f99a764c7a84a378a12d0` |
| `test/tests/ext/hx-live.js` | `b7f03fda0b5f850cd05bcbd430226ba3c49ed6cb3e1b7cff8cf38b33d8775960` |
| `www/src/content/docs/whats-new-in-htmx-4.md` | `fdfd6704a34a9c409fcadae7ea6dd1271755237c6331c255e14ce0ebce7ac938` |
| `www/src/content/docs/extension-htmx-4-migration-guide.md` | `b2cdbfdbbf45c4d2f6bb4af955f9570343e70f7fe7f762e51357e7ae0d1e0042` |
| `www/src/content/docs/hcon-guide.md` | `36f802c425e9a55e960b2b13fa3a1e1a6c200340bcc1fb12ba58dfa804bd6935` |
| `www/src/content/docs/htmx-events-guide.md` | `cd8755ae6988ce324d0608cfd0e094c181c7266e06af0f7eb702717df9b3525f` |
| `www/src/content/docs/extension-authoring-guide.md` | `bd7b91d69091b66513bbff43a6b193dc9f06d6e4fe75eb94fd7b78e5aca1d915` |
| `www/src/content/docs/morphing-swaps-guide.md` | `f2063ab22a5085a61d3499dddbf684a5a8a8a629b5e45d8baf6a2af51349a460` |
| `www/src/content/extensions/02-hx-sse.md` | `85e90db70ee6478c6eeaca8ebb27b658e5c905741f58543d05392f4f502b5e25` |
| `www/src/content/extensions/06-hx-live.md` | `4df828fd0ee976725c45cf11765059bca53775870cd69db8e3ef8d1991c42111` |

Git tree identities: `HEAD:test/tests` is
`6e0085d678f8e92fc6b445794fccf63ffdcb0562`; `HEAD:www/src/content` is
`b9479f2be17d2e389abbbfff5bc280f0ba52d9b4`. These pin the populations;
they do not reconcile every case. Registry/CDN bytes, all other dist forms and
test/dependency hashes remain Slice01 manifest work. No upstream package
installation or build was run.

## Contract and verification ownership

Paths in this section resolve within the exact upstream tree above. Online
guides are navigation aids; the release-tree counterparts supply the selected
version's text. Where source, types, tests or prose disagree, retain both and
resolve the observed contract explicitly instead of silently following newer
docs or adding a speculative upstream fix.

| Boundary | Port implication / discriminating check | Owner |
| --- | --- | --- |
| HCON and inheritance | One structured parse/merge contract across triggers, swaps, vals/headers/config; test quoted commas, false/zero, JSON fallback, dotted paths, aliases, `:inherited` and `:append` | Arc01 inventory; Arc03 implementation |
| Request/context | Replace the current XHR owner with Fetch and one live mutable `ctx`; observe mutation before encoding, unconsumed response hooks, cancellation, abort/timeout, finalization and queue progress | Arc03 |
| Forms and HTTP | Native successful controls, submitters, validation, multipart/files, GET/DELETE versus body encoding, method/action precedence, status routing and headers | Arc03 |
| Triggers/concurrency | Full grammar, polling/intersection and event options; queue/drop/replace/abort, including a delayed older response that must not overwrite the replacement | Arc03 |
| DOM swaps | Ordinary aliases plus `outerSync`, morphing, preservation/focus/selection, settlement, cleanup, OOB/partials and their ordering; retain node identity observations | Arc03 |
| Navigation/history | Boost, redirect/header precedence and history refetch; direct URL access/full-page response, back/forward and superseded restoration requests | Arc03 |
| Extension host | Registration/allowlist, internal API, direct `handle_swap`, scope/morph/lifecycle hooks, response takeover and asynchronous completion | Arc03; unmodified SSE/live used as host consumers |
| Streaming | SSE consumes the response before ordinary body reading, and uses the actual swap host for each accepted unnamed message | Arc04 |
| Live | DOM binding/proxy/scope behavior, observer/microtask/timer lifecycle and swap/morph interaction | Arc07; core hooks required in Arc03 |
| Distribution/effects | Real staged named exports and browser globals, cold import, declaration usability, isolated graphs; no mandatory SSE/live payload | Each increment; assembled Arc05/07 |

Primary guides inspected: [HCON](https://four.htmx.org/docs/hcon-guide/),
[events/context](https://four.htmx.org/docs/htmx-events-guide/),
[extension authoring](https://four.htmx.org/docs/extension-authoring-guide/),
[morphing](https://four.htmx.org/docs/morphing-swaps-guide/), and
[migration](https://four.htmx.org/docs/whats-new-in-htmx-4/). Full parity also
includes the applicable reference surface; this table is an ownership seed,
not an exhaustive feature or test count.

### Core changes that affect accepted Arc02 work

At Lykn `release/0.6.x` commit
[`6f1376bab66552972ce8e4a75d2811f081e75f3d`](https://github.com/lykn-lang/lykn/tree/6f1376bab66552972ce8e4a75d2811f081e75f3d),
`lib/htmx/runtime.lykn` still constructs XHR, exposes `xhr/requestConfig`,
walks ancestors for target/select/swap, uses v2 events and a 20ms default settle
delay. Rework these owners before layering v4 features. Reuse existing native
form, inserted-node, detached-element, selection and swap fixtures with v4
oracles; keep original v2 observations intact.

The v4 release defaults include explicit inheritance, 60s request timeout,
1ms settlement and status exclusions 204/304. Its migration guide also changes
DELETE form inclusion, request-header identifiers, OOB order and queue syntax.
Do not implement migration by event-name substitutions alone: context shape,
mutable timing, task lists and header precedence change too.

The v2 pin already had partial handling. Preserve that obligation from the
old full-core plan and reconcile its v4 semantics; a headline “new feature”
list is not the version delta. The
[original follow-up register](../../../arc02-core-request-and-swap/artifacts/full-core-follow-ups.md)
continues to own unresolved startup BODY events, matching-ID transition
attributes, full policy/API, declarations and compiler/ADT/consl composition.
V2-only mechanisms receive explicit removed-contract dispositions, not silent
deletion of their historical evidence.

### SSE implications

The same-release extension is in `src/ext/hx-sse.js`; its selected unminified
dist bytes match that source. It registers as `sse`, hooks response arrival,
and extends core's completion path. Implement ordinary finite-request streams
and persistent `hx-sse:connect` separately. The latter defaults to reconnect,
background pause and immediate release; ordinary request streams default to
release at end. Release affects request ownership/indicators/disabled controls
as well as eventual stream cleanup.

Acceptance must cover incremental UTF-8/line/field boundaries, multiline data,
comments, BOM, IDs and empty-ID reset; named events versus unnamed HTML;
async `waitUntil` and cancellation; retry/backoff/jitter/timeouts; close reasons,
removal/abort and no leaked reader/listener/timer. Observe the exact release
before asserting an intended edge-case result. Replay is server-owned and
does not confer deduplication. Include OOB-only messages and explicit empty
swap overrides. [SSE guide](https://four.htmx.org/extensions/hx-sse/)

### Separate hx-live arc

The same-release extension registers as `hx-live`; its selected source/dist
hashes match. Its core dependencies include HCON, attribute/element state,
expression execution and `htmx:scope`, before-morph-attribute, after-process,
before-cleanup, before-swap and finally-swap hooks. Core completeness must
retain these even before Lykn live ships.

Arc07 covers bindings and their value conversions, q/query proxies and scoped
data/ARIA/classes/styles, helpers/async effects, configuration and actual
`htmx.live` API. Check input/change versus property writes, coalescing,
self-mutation, morph reprocessing, async overlap/debounce and deactivation
after the last binding. This is DOM-based reactivity, not a Datastar-compatible
signal implementation. [Live guide](https://four.htmx.org/extensions/hx-live/)

## Lykn implementation implications

The explicitly requested `lang/skills/lykn/SKILL.md` in the main checkout at
`ba60fdea` was read completely, together with relevant release-home guidance.
Use the assigned source checkout's current AGENTS, `skills/lykn/SKILL.md`,
`docs/philosophy.md` and guides when implementing; older skill shorthand about
runtime targets or syntax cannot override current browser/package contracts.
Release-home source pointers for this inspection resolve at `6f1376ba` above.

- Use surface `func`/`fn`, typed boundaries, named exports and controlled
  mutation. Host-facing `:any` is an intentional interop option. Keep the
  ordinary public mutable `ctx`, FormData, Headers, Response, DOM and AbortSignal
  live; do not convert them into cloned ADTs. Internal ADTs are a separate
  benefit-based design choice, not an upstream public contract change.
- Fetch, AbortController, TextDecoder, streams and async generators/iteration
  have relevant language/guide forms. This establishes a plausible translation
  route, not current-compiler or browser proof. Slice02 must exercise reader
  lock release, abort reasons and Promise/finally sequencing.
- The upstream implementation uses classes/private fields, receiver-bound
  callbacks, proxies and dynamic expression constructors. Lykn can use closures
  or appropriate class interop while preserving behavior. Probe receiver and
  proxy identity semantics; avoid blanket immutable rewrites of mutable hosts.
- HTML expressions remain upstream-compatible JavaScript. Writing the runtime
  in Lykn does not authorize silently changing `hx-on`, filters, `js:` values
  or live expressions into Lykn syntax. Preserve the core expression/security
  hooks; translating the optional CSP extension is separate scope.
- The existing safe cold ESM import is a Lykn requirement. Upstream browser
  initialization dereferences browser globals. Design the guarded package
  facade and ESM/global extension registration explicitly, including whether
  import order causes one or two runtime instances. Inspect generated graphs.
- Inspect generated interop against `docs/host-contract.md` v2, especially
  callable receivers, protected-root shadowing and any inline data-module
  fallback. Its documented ESM/CSP and bundled-eval limits matter to browser
  delivery. Prove the actual chosen source/build path; do not assert generic
  CSP support or weaken host protections to make a port specimen pass.
- The main skill's async/mutation/module guidance and release guides
  `07-async-concurrency.md` (microtasks, generators, abort and streams),
  `06-functions-closures.md` (interop/receivers) and `05-type-discipline.md`
  are implementation inputs. Compiler gaps return to their owners instead of
  handwritten-JS product fallbacks.

## Test and distribution findings

The clean release has 88 files under `test/tests` (native file enumeration;
not a case count or execution denominator). The tree identity above is the
reproducible population. The configured runner loads source, a Fetch mock and
a CDN Chai script; package scripts use web-test-runner/Playwright and include
Node/Python helpers. Those recipes were inspected, not installed or executed.
Inventory scope also includes the manual/browser tests and relevant types.

Source tests call `__` internal methods, while the release build rewrites those
names into private methods in core dist. Ext unminified files are copied and
declarations forwarded; upstream ESM adds a default export and browser global.
The port's named exports and cold import are separate adapter obligations.
Use dist for deployed-browser comparison; map source-only tests to equivalent
assertions without promising internal implementation parity.

High-value retained test families: `unit/HCON.js`, `unit/__issueRequest.js`,
`unit/swap.js`, `unit/morph.js`, attribute tests, `end2end/basic-history.js`,
`end2end/events.js`, `ext/hx-sse.js` and later `ext/hx-live.js`. Selected SSE
cases inspect cancellation/async ordering, release, cursor clearing, OOB-only
messages and removal; live cases inspect mutation coalescing and cleanup.
These are discriminating oracle inputs, not evidence that the Lykn port passes.

Next steps must reconcile all required cases, skips and dependencies and add
real served fixtures where mocks cannot establish browser/network behavior.
Include POST stream, delayed response replacement, history refetch, split
decoder chunks, and core/SSE/live interoperation. Do not execute upstream
Python or add npm/Node tooling without an explicit policy-compatible decision.
No new helper/validator logic is authored outside surface Lykn.

## Downstream application migration handoff

Owner: **Operator**, outside Project09 implementation and acceptance. These
are migration considerations for applications adopting htmx 4.x:

| Boundary to check | Application implication |
| --- | --- |
| Inheritance | Mark intended parent target/headers/confirmation/config inheritance explicitly, including session/CSRF headers |
| Events/context | Update names and payload access; recheck cancellation and completion timing |
| Attributes/config | Audit ignore/disable renames, removed attributes, trigger queue syntax and changed defaults |
| Headers/errors | Adapt server identifier parsing and response handling; return appropriate error fragments or configure status swaps |
| History | Ensure navigable URLs return a full resource suitable for refetch; retest login/logout and protected-page back navigation |
| SSE | Replace v2 connect/swap/close attributes; named messages now dispatch events, unnamed messages swap; review replay, visibility, release and terminal auth handling |
| Assets/extensions | Pin core and SSE together at 4.0.2; legacy `sse-*` aliases are removed in 4.0.2; optional v2-compat is an application choice, not a port prerequisite |

Project09 can provide this contract and a candidate before downstream adoption.
If the Operator later supplies a migrated build, compare upstream 4.0.2 and
Lykn assets against that same application and separate application migration
failures from translation failures. No asset-only replacement of the old v2
application is claimed. Deployment, account and data actions, and rollback
remain under its own authorization.

## Remaining proofs and next ownership

Slice01: complete manifest/registry-dist reconciliation, full public/test matrix,
v2 applicability mapping, browser and harness/tool policy, adapters and useful
declaration decisions. Slice02: bounded real upstream and Lykn host/package
proofs under an issued assignment. Arc03/04: implementation and fresh v4
comparison. Arc05: standalone core/SSE acceptance. The later live arc:
separate full live acceptance and composition. All corresponding ledger rows
remain open; this source research does not close an implementation gate.
