---
project: project09-htmx-port
status: active
version: "1.56"
planned-release: null
depends-on: []
blocks: []
related: [project03-language-evolution, project07-core-library-research]
---

# htmx port to Lykn

Build a complete surface-Lykn port of **htmx 4.0.2 core and its same-release
official SSE extension**, as an optional standard-library package. Deliver
core and SSE first. Translate **hx-live in a separate, later Arc10**, with its
own opt-in entrypoint and acceptance. The upstream release defines behavior;
Lykn owns source authoring, build and package delivery.

## Decision, authority and current state

**2026-12-17 current execution resumption:** after root verified the scoped
planning publication at `61672363534523a427c45895694a12e8a4b9befa`, the Operator
authorized Slice02 kickoff and continuous execution through the rest of Arc09
or a real blocker, with the same requested Sol6.1/high coordination and distinct
explicit GPT-6 Luna/high implementation/review. The prior opening-only turn is
complete; its record below remains historical. Arc09 owns all remaining core
acceptance, independent composition and closing retrospectives. No further
publication, source integration, other arc or remote CI follows from this
authorization; root remains the sole IAB operator.

**2026-12-17 prior kickoff authority:** after verified Arc01 publication at
`072ee39cfea35b1d7ee1ce3e63784ff4039fed33`, the Operator activated
[Arc09 v4 core](arc09-v4-core/arc-plan.md) in Autonomous Mode with requested
Sol6.1/high CDC and explicitly selected, distinct Luna6/high implementation
and independent review. Its first usable Fetch/context/request/swap slice is
[independently closed](arc09-v4-core/slice01-fetch-request-and-swap/crc-verification.md)
at local source `4bcdf3c1daac66335659d953bbf94ebe75fd31c8` for the explicitly
bounded development subset. Four actual native mode observations pass. Full
core parity remains open. The kickoff checkpoint includes the committed
[Slice02 opening](arc09-v4-core/slice02-request-configuration-and-forms/slice-plan.md),
with its prepared prompt and eight open rows, but no Slice02 implementation or
execution dispatch in this turn.
The dedicated source branch is `codex/project09-arc09-core`, initially
`c1b83f6447b218b747432f16ab1e0fb44c5e91d0`; actual models/roles, app-managed
home, IAB owner and full-core row ownership are in that arc's preflight.
This supersedes the earlier stop-before-Arc09 execution boundary for Arc09
only. No integration, push/publication or later arc is authorized.

On 2026-12-15 the Operator authorized retargeting from core 2.0.11 plus
SSE 2.2.4 to 4.0.2, core/SSE first and hx-live separately, and requested this
research and planning update. The package serves Lykn users and third-party
applications that depend on `@lykn/htmx`. Arc05 uses a standalone example
and exact package and browser controls so acceptance is independent of any
consumer's rollout.

Planning remains branch `planning`, `.worktrees/planning`, under this project.
Use the default Two-Contributor Workflow for future execution unless the
Operator selects otherwise; assign actual contributor contexts when work is
issued. The Arc02 and Arc03 Autonomous assignments were for the v2 baseline.
The Operator has now selected v4 Arc01 Slice01 in Autonomous Mode with
GPT-6.1 Sol/high CDC and GPT-6 Luna/high CC plus fresh independent CRC.
[The active preflight](arc01-compatibility-baseline/slice01-upstream-contract/slice-plan.md#autonomous-execution-preflight)
records scope and ownership. The assignment completed its independently reviewed
static Slice01 contract on 2026-12-16 at candidate3cc9f556, with local closure
and a reviewed prepared Slice02 handoff. The Operator then authorized the rest
of Arc01 on 2026-12-16 in the same Autonomous Mode and models/settings.
Slice01 was published separately at c00cb84a99b5d433c4bb2d08bf6265320c67737e.
The [current Slice02 preflight](arc01-compatibility-baseline/slice02-reference-and-feasibility/slice-plan.md#autonomous-execution-preflight)
records actual CC/CRC contexts and exclusive root IAB operation. Continue
through independently reviewed Arc01 composition/closure and retrospectives;
stop before Arc09. New records remain local; no further push, source integration
or publication is authorized. Existing independent and human gates apply.

**Preserved v2 results.** [Arc02](arc02-core-request-and-swap/closing-report.md)
completed its bounded 2.0.11 request/swap contract. [Arc03](arc03-full-core-parity/arc-plan.md)
added locally verified core slices and left its full parity census open.
Retain their source pins, prompts, failures and accepted observations as v2
evidence. Arc01 owns the classification of that evidence against the 4.0.2
contract.

The retarget research inspected `release/0.6.x` at `6f1376ba`. The release
worktree observed during reconciliation was at `c12e0da7373079be16b7f06a6cf45687a486242c`.
**Arc01 is closed at bounded v4 contract/reference/native-package feasibility
strength.** Both slices and HB01–03 are independently accepted after the one
explicit post-cap iteration07. The [v4 close](arc01-compatibility-baseline/closing-report.md#v4-iteration07-bounded-close),
[fresh Arc CRC](arc01-compatibility-baseline/artifacts/v4-iteration07-arc-crc.md)
and [CDC gate](arc01-compatibility-baseline/cdc-verification.md#v4-iteration07-design-and-composition-acceptance)
retain exact evidence, original failures/cap and all limits. Project09 remains
active. Full v4 core/SSE/product delivery and human/project gates stay open;
no tracked product source integration, publication or Arc09 execution is
authorized by this bounded close.
Earlier handoff/package commits were published by a separate concurrent sync
observed at 504a9f93; the final CRC addendum qualifies that timing. Current
iteration07 records are local unless separately synchronized; this CDC task
does not push or rewrite history.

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
- **hx-live:** complete same-release extension in Arc10. Core must already
  preserve its scope, morph and lifecycle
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
The [planning assessment](arc01-compatibility-baseline/slice01-upstream-contract/artifacts/htmx-4.0.2-plan-assessment.md)
records the registry spot check and allocates remaining research. Use this
roadmap for current arc ownership where the research seed records earlier
numbering.

**Superseded baseline:** v1.0/v1.1 proposed 2.0.11 at
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` plus official SSE 2.2.4 because
an early downstream consumer used core 2.0.8/SSE 2.2.4. Keep those pins and Arc02 observations as
historical controls. Current compatibility claims use 4.0.2. The v4 core
inventory tracks the upstream changes to parameter filtering and native
prompt support. The v2 `hx-params` fix draft and the v2 prompt test
remain with the historical slice. Under 4.0.2, parameter customization
goes through `htmx:config:request`, and `hx-prompt` is an optional
upstream extension outside the core/SSE translation.
[Official v4 changes](https://four.htmx.org/docs/whats-new-in-htmx-4/)

## Package and engineering direction

Keep `lib/htmx/`, proposed JSR name `@lykn/htmx`, stable named Lykn exports,
an explicit ESM interface and classic browser delivery supplying the `htmx`
global. Keep SSE at opt-in `./sse`; reserve `./live` for Arc10. An app importing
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

### Compatibility decisions carried into delivery

| Decision | Evidence required before depending on it |
| --- | --- |
| Which bytes define the contract | Arc01 ties exact Git source, release dist and registry files to the intended delivery mode. Runtime controls use verified upstream artifacts. Vendor/CDN paths get their own evidence when claimed. Source, declarations and docs disagreements get explicit dispositions. |
| When a core increment is usable | Arc09's first increment goes through public HTML/API entry points and actual staged ESM/classic assets. It verifies the native request, mutable context, inheritance and response lifecycle inside a standalone application. Add applicable docs and parity rows at each increment. |
| When the SSE lane can proceed | Arc04 needs accepted core proofs of registration and handler scope, an unread Fetch response at takeover, async event/task completion, request release, the actual swap host and cleanup ownership. Arc09 may continue independent core families once those interfaces are stable. Satisfying the SSE entrance leaves the remaining full-core rows open. |
| Which browsers and package forms are supported | Arc01 identifies upstream runner targets and candidate environments. Start with the in-app surface, recording what it can actually observe. Support claims and broader engine runs require explicit coverage and recorded permission where applicable. Arc01's [real build/dist gate](arc01-compatibility-baseline/arc-plan.md#real-libhtmx-build-and-dist-gate) establishes actual generated entrypoints and import/effect boundaries. |
| What needs a compiler change | Reproduce it on the chosen real compiler and through the relevant staged consumer before opening or reviving a dependency. Keep exported ADT and console adoption conditional on actual v4 call sites. Scope pure source inspection, compiler witnesses and cross-browser evidence separately. |

The public contract includes host-observable safety defaults, including
expression/script settings, request-origin policy and history behavior.
Keep those rows connected to their actual browser observations. The standalone
consumer exercises ordinary traffic and lifecycle behavior on loopback.

## Roadmap

| Arc | Deliverable | Actual prerequisite | Status |
| --- | --- | --- | --- |
| [01 Compatibility baseline](arc01-compatibility-baseline/arc-plan.md) | Frozen4.0.2 contract/test inventory, release mapping and bounded host/package proof | Selected release, current source/compiler pin and retained v2 evidence | Closed at bounded v4 strengths; both slices and all3 HB rows independently accepted. Full parity/product/human gates remain downstream. |
| [02 Core request and swap](arc02-core-request-and-swap/arc-plan.md) | Historical native request/swap subset against 2.0.11 | Historical source and oracles in close report | Complete only for recorded v2 scope; preserved |
| [03 Full v2 core parity](arc03-full-core-parity/arc-plan.md) | Historical trigger, inheritance, request and DOM work on 2.0.11 | Original v2 control and source pins | Superseded for active delivery. Retain bounded acceptance and open observations. |
| 04 v4 SSE | Complete 4.0.2 SSE, using the actual compatible extension/response/swap host | Accepted core hooks and request/context/swap/cleanup behavior used by SSE | Planned; can start when those bounded inputs are accepted |
| 05 Core/SSE package and composition | Complete remaining parity reconciliation, declarations/distributions, docs, reproducible builds and assembled real-browser acceptance | Accepted core and SSE candidates, applicable browser matrix and package contracts | Planned core/SSE milestone |
| 06 Downstream adoption (original roadmap) | Originally an asset-only replacement in an early downstream application | Arc05 and separate application authority | Superseded 2026-12-15. Application maintainers own adoption. |
| [07 Exported ADT compatibility](arc07-exported-adt-compatibility/arc-plan.md) | Reuse verified compiler/package evidence on any v4 caller that actually needs an exported ADT | Chosen compiler and concrete call site | Existing evidence retained. Re-pin if a v4 caller depends on it. |
| [08 Console standard library](arc08-consl/arc-plan.md) | Preserve the independent `@lykn/consl` package and evaluate a v4 logging caller against actual hooks | Exact v4 logging lifecycle and package composition | Existing package evidence retained. Logging adoption remains open. |
| [09 v4 core](arc09-v4-core/arc-plan.md) | Move request and response handling to Fetch and the v4 context, then implement the complete core including morphing, history, full API and extension host | Relevant Arc01 rows and host/build proof | Active continuous Autonomous execution after accepted S1 publication; request/config/forms Slice02 dispatched to fresh explicit CC/CRC contexts, all eight rows open. |
| 10 hx-live | Complete opt-in 4.0.2 live bindings/helpers, scope, scheduling, morph/cleanup and package composition | Accepted core/SSE milestone and live-used core hooks | Later package and acceptance. |

Execution order is Arc01, the first usable Arc09 request/swap and extension
host increment, Arc04 once the hooks it consumes are accepted, Arc05 once
core/SSE are accepted, and Arc10 after that milestone. Arc09 grows capability
while retaining the full-core rows. Draft individual assignments near delivery.
Arc05 is a composition milestone, not a reason to postpone packaging, docs or
verification for earlier increments. Arc10's first slice and final composition
must demonstrate both core/live and core/SSE/live.

### First v4 delivery increments

| Increment | Verification at delivery |
| --- | --- |
| Baseline manifest and behavior map (Arc01) | Exact published assets, license and notices, versioned source/tests, and public/extension scopes. Every retained v2 test family has a v4 owner and a disposition. |
| Host and package entrance proof (Arc01) | The real upstream browser pair and bounded Lykn specimens exercise Fetch, abort, DOM swaps, readable streams, cold ESM import and opt-in registration. |
| Usable core request and swap (Arc09) | A standalone Lykn example runs a native request using mutable v4 context, explicit inheritance and real response handling in the staged ESM and classic distributions. Include success, cancellation, default error swaps and the relevant headers. |
| Extension host and remaining core (Arc09) | Deliver actual request/response interception, lifecycle and cleanup used by SSE. Continue the full core census covering triggers, controls, synchronization, history, morphing, OOB/partials and public API. |
| SSE opt-in and composition (Arc04/05) | The standalone example consumes staged core and SSE, exercises a streamed request and a persistent connection, and verifies named events, HTML swaps, reconnect/replay and cleanup. Check the core-only graph and all selected delivery forms. |

The [Arc01 Slice01](arc01-compatibility-baseline/slice01-upstream-contract/slice-plan.md)
static entrance is closed. Its contract matrix distinguishes static evidence,
future native oracles and explicit owner decisions. Slice02 selects its
bounded probes from those rows. Arc09 and Arc04 use the accepted inventory
and feasibility evidence to write their first implementation slices.

## Downstream application ownership and handoff

Maintainers own migration and deployment for applications that use
`@lykn/htmx`. A migration from 2.x to 4.x may change templates, events,
headers and SSE handling. Publish the exact core and SSE asset pins alongside
the migration notes for those boundaries. The standalone community example
uses the same public contract.

Use generic downstream references in public plans, fixtures and receipts.
Keep private application identifiers, source paths and custom protocol names
with the application maintainers.

When a maintainer supplies a migrated build, compare the same build with
upstream 4.0.2 and the Lykn candidate to isolate translation differences.
Deployment, rollback, account and data actions stay with the application.

## Definition of done

**Core/SSE milestone:** every frozen core/SSE requirement has independently
reproduced evidence or an explicit accepted contract disposition. Real browser
composition covers native requests, errors, races/abort, all swaps/morphing,
navigation/history, extension response takeover, stream reconnect/replay and
terminal cleanup. The core and SSE packages, actual browser assets, declarations,
initialization and optional graphs meet their recorded contracts. Maintainers
can reproduce the baseline, builds, update procedure and evidence.
All applicable [ledger](ledger.md) rows remain open
until their own evidence exists.

**Project completion:** additionally accept Arc10's full live contract and its
core/SSE/live composition, with no observer/effect leakage into core-only users.
Core/SSE readiness can be reported before that; it is not full project closure.
Human project acceptance, release-version selection, registry publication and
remote Git actions remain separate decisions.

## Version history

- 2026-12-17 v1.56 — Record verified S1-close/S2-opening publication and the
  renewed explicit whole-Arc09 continuous execution authority, unchanged model
  choices and fresh Slice02 roles. Preserve the prior kickoff checkpoint and
  all full-core, review, retrospective and external-action boundaries.

- 2026-12-17 v1.55 — Commit the next Arc09 request/config/forms opening after
  independently accepted S1, with eight open rows and a concrete prepared
  prompt. The kickoff turn ends at this checkpoint; no S2 implementation,
  Arc04 translation, integration or publication occurred.

- 2026-12-17 v1.54 — Record independent bounded Arc09 Slice01 acceptance at
  source4bc with four native modes and all seven RF rows; retain full core,
  Slice06 task-list/settle and project composition obligations. This kickoff
  turn ends after the committed Slice02 opening, with no implementation of it,
  source integration, publication or next-arc execution.

- 2026-12-17 v1.53 — Activate Arc09 after verified Arc01 publication under
  the Operator's explicit Autonomous role choices. Inspect the clean current
  source, create the dedicated app-managed source branch, retain all full-core
  obligations and issue a first usable Fetch/context/request/swap increment.
  No new integration, publication or next-arc authority.

- 2026-12-16 v1.48 — Reconcile Arc01 Slice02 iteration04, preserving native
  HF-02 acceptance and all open upstream/package/composition gates. Changed
  Stage B freeze is retained as rejected provenance; new guard precedes start.

- 2026-12-16 v1.47 — Bubble up Slice02 candidate03 independent native acceptance
  and active iteration03 Stage B. Keep upstream/package and higher-scale gates
  open; no source integration or publication change.

- 2026-12-16 v1.46 — Record Operator rest-of-Arc01 Autonomous authority,
  Slice01 publication, actual Slice02 dispatch, exclusive IAB owner and local
  endpoint before Arc09; preserve runtime and composition gates.

- 2026-12-16 v1.45 — Arc01 Slice01 independently closes five static HC rows
  and retains one no-op at3cc9f556. Record the prepared reviewed Slice02 handoff
  and stop before execution. Full v4 runtime, arc/project and human acceptance
  remain open; local/remote publication is a separate action.

- 2026-12-15 v1.44 — Record the Operator's Autonomous v4 Slice01 assignment,
  approved role models/settings and independent-review/local-handoff endpoint.

- 2026-12-15 v1.43 — Expand the 4.0.2 handoff from Arc01's planning assessment.
  Record the scoped registry comparison, browser/oracle decisions, actual
  package gate and explicit Arc09-to-Arc04 entry conditions. Detail the next
  inventory slice while preserving the historical v2 close records.

- 2026-12-15 v1.42 — Reconcile the published 4.0.2 decision in `093528b9`
  with the local v1.41 v2 lineage. Preserve existing Arc03, Arc07 and Arc08
  numbers and evidence. Allocate new Arc09 to v4 core and Arc10 to hx-live.
  Arc01 reopens the compatibility inventory, and Arc05 verifies the public
  package independently of downstream application adoption. The original local plan history
  remains at `6e14bdf5`.
- 2026-12-15 v1.2 — Operator-directed retarget to exact 4.0.2 core/SSE;
  propose a separate later hx-live arc, preserve accepted v2 Arc02, and replace
  downstream application asset-only acceptance with Operator-owned external migration. Update
  Arc01 preparation and ledgers; retain exact-release research and selected
  hashes, with full manifest and runtime proofs still open. This is a
  project-level decision, not a child-arc acceptance.
- 2026-12-14 v1.1 — Record the completed core request and swap arc and its
  independently reproduced package and browser evidence. Full-core and SSE
  compatibility remain open.
- 2026-12-13 v1.0 — Open the planning project for the complete port. Record
  the recommended 2.x baseline, first-slice plan and package boundary.

## v4 Arc01 execution cutoff

On 2026-12-16 the bounded Autonomous run reached its five-refinement cap. The
[independent arc composition](arc01-compatibility-baseline/artifacts/v4-arc01-composition-crc.md)
and [open handoff](arc01-compatibility-baseline/artifacts/v4-open-arc-handoff.md)
record completed static contract/HF03 technical gates separately from the open
native/oracle criteria. Completion of these children does not close project
HT rows. The Operator may explicitly authorize narrow fixture remediation and
dependent gates, or pause the arc; no extra pass follows from this record.

- 2026-12-16 v1.51 — Arc01/Slice02 received explicit four-condition fixture
  remediation authority after the preserved refinement cap. One pass and only
  affected checks are authorized; Project09 and all outstanding gates stay open.

- 2026-12-16 v1.52 — Arc01/Slice02's explicitly authorized four-condition
  iteration07 closes the bounded v4 compatibility entrance proof after distinct
  CC, S02 CRC, fresh Arc CRC and CDC gates. No new project capability/order is
  introduced. Project HT rows and downstream acceptance remain separately open;
  do not start Arc09 or publish from this close. Ignored-output cwd incident is
  retained without restoration; no tracked product source change supplies proof.
