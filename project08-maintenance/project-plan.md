---
project: project08-maintenance
status: active
version: "1.7"
planned-release: null
depends-on: []
blocks: []
related: [project01-mvp, project02-language-toolchain-alignment, project03-language-evolution, project07-core-library-research]
---

# Lykn maintenance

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

## Issue ownership and roadmap

| Issue | Primary owner / useful result | Inputs and current state |
| --- | --- | --- |
| [#3 diagnostic phase](https://github.com/lykn-lang/lykn/issues/3) | [Slice02 expression diagnostic disposition](slice02-expression-diagnostic-disposition/slice-plan.md): resolve the remaining pre-emission diagnostic contract | P02 Arc10/S04 and P03 checked emission; bug repair exists, phase decision remains |
| [#4 source maps](https://github.com/lykn-lang/lykn/issues/4) | [Arc02 source-map debugging](arc02-source-map-debugging/arc-plan.md): usable maps through supported compiler/build consumers | Post-0.6.0 intent; design and implementation gated |
| [#5 dependency addition](https://github.com/lykn-lang/lykn/issues/5) | [Slice01 dependency-add reconciliation](slice01-dependency-add-reconciliation/slice-plan.md): reconcile the ticket with accepted `add` behavior | P02 Arc06/S03 and host acceptance; fresh reconciliation required |
| [#6 cache wrapper](https://github.com/lykn-lang/lykn/issues/6) | [Arc01 dependency lifecycle, DL-02](arc01-dependency-lifecycle/ledger.md): an explicit optional-wrapper disposition, and usable delivery if adopted | Accepted add-time cache preparation; lock interaction must be explicit |
| [#7 project locks](https://github.com/lykn-lang/lykn/issues/7) | [Arc01 dependency lifecycle, DL-01](arc01-dependency-lifecycle/ledger.md): reproducible project dependency contract | Exact direct pins/deno.lock are inputs, not complete lifecycle proof |
| [#9 exported ADT bindings](https://github.com/lykn-lang/lykn/issues/9) | [Slice03 exported ADT pattern bindings](slice03-exported-adt-pattern-bindings/slice-plan.md) | Verified on the pinned `release/0.6.x` compiler at `9e67f980`. The paired native/public regression is locally verified at `1a1cb052`. [Evidence](slice03-exported-adt-pattern-bindings/cdc-verification.md) |
| [#10 formatter layout](https://github.com/lykn-lang/lykn/issues/10) | [Slice05 formatter layout](slice05-formatter-layout/slice-plan.md): readable stable layouts and explicit width policy | Current reviewed corpus and runtime baseline pinned. Source preservation and width/configuration design need agreement. Coordinate P07 authoring feedback |
| [#11 source imports](https://github.com/lykn-lang/lykn/issues/11) | [Slice04 source-module imports](slice04-source-module-imports/slice-plan.md) | Published on `release/0.6.x` at `f0504067`, with passing local and GitHub CI. Issue closed as completed. [Release receipt](slice04-source-module-imports/artifacts/reproduction-and-verification.md#release-integration-2026-12-13) |
| [#12 tail try](https://github.com/lykn-lang/lykn/issues/12) | [Slice06 tail-try contract](slice06-tail-try-contract/slice-plan.md): explicit documented return semantics | DD-50.6 and P03 completion/finally design; Operator policy decision required |
| [#13 one-arm if in fn](https://github.com/lykn-lang/lykn/issues/13) | [Slice08 statement-only anonymous function bodies](slice08-fn-statement-body/slice-plan.md) | Integrated at `78ffea1d` on `release/0.6.x`. The integrated gate and all six CI jobs passed, and GitHub closed #13 as completed. [Release and CI receipt](slice08-fn-statement-body/artifacts/delivery-verification.md#release-integration-and-github-ci) |

Slice01 is the first bounded reconciliation candidate, not permission to run
it now. Slice02 can proceed independently once phase policy is settled. Slices03
and04 address concrete adopter regressions and need not wait for new qualified
ADT features or the dependency lifecycle arc. Slice05 needs layout agreement;
Slice06 needs semantic agreement and coordination with existing completion work.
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

[Slice07](slice07-live-dist-outputs/slice-plan.md) delivers the staging fix
at verified local head `bd47c3e9`. Dist selects outputs backed by current
member sources, and an authored JavaScript replacement supplies its current
bytes even with an older mtime. A build-cache pruning policy would need a
way to distinguish versioned inputs and explicitly compiled files.

Project 09's independently verified `lib/htmx` feasibility gate used a
`./helper.js` source specifier and a fresh Deno consumer of root and
`./sse`. The checked-in conclusion is that its next arc can continue
using that spelling. [Project 09 close](../project09-htmx-port/arc01-compatibility-baseline/slice02-reference-and-feasibility/closing-report.md)

## Same-module ADT field binding

Slice03 verified equal typed-field matching for inline exported and local
ADT declarations on the pinned release. The regression protects native
and public consumers. The existing qualified-ADT and module-interface
plans continue to own their identity and cross-module changes. P07 and
Project 09 can use this verified same-module behavior in authored code.
[Slice03 close](slice03-exported-adt-pattern-bindings/closing-report.md)

## Intake and programme definition of done

The [project ledger](ledger.md) checks ongoing service obligations, not a claim
that Lykn has no remaining bugs. New reports get one primary owner, explicit
scope and a re-entry condition; cross-links are not duplicate delivery owners.
Promote a unit to a new arc/project if source-grounded sizing demands it, retaining
the issue and ledger identities. Deferred items remain visible with an owner;
no "later" without a trigger. The Operator alone retires this programme after
every remaining obligation is accepted or transferred to a real committed home.

## Version history

- 2026-12-13 v1.0: Operator authorized planning/commit/push and nine issue tracking
  notes, confirmed the maintenance name/layout. Accounted for #3-7 and #9-12
  with six bounded slice candidates and two finite arcs; no implementation opened.
- 2026-12-13 v1.1 — Stage #11, #9 and #10 as separate source lanes alongside
  the Project 09 inventory. Record integration overlap and consumer triggers.
- 2026-12-13 v1.2: Rolled up Slice04's verified local source-import fix and recorded the warm orphan-output finding with a re-entry trigger.
- 2026-12-13 v1.3: Recorded the published #11 merge and completed Slice07's local stale-dist fix.
- 2026-12-13 v1.4: Recorded Slice03's verified release behavior and local exported-ADT regression coverage.
- 2026-12-13 v1.5: Assigned issue #13 to Slice08, with a dedicated source branch and a separate pre-merge decision.
- 2026-12-13 v1.6: Recorded #13's release integration, CI result and GitHub closure.
- 2026-12-14 v1.7: Refreshed Slice05 against the current release, approved
  examples, and Project 09 Arc08 Slice05 package rollout. The refreshed child
  plan records format-related source loss and the remaining policy decisions.
