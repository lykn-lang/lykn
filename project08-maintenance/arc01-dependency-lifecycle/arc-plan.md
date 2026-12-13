---
project: project08-maintenance
arc: arc01-dependency-lifecycle
status: planned
planned-release: null
depends-on: []
related: [project02-language-toolchain-alignment, project03-language-evolution]
---

# Reproducible project dependency lifecycle

## Capability and authority

Primary owner of [#7 project lock files](https://github.com/lykn-lang/lykn/issues/7)
and [#6 optional cache command](https://github.com/lykn-lang/lykn/issues/6).
Deliver an explicit reproducibility/update/frozen-build contract for ordinary
Lykn project dependencies and a deliberate cache-wrapper outcome. This finite
arc can close while the [maintenance programme](../project-plan.md) stays open.
It is planned, not an implementation or investigation assignment. No slice
directories/prompts are issued; prepare the next useful increment only on selection.

## Existing work and non-duplication

- [P02 Arc06/S03](../../project02-language-toolchain-alignment/arc06-cross-project-dep-ergonomics/slice03-lykn-add/slice-plan.md)
  delivered add/resolve/cache preparation. [Maintenance Slice01](../slice01-dependency-add-reconciliation/slice-plan.md)
  owns #5 reconciliation, not a replacement add command.
- [DD-51 future work](../../project01-mvp/arc17-deno-tool-boundaries/artifacts/design/06-final/0051-deno-native-tool-boundaries-deno-add-deno-task-deno-cache-lykn-add.md)
  explicitly deferred #6/#7. [DD-63](../../project02-language-toolchain-alignment/arc06-cross-project-dep-ergonomics/artifacts/design/04-accepted/0065-dd-63-lykn-add-cross-project-deps-ergonomics.md)
  pins direct dependencies and names deno.lock as a second belt, not proof of
  an end-to-end project lock/update lifecycle.
- [P03 backlog A1/A1.1](../../project03-language-evolution/BACKLOG.md)
  retains the broader build-tool survey and future requirements DSL/update
  direction. Coordinate those contracts; no new survey or version engine is
  commissioned by this arc. Plugin-command package locks and compiler-owned
  embedded dependency locks are distinct scopes, not project lock acceptance.

## Roadmap and actual dependencies

| Candidate | Useful delivered increment | Required inputs / readiness |
| --- | --- | --- |
| S01 reproducible project lock | One project can record exact resolved dependencies/integrity, commit the lock, and rebuild/check without silent mutation | Operator-approved Deno delegation versus Lykn-owned format/location, current add/config/run/build consumers, scope and migration policy; design and tests land with the useful route |
| S02 explicit update and frozen workflow | Add/update and CI/consumer verification share one lock lifecycle, with safe failures and clear stale-lock diagnostics | Accepted S01 lock contract; exact relationship to P03 requirements/update work. Split more if actual source sizing requires it, retaining all #7 criteria |
| S03 cache command disposition and conditional delivery | #6 is explicitly accepted/rejected/deferred; if accepted, a documented user-facing prefetch workflow actually works | Existing add-time caching. Frozen-lock verification depends on the particular accepted S01 contract, not an entire build-tool project. Wrapper decision need not wait for new format implementation |

## Required design decisions and acceptance scope

For #7, explicitly settle format/location or delegation to deno.lock, direct
versus transitive versions/integrity, workspace/member resolution, interaction
with project.json/project.local.json and existing plugin/compiler locks, commit
default, lock creation/update triggers, and verification entrypoints. No
unapproved command spelling (`lykn lock`, `check --lock`, etc.) is prescribed.
Specify missing/stale/corrupt locks, offline/frozen operation, failure rollback
and supported registry/runtime versions. Exact pins alone cannot close #7.

Proof requires two genuinely independent project/cache roots with the same
manifest and committed lock producing equivalent resolved inputs; mutation
and stale/missing/integrity-negative controls; deterministic update behavior;
no silent network fetch or lock rewrite under the selected frozen contract;
and an inspectable audit trail. Distinguish direct pins, transitives, bytes and
successful runtime use. Record any unsupported registry/target explicitly.

For #6, decide whether convenience justifies a new command after considering
add-time cache preparation and allowed Deno infrastructure. If adopted, settle
all-import discovery versus supplied specifiers, project/member scope, macro
and local overlays, offline flags, lock behavior, exit/output, help and docs.
Test actual cold-to-offline consumption and wrong/missing dependency controls.
Do not add implicit permission grants or underlying-tool safety bypasses.
If rejected, publish the supported workflow/rationale. If deferred, retain an
owner and explicit re-entry trigger; deferral alone does not close the issue.
Cache cleanup is a different request, not silently included in #6.

## Boundaries, re-entry and closure

No new package/version DSL, dependency adoption, registry publication, broad
build-tool project or source changes are authorized now. CDC owns next-action
planning with the Operator when dependency reproducibility or cache workflow
is selected. Resolve substantive policy choices first; any separate research
needs usefulness/applicability/resource agreement. Source destination is the
selected release source home, never planning. Future supporting evidence lives
under the actual owning slice's artifacts/, not an arc-wide scratch archive.

Apply programme delivery/independent verification and the [DL ledger](ledger.md).
Close only after accepted child outcomes and actual add/build/run/test/CI
composition, including any explicit supported limitations. Keep issue outcomes
independent: accepting #7 does not prove a cache command, nor vice versa.
No full open set or retrospective success record is pre-created.

## Version history

- 2026-12-13 v1.0: Gave #6/#7 a finite delivery owner, preserved DD-51/DD-63
  decisions and P03 version-management scope; all implementation remains gated.
