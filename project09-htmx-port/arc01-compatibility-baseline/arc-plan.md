---
project: project09-htmx-port
status: closed
version: "1.14"
---

# Compatibility baseline

Establish the finite **4.0.2 core/SSE** contract and the real comparison
substrate needed for v4 delivery. Identify the same-release hx-live contract
for later Arc10. The [current project decision](../project-plan.md#decision-authority-and-current-state)
governs scope. Application maintainers own downstream migrations.

## Current state and superseded preparation

Current v4 disposition is the bounded close linked below. Earlier preparation,
open-at-cap and re-entry paragraphs retain their dated historical authority;
they do not override the final iteration07 close or authorize another pass.

This arc is closed at bounded v4 contract and feasibility strength. Its former 2.0.11/SSE 2.2.4 baseline is superseded for
future execution by the Operator's 2026-12-15 decision. Preserve original
prompts and v2 evidence. Arc02's bounded v2 completion is valid history, not
proof of this arc's v4 rows. The prepared Slice01 `cc-prompt.md` is historical
and belongs to the independently closed v2 inventory. The Operator's Autonomous
v4 Slice01 assignment is now independently accepted at static-contract strength
on 2026-12-16, candidate `3cc9f5569aa200d1dbd4f98f5f4f504cbc23f010`.
The completed assignment is
[iteration03](slice01-upstream-contract/cc-prompt-iteration03.md), with
[role/scope preflight](slice01-upstream-contract/slice-plan.md#autonomous-execution-preflight).
The initial authorized endpoint was reached by local Slice01 closure and the reviewed
[prepared Slice02 handoff](slice01-upstream-contract/artifacts/v4-feasibility-handoff.md).
On 2026-12-16 the Operator authorized continuation through the rest of Arc01 in
the same Autonomous Mode/models. Slice01 was separately published at
c00cb84a99b5d433c4bb2d08bf6265320c67737e. Slice02 reached its fifth-refinement
cap with HF02 and independently reproduced HF03 done, HF01/HF04 open.
The [current preflight](slice02-reference-and-feasibility/slice-plan.md#autonomous-execution-preflight)
records actual approved roles and root's exclusive IAB operation. A fresh
[independent arc composition review](artifacts/v4-arc01-composition-crc.md)
accepts HB01 only at static source-accounting strength; HB02/HB03 remain open.
The [open handoff](artifacts/v4-open-arc-handoff.md) states the four remaining
fixture/oracle conditions and a narrow Operator remediation choice or pause.
No v4 arc close is issued. The Operator subsequently selected the four-condition
remediation in [iteration07](slice02-reference-and-feasibility/cc-prompt-iteration07.md),
one explicit post-cap pass with the same roles, scope and affected-only checks.
The original no-post-cap authority state is superseded only by that decision;
no product source or further pass is authorized.
An external Project12 sync replayed earlier planning commits without changing
Project09 bytes, verified at published ace823c7; original identities stay
historical. Later separate synchronization published exact f734cd49/8d46e0ff
by 504a9f93, as qualified in the final CRC addendum. Current iteration07 writes
remain local unless separately synchronized.

The [research seed](slice01-upstream-contract/artifacts/htmx-4.0.2-retarget-research.md)
provides exact-release source findings and selected hashes. It is retained
here because it answers the retarget and compiler/package design questions.
It does not close the complete inventory, source/dist correspondence or real
browser feasibility requirements.

## Slice breakdown

| Slice | Outcome | Required input |
| --- | --- | --- |
| [01 Upstream contract](slice01-upstream-contract/slice-plan.md) | Closed static contract: five independently accepted HC rows plus one no-op; frozen release/matrix, v2 crosswalk and native/package handoff | Exact 4.0.2 tree/package and local compiler source pin; [CRC acceptance](slice01-upstream-contract/crc-verification.md) at3cc9f556 |
| [02 Reference and feasibility proof](slice02-reference-and-feasibility/slice-plan.md) | Closed bounded v4 reference/native/package entrance proof after one explicit07 pass | Accepted S01 pins and actual compiler/HTTP/IAB/package evidence; [v4 close](slice02-reference-and-feasibility/closing-report.md#v4-iteration07-accepted-close) |

The [assessment](slice01-upstream-contract/artifacts/htmx-4.0.2-plan-assessment.md)
narrows the key unknowns to complete input identity, public-oracle coverage,
browser reach, and package and compiler interop. Slice01 freezes the
requirements and proposes the exact probes. Slice02 exercises a representative
set and reports any host/compiler blocker with its affected rows.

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
its distribution build. Map them to public observations where feasible and
retain any irreducible invariant with an explicit owner. Tests that substitute
Fetch inform the contract by source inspection. Boundary evidence comes from
real network, DOM, history and stream observations. Choose the smallest
discriminating set for Slice02 and retain the unexercised rows with their owners.

## Real lib/htmx build and dist gate

Slice02 re-establishes this gate for the selected v4 compiler and package
shape. Pin the clean compiler revision, actual binary identity and tool
versions. Exercise real `lykn build` and `lykn dist` on a bounded source
member at `lib/htmx`. Record actual artifact paths, exports and declarations.
From a fresh consumer, resolve the generated package and its sibling modules
using the intended entrypoints. Keep a staged package present in the no-import,
root-only and root/SSE comparisons. Inspect resolved graphs, retained output
where applicable, and runtime effects. Use an isolated broken sibling or
export as a discriminating resolution check. Extend the live graph only in
Arc10.

Show root ESM can be imported without browser globals, then observe actual
browser activation and the classic global separately. Compare extension load
order and repeated registration on the chosen package forms, including whether
both forms address the same host instance when mixed loading is supported.
Use real staged/browser assets and declaration consumers. A working scratch
import or a manifest spelling alone leaves the corresponding gate open.

The [historical v2 reproduction](slice02-reference-and-feasibility/artifacts/reproduction.md)
is a reusable recipe and records its own distribution limitations. Carry those
limitations forward as questions on the selected compiler and package forms.
Arc05 repeats the gate for the assembled delivery, and Arc10 extends it to live.

## Exit and downstream contract

Compose inventory, reference runs and host/package proof. Resolve supported
delivery forms, useful declarations, browser matrix and test-reuse policy.
Give Arc09 an explicit core contract, Arc04 the hooks and stream contract it
consumes, and Arc10 a bounded live dependency inventory. Do not block a usable
increment on unrelated future extension investigations; unresolved requirements
still block dependent claims and whole-core acceptance.

The [arc ledger](ledger.md) owns completion. Future assignments use surface
Lykn for helper/evidence logic; no Python execution is authorized. This update
issues only the reviewed bounded Slice02 probes; it does not change product source.

## Version history

- 2026-12-16 v1.10 — Reconcile iteration04 after source rejection and a changed
  Stage B freeze. Native HF-02 stays independently accepted; remaining HF/HB
  gates stay open. New immutable batches require independent guard before start.

- 2026-12-16 v1.9 — Slice02 independently accepts the exact four-specimen
  native candidate03 and advances original upstream controls into separate
  Stage B. Final package and arc composition remain open; no inherited close.

- 2026-12-16 v1.8 — Issue Slice02 under new rest-of-Arc01 Autonomous authority,
  with distinct Luna/high CC/CRC and root IAB owner. Preserve four HF and three
  HB open gates; stop after reviewed arc closure, before Arc09.

- 2026-12-16 v1.7 — Slice01 closes its static inventory/handoff after fresh
  CRC acceptance of3cc9f556. Eight runtime skips, explicit release/interop
  oracles and isolated consumer layout are now accounted for; no roadmap or
  acceptance reduction. Slice02 is prepared, not issued; arc proof stays open.

- 2026-12-15 v1.6 — Start the Operator-authorized v4 Slice01 contract freeze,
  retain all v2 evidence and stop at the independently reviewed Slice02
  handoff without running feasibility probes.

- 2026-12-15 v1.5 — Arc01 Slice01 assessment distinguishes the verified
  registry spot check from the complete manifest, restores the explicit real
  build/dist gate, and defines the inventory-to-native-proof handoff.

- 2026-12-15 v1.4 — Reconcile the retarget with the local v2 acceptance history.
  Use Arc09 for v4 core and Arc10 for live, and define the standalone browser
  fixture as the entry point for community-ready evidence. Full v4 gates
  remain open.
- 2026-12-15 v1.1 — Apply project v1.2 Operator retarget: replace v2/EventSource
  preparation with 4.0.2 Fetch/context/stream proof, identify later live hooks,
  preserve original prompts and history, and use independent acceptance controls.
- 2026-12-13 v1.0 — Original v2 core/SSE inventory and reference-proof plan.

## v4 composition boundary clarification

The [CDC scope decision](artifacts/v4-composition-scope.md) distinguishes the
actual same-origin service per isolated probe from an unexecuted combined
router, and records a dated local compiler tracking-ref observation without
rewriting Slice01 history. Independent CRC must disposition this boundary with
final native/package evidence. It does not close any HB row.

- 2026-12-16 v1.12 — Record independent HF03 and separate HB01 acceptance at
  their exact strengths, retain HF01/HF04/HB02/HB03 open at the cap, and issue
  a concrete reviewed open handoff rather than a false closure.

- 2026-12-16 v1.13 — Slice02 received explicit Operator authority for its four
  recorded fixture conditions in one post-cap iteration07. Preserve the old cap,
  unchanged acceptance and open HB rows until affected independent review passes.

## V4 iteration07 close

The explicitly authorized one-pass repair met the four handoff conditions.
All4 S02 HF rows and all3 HB rows are independently accepted; the final union
has32inputs/28Lykn,33build and63dist files. The
[v4 close](closing-report.md#v4-iteration07-bounded-close),
[fresh Arc CRC](artifacts/v4-iteration07-arc-crc.md),
[CDC gate](cdc-verification.md#v4-iteration07-design-and-composition-acceptance)
and [retrospective](cdc-retrospective.md#v4-iteration07-closure-synthesis)
cover that same candidate. Final committed-tree review is a distinct retained
signoff before handback. Older open/cap states above remain dated provenance.
The bounded capability is delivered; full core Arc09, SSE Arc04, delivery Arc05,
live Arc10, docs/book and human/project gates retain their owners. Stop here;
no next arc, tracked product source integration, push or publication by this task.

- 2026-12-16 v1.14 — Slice02's four-condition post-cap07 pass closes the
  bounded v4 entrance proof; fresh CRC and CDC independently verify Arc01
  composition. Preserve the single exception and all prior cap/failure history.
