---
project: project09-htmx-port
status: active
version: "1.41"
planned-release: null
depends-on: []
blocks: []
related: [project03-language-evolution, project07-core-library-research, canopy-sse-htmx]
---

# htmx port to Lykn

Build a complete surface-Lykn port of the selected htmx core release and the
official SSE extension. Preserve consumer-visible behavior across HTML,
JavaScript, HTTP, browser history, and extension interfaces. Ship it as an
optional Lykn standard-library package. Canopy is the first intended consumer
and supplies a real application check. The upstream surface defines the port's
scope.

Planning lives on branch `planning`, in `.worktrees/planning` under
`project09-htmx-port/`. The operator requested the full port and the planning
project on 2026-12-13. The follow-up authorizes the read-only upstream inventory
and preparation of the maintenance handoffs. The source
checkout, execution mode and contributor assignments are selected when work
is authorized. Lykn release version, registry publication and Canopy adoption
each require their own decision.

## Compatibility baseline

- **Frozen first implementation target.** htmx 2.0.11 at
  `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`, with official SSE 2.2.4.
  Arc01 records immutable identifiers and checksums for the input sources,
  distributions, declarations, docs, tests and notices. Handle later upstream
  fixes as explicit version updates with retained evidence.
  [2.0.11 release](https://github.com/bigskysoftware/htmx/releases/tag/v2.0.11) ·
  [Pinned core tree](https://github.com/bigskysoftware/htmx/tree/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1) ·
  [Pinned SSE package metadata](https://registry.npmjs.org/htmx-ext-sse/2.2.4)
- **Consumer reference.** Canopy currently uses core 2.0.8 and SSE 2.2.4.
  The locally inspected Canopy feature revision is `8385f2888f60b9203c43b6b3a7e421941b679eac`.
  Keep its vendored pair as the second control. Separate changes between
  upstream 2.0.8 and 2.0.11 from changes introduced by the translation.
- **Version boundary.** htmx 4.x has its own event, inheritance, history and
  streaming contracts. Record the version decision before claiming compatibility
  with that line. The first plan is built around the 2.x stack already discussed
  for Canopy. [Upstream 4.x migration notes](https://four.htmx.org/docs/#migrating-from-htmx-2x-to-4x)
- **Extension boundary.** The v2 core extension API and its ordering, payloads,
  cancellation and lifecycle are in scope. The official SSE extension is itself
  translated in full. Inventory other first-party extensions as consumers of the
  extension API and use representative unmodified ones for compatibility proof.
  Translating those separate packages is an additional scope decision.
  [Extension catalog](https://htmx.org/extensions/)

Full core parity includes every attribute and its aliases, parsing and defaults,
imperative functions, extension callbacks, request and response headers, event
names and details, history behaviors, settlement and cleanup, and documented
configuration and error paths. Record intentional version or platform boundaries
by case. Unexplained differences or required cases without observations leave
the parity claim open.

## Package and engineering direction

Use `lang/lib/htmx/` with the proposed JSR name `@lykn/htmx`. Keep SSE at the
same package's opt-in `./sse` entrypoint. The core import graph must exclude
SSE. An app that imports neither must acquire zero stdlib payload. Preserve
stable named public exports and the behavior of observable initialization.
Apply the [approved stdlib model](../project07-core-library-research/project-plan.md#core-library-research)
and its [packaging and effect contract](../project03-language-evolution/project-plan.md).
Verify actual `lib/` build and package support before relying on it.

[Arc08](arc08-consl/arc-plan.md) delivers `@lykn/consl` as an independently
opt-in package. Its adoption in the Lykn htmx logging path preserves the
public logger and native console behavior. Arc05 incorporates that resolved
dependency into the verified htmx package and browser forms.

Author the runtime and new research tooling in surface Lykn. Use the compiled
output, a classic browser script that supplies the expected `htmx` global,
and an explicit ESM package interface. Reconcile each pinned distribution
form and public declaration with the delivered forms. Upstream also ships
AMD and CommonJS adapters. Inventory them, keep any compatibility claim
specific to the forms verified, and settle their delivery requirements in Arc01
against Lykn's ESM and Node policy. Package assembly and optional minification are
build concerns. The deployed browser assets use browser APIs and require no
Node runtime or package install. Preserve upstream provenance and notices in
derived source and packages. Decide the licensing and notice treatment of new
work and reused code before release.
[Upstream dist inventory](https://github.com/bigskysoftware/htmx/commit/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1) ·
[Upstream license](https://github.com/bigskysoftware/htmx/blob/v2.0.11/LICENSE)

Use the real upstream scripts as the reference and the generated Lykn assets
as the candidate. Reconcile the upstream test inventory to original executable
tests or equivalent cases whose asserted behavior is preserved. Upstream's
reference test tooling is separate from the Lykn product and its build. Decide
how to consume that tooling under repository policy in Arc01. Require real
HTTP, browser DOM, history and EventSource observations for boundary claims.
Keep original trials, failed checks and unresolved cases attributable.

## Open Lykn tickets and parallel work

2026-12-13 planning decision. The upstream inventory proceeds now. Three
maintenance implementation lanes are prepared in their existing Project 08
owners. Each has a separate source boundary and can be assigned independently.
Their actual source pins and overlap are checked at dispatch.

| GitHub issue | Project 09 impact and trigger | Parallel work and coordination |
| --- | --- | --- |
| [#11](https://github.com/lykn-lang/lykn/issues/11) — source-module imports | Conditional blocker at Arc01 exit and Arc02 entry. The reported `.lykn` suffix fails in staged JS, while the `.js` sibling spelling passed the issue repro. Project 09 tests that spelling in real `lib/htmx/` before deciding whether it needs the fix. | Module routing and staging lane. Independent of #9 and formatter core in #10. Coordinate later lock integration with #7 and package source maps with #4. [Handoff](../project08-maintenance/slice04-source-module-imports/slice-plan.md#parallel-handoff-for-project-09) |
| [#9](https://github.com/lykn-lang/lykn/issues/9) — exported ADT pattern binding | Same-module matching on an inline exported type passed at release `9e67f980`. [Arc07](arc07-exported-adt-compatibility/arc-plan.md) checks the selected compiler and the actual htmx package before the first port path that depends on it. | [Project08 verified the local regression](../project08-maintenance/slice03-exported-adt-pattern-bindings/closing-report.md). [Project03 Arc06](../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md) owns typed matching across module boundaries. |
| [#10](https://github.com/lykn-lang/lykn/issues/10) — formatter layout | Nice-to-have throughout translation and review. Layout and width policy need a decision before implementation. | Formatter and golden cases lane. Separate from routing and ADTs. Coordinate any CLI/config wiring with #11 and keep formatting churn scoped. [Handoff](../project08-maintenance/slice05-formatter-layout/slice-plan.md#parallel-handoff-for-project-09) |
| [#7](https://github.com/lykn-lang/lykn/issues/7) — project locks | Implicit Arc05 requirement for reproducible inputs. A verified frozen dependency set can satisfy Project 09 independently of the general lock feature. | Design can run alongside all three lanes. Coordinate add, workspace config, build and lock-aware cache work with #5, #11 and #6. [Owner](../project08-maintenance/arc01-dependency-lifecycle/arc-plan.md) |
| [#4](https://github.com/lykn-lang/lykn/issues/4) — source maps | Nice-to-have with high debugging value in Arcs02–06. | Design and single-file fixtures can proceed in parallel. Coordinate emitter edits with #9 and multi-file delivery with #11. [Owner](../project08-maintenance/arc02-source-map-debugging/arc-plan.md) |
| [#5](https://github.com/lykn-lang/lykn/issues/5) — dependency add | Nice-to-have for Arc05 consumer setup. Existing add behavior has a reconciliation owner. | Reconciliation can run alongside the three technical lanes. Coordinate any new cache or lock behavior with #6/#7. [Owner](../project08-maintenance/slice01-dependency-add-reconciliation/slice-plan.md) |
| [#6](https://github.com/lykn-lang/lykn/issues/6) — cache wrapper | Nice-to-have for preparing registry inputs when a verification or consumer workflow needs them. | Disposition can proceed independently. Lock-aware implementation consumes the #7 contract. [Owner](../project08-maintenance/arc01-dependency-lifecycle/arc-plan.md) |
| [#3](https://github.com/lykn-lang/lykn/issues/3) — diagnostic phase | No port dependency. The issue retest reports compile-time rejection and no emitted output. | Separate diagnostic phase decision. [Owner](../project08-maintenance/slice02-expression-diagnostic-disposition/slice-plan.md) |
| [#12](https://github.com/lykn-lang/lykn/issues/12) — tail-position try | No port dependency under current semantics. Use explicit branch returns and keep catch/finally parity cases. | Separate language policy. Replay affected cases if a compiler re-pin takes that change. [Owner](../project08-maintenance/slice06-tail-try-contract/slice-plan.md) |

The [real package gate](arc01-compatibility-baseline/arc-plan.md#real-libhtmx-build-and-dist-gate)
is broader than #11. The gate requires both usable entrypoints, a fresh
staged consumer and the expected import graphs. Completion of #11 alone
does not discharge it.

## Roadmap

| Arc | Deliverable | Prerequisite | Status |
| --- | --- | --- | --- |
| [01 Compatibility baseline](arc01-compatibility-baseline/arc-plan.md) | Pinned upstream artifacts, full surface/test inventory, parity protocol, package and host feasibility decisions | Known upstream inputs and existing Lykn source | Closed |
| [02 Core request and swap](arc02-core-request-and-swap/arc-plan.md) | Executable Lykn slice for native activation, request construction, response selection, swaps and settlement, with upstream comparison | Arc01 contract and compiler/backend feasibility | Complete locally at b1c16c1c on compiler7c61; three accepted slices and actual independently reviewed composition |
| [03 Full core parity](arc03-full-core-parity/arc-plan.md) | Remaining triggers, inheritance, validation, synchronization, history, redirects, OOB and partials, configuration, lifecycle, imperative API and extension host | Arc02 baseline and Arc01 inventory | Active S05, all runs in-app. B49+three cache cases have bounded native52/52 in all three modes at1e1c932d with exact gates; original collector/filter/proxy census09 now executes. Seven native confirmations and finite C1 remain accepted; native prompt proof is environmentally blocked. All six RV/full143+mixed and full862ordinary+1skip composition stay open. Endpoint S05; concurrent Arc08 unchanged. |
| 04 SSE extension | Full SSE 2.2.4 lifecycle, swapping, event triggers and close/reconnect behavior. Show core alone has no SSE graph and official extension consumers can use the port | Core extension and swap interfaces from Arc03 | Planned |
| 05 Package and verify | Complete parity reconciliation, stdlib package and browser distributions, declaration/consumer checks, documentation and reproducible builds | Arc03 and Arc04 plus the Arc01 package gate | Planned |
| 06 Real Canopy acceptance | Compare Canopy with its own vendored pair, the pinned upstream target and the port. Demonstrate an asset-only swap and rollback in local Canopy | Arc05 candidate and permission to exercise a separate Canopy checkout | Planned |
| [07 Exported ADT compatibility](arc07-exported-adt-compatibility/arc-plan.md) | Verify #9 on the port's chosen compiler and staged package. Validate one ADT-bearing htmx path or record the product no-op. | Arc01 package gate. Product application follows the relevant Arc02 path and gates only port work that uses the ADT boundary. | Active; historical Slice01 at72c7. Actual Arc02 owner acceptedb1 with source-backed boolean decision; Arc07 product/pin/composition reconciliation remains separately open |
| [08 Console standard library](arc08-consl/arc-plan.md) | Stage `@lykn/consl` with one import for the 19 native methods, host extras and the two line helpers. Verify its adoption on the actual htmx logging path. | Arc01 package route for the library. Adoption follows the actual port caller and supplies the logging dependency evidence to Arc05. | Slices01–03/05 closed; language promoted7fb021a3/CI green, Bookf6fc842 verified local. Slice04/formal close blocked on required public event/logAll/logNone/custom logger contract in Arc03 Slice09; accepted57b91 meta-error caller is partial substrate only |

## Definition of done

The pinned inventory maps every required behavior to independently reproduced
evidence or an explicitly agreed contract decision. Real browser comparisons
cover the accepted browser matrix and retained upstream cases. The two
package entrypoints and supported script artifacts preserve their import and
effect contracts. Local Canopy verifies native forms, real protected screens,
history, request races, failure and recovery, SSE reconnect and authorization
end behavior. The package has version mapping, provenance, documentation,
a supported compiler range and a repeatable update and validation recipe.
Project acceptance uses the [ledger](ledger.md). A release or remote action
requires separate authority.

## Version history

- 2026-12-15 v1.35 — Close bounded timed11 after the approved one-pass
  native-flag/return-full proof and independent six-row review. Preserve all
  failed evidence, full-core/shared-owner gates and concurrent Arc08. No05
  source dispatch, integration, release or publication follows this turn.

- 2026-12-15 v1.34 — Close bounded ordinary S04 after approved C-only repair
  and independent full review; dispatch timed11 before05 with the same selected
  Autonomous roles. Preserve concurrent Arc08 and all full-core obligations.

- 2026-12-15 v1.33 — Record approved S04 iteration08's four expected strings,
  selector-only replay and final-review requirement. No runtime change, history
  reset, integration or timed execution is inferred.

- 2026-12-14 v1.32 — Record complete S04 original-scope review and the narrow
  verification-fixture correction hold, with actual behavior and raw failures
  distinguished. No source repair, timed execution or budget reset is inferred.

- 2026-12-14 v1.31 — Record bounded same-byte S04 candidate acceptance and
  original-work continuation, retaining all failed diagnostic/measurement values.
  Full S04 and all core obligations remain open; no timed11 shortcut is taken.

- 2026-12-14 v1.30 — Record the explicit same-byte diagnostic-scope approval
  for Arc03 S04. Preserve both failed timing observations, original assertions,
  remaining work and independent acceptance; no new source variant is authorized.

- 2026-12-14 v1.29 — Record Arc03 S04's held iteration07 outcome, old37 pass
  versus two failed added header checks, and the concrete pending scope decision.
  Preserve concurrent Arc08 and all full-core obligations; no candidate replay or
  timed11 dispatch is inferred.

- 2026-12-14 v1.28 — Record the explicit one-variant iteration07 approval for
  Arc03 S04 with upstream-first conditional replay. Preserve six prior rounds,
  all failed evidence and full original acceptance; no product change or weaker
  criterion is authorized. Concurrent Arc08 status is unchanged.

- 2026-12-14 v1.27 — Record Arc03 S04's executed sixth round: export/graph
  correction succeeds, but ancillary111 checks remain failed in all modes.
  Preserve complete final HTTP state and all open core obligations; proposed
  fixture protocol check needs a new explicit decision. Arc08 is unchanged.

- 2026-12-14 v1.26 — Record the explicit one fixture-only extra round for
  Arc03 S04 export/link/replay, preserving the five-pass history and all original
  acceptance. Same Autonomous roles continue; timed11 follows independent S04
  acceptance. Concurrent Arc08 and downstream authority remain unchanged.

- 2026-12-14 v1.25 — Arc03 S04 holds at its exhausted fifth correction after
  the actual98d2 fixture-link failure. Preserve successful bounded evidence and
  all open full-core obligations; record the narrow pending Operator decision.
  Concurrent Arc08 status and downstream scope remain unchanged.

- 2026-12-14 v1.24 — Close Arc08 Slice05's four independently reconciled rows:
  source aba88478 promoted7fb021a3 with successful CI, Book f6fc842 verified and
  unpromoted. Preserve Arc03 S03 acceptance/status and refresh the precise
  Slice04 gate: real meta parse-error caller exists at57b91, required public
  logging contract still absent; no unilateral partial split or formal arc close.
- 2026-12-14 v1.23 — Arc03 S03 closes six independently accepted bounded rows
  at57b91, with actual configuration/wildcard/fragment evidence and exact gates.
  S04 intake and range reconciliation completed before explicit source lease
  transfer to the fresh requested Luna contributor; ordinary trigger work is
  active continuously. Core/SSE/delivery/adoption and concurrent Arc08 status
  remain open and otherwise unchanged.

- 2026-12-14 v1.22 — Arc03 S02 closes six bounded query/inheritance rows at388
  with distinct review, actual101 native attempts and exact final gates. S03
  config/meta/styles/wildcard dispatch follows under the same Autonomous endpoint.
  Full core/composition remains open; preserve concurrent Arc08 rollout/status.

- 2026-12-14 v1.21 — Arc08 remaining slices authorized in the same explicit
  Autonomous roles. Independent Slice05 docs/Book rollout is active; exact
  Slice04 preflight finds no accepted logging caller at Arc03 1539449b, so its
  Slice09 prerequisite and formal arc composition/closure remain open.

- 2026-12-14 v1.20 — Arc03 S01 closes six bounded criteria at1539449b with
  independent source/package review,47 actual root native actions and exact
  final gates. Preserve partial exact-case assertions under FC-01. S02 continues
  queries/inheritance on the verified successor without a per-slice pause;
  original proposals remain preserved and unintegrated.
- 2026-12-14 v1.19 — Close Arc08 Slice03 on independently accepted line helpers,
  retained standard/native behavior, real staged Deno/in-app proof, exact errors/
  cleanup and both full gates. Slices04–05 and integration remain pending;
  parallel Arc03 plans and work are preserved.

- 2026-12-14 v1.18 — Open Operator-approved Arc08 Slice03 only in the same
  selected Autonomous roles to add both iterable helpers and real staged Deno/
  in-app proof, retaining native host behavior. No later slice or integration.

- 2026-12-14 v1.17 — Close Arc08 Slice02 on independently accepted live native
  host functions/data/reflection/invariant behavior, actual staged Deno/in-app
  consumers, exact bytes and full gates. Candidate 877c8cb8 is pre-integration;
  no later slice or publication is authorized. Parallel Arc03 changes untouched.

- 2026-12-14 v1.16 — Operator authorized full Arc03 planning and continuous Autonomous execution to completion or a concrete blocker, with Sol6.1/high CDC and Luna6/high implementation/distinct review. Source/CLI repinned to integrated fede5999; Arc03 owns retained core follow-ups. Separate SSE, delivery, adoption and project acceptance gates remain.

- 2026-12-14 v1.15 — Activate Operator-approved Arc08 Slice02 only, using the
  same Sol6.1/high and Luna6/high Autonomous assignments on accepted Slice01
  source, with live host pass-through/reflection and real staged Deno/browser
  proof. No integration or later-slice authority is inferred.

- 2026-12-14 v1.14 — Arc02 completes its bounded native request/swap capability
  at b1 after three accepted slices, real integrated native/HTTP/ESM/classic
  proof, final exact gates and fresh independent composition. Full core,
  observed startup/transition gaps, SSE/typing/adapters/licensing and project
  adoption remain open; no next-arc implementation or release is inferred.

- 2026-12-14 v1.13 — Arc02 S02 independently accepts ordered native form,
  five-verb, mutable request/cancellation and selected status routes at880.
  Preserve failures, source-derived limits and actual export/graph/browser
  evidence; fully activate S03 styles/settlement and whole-arc composition.

- 2026-12-14 v1.12 — Arc02 Slice01 independently accepts actual native GET
  product at2be042c5 on compiler7c61, clean normal/canonical gates and real
  ESM/classic UI. Continue immediately to request construction. Concrete
  Arc07 caller exists; full request-info and whole product composition remain
  open, with Arc08 and all publication/typing/release obligations preserved.

- 2026-12-14 v1.11 — Arc08 Slice01 independently accepted the 19-method
  standard console package, fresh staged Deno/in-app consumers and exact-byte
  proof with full gates. Local source fa6441ea is pre-integration; later slices
  and newer-release drift review remain pending. Parallel Arc02 work is intact.

- 2026-12-14 v1.10 — Operator authorizes whole Arc02 Autonomous execution until
  completion or a concrete blocker with Sol 6.1/high and distinct Luna 6/high
  CC/reviewer. Open the actual native GET product slice on a dedicated branch
  at verified release `7c61da5c`; continue routine slices without permission
  pauses, preserving Arc08 and downstream acceptance/integration boundaries.

- 2026-12-14 v1.9 — Activate Arc08 Slice01 in Operator-selected Autonomous
  Mode with Sol 6.1/high CDC and distinct Luna 6/high implementation/review
  contexts, pinned to the dedicated 0.6.x task branch. Later slices remain
  pending; Arc07 changes and integration/publication gates remain intact.

- 2026-12-13 v1.0 — Open the planning project for the complete port. Record
  the recommended 2.x baseline, first-slice plan and package boundary.
- 2026-12-13 v1.1 — Record issue impact and parallel handoffs, open the
  upstream inventory, and require real `lib/htmx/` build and dist proof at
  the Arc01 exit.

- 2026-12-13 v1.2 — The operator authorizes Arc01 in Autonomous Mode with
  Sol/high coordination and separate Luna/high implementation and independent
  review. The approved execution is one inventory slice followed by the
  browser and Lykn feasibility slice, including the already recorded package
  gate. This is the execution authority for Arc01. Subsequent port arcs and
  maintenance source changes retain their own authorization.
- 2026-12-13 v1.3 — Close Arc01 and accept HT-01. The implementation baseline is
  htmx 2.0.11 and official SSE 2.2.4. The initial build follows the staged
  Lykn/Deno route with one package and an opt-in SSE subpath, plus classic
  browser delivery for Canopy. The generated npm-style export map is
  root-only. Arc05 owns final release-form and browser support verification.
  Package support for `.js` sibling specifiers removes the conditional Arc02
  dependency on #11. [Arc close](arc01-compatibility-baseline/closing-report.md)
- 2026-12-13 v1.4 — Add Arc07 for htmx's use of exported ADTs. Record the
  verified #9 compiler baseline, package acceptance, and the conditional
  handoff to Project03 for typed matching across module boundaries.
- 2026-12-13 v1.5 — Arc07 Slice01 independently verifies same-module #9 and
  actual fixture build/dist, fresh consumer and browser delivery at selected
  `72c7e3e5`. Retain forwarding-only staged declarations as a claim boundary.
  Stop at the Slice01-only Autonomous endpoint; the product caller and
  Arc05/project composition remain open.
- 2026-12-13 v1.6 — Operator starts Arc07 Slice02 with the same Autonomous
  model assignments. Record the absent approved Arc02 response caller as an
  explicit product dependency; bounded upstream/readiness work does not create
  a product no-op, candidate implementation or parity claim.
- 2026-12-13 v1.7 — Add Arc08 for the optional `@lykn/consl` package and
  its use in the htmx logging path. Keep stand-alone package proof and actual
  port adoption independently verifiable through HT-07.
- 2026-12-14 v1.8 — Arc07 Slice02 independently reconciles its upstream-only
  positive-mutation/cancellation oracle and caller-readiness boundary. Keep
  actual adoption/no-op, candidate delivery and composition open on the absent
  approved Arc02 caller; preserve the concurrently added Arc08 scope unchanged.

Current execution update, 2026-12-15: Arc03 Slice11 is locally accepted at
 eb1d2ddd; the Operator next commissioned Slice05 request values/validation in
continuous Autonomous Mode with the same selected roles. Its initial A batch
starts on the existing dedicated source lease. The full core denominator and
other arcs, including concurrent Arc08, retain their recorded status; no release,
integration or publication is authorized by this update.

Version1.36 records this S05 execution status and preserves concurrent Arc08's
independent obligations. This is a planning/status change, not project parity,
source integration, packaging/license adoption or release acceptance.

Version1.37 records Arc03 S05's new values-verified source lease at2d1b968d in
the same task worktree. The non-rewriting two-commit metadata recovery preserves
old refs and identical source trees; all S05/arc/project acceptance gates stay
open. Concurrent Arc08 and other project statuses are unchanged by this note.

Version1.38 records Arc03's concrete native-prompt verification boundary in
Slice05. Pinned upstream prompt() is unsupported in the actual in-app surface;
native confirm success is a separate observation. Finite C1 at1429f941 has
actual three-mode25/25, exact real request histories and clean no-dist/Make
checks, but every S05 acceptance row and full-core composition stays open.
Root directs durable HOLD after this finite work; no C2/later source, browser
switch or prompt override follows. Re-entry needs an actual supported native
prompt surface or explicit Operator verification-lane/scope disposition, not
an inferred deferral. Concurrent Arc08 status and every other arc are retained;
no source integration, publication, release or adoption is authorized.

Version1.39 records the explicit Operator native-prompt browser exception and
continuous S05 re-entry, same selected contributors. Root proves native prompt
against pinned upstream first; all other browser checks remain in-app. Original
C2 is issued365f4e45, with all143+mixed and all6RV rows open. Prior hold evidence
and finite C1 acceptance remain; failed native prompt pass permits one new
written evidence-led retry then hold if still blocked. No later slice source,
external Git or parity waiver is authorized. Concurrent Arc08 is preserved.

Version1.40 records the latest Operator instruction to use the in-app browser,
superseding the outside-browser exception. Pinned upstream again reports native
prompt unsupported; unavailable named Chrome and an expired installed-app call
supplied no outside-browser test. Repeating fixture changes cannot provide that
host capability. Seven native confirmation cases pass in all three modes at
b8c2fc92, with independent exact package and stock gates. Native prompt proof
remains open while original B49 plus three cache cases proceed under issued
iteration08 at ffd18c32; A/mixed duties follow within S05. No prompt override,
further browser variant, later slice source or parity waiver is authorized.

Version1.41 records bounded S05 B08 acceptance at1e1c932d: all49 original
values/vars/header bodies plus three cache cases have native52/52 in all three
modes,156 initial/terminal records and153 actual requests. Independent review
115f153f retains public-method/mixed limits and the separate method-history
proof. Exact package applicability/no-dist/Make are green. Original09 is issued
170aa6af on the released clean lease; include/mixed packets remain prepared.
Every RV/full-core composition gate stays open and native prompt proof remains
unsupported in-app. No later source or concurrent Arc08 change is authorized.
