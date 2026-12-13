---
project: project09-htmx-port
arc: arc01-compatibility-baseline
status: closed
version: "1.2"
depends-on: []
---

# Upstream contract

Prepare the contract for the full port by mapping pinned upstream inputs to
public behaviors, evidence and the proposed owning arc. This scope produces a
reviewable baseline before any source translation. The deliverable is an
auditable inventory of the selected core and SSE source, published files and
behavior, with the existing Canopy build as a specific compatibility consumer.

## Inputs already identified

| Input | Pin and evidence |
| --- | --- |
| Upstream core | [htmx v2.0.11](https://github.com/bigskysoftware/htmx/releases/tag/v2.0.11), [commit fa978b24e75fb03c137bf2cdae4fef0e711cf8a1](https://github.com/bigskysoftware/htmx/commit/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1). Start with its source, release docs, test entrypoints, dist assets, declarations and notice. |
| Upstream SSE | Official `htmx-ext-sse@2.2.4`, [registry metadata](https://registry.npmjs.org/htmx-ext-sse/2.2.4). Resolve the exact source, dist and notice from release evidence. Verify the link between the package bytes and Canopy's copy. |
| Exact Canopy control | Canopy checkout `sse+htmx/finx-api-explorer` observed at `8385f2888f60b9203c43b6b3a7e421941b679eac`. Core 2.0.8 `services/canopy-web/static/htmx.min.js` SHA-256 `22283ef68cb7545914f0a88a1bdedc7256a703d1d580c1d255217d0a50d31313`. SSE `services/canopy-web/static/sse.js` SHA-256 `3b5992a541619babefc4c169505af474df5c3039da51e59b96ccf9241ecd61d2`. Both hashes reproduced while planning. |
| Lykn source inspected during planning | Existing `release/0.6.x` worktree at `2d0470ea3ecddfe63bad77eeb062815021bf7314`. Re-pin at execution. This inspection neither selects the eventual release branch nor counts as a compiler feasibility run. |

## Work and evidence

1. Capture version, URL, identity and SHA-256 for sources, test corpus, docs,
   declarations, shipped forms and notices. Resolve any source-to-package gap
   before treating the artifact as the version oracle. Preserve both Canopy
   controls if the active feature branch advances.
2. Inventory all documented interfaces and source-visible exported behavior.
   Map behavior rows to upstream cases or name the missing oracle. Reconcile
   the test inventory in both directions, including skips, unsupported
   contexts and version-specific cases. Include selectors and inheritance,
   trigger modifiers, encoding, concurrency, status routing, headers,
   out-of-band swaps, partials, lifecycle cancellation, history, configuration
   and extension notifications. Record delivery form and startup semantics.
3. Inventory Canopy's actual attributes, HTMX headers, event handlers and
   stream lifecycle hooks. List witnessed v2 patch differences separately from
   translation gaps. Carry the Canopy profile for dynamic evaluation, request
   origin, script and private history behavior into the real comparison.
4. Identify required host and compiler features, selectable package shapes and
   unresolved license, artifact and harness decisions. Use existing Lykn
   tooling policy and the [approved package direction](../../../project07-core-library-research/project-plan.md).
   Record which facts came from reading versus execution. Route unresolved
   compiler behavior to Slice02 for an explicit proof.

Use `artifacts/` under this slice for a source manifest, parity matrix and
decision readback. An independent reviewer rechecks the pins and verifies that
the matrix, test population, public boundary and held decisions agree. The
[ledger](ledger.md) defines the exit. Browser or compiler feasibility execution
belongs to Slice02.

## Started on 2026-12-13

The Operator opened the read-only inventory and parallel maintenance
preparation. The first source receipt and surface map are recorded in
[the upstream inventory](artifacts/upstream-inventory.md). The coordinator
captured the pinned sources, distribution checksums and test-file counts.
The full case mapping remains active. Slice02 owns the
[real package gate](../arc-plan.md#real-libhtmx-build-and-dist-gate).

## v1.2 verified inventory

Independent static review accepted the exact pin and complete source inventory.
The four HC rows are closed. [Close and handoff](closing-report.md)
