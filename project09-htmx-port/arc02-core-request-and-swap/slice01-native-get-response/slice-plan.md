---
project: project09-htmx-port
arc: arc02-core-request-and-swap
slice: slice01-native-get-response
status: complete
version: "1.1"
---

# Native GET response

Deliver the first real `lib/htmx` product route: import the normal package,
activate native `hx-get` / `data-hx-get`, issue a real asynchronous XHR, select
the response fragment, preserve mutable/cancelable response events and complete
an innerHTML swap/settle. The same product code runs in ESM and classic forms.
This is a useful partial core, not a complete htmx compatibility claim.

## Acceptance

CDC accepted exact source `2be042c59ba734c06871f02f0596a1f307762fb7` after
independent Luna source/package reproduction, root-owned real in-app comparison
and clean exact-commit standalone/canonical gates. NG-01–05 are done within
their stated subset. See [CDC verification](cdc-verification.md),
[closing report](closing-report.md) and [retrospective](cdc-retrospective.md).
The following preflight remains historical. Full requestConfig is Slice02;
Arc07 HC-03–05, full core, useful staged typing and release remain open.

## Current preflight, authority and ownership

The Operator authorized all Arc02 slices in Autonomous Mode until completion or
a concrete blocker; no per-slice pause. CDC is Sol 6.1/high in
`/root/slice01_cdc`. CC is separately dispatched OpenAI Luna 6/high; the fresh
reviewer is `/root/slice01_cdc/arc02_review`, also explicitly Luna 6/high.
Actual CC context is `/root/slice01_cdc/arc02_cc`. Requested dispatch settings are
explicit; backend self-report may remain unknown. No model fallback inferred.

Planning is `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
`planning`, starting at `f3be8949db312c2e1f6a54f9a3d1f36dbbd6fc73`. Protect
concurrent Arc08 consl planning/source. Product source is
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc02-core`, branch
`codex/project09-arc02-core-request-swap`, initially clean exact
`7c61da5c94f96a2a4323e43602ffdaa422357e1f`. No source exists under `lib/htmx`
yet. Only this dedicated product worktree is mutable for implementation.

CC owns its explicit product allowlist, source index, slice evidence artifact
`artifacts/reproduction.md`, eventual proposed closing report and task-generated outputs
until scoped commit/freeze; CDC owns planning and planning Git/index. Reviewer
prepares immutable upstream contract now, reads frozen candidate later and uses
separate build outputs. Root owns all in-app browser interaction and can run
`make check` in a real isolated exact-commit checkout after CC commit. Coordinate
output ownership before any recursive build/test loader or cleanup. No merge,
rebase, push, publication, remote CI, license selection or other-arc implementation.

Root freshly built the actual selected compiler with Rust 1.97.0, locked/offline:
`/private/tmp/lykn-p09-a02-toolchain.MPvGlT/target/debug/lykn`, SHA-256
`a925ff8b51e11e9d25a47af216f7f082d2941c9d16d6e84a0541cef8dfd749eb`.
Deno 2.9.6 remains at `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
Root replayed both stronger native #9 fixtures on this compiler, and actual
Arc01 `lib/htmx` fixture build/dist plus fresh none/core/both consumers passed
on the new pin. These retained root preflights do not replace product gates.

## Product design and exact supported route

Use a runtime member named `@lykn/htmx`, development metadata only, with
`exports: {".": "./mod.js"}` (the proven emitted-JS spelling). Add the real
`./lib/htmx` workspace member and a contributor import alias in root project.json.
Do not advertise a `./sse` product entry or add an SSE/console stub. Runtime
package files are ordinary surface Lykn at package root. Split modules only
where actual cohesion warrants it; recommended first files are `mod.lykn`,
`runtime.lykn` and `browser.lykn`. Root exports the actual default object and
named `version`, `config`, `process`; add further public functions only when
implemented and supported by the scoped source contract. Classic entry exposes
the same real object as browser `htmx`. Cold Deno import is safe without a DOM;
normal browser import automatically initializes once.

`process` handles the supplied root and current eligible descendants without
duplicate listeners; changed/removed activation on an explicitly processed
node must not retain a stale handler. Process newly inserted native controls
on settlement. Preserve native click cancellation: bare non-form buttons are
not canceled; form submitters and navigable anchors follow pinned shouldCancel.
Extended triggers, inheritance/validation policy and full imperative API remain
Arc03; state the currently supported attribute/selector forms honestly.

The request path creates a real `XMLHttpRequest`, opens uppercase GET async,
sets the source-backed HX headers and MIME, and sends a null GET body. Do not
substitute fetch or a fake xhr-shaped detail object. Keep actual xhr, target,
requestConfig and path info references in ordinary mutable response details.
Use original source behavior for target/default selection and supported
`hx-`/`data-hx-` spellings. A simple owner-local boolean is the initial swap
representation; cancellation returns before accepted-callback outcome flags.

For the chosen response path: beforeOnLoad then beforeSwap; cancel returns
without swap or outcome flag updates. Accepted callbacks may mutate target,
serverResponse, shouldSwap/error/select/swap fields; reread their final values
before the branch. A 200 response swaps; a canceled response still reaches
request completion. Preserve bubbling/cancelable/composed events, live details,
source kebab dispatch and extension-call short-circuit rules where applicable;
no extension host is implemented or advertised here. AfterSwap precedes settle
work/afterSettle. Zero delays are synchronous; default settle delay is20ms.
Use normal added/swapping/settling class defaults and real DOM operations.
No fake reference-side request/swap function may drive the candidate.

## Proof and files

S01's real HTTP fixture compares pinned upstream core
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` against actual staged candidate
ESM/classic assets with the same markup and observer. Adapt the accepted Arc07
observer only for implementation/case addressing; keep its projections real.
Positive mutation must yield `mutated-selected-v1`, one selected node/no decoy,
unchanged sibling, one request, beforeSwap status200/shouldSwaptrue and the
selected six-event zero-delay sequence. Fresh cancellation must keep the initial
DOM, make one request, set defaultPrevented, have no swap/settle events and omit
later successful/failed flags. Capture actual values, not injected expectations.
Record actual xhr identity and native click/cold/import/process properties.
Use fresh pages/counters and retain a failed attempt separately if it occurs.

Build and dist the actual product member, copy actual stage to a fresh consumer,
resolve the generated root export and compiled sibling, inspect actual emitted
modules/declarations and retained no-import/core graphs. Native Deno is used
for actual package/API/import checks, not a fake DOM. Root runs actual in-app
upstream/candidate pages; send stable URL batches, expected interactions,
PID/session and exact consumed hashes promptly. Syntax checks alone do not prove
browser behavior. Product `./sse` remains absent until Arc04; the current-pin
Arc01 two-entrypoint fixture is only separate substrate evidence.

Source allowlist: `project.json`, `deno.lock` (only the generated local
`@lykn/htmx@0.0.0-dev` workspace-link metadata), `README.md` (scoped stdlib/provenance addition),
`lib/htmx/deno.json`, `lib/htmx/mod.lykn`, `lib/htmx/runtime.lykn`,
`lib/htmx/browser.lykn`, `lib/htmx/README.md`, `lib/htmx/UPSTREAM.md`,
`test/htmx/` Lykn tests/fixtures/config only, and
`test/fixtures/htmx-browser/` Lykn fixtures/config only. Resolve any additional
source path with CDC before editing; do not touch Rust/compiler/generated files.
The staging tool copies root README/LICENSE, so retain the pinned upstream
provenance/notice in the scoped root README addition as well as source package
UPSTREAM; do not choose a new license or hand-edit stage metadata. Useful staged
typed signatures remain a separate verified claim, not forwarding-shim presence.

Planning artifacts live in this slice's `artifacts/`: one reproduction record,
actual parity receipts/logs when needed, and pointers to source-committed fixtures.
Do not duplicate the product under planning. Generated code/captures stay in
ignored `target/` paths. Run focused CLI source checks and real package/browser
checks, then commit the explicit reviewed allowlist with both coauthor trailers
before independent acceptance. Run canonical `make check` at the exact committed
candidate in a real Git checkout; retain warnings/failures/exits/populations.
No broader corpus before the candidate exists; no skipped staleness/citation gate.

## Applied guidance and author readiness

The selected source and actual Arc01/Arc07 gates establish viable module/stage/
browser APIs. Typed surface functions and `:any` only at actual host boundaries
keep the interop explicit. Use `inner-HTML`/`response-URL` for host acronym keys
or verified literal access, not guessed camelization. ESM sibling specifiers
and deno export targets are `.js`. Generic defensive-copy guidance yields to
the explicit mutable public event contract. Testing Proportionate Proof selects
the complete real vertical route and meaningful negative cancellation; no fake
DOM/XHR or new broad harness. Exact upstream sections and source modules are
named in the prompt; unresolved full-core cases retain their later owners.

## Assignment history

- 2026-12-14: `cc-prompt.md`, active initial product assignment. Five corrective
  iterations max. Source/compiler pin changes need recorded affected rechecks;
  already authorized Arc02 routine progression does not need another approval.
