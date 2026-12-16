---
project: project09-htmx-port
status: preparation
version: "1.4"
---

# Compatibility baseline

Establish the finite **4.0.2 core/SSE** contract and the real comparison
substrate needed for v4 delivery. Identify the same-release hx-live contract
for later Arc10. The [current project decision](../project-plan.md#decision-authority-and-current-state)
governs scope. Application maintainers own downstream migrations.

## Current state and superseded preparation

This arc remains open. Its former 2.0.11/SSE 2.2.4 baseline is superseded for
future execution by the Operator's 2026-12-15 decision. Preserve original
prompts and v2 evidence. Arc02's bounded v2 completion is valid history, not
proof of this arc's v4 rows. The prepared Slice01 `cc-prompt.md` is historical
and not the current execution assignment; a new prompt is required before CC
starts under the revised contract.

The [research seed](slice01-upstream-contract/artifacts/htmx-4.0.2-retarget-research.md)
provides exact-release source findings and selected hashes. It is retained
here because it answers the retarget and compiler/package design questions.
It does not close the complete inventory, source/dist correspondence or real
browser feasibility requirements.

## Slice breakdown

| Slice | Outcome | Required input |
| --- | --- | --- |
| [01 Upstream contract](slice01-upstream-contract/slice-plan.md) | Frozen core/SSE release and test/distribution matrix, live inventory, and decisions on v2 reuse, host APIs and package delivery | Exact 4.0.2 tree, research seed, current Lykn source and Arc02/03 records |
| 02 Reference and feasibility proof | Actual upstream v4 reference plus bounded surface-Lykn Fetch/context/stream/registration/package specimens | Accepted relevant Slice01 rows; explicit runtime probe scope and allowed harness recipe |

For Slice02, prove an ordinary same-origin native request, mutable v4 request
context, cancellation and DOM swap using real HTTP/browser APIs. Then prove a
POST streaming response and a persistent GET connection, including cleanup and
the request-release boundary. These are bounded entrance proofs, not a second
implementation or a claim of complete core/SSE parity.

Run the same frozen upstream core and same-release SSE assets through a
small application fixture any Lykn user can reproduce. Observe cancellation,
HTTP error swaps and full-resource history refetch on real requests. Keep SSE
coverage for named events, unnamed swaps, reconnect and cursor handling.
Use in-app as the first browser surface and record which requirements the
actual surface can exercise. Map any unsupported in-scope host behavior to
an explicit verification decision before claiming it.

Exercise compiler support for async functions/generators and stream decoding,
live host references, Promise finalization, bound callbacks and extension
registration. Inspect actual ESM/classic output and selective imports. Resolve
cold ESM import and browser-global registration together: importing source in
Deno is not the browser initialization proof. A failure produces a precise
compiler/package finding with owner and re-entry condition.

Use the same frozen upstream assets and fixtures on the agreed browser matrix.
The exact release's source-level unit tests expose internal methods hidden by
its distribution build; decide a public-equivalent mapping rather than require
the Lykn runtime to publish those private test seams. Existing fetch-mocked
tests remain useful algorithmic oracles; real network/DOM/history/stream
observations must substantiate their respective boundary claims.

## Exit and downstream contract

Compose inventory, reference runs and host/package proof. Resolve supported
delivery forms, useful declarations, browser matrix and test-reuse policy.
Give Arc09 an explicit core contract, Arc04 the hooks and stream contract it
consumes, and Arc10 a bounded live dependency inventory. Do not block a usable
increment on unrelated future extension investigations; unresolved requirements
still block dependent claims and whole-core acceptance.

The [arc ledger](ledger.md) owns completion. Future assignments use surface
Lykn for helper/evidence logic; no Python execution is authorized. This update
does not issue runtime probes or change product source.

## Version history

- 2026-12-15 v1.4 — Reconcile the retarget with the local v2 acceptance history.
  Use Arc09 for v4 core and Arc10 for live, and define the standalone browser
  fixture as the entry point for community-ready evidence. Full v4 gates
  remain open.
- 2026-12-15 v1.1 — Apply project v1.2 Operator retarget: replace v2/EventSource
  preparation with 4.0.2 Fetch/context/stream proof, identify later live hooks,
  preserve original prompts and history, and use independent acceptance controls.
- 2026-12-13 v1.0 — Original v2 core/SSE inventory and reference-proof plan.
