---
project: project09-htmx-port
status: active
version: "1.2"
planned-release: null
depends-on: []
blocks: []
related: [project03-language-evolution, project07-core-library-research, canopy-sse-htmx]
---

# htmx port to Lykn

Build a complete surface-Lykn port of **htmx 4.0.2 core and its same-release
official SSE extension**, as an optional standard-library package. Deliver
core and SSE first. Translate **hx-live in a separate, later Arc07**, with its
own opt-in entrypoint and acceptance. The upstream release defines behavior;
Lykn owns source authoring, build and package delivery.

## Decision, authority and current state

On 2026-12-15 the Operator authorized retargeting from core 2.0.11 plus
SSE 2.2.4 to 4.0.2, core/SSE first and hx-live separately, and requested this
research and planning update. The Operator then took ownership of Canopy's
application migration. Canopy readiness is **not a dependency or acceptance
gate for this port**. This turn authorizes planning edits and source research,
not product implementation, integration, remote CI, publication or release.

Planning remains branch `planning`, `.worktrees/planning`, under this project.
Use the default Two-Contributor Workflow for future execution unless the
Operator selects otherwise; assign actual contributor contexts when work is
issued. Historical Arc02 Autonomous Mode ended at that arc. It does not
authorize v4 execution. Existing independent review and human acceptance gates
remain. No new CC assignment is issued by this plan change.

**Preserved v2 result:** [Arc02](arc02-core-request-and-swap/closing-report.md)
is complete for its bounded 2.0.11 request/swap contract. Its plans, prompts,
reviews, failures and acceptance records remain unchanged. That acceptance
does not establish v4 behavior. The current source inspected for this update
is `release/0.6.x`, `.worktrees/0.6.x`, exact
`6f1376bab66552972ce8e4a75d2811f081e75f3d`; re-pin before implementation.
Arc01 remains open and is the next contract-preparation work.

## Compatibility baseline and boundaries

- **Selected release:** [htmx v4.0.2](https://github.com/bigskysoftware/htmx/releases/tag/v4.0.2),
  commit [`b3ad39a947fe6ee48dd5e9958959e24964dac430`](https://github.com/bigskysoftware/htmx/commit/b3ad39a947fe6ee48dd5e9958959e24964dac430).
  Core `src/htmx.js`, SSE `src/ext/hx-sse.js`, and later
  `src/ext/hx-live.js` come from this same tree. The separate v2
  `htmx-ext-sse@2.2.4` package is no longer the SSE target.
- **Oracle:** pin release sources, built browser assets, declarations, tests,
  notices and relevant docs by identity and checksum. Use published/built
  upstream assets as runtime controls, not raw source assumed equivalent.
  Live 4.x documentation is explanatory; reconcile it with the frozen release
  and record discrepancies before adopting behavior. Upstream updates require
  an explicit version change with retained evidence.
- **Full core:** all applicable attributes/aliases, parsing, defaults,
  imperative API, events/details/cancellation, headers, form and validation
  behavior, synchronization/abort/error handling, swaps/morphing/preservation,
  OOB/partials, history/navigation, script processing and extension interfaces.
  Early usable subsets are named as subsets; they do not reduce final scope.
- **SSE:** the complete same-release Fetch/ReadableStream extension, including
  response takeover, normal requests and persistent connections, incremental
  decoding, messages, retry/replay, visibility, release and cleanup semantics.
- **hx-live:** complete same-release extension in Arc07, not a home-grown
  signal system. Core must already preserve its scope, morph and lifecycle
  hooks; the extension's runtime and effects remain optional.
- **Other extensions:** translating WebSockets, multipart, history-cache,
  CSP, pending, compatibility and other extension packages is outside this
  change. Inventory them as extension-API consumers; use representative
  unmodified controls to verify the host. No `htmax` all-extensions bundle or
  v2 compatibility mode is implicitly promised.

The [retarget research](arc01-compatibility-baseline/slice01-upstream-contract/artifacts/htmx-4.0.2-retarget-research.md)
records the source findings, migration questions, verification ownership and
evidence limits. It serves the baseline decision and next implementation
design; it is not a completed parity manifest or runtime acceptance report.

**Superseded baseline:** v1.0/v1.1 proposed 2.0.11 at
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` plus official SSE 2.2.4 because
Canopy used core 2.0.8/SSE 2.2.4. Keep those pins and Arc02 observations as
historical controls. Current compatibility claims use 4.0.2.

## Package and engineering direction

Keep `lib/htmx/`, proposed JSR name `@lykn/htmx`, stable named Lykn exports,
an explicit ESM interface and classic browser delivery supplying the `htmx`
global. Keep SSE at opt-in `./sse`; reserve `./live` for Arc07. An app importing
neither acquires no payload. Core must import neither extension; SSE must not
import live. Verify actual generated package exports, declarations, module
graphs and effects rather than infer them from metadata.

Retain browser-global-free core ESM import as a Lykn package boundary. Verify
browser initialization and the interaction between ESM/global extension
registration explicitly; upstream browser ESM initialization is not proof of
that additional package guarantee. Resolve exact ESM default/global adapters
and supported delivery forms in Arc01. Reconcile the v4 distribution inventory
afresh rather than carrying v2 AMD/CommonJS requirements forward unexamined.

Author runtime and new helper/orchestration/validation/evidence-processing
logic in **surface Lykn**. Native shell/CLI is for direct invocation and simple
filesystem lifecycle. No Python execution is authorized. Normal users use
`lykn build`, `lykn dist` and `lykn test`; contributor commands follow AGENTS.
Generated JavaScript and package metadata are compiler-owned output. Record
license/notice treatment before release; this plan makes no new license grant.

Read the repository-owned Lykn skill and relevant source guides in the assigned
source checkout. Preserve live mutable public contexts and host references;
avoid copying them into immutable snapshots or forcing public ADTs. Use typed
boundaries and controlled mutation where compatible with the upstream contract.
Prove async iteration, abort, callback receivers and package initialization in
bounded specimens before depending on uncertain compiler behavior. Keep source,
package and browser checks with each useful delivery increment.

Apply the [approved stdlib model](../project07-core-library-research/project-plan.md)
and [packaging/effect contract](../project03-language-evolution/project-plan.md).
Use the actual upstream runtime as control and generated Lykn assets as
candidate. Reconcile upstream tests in both directions, with explicit skipped,
replaced, missing-oracle and platform dispositions. Upstream Node/npm/Python
test/build recipes are inventory inputs, not authority to execute them under
Lykn's tooling policy. Real HTTP, DOM, history and streams are required where
the boundary demands them. Timing/race claims need discriminating observations.

## Roadmap

| Arc | Deliverable | Actual prerequisite | Status |
| --- | --- | --- | --- |
| [01 Compatibility baseline](arc01-compatibility-baseline/arc-plan.md) | Frozen 4.0.2 contract/test inventory, release-artifact mapping and bounded host/package proof | Selected release, existing Lykn package and retained v2 evidence | Open; retargeted, no v4 acceptance |
| [02 Core request and swap](arc02-core-request-and-swap/arc-plan.md) | Historical native request/swap subset against 2.0.11 | Historical source and oracles in close report | Complete only for recorded v2 scope; preserved |
| 03 v4 core | Migrate the existing route to Fetch/context and deliver complete v4 core, including morphing, history, full API and extension host | Relevant frozen Arc01 rows and proven host/build inputs; reuse Arc02 cases with v4 expectations | Planned; detail useful slices before execution |
| 04 v4 SSE | Complete 4.0.2 SSE, using the actual compatible extension/response/swap host | Accepted core hooks and request/context/swap/cleanup behavior used by SSE | Planned; can start when those bounded inputs are accepted |
| 05 Core/SSE package and composition | Complete remaining parity reconciliation, declarations/distributions, docs, reproducible builds and assembled real-browser acceptance | Accepted core and SSE candidates, applicable browser matrix and package contracts | Planned; core/SSE milestone, no Canopy/live dependency |
| 06 Real Canopy acceptance (original roadmap) | Was: asset-only replacement in Canopy | Was: Arc05 and separate Canopy authority | Superseded 2026-12-15: application migration/adoption owned by Operator, outside port acceptance |
| 07 hx-live | Complete opt-in 4.0.2 live bindings/helpers, scope, scheduling, morph/cleanup and package composition | Accepted core/SSE milestone; live-used core hooks; no Canopy dependency | Planned separately; detailed arc/slice plans when near |

Do not pre-create distant slice packets. Arc03 starts with a usable migrated
request/swap increment and grows capability while retaining full-core rows.
Arc05 is a composition milestone, not a reason to postpone packaging, docs or
verification for earlier increments. Arc07's first slice and final composition
must demonstrate both core/live and core/SSE/live.

## Canopy ownership and handoff

The Operator will migrate Canopy's port of its original React application from
htmx 2.x to 4.x. Project09 does not edit, migrate or release Canopy and does not
wait for it. The old requirement for an unchanged asset-only replacement is
explicitly retired; template, event, header and SSE-protocol changes may be
needed in that application. The research record includes a concise handoff,
not an audit of current Canopy source or a new Canopy implementation assignment.

If a migrated Canopy build becomes available, compare that same build with
upstream 4.0.2 and the Lykn candidate to isolate translation differences.
Treat old Canopy/2.x as migration context, not the v4 port's behavior oracle.
Optional application findings get ordinary scope/disposition handling; Canopy
adoption, rollback and account/data actions retain their own authority.

## Definition of done

**Core/SSE milestone:** every frozen core/SSE requirement has independently
reproduced evidence or an explicit accepted contract disposition. Real browser
composition covers native requests, errors, races/abort, all swaps/morphing,
navigation/history, extension response takeover, stream reconnect/replay and
terminal cleanup. The core and SSE packages, actual browser assets, declarations,
initialization and optional graphs meet their recorded contracts. Maintainers
can reproduce the baseline, builds, update procedure and evidence. Canopy is
not required. All applicable [ledger](ledger.md) rows remain honest and open
until their own evidence exists.

**Project completion:** additionally accept Arc07's full live contract and its
core/SSE/live composition, with no observer/effect leakage into core-only users.
Core/SSE readiness can be reported before that; it is not full project closure.
Human project acceptance, release-version selection, registry publication and
remote Git actions remain separate decisions.

## Version history

- 2026-12-15 v1.2 — Operator-directed retarget to exact 4.0.2 core/SSE;
  add separate later hx-live Arc07, preserve accepted v2 Arc02, and replace
  Canopy asset-only acceptance with Operator-owned external migration. Update
  Arc01 preparation and ledgers; retain exact-release research and selected
  hashes, with full manifest and runtime proofs still open. This is a
  project-level decision, not a child-arc acceptance.
- 2026-12-14 v1.1 — Record the completed core request and swap arc and its
  independently reproduced package and browser evidence. Full-core and SSE
  compatibility remain open.
- 2026-12-13 v1.0 — Open the planning project for the complete port. Record
  the recommended 2.x baseline, first-slice plan and package boundary.
