---
project: project08-maintenance
status: active
version: "1.13"
planned-release: null
depends-on: []
blocks: []
related: [project01-mvp, project02-language-toolchain-alignment, project03-language-evolution, project07-core-library-research, project08-cli-plugins]
---

# Lykn maintenance

## Full-stack hardening coordination — 2026-12-16

[Project12](../project12-language-workflow-hardening/project-plan.md) owns the
finite full-stack intake and tightly related staging audit requested by Duncan,
with paired Lykn Book delivery for every change. Its Arc02 owns
D-2612-ADCF explicit add/config preparation and D-2612-NAPI scoped native setup;
Arc03 owns D-2612-DIST/PIMP/NDEP/NEXP staging corrections. The current plan does
not close #5 reconciliation, #6/#7 lifecycle work, reopen accepted #12/#13 or
assign another writer to their source paths. Coordinate shared config/stager
changes before dispatch and consume only actual accepted revisions. No new
source/integration/external authority is inherited by this maintenance programme.

## Purpose and lifetime

Keep small and cross-project user-facing problems owned until their actual
resolution, without requiring a new project for every report. This is an
ongoing maintenance programme, not an indefinitely open implementation arc.
Individual slices and arcs have finite outcomes and close normally. New intake
does not reopen accepted historical work or inherit its acceptance.

The initial intake is the nine open GitHub issues reviewed on 2026-12-13.
All remain open; this plan records work, not fixes or permission to close them.
Historical issue reproductions reference source
[release/0.6.x at 2d0470ea](https://github.com/lykn-lang/lykn/commit/2d0470ea3ecddfe63bad77eeb062815021bf7314).
That is evidence provenance, not the current execution baseline: other-machine
CI repairs are proceeding independently. Refresh source and planning pins before
any assignment. No CI diagnosis or source mutation is authorized by this intake.

## Layout, workflow and authority

Operator confirmed `project08-maintenance/` on 2026-12-13 in the existing
`planning` branch, `.worktrees/planning`. Use the canonical project/arc/slice
plans and sibling ledgers. One-slice work is collapsed directly under this
project; durable evidence defaults to the owning slice's `artifacts/` when
needed. No redundant source copies or empty evidence directories are required.

CDC owns planning and coordination with Duncan (Operator). Future implementation
uses the default Two-Contributor Workflow: a separately assigned CC implements,
CDC independently verifies in `cdc-verification.md`. No CC is assigned now.
The records below are requirements/roadmap plans, not issued open sets: no
`cc-prompt.md` exists or is authorized until source-grounded design, applicable
domain guidance, sizing and Operator decisions make the assignment ready.
No Autonomous Mode, implementation, experiment, new dependency, release,
publication or issue closure is authorized. Investigation-only work needs its
own usefulness/applicability/resource agreement before starting.

Current authority covers these planning changes, a normal push of planning
(rebasing local commits if needed), and a tracking comment on each issue after
the pushed documents are verified. Preserve existing prompts and verdicts.

**2026-12-14 Slice06 authorization amendment:** Duncan requested Autonomous
review/update and bounded local candidate work for #12 only. This supersedes
the original planning-only restriction for that slice, with separate requested
Sol/high CDC and initially Luna/high CC contexts, dedicated `codex/tail-try-contract`
source branch and independent review. Its [current preflight and decision
packet](slice06-tail-try-contract/slice-plan.md#current-source-review-and-decision-packet)
records the explicit Operator semantic gate and identifies the protected
checked-exit prerequisite of complete implicit-tail delivery. Duncan subsequently
approved implicit tails plus the necessary bounded checked-exit support;
[attributed decision](slice06-tail-try-contract/slice-plan.md#semantic-decision--2026-12-14).
TT-01 is resolved and the initial [CC assignment](slice06-tail-try-contract/cc-prompt.md)
contains the bounded recipe and runtime matrix. Duncan later explicitly approved Sol6.1/high
for the CC; the [model handoff](slice06-tail-try-contract/cc-prompt-iteration02.md)
retains separate CDC review and all prior evidence. Initial implementation and
correction01 returned local commits; correction01 is independently resolved.
[Final correction02/5](slice06-tail-try-contract/cc-prompt-iteration05.md)
repaired the existing logical-last-operand result-tail role and completed a finite
Return-adapter/admission/NoValue census. All3 TT rows are done at independently
accepted local candidate `c251364f653a5336eaa79a1735fba5e92e4ba8d3`; the
[independent record](slice06-tail-try-contract/cdc-verification.md) preserves
final full/focused/delivery evidence and earlier blocking observations with
their source pins. The local slice is closed; integration is a separate gate.
No integration, push, hosted CI, publication or
GitHub mutation is authorized by this amendment; other programme work retains
its own authority.

**Subsequent Slice06 integration authority, 2026-12-14:** Duncan explicitly
authorized release/0.6.x integration, full checks, normal push and exact-SHA CI,
then close #12 after green and publish updated own planning. The
[current integration plan](slice06-tail-try-contract/slice-plan.md#authorized-release-integration-continuation--2026-12-14)
and iteration06 preserve recovery/rebase/fast-forward checks, formal-projection
composition and the protected shared-planning publication route. Original local
TT-01–03 remain done; added TT-04/05 track this expanded endpoint. No force,
other-branch propagation, package release or foreign planning publication.

## Issue ownership and roadmap

**2026-12-14 CLI review intake:** [Arc03 CLI cleanup](arc03-cli-cleanup/arc-plan.md)
records the requested `lykn mdify` experience and alphabetical help. Duncan
expanded the [CLI plugins project](../project08-cli-plugins/project-plan.md)
to own the conversion and chapter rewrite, allowing a retained compiler-bound
core. That project owns mechanisms/source/book delivery; this finite maintenance
batch tracks findings and reconciles actual results, avoiding duplicate edits.
No implementation or GitHub issue/comment action follows from this new intake.
Hands-on plugin UAT is held by Duncan until the conversion/guidance are ready.

| Issue | Primary owner / useful result | Inputs and current state |
| --- | --- | --- |
| [#3 diagnostic phase](https://github.com/lykn-lang/lykn/issues/3) | [Slice02 expression diagnostic disposition](slice02-expression-diagnostic-disposition/slice-plan.md): resolve the remaining pre-emission diagnostic contract | P02 Arc10/S04 and P03 checked emission; bug repair exists, phase decision remains |
| [#4 source maps](https://github.com/lykn-lang/lykn/issues/4) | [Arc02 source-map debugging](arc02-source-map-debugging/arc-plan.md): usable maps through supported compiler/build consumers | Post-0.6.0 intent; design and implementation gated |
| [#5 dependency addition](https://github.com/lykn-lang/lykn/issues/5) | [Slice01 dependency-add reconciliation](slice01-dependency-add-reconciliation/slice-plan.md): reconcile the ticket with accepted `add` behavior | P02 Arc06/S03 and host acceptance; fresh reconciliation required |
| [#6 cache wrapper](https://github.com/lykn-lang/lykn/issues/6) | [Arc01 dependency lifecycle, DL-02](arc01-dependency-lifecycle/ledger.md): an explicit optional-wrapper disposition, and usable delivery if adopted | Accepted add-time cache preparation; lock interaction must be explicit |
| [#7 project locks](https://github.com/lykn-lang/lykn/issues/7) | [Arc01 dependency lifecycle, DL-01](arc01-dependency-lifecycle/ledger.md): reproducible project dependency contract | Exact direct pins/deno.lock are inputs, not complete lifecycle proof |
| [#9 exported ADT bindings](https://github.com/lykn-lang/lykn/issues/9) | [Slice03 exported ADT pattern bindings](slice03-exported-adt-pattern-bindings/slice-plan.md) | The regression is on `release/0.6.x` at `0ad98903`. The integrated local gate and all six GitHub CI jobs passed. GitHub closed the issue as completed. [Release and CI receipt](slice03-exported-adt-pattern-bindings/artifacts/reproduction-and-verification.md#release-integration-and-ci-2026-12-13) |
| [#10 formatter layout](https://github.com/lykn-lang/lykn/issues/10) | [Slice05 formatter layout](slice05-formatter-layout/slice-plan.md): readable stable layouts and explicit width policy | Reviewed corpus and runtime baseline are pinned. Source preservation and width/configuration design remain open. Coordinate P07 authoring feedback. |
| [#11 source imports](https://github.com/lykn-lang/lykn/issues/11) | [Slice04 source-module imports](slice04-source-module-imports/slice-plan.md) | Same-member source suffix resolution is integrated into `release/0.6.x` at `f0504067`. [Evidence](slice04-source-module-imports/cdc-verification.md) |
| [#12 tail try](https://github.com/lykn-lang/lykn/issues/12) | [Slice06 tail-try contract](slice06-tail-try-contract/slice-plan.md): implicit function-tail values with bounded settled contract checks | Integrated/pushed release8f04d527; independent full gates and all six [CI jobs](https://github.com/lykn-lang/lykn/actions/runs/49461314485) passed; GitHub CLOSED/COMPLETED. Own planning published/verified, all5 TT rows done. [Evidence](slice06-tail-try-contract/cdc-verification.md) |
| [#13 one-arm if in fn](https://github.com/lykn-lang/lykn/issues/13) | [Slice08 statement-only anonymous function bodies](slice08-fn-statement-body/slice-plan.md) | Integrated at `78ffea1d` on `release/0.6.x`. The integrated gate and all six CI jobs passed, and GitHub closed #13 as completed. [Release and CI receipt](slice08-fn-statement-body/artifacts/delivery-verification.md#release-integration-and-github-ci) |

Slice01 is the first bounded reconciliation candidate, not permission to run
it now. Slice02 can proceed independently once phase policy is settled. Slices03
and04 address concrete adopter regressions and need not wait for new qualified
ADT features or the dependency lifecycle arc. Slice05 needs layout agreement;
Slice06 is closed: integrated, exact CI green, issue12 completed and own planning
published/verified. Separate book/package-release gates retain their owners.
Arc01's optional-cache decision can proceed without implementing a new lock
format. Arc02 is deliberately later than the 0.6.0 release; no date is promised.
Numbers identify documents, not a mandatory execution sequence.

## Parallel handoff for Project 09

2026-12-13: the Operator asked to line up #11, #9 and #10 while Project 09
starts its upstream inventory. The issue slices below own their existing
acceptance contracts. [Project 09 ticket assessment and gate](../project09-htmx-port/project-plan.md#open-lykn-tickets-and-parallel-work)
records where their results are consumed.

| Issue | Prepared source lane | Isolate or coordinate |
| --- | --- | --- |
| #11 | [Source-module imports](slice04-source-module-imports/slice-plan.md#parallel-handoff-for-project-09) | Build, run and dist resolution. Own package-routing edits and stage tests in the assigned checkout. |
| #9 | [Exported ADT pattern bindings](slice03-exported-adt-pattern-bindings/slice-plan.md#parallel-handoff-for-project-09) | Native/public compiler and paired pattern fixtures. Coordinate shared compiler work with Project 03 before dispatch. |
| #10 | [Formatter layout](slice05-formatter-layout/slice-plan.md#parallel-handoff-for-project-09) | Formatter and golden tests. Settle layout/width policy and coordinate only the required shared CLI/config edits. |

At dispatch, refresh the accepted source baseline and current worktrees, use
separate non-default task branches and build directories, and assign one
writer per lane. Choose one owner for any overlapping `main.rs`, config or
crate-wide integration edits. Independently verify each candidate, then rerun
affected build and fixture checks on the composed source. These are prepared
handoffs. Issue assignments and source integration use their own scope.

## Delivery, verification and closure contract

- Before execution, inspect current release/0.6.x source in its assigned source
  home, current tests, issue changes and overlapping tasks. Coordinate writes
  with existing compiler/ADT/completion and CI contributors. Keep source out of
  this tree. A candidate and an integrated result are distinct states; obtain
  explicit source/integration/push authority at handoff.
- Each implementation increment includes its actual native/public JS/browser/
  embedded/package consumers where affected, documentation and discriminating
  regressions. Not every slice changes every compiler; justify route exclusions.
  Refresh ignored build artifacts and delivered compiler payloads for proof.
- Reproduce reported failures before fixing them; compare runtime values,
  errors and effects, not just emitted text. Use focused tests then the source
  repository's required `make check`/citation/package/size gates as applicable.
  CI repair scope is not inherited. Record exact commits, failures and unruns.
- Every slice closes with its ledger row walk, closing report and actual
  independent verification, bubbling residuals to this project or its arc.
  Arc closure also needs composition proof; pointers to closed children alone
  are insufficient. Human/design decisions remain separately attributed.
- Closing an issue requires its promised result or an explicit Operator-approved
  rejection/deferral, evidence links and authority to update/close GitHub. A
  tracking comment or completed planning task is not acceptance of the software.
- Use Lykn for authored helper/validator/orchestration logic; no Python execution
  is permitted. Repeat this policy in every future initial/iteration prompt.

## Follow-up from source-module imports

Project 08 intake owns the legacy warm-output finding from Slice04. Deleting
an unreferenced source after a successful build can leave its generated
`.js` and `.d.ts` in build and the subsequent ordinary runtime dist. It was
reproduced on the pre-fix baseline and the initial #11 candidate with the
real CLI. Re-enter this finding when planning changes to incremental
build or stage lifecycle, or when an affected package shows stale staged
files after a source deletion. Confirm expected pruning and its interaction
with handwritten JS, assets and declared exports before opening implementation.
[Reproduction](slice04-source-module-imports/artifacts/reproduction-and-verification.md#independently-reproduced-maintenance-finding)

[Slice07](slice07-live-dist-outputs/slice-plan.md) delivered the staging
fix on `release/0.6.x` at `9e67f980`. Dist selects outputs backed by
current member sources, and replacement JavaScript supplies its authored
bytes even with an older timestamp. The integrated head passed
`make check` and all six GitHub CI jobs.
[Release and CI receipt](slice07-live-dist-outputs/artifacts/reproduction-and-verification.md#release-integration-and-ci-2026-12-13)

Build-cache pruning remains a separate policy. It must distinguish
versioned inputs and explicitly compiled files if re-entered.

Project 09's [v2 feasibility proof](../project09-htmx-port/arc01-compatibility-baseline/slice02-reference-and-feasibility/closing-report.md)
verified the source specifier `./helper.js` and a fresh Deno consumer of
root and `./sse`. Arc01 will recheck the package boundary for 4.0.2.

## Same-module ADT field binding

Slice03 verified typed-field matching for both inline exported and local
ADT declarations. The regression protects native and public consumers.
Qualified ADTs and the module-interface plans own their identity and
cross-module contracts. [Slice03 close](slice03-exported-adt-pattern-bindings/closing-report.md)

## Intake and programme definition of done

### Slice06 handoffs retained by the programme

The [tail-try guide/book packet](slice06-tail-try-contract/artifacts/guide-book-handoff.md)
names the existing P03 impact-register/conditional-documentation and P02 book
coordination recipients. Project08 retains it until consumption is recorded;
separate book fence/render/HTML/EPUB and designated human gates remain with the
recipient before a book/release candidate incorporates this language change.
Broader P03 I4 remains with its existing owner; the approved Slice06 subset
does not accept that entire completion workstream.

Project08 intake also retains the two existing try-boundary residuals disclosed
in that packet: legacy top-level malformed bare catch can panic, and public
non-tail binding try can emit invalid statement-only expression JavaScript.
Re-enter when generic try-shape validation or expression diagnostics is
authorized, refreshing source/grammar policy first. The new Return-tail adapter's
malformed-catch panic is separately repaired under CDC-01; it does not excuse
the legacy residual or reopen closed #8. No additional implementation assignment
or external action follows from recording these owners/triggers.

The [project ledger](ledger.md) checks ongoing service obligations, not a claim
that Lykn has no remaining bugs. New reports get one primary owner, explicit
scope and a re-entry condition; cross-links are not duplicate delivery owners.
Promote a unit to a new arc/project if source-grounded sizing demands it, retaining
the issue and ledger identities. Deferred items remain visible with an owner;
no "later" without a trigger. The Operator alone retires this programme after
every remaining obligation is accepted or transferred to a real committed home.

## Version history

- 2026-12-14 v1.13: Verified selective Slice06 planning publication at dbac040c,
  closed all5 expanded rows and the source/CI/issue/planning endpoint; foreign
  shared history/files and separate book/package gates remain protected.
- 2026-12-14 v1.12: Slice06 integrated/pushed exact8f04, passed independent
  release gates and six hosted jobs, then closed GitHub12 completed. Selective
  own planning publication remains pending, with foreign history protected.
- 2026-12-14 v1.11: Recorded Duncan's explicit Slice06 release integration,
  hosted CI, post-green issue closure and selective planning-push authority;
  original local evidence retained and new outcome gates remain open.
- 2026-12-14 v1.10: Slice06 closes its local candidate at independently accepted
  c251364f after correction02/5; replaced stale unselected-policy wording.
  Original failures and resolved corrections retain actual source pins.
  Retains actual guide/book/P03 handoff recipients and bounded legacy residual
  re-entry triggers in programme intake, without a new implementation assignment.
- 2026-12-14 v1.9: Slice06 records Operator-approved Sol6.1/high CC switch,
  safe sequential retirement and unchanged source/acceptance scope.
- 2026-12-14 v1.8: Slice06 records Duncan's implicit-tail semantic decision and
  necessary bounded checked-exit support; design/verification gates remain open.
- 2026-12-14 v1.7: Slice06 source review records bounded Autonomous authority,
  frozen task baseline and unselected complete tail-try dispositions; TT-01
  remains an Operator decision and TT-02 retains protected checked-exit proof.
- 2026-12-14 v1.6: Added finite Arc03 CLI review intake, CLI-01 mdify and CLI-02
  alphabetical help, cross-linked to the expanded CLI plugins project's actual
  delivery owners. Programme rows remain open; no implementation assignment.

- 2026-12-13 v1.0: Operator authorized planning/commit/push and nine issue tracking
  notes, confirmed the maintenance name/layout. Accounted for #3-7 and #9-12
  with six bounded slice candidates and two finite arcs; no implementation opened.
- 2026-12-13 v1.2: Rolled up Slice04's verified source-import integration and recorded the warm orphan-output finding with a re-entry trigger.
- 2026-12-13 v1.3: Recorded the completed Slice07 staging fix and release verification.
- 2026-12-13 v1.4: Recorded the verified #9 regression on the release branch and its GitHub closure.
- 2026-12-13 v1.5: Recorded #13's release integration, CI result and GitHub closure.
