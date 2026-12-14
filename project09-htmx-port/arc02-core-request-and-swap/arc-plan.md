---
project: project09-htmx-port
arc: arc02-core-request-and-swap
status: complete
version: "1.4"
planned-release: null
depends-on: [arc01-compatibility-baseline]
related: [arc07-exported-adt-compatibility, arc08-consl]
---

# Core request and swap

Deliver a usable native-attribute Lykn core under `lib/htmx`, growing one real
request/response route into native request construction and ordinary swaps and
settlement. The actual product package and compiled browser assets, rather than
a fixture-side reimplementation, must execute the behavior. The target remains
htmx 2.0.11 at `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`.

## Execution authority and source home

On 2026-12-14 the Operator authorized as much of Arc02 as can be completed until
actual outstanding work blocks it, in the same Autonomous Mode with Sol
6.1/high CDC and distinct Luna 6/high implementation/independent review. Continue
slice-to-slice without asking again. Endpoint is this arc or a concrete blocker;
no other arc implementation, integration, push, remote CI, licensing decision,
publication or release is inferred. Local explicit-path commits are authorized.
Existing material architecture/acceptance gates remain; routine in-scope design
choices do not create a new approval gate.

Planning is canonical `.worktrees/planning`, branch `planning`, starting at
`f3be8949db312c2e1f6a54f9a3d1f36dbbd6fc73`. Product source is dedicated
`.worktrees/project09-arc02-core`, branch
`codex/project09-arc02-core-request-swap`, initially clean exact
`7c61da5c94f96a2a4323e43602ffdaa422357e1f`. Root independently reconciled
local/GitHub release identity and rebuilt a real CLI from that source. The
later documentation commits after `78ffea1d` do not replace exact-pin checks.
Arc07's older `72c7e3e5` proof remains historical, not new-pin validation.

CDC owns design, plans/ledgers, iteration/acceptance coordination and final
planning commits. Luna CC owns product source/index/ignored outputs during an
active implementation assignment and commits only its explicit source allowlist.
A separate Luna reviewer prepares the stable upstream contract in parallel,
then checks frozen candidate source and independently reproduces real gates;
its actual context and attribution are recorded per slice. Root owns user-facing
updates and actual in-app browser interaction. Build/output ownership is handed
off explicitly before recursive loaders, review or the full Make gate. Protect
Arc08 consl work and all unrelated source/planning changes.

## Capability and boundaries

The arc delivers:

- Normal optional package root and actual native DOM activation, automatic
  browser initialization and explicit idempotent processing of inserted content.
- Real `XMLHttpRequest` request/response state, default native GET and form
  submission, the basic declared HTTP verbs, URL/body construction and core
  request headers; normal mutable request/response events on these routes.
- Target and response selection, accepted/canceled beforeSwap behavior, default
  status handling and error/no-swap observations on selected real HTTP cases.
- Ordinary in-band swap styles, configurable swap/settle delays and normal
  added/swapping/settling classes and processing of inserted native controls.
- Real workspace build/dist, fresh package consumer resolution, no-import and
  core-only retained graphs, and actual ESM/classic browser delivery.

Each increment documents what is implemented. Full-core compatibility is not
claimed here. Arc03 retains extended triggers/filtering/queues, full inheritance
and validation policy, synchronization/abort races, history and redirects,
OOB/partials, full configuration/error/event/API/extension-host parity and other
inventory cases beyond the routes explicitly accepted in this arc. Arc04 owns
the actual SSE extension. Arc05 composes actual core/SSE, supported distribution
adapters/browser matrix, useful staged typings, notices/licensing and release
acceptance. Preserve these obligations rather than silently dropping them.

Arc08's console package/logging adoption is a parallel composition lane, not a
prerequisite to the first native GET. Use no unverified consl dependency or
shipping stub. Adopt it only after its actual source/package and applicable
logging contract are available within their existing authorization.

## Design spine

Use a normal `@lykn/htmx` runtime workspace member at `lib/htmx`, source files
at the package root and `.js` sibling spellings in Lykn imports. Its ESM entry
exports the actual implemented API, including the normal default object and
stable named entrypoints. A compiled product browser entry supplies the classic
`htmx` global. Browser import initializes the real attribute-driven path; no
reference-fixture callback may supply missing product request/swap behavior.
Cold non-browser import must not pretend to provide a DOM.

Keep DOM/XHR interop in ordinary typed surface functions with explicit `:any`
at genuine host-object boundaries. Use ordinary control flow and a final
boolean for the initial swap decision: cancellation must return before later
outcome flags, and callbacks may mutate live event details before the accepted
branch rereads them. A local ADT is conditional on an actual design benefit,
not a requirement to force an exported type into this path. Preserve that
source-backed choice for Arc07's actual caller handoff. Do not replace public
mutable event objects or live xhr with closed ADTs or fetch-shaped surrogates.

## Slice breakdown

| Slice | Usable increment | Input and scope |
| --- | --- | --- |
| 01 Native GET response | Actual package and default/named/global entries; normal native click→live XHR→target/select→innerHTML→settle, mutation/cancel controls and current-pin package proof | Arc01 package substrate, Arc07 observed reference; no product SSE or consl dependency |
| 02 Request construction | Extend the same engine to native form submission/basic HTTP verbs, successful controls/query/body and request headers/events; default status/no-swap/error cases | Accepted Slice01 and pinned request contract; extended trigger/validation/sync remains Arc03 |
| 03 Swap and settle | Compose ordinary in-band styles and timing/class/inserted-control behavior, rerun affected native request routes and package/browser forms | Accepted request engine and pinned swap contract; OOB/partials/history/extension host remain Arc03 |

Prepare stable contracts in parallel. Source execution follows predecessor
acceptance, except the recorded lead-authorized conditional S03 preparation
while the final S02 snapshot was checked. That condition is now discharged by
accepted880; preserve its history. Keep assets isolated during active UI.
Do not turn the
roadmap into permission to execute a later unrelated arc. If a real compiler
or package limitation blocks a promised route, retain the minimal source,
exact pin, actual failed command/output and affected rows, identify its owner,
and continue only independent authorized work that does not depend on it.

## Validation and package interpretation

Root rebuilt exact `7c61da5c` with locked offline Rust 1.97.0 and re-ran the
native stronger exported/unexported #9 witnesses successfully. Root also reran
Arc01's actual `lib/htmx` two-entrypoint fixture build/dist and three fresh
consumers on the selected CLI; it passed with `.js` siblings. These are retained
current-pin preflight, not product acceptance or public/compiler-package proof.

For the product, run real `lykn build` and `lykn dist`, copy the actual stage
into a fresh consumer, resolve package exports, inspect emitted modules and
claimed declarations, and exercise actual compiled ESM/classic assets through
real HTTP and the in-app browser. Graphs must show no stdlib payload when none
is imported and no SSE in a core-only application. Do not advertise an actual
`./sse` product entry until Arc04 supplies one. The accepted two-entrypoint
fixture establishes substrate support only; whole HT-04 composition stays open.

Each source-changing slice runs focused real checks and the canonical
`make check` after a scoped candidate commit in a real Git checkout. Root may
run that gate in an isolated exact-commit checkout while reviewer-owned builds
use separate outputs. No skipped safety/staleness/citation gates, no fake DOM,
XHR or services, and no auto-accepted snapshots. Preserve actual exits,
warnings, failures, populations and unrun checks.

Reconcile each slice to its ledger and bubble actual findings to this plan.
Arc closure requires all children accepted, a reproduced composition check and
fresh independent design/composition assessment, plus CDC retrospective. No
single browser sentinel or child-pointer list establishes full arc composition.

## Execution state

Slice01 is accepted at source `2be042c59ba734c06871f02f0596a1f307762fb7`:
actual native GET/selected200/innerHTML route, real ESM/classic package/browser
proof, independent final source/package reproduction and exact clean gates.
See its [close](slice01-native-get-response/closing-report.md). CR-01 is done;
full request configuration remains partial. Slice02 is active immediately under
existing authority, with the independent source/member projection contract
frozen before new observers. S02 is now accepted at source
`880cb7289aacf26875c759b7d074eeb075345b3d`: all five basic verbs, native
successful controls/ordered submitter data, mutable selected request surface,
cancellation and real status/no-swap cases. See [S02 close](slice02-request-construction/closing-report.md).
CR-02 is done. S03 is now accepted at source
`b1c16c1c27cc9656d3dd2fb7a31ed8cba28501ff` with all named ordinary styles,
native class/timing evidence and actual three-mode POST→replacement→nativeGET
composition. Fresh independent final source/package/design and full CR row
walk pass; all CR-01–05 are done. See [arc close](closing-report.md) and
[CDC composition acceptance](cdc-verification.md). Whole-project acceptance,
full core, SSE, useful typing/adapters and release remain open.

## Version history

- 2026-12-14 v1.4 — Close all three slices and the bounded Arc02 capability at
  exact b1 after actual integrated native/HTTP/ESM/classic proof, final clean
  gates and fresh independent composition. Preserve BODY source-only coverage,
  observed startup-load gap and all later project obligations.

- 2026-12-14 v1.3 — Independently accept exact880 request construction and
  fully admit S03 ordinary styles/settlement; retain explicit broader proxy,
  focus/trigger, transition/configuration and delivery obligations.

- 2026-12-14 v1.2 — Record conditional S03 preparation while explicit S02
  proxy/submitter corrections are validated; preserve predecessor acceptance
  and matching-ID transition/configuration follow-up boundaries.

- 2026-12-14 v1.1 — Accept bounded actual native GET product after independent
  review; retain failed attempts, partial requestConfig and downstream limits.
  Record concrete Arc07 caller handoff and activate request construction without
  a per-slice pause.

- 2026-12-14 v1.0 — Operator authorizes whole Arc02 Autonomous execution until
  a real blocker. Pin the source task at verified current release, open the
  first genuine native GET increment and retain downstream parity/composition
  obligations, conditional ADT adoption and parallel consl ownership.
