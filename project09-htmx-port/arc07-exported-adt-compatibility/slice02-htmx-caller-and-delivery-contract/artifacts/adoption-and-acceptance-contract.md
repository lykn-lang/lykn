# Slice02 adoption and acceptance contract

**CDC readiness reconciliation, 2026-12-14:** the independent
[readiness assessment](../cdc-verification.md) reconciles HC-01/02 only.
The [ledger](../ledger.md) now records those two rows done; the CC handoff
strength labels below preserve the earlier pending-assessment state.
HC-03..05 remain open and the slice is dependency-blocked, not accepted or no-op.

## Current decision and authority

The actual approved Arc02 response caller is still absent from the bounded
planning/source inventory. No product ADT adoption and no product no-op is
selected. This document freezes a source-grounded upstream reference and
re-entry contract only; it does not approve a new Arc02 design, candidate,
branch or product implementation.

Local evidence checked only these populations: the canonical Project09
planning directory kickoff snapshot (Arc01 and Arc07 only; Arc08 was added
later, as recorded in reproduction.md), current local branch names matching
`*htmx*` or `*arc02*` (none), and the exact `lib/htmx` tree path on the
three existing release worktrees (no paths at the observed commits). Root’s
separate filtered remote branch observation found no htmx/Arc02 product branch.
These bounded checks do not establish a product no-op or prove work is absent
outside those locations. Re-entry requires an approved actual Arc02 caller
source branch/worktree and immutable commit, response owner, and intended
path/API contract. CDC assesses that actual path and records the
evidence-backed adoption or justified no-op under existing Arc07 authorization.
Operator approval is needed if the result widens product scope or materially
changes architecture/acceptance; routine owner-local boundary choices do not
add a new approval gate.

## Pinned public behavior to preserve

Source identity: htmx core 2.0.11, immutable upstream commit
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. The served runtime is the pinned
`dist/htmx.min.js`, SHA-256
`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`. Source
and contract witnesses are recorded in [the Arc01 manifest](../../../arc01-compatibility-baseline/slice01-upstream-contract/artifacts/manifest.md).
The selected source was loaded by immutable `git show <pin>:<path>` because the
local checkout contains unrelated sparse/deleted paths; it was not treated as
a clean full checkout.

`makeEvent` creates bubbling, cancelable, composed `CustomEvent`s carrying the
detail object passed to it. `triggerEvent` resolves the event target and writes
`detail.elt` and dispatches the event. The alternate kebab dispatch and
extension `onEvent` calls are evaluated only while the accumulated result
remains true; cancellation short-circuits those later calls. Callback mutations
therefore remain observable after
`triggerEvent` returns. The documented
[`htmx:beforeSwap` documentation](https://github.com/bigskysoftware/htmx/blob/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1/www/content/events.md#L128-L150) describes the
public mutable detail fields: `shouldSwap`, `serverResponse`, `isError`,
`ignoreTitle`, `selectOverride`, `swapOverride`, and `target`, plus the request
information represented by `HtmxBeforeSwapDetails` in the pinned declaration.
Keep its shape, live references and callback/extension order. Do not freeze,
clone or replace that public surface with a Lykn ADT.

In pinned `handleAjaxResponse`, `beforeOnLoad` runs before the response
handling path. The normal response path builds the beforeSwap detail and calls
`triggerEvent`. If cancellation makes that call return false, the function
returns immediately: it does not reread mutated fields and does not set
`responseInfo.failed` / `.successful`. When not canceled, htmx reads back the
final `target`, `serverResponse`, error/title/select/swap fields, updates the
request details, and follows the final `shouldSwap` decision. If swapping, it
applies extension `transformResponse`, resolves selection/swap overrides and
calls the ordinary swap function. With zero swap/settle delays, that function
performs the selected DOM update and fires `afterSwap` then `afterSettle`
before returning. `xhr.onload` then emits `afterRequest` followed by
`afterOnLoad` and completes its request path. These source rules explain the
tested result; do not generalize the resulting event order beyond this exact
path and delay configuration.

A future candidate value, if the real caller justifies one, stays owner-local.
Derive it only after every mutable beforeSwap callback/extension has run and
cancellation is known; derive it from the final detail fields, not a pre-callback
snapshot. Ordinary functions remain the cross-module API. A boolean may suffice
for a single swap/no-swap outcome; an ADT is not justified merely by this
reference fixture. The actual caller and its decisions, not this helper, decide
whether a richer local result is useful.

## Frozen upstream-only fixture protocol

`fixtures/reference-server.lykn` and `fixtures/reference-observer.lykn` are the
Lykn-authored reference fixture. The real HTTP server serves the pinned minified
core, compiled observer JS, two separate fresh pages, the same original GET
fragment per case, and per-case request counts. The button is outside
`#swap-target`; both pages use `hx-target="#swap-target"`,
`hx-select="#fragment-selected"`, and
`hx-swap="innerHTML swap:0ms settle:0ms"`. The initial target is
`initial-target`; its sibling is `sibling-untouched`. The HTTP 200 body contains
`original-selected-v1` and a decoy.

- **Positive:** a normal body bubbling `htmx:beforeSwap` listener mutates only
  `detail.serverResponse` to a distinct selected marker plus a decoy. The
  observer records event details before mutation, before/after marker presence,
  target/status/shouldSwap/defaultPrevented, initial/final DOM, selection/decoy
  counts, request count and the actual ordered canonical trace. It captures a
  final JSON projection after terminal `afterOnLoad` and a 150 ms quiet window.
- **Canceled:** on a fresh page with the same markup and HTTP response, the
  listener calls `preventDefault()` and does not mutate the response. The
  observer records `defaultPrevented`; the request still completes. The target
  and sibling must stay unchanged, with no selected fragment, decoy,
  `afterSwap`, or `afterSettle` through the same bounded quiet window. Do not
  assume success/failure detail flags after cancellation.

The upstream unit tests for updated targets and swap overrides use simulated
XHR. They support static understanding only and were not executed as evidence.

The observer records only the listed relevant canonical lifecycle events; its
trace is not a complete log of every htmx event emitted. This limits the oracle
to the selected response/callback/swap/terminal sequence.

## Observed reference outcomes

The actual root-owned in-app browser replay on 2026-12-14 used fresh tabs 5 and
6, one native click per page, and reached the observer's Complete state. Full
projections, source/runtime provenance and the separate failed attempt are in
[the reproduction record](reproduction.md#clean-root-owned-in-app-browser-observation).
The clean run observed:

| Case | BeforeSwap | Final target / sibling | Selected / decoys | Request count | Actual canonical trace |
|---|---|---|---:|---:|---|
| Positive mutation | status 200, `shouldSwap=true`, `defaultPrevented=false`; original marker true before callback, mutated marker true and original false after | `mutated-selected-v1` / `sibling-untouched` | 1 / 0 | 1 | `beforeOnLoad → beforeSwap → afterSwap → afterSettle → afterRequest → afterOnLoad` |
| Canceled | status 200, `shouldSwap=true`, `defaultPrevented=true`; original marker true before and after callback, mutated false | `initial-target` / `sibling-untouched` | 0 / 0 | 1 | `beforeOnLoad → beforeSwap → afterRequest → afterOnLoad` |

For the canceled observation, the last two events omit `successful` and `failed`;
those unknown/absent payload values remain absent in the evidence. The positive
case includes `successful=true` and `failed=false` after swap/settle. Each trace
is evidence for its one actual case, not a universal ordering rule. The 150 ms
window is a fixture observation bound, not a timing guarantee for other
browsers or paths.

Attempt01 is separately preserved: the first positive browser click observed
HTTP 500 because both server fragment blocks evaluated a Response without
returning it. It is fixture-authoring failure, not htmx behavior or cancellation
evidence. Iteration02 added explicit Response returns, and both direct warm-up
GETs then returned the expected 200 HTML. Warm-up counters were discarded by
stopping that process; the clean browser run started with `{positive:0,
cancelled:0}` and ended at `{positive:1,cancelled:1}`. Do not combine traces or
counters across attempts.

## Evidence strength and held acceptance

**HC-01 — open, CC-attested bounded readiness:** pinned input identities,
accepted Slice01 toolchain, current planning-directory entries, local branch
filter and exact release trees are recorded in [reproduction.md](reproduction.md).
Root's separate filtered remote result is attributed there. None of those
populations proves a product no-op.

**HC-02 — open pending independent reconciliation, with CC and root observations:**
source-only behavior is tied to the pinned upstream code/docs/type declaration;
the two actual reference cases used real upstream minified bytes, real HTTP,
compiler-generated observer JS, and root's in-app browser. HTTP-served core and
observer bytes hash-match their pinned/generated sources. A distinct fresh
reviewer still must verify this artifact, the Lykn compile, real substrate and
claimed served identities. This is readiness evidence, not product parity.

**HC-03 remains held:** needs the approved actual Arc02 caller source
branch/worktree and immutable commit, response owner, and intended path/API
contract. CDC assesses the evidence-backed adoption or justified no-op within
existing Arc07 authorization. Escalate to the Operator only for widened product
scope or a material architecture/acceptance change; do not invent a new approval
gate for the routine boundary choice. Until the source/path exists, neither
adoption nor product no-op is established.

**HC-04 remains held:** after HC-03 establishes the actual path, run paired
positive/canceled candidate browser cases against this frozen reference; build
and stage the actual candidate through its normal package path; run fresh root
and SSE consumers; verify root/SSE exports and core-only graph exclusion of SSE;
record exact candidate/compiler/runtime artifact identities. The existing
Slice01 package witness does not satisfy this row.

**HC-05 remains open:** requires the full row-by-row slice and arc composition
handoff, scope-diff/discrepancy ownership, Arc05 delivery and the assigned
independent/CDC close work. A readiness reviewer does not close this slice or
Arc07. Product rows and their owner/re-entry condition remain explicit until
the real Arc02 input is supplied.

## Cancellation and callback no-swap are distinct

A future local `Swap`/`NoSwap` value must not collapse two source paths into a
shared flag-update flow. If `beforeSwap` is canceled, `triggerEvent` returns
false and `handleAjaxResponse` exits before it rereads final detail fields or
assigns `responseInfo.failed` / `.successful`; the clean canceled receipt
therefore omits those later flags. If callbacks are accepted but leave or set
`shouldSwap` to false, `triggerEvent` returns true, htmx rereads the final
mutable detail and assigns the response outcome flags, then skips only the swap
branch (and may still emit a response error according to final `isError`).
Keep those control-flow outcomes distinct in any eventual owner-local
representation and in the future candidate acceptance cases. This is a
source-preservation constraint, not a choice to adopt an ADT or a claim that
Arc02 needs one.
