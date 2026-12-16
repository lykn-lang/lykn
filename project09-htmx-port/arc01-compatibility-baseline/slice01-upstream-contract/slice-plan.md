---
project: project09-htmx-port
arc: arc01-compatibility-baseline
status: preparation
version: "1.4"
depends-on: []
---

# Upstream contract

Prepare a reproducible contract for **4.0.2 core and same-release SSE**, with
hx-live's inputs and core dependencies identified separately for Arc10. Deliver
the manifest/matrix and decisions needed to write bounded implementation
assignments. The 2026-12-15 research/planning turn supplies a seed, not full
slice completion or authority to run future feasibility experiments.

## Decision and assignment history

- Original `cc-prompt.md`: prepared v2 contract draft, awaiting issue; retained
  unchanged. Superseded as an execution assignment by project plan v1.2.
- 2026-12-15: Operator selected 4.0.2, core/SSE first, separate later hx-live;
  then took ownership of Canopy migration. This plan and ledger are amended.
- **Current assignment:** no CC execution prompt issued. Prepare a distinct
  `cc-prompt-iteration01.md` if/when this slice is assigned, preserving the
  original draft path. No runtime/source work follows merely from this plan.

## Inputs

| Input | Pin / treatment |
| --- | --- |
| Active upstream | [4.0.2 exact tree](https://github.com/bigskysoftware/htmx/tree/b3ad39a947fe6ee48dd5e9958959e24964dac430): core, `src/ext/hx-sse.js`, later `src/ext/hx-live.js`, dist, declarations, notice, docs and tests |
| Research seed | [Retarget research](artifacts/htmx-4.0.2-retarget-research.md); selected hashes reproduced locally, full inventory/runtime acceptance still open |
| Lykn implementation inspected | `.worktrees/0.6.x`, `release/0.6.x`, exact `6f1376bab66552972ce8e4a75d2811f081e75f3d`; re-pin at execution |
| Retained v2 core | 2.0.11 `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`; official SSE 2.2.4; original Arc02 proof revisions stay as recorded |
| Historical Canopy context | Inspected during original planning: revision `8385f2888f60b9203c43b6b3a7e421941b679eac`, core 2.0.8 and SSE 2.2.4. Original asset SHA-256 values: core `22283ef68cb7545914f0a88a1bdedc7256a703d1d580c1d255217d0a50d31313`; SSE `3b5992a541619babefc4c169505af474df5c3039da51e59b96ccf9241ecd61d2`. Historical only, not re-inspected or required as a v4 control. |

## Work and evidence

1. Complete the release manifest: identity and SHA-256 of applicable sources,
   built assets, declarations, notices, docs and tests; resolve source-to-dist
   build transformations and release-tree versus published-package differences.
   Selected release-tree hashes are already in the seed; do not report package
   byte identity until compared. Pin browser/harness inputs for later runs.
2. Reconcile required public behavior and upstream tests in both directions.
   Include HCON/aliases/inheritance; native triggers and full grammar; controls,
   encoding/validation; mutable context and callback receivers; concurrency,
   abort/timeouts; headers/statuses; swaps/morph/preservation; OOB/partials;
   history/boost; initialization, cleanup, scripts and extension API.
3. Map SSE response interception, parser, event/replay/retry, visibility,
   release and cleanup cases to actual core inputs and Arc04 ownership. Mark
   whether observations are mocked, source-only or real browser/network.
   Separate later live inventory, including scope and morph hooks, from the
   core/SSE milestone. Do not turn excluded extension packages into translation
   obligations merely because their tests appear in the release tree.
4. Map the Arc02 and Arc03 evidence and follow-ups to v4 reuse, changed
   expectations, removed or separately extended behavior, or pending proof.
   Include the v2 prompt environment limit and the absent-`hx-params` failure
   in shadow roots. For v4, verify shadow-root form collection through the
   real request context and inspect the optional prompt extension as a
   possible extension-host control. Preserve the compiler, ADT and consl
   obligations with their existing owners.
5. Resolve package/API forms, cold imports, browser extension registration,
   useful declaration generation and tool-policy-compatible test reuse. Frame
   concrete host/compiler questions for Slice02. Existing useful fixtures can
   be adapted; avoid a new harness when the current one suffices.
6. Define the standalone core/SSE consumer example and its exact acceptance
   cells. Cover initialization and opt-in assets, a real request and fragment
   swap, navigation refetch, ordinary error handling, and SSE connection
   cleanup. Provide the corresponding template, header and event inventory to
   Canopy's migration owner.

Canopy work is an Operator-owned external migration. Keep the seed's handoff
available without requiring a live Canopy audit, application edit or adoption
result. Reference the [approved package direction](../../../project07-core-library-research/project-plan.md).

## Artifacts, verification and stop conditions

Use this slice's established `artifacts/` home. The retained research seed
serves the retarget decision and implementation design; the eventual manifest
and matrix serve complete parity reconciliation. Reuse existing records and
upstream paths instead of duplicating payloads. A manifest/matrix may be
combined when traceability stays clear.

An independent reviewer rechecks release identities, inventory population,
ownership and unresolved decisions against the [ledger](ledger.md). Stop a
dependent assignment on conflicting identities, a missing oracle or unresolved
tool/host policy; record the exact owner and re-entry condition. No slice close
is claimed by this update. Runtime probes and source translation need their
own issued scope. Research helper/JSON/validator logic must be surface Lykn;
native CLI is direct invocation only; **no Python execution is authorized**.

## Version history

- 2026-12-15 v1.4 — Retain Arc02/03 v2 evidence and pin v4 proof ownership.
  Add a standalone public consumer example and classify the former prompt
  and parameter-filter obligations against upstream 4.0.2.
- 2026-12-15 v1.1 — Project v1.2 retarget, selected source research and
  release hashes, explicit original-draft supersession, external Canopy transfer
  and separate live inventory (then proposed as Arc07).
- 2026-12-13 v1.0 — Original 2.0.11/SSE 2.2.4/Canopy baseline preparation.
