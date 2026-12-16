---
project: project09-htmx-port
arc: arc07-exported-adt-compatibility
slice: slice02-htmx-caller-and-delivery-contract
status: blocked
version: "1.1"
---

# htmx caller and delivery contract

Choose the verified owner-local ADT boundary for one approved Arc02 response
path, or justify a product no-op from that actual design. Reproduce its
observable behavior and package delivery. This slice is opened; its product
prerequisite is currently absent, so the present assignment advances only
readiness and the upstream oracle. Absence is not a product no-op.

## Authority, ownership and current inputs

On 2026-12-13 the Operator explicitly requested: “Let’s kick off Arc07 Slice
02 in the same Autonomous Mode with Sol 6.1/high and Luna 6/high.” CDC remains
Sol 6.1/high. CC and a distinct fresh independent reviewer are OpenAI Luna
6/high. CC is `/root/slice01_cdc/slice02_cc`; fresh independent reviewer is
`/root/slice01_cdc/slice02_review`. The reviewer first checks stable upstream
contracts and dependency evidence while CC owns the mutable artifact sources;
it waits for explicit freeze before traversing those sources and uses separate
scratch outputs. This separation targets mutation/cancellation/order errors
before the oracle is treated as frozen. Local scoped
planning commits are authorized; no merge, push, publication, release or
separate Arc02 product implementation is authorized. Endpoint: Slice02 only.

On 2026-12-14 root clarified the existing authority: once an approved actual
Arc02 caller branch/commit/path is available, the routine evidence-backed
ADT-versus-boolean/adoption decision may be made and recorded within the
approved Arc07 scope. It does not require a new mandatory Operator approval.
Newly widened Arc02 product scope or material architecture/acceptance changes
still require their existing approval. Earlier issued prompt/readback wording
that appeared to demand a new approval for every routine adoption decision
does not add such a gate. No actual caller is available in this assignment.

Canonical planning is `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
`planning`, starting this slice at `f0729b9a2fb6395a34e6a0d185b2416f132753ad`.
Unrelated Project08 changes are protected. CDC owns parent plans, ledger/status
and all Git/index changes. CC owns only this slice's `artifacts/` while working;
the fresh reviewer owns its actual readiness assessment record
`cdc-verification.md`, explicitly not whole-slice acceptance. Each uses separate
scratch `target/` outputs. No source-authoring worktree is commissioned while
there is no actual product caller. Revalidate ownership after each handoff.

The accepted [Slice01](../slice01-compiler-and-package-witness/cdc-verification.md)
proved same-module #9, native/public owner routes, real fixture build/dist,
fresh root/SSE consumers and ESM/classic delivery on exact
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`. Its CLI and Deno bytes can be
retained with identity checks for the reference-only helper compilation. This
is not a rebuild on kickoff release `0ad98903`, a test-only child of that pin.
Build declarations are substantive; staged declarations are forwarding shims.
A typed staged consumer, imported ADT matching and actual port parity remain
unproven.

Root's current repository/remote preflight found only Arc01 and Arc07 planning,
no Arc02 directory or approved response-path source, no `lib/htmx` source
history and no htmx task branch. GitHub release/0.6.x is `0ad98903`; the filtered
remote branches contain no htmx/Arc02 product branch. These are bounded current
repository observations, not proof that no work can exist anywhere. The actual
Arc02 source home, immutable commit, response owner and approved intended path
are required before product adoption. Its owner and the Operator supply that
input; CDC then records the choice before resuming product work.

During the readiness run, the fresh reviewer observed the release worktree at
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`, with no `lib/` entry in its root
tree. This later concurrent movement is distinct from root's earlier kickoff
observation. The reference helpers retain the accepted `72c7e3e5` CLI; no claim
of rebuilding or validating the later compiler is made. Any actual product
compiler selection must be pinned and its affected gates replayed at re-entry.

## Present useful increment

Retain Arc01's core 2.0.11 pin
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` and its real positive GET/selection
receipt. Its existing browser receipt does not cover beforeSwap mutation or
cancellation. Complete one bounded upstream-only oracle with two fresh pages
using the actual pinned minified core and real HTTP. Author observer/server
logic in Lykn and put compiled output only in scratch `target/`.

The positive case uses GET 200, an unchanged sibling, `hx-select` for one marked
fragment, an explicit innerHTML swap with zero swap/settle delays, and a normal
bubbling `htmx:beforeSwap` listener that mutates only `detail.serverResponse`
to a distinct selected-fragment marker. The canceled case uses a fresh page
and calls `preventDefault()` in that event. Observe selected DOM/decoy exclusion,
request count, relevant event details, actual event order and settlement.
After terminal request events, retain a 150ms quiet window before the final
snapshot; cancellation requires unchanged target and no afterSwap/afterSettle.
The window is a bounded fixture observation, not a universal timing guarantee.

Freeze exact observed traces from these two selected cases. Source-derived
expectations remain labelled until real observation. Do not assert a universal
event order or assume canceled response success/failure flags. Record unknown
or absent payload values honestly. Existing upstream unit tests use simulated
XHR; read them for intent only, do not execute them as acceptable evidence.

The candidate boundary remains a recommendation: if the real Arc02 design
benefits from a typed swap/no-swap result, derive that owner-local value only
after cancellation and mutable beforeSwap callbacks finish, using their final
fields. Keep public event details ordinary mutable objects and expose ordinary
operations across modules. A boolean/ordinary function may be sufficient; the
current missing caller does not choose either adoption or no-op. Do not author
product ADTs or invent a candidate to obtain a comparison.

## Artifacts, proof and held work

`artifacts/` serves the concrete readiness handoff: one source-grounded decision
and future paired acceptance contract, the actual Lykn reference observer/server
sources, and one reproduction record with intake/commands/exits/observations.
Reference the existing Arc01 inventory and Slice01 proof instead of duplicating
them. Root owns in-app browser interaction and supplies actual UI/served-byte
receipts. The fresh reviewer inspects actual sources and independently checks
the helper build, real substrate and claimed identities; root may supply a
second real UI replay if necessary. No mocks, fake service, fake CLI or second
implementation of htmx is evidence.

Product criteria remain open: adoption/no-op decision, paired candidate browser
parity, actual candidate build/dist and root/SSE graphs, and Arc07 composition.
Re-entry requires an approved Arc02 source branch/worktree+commit and response
owner, its intended path/API contract, and an explicit adoption decision. If
that input is unavailable after the bounded readiness work, record this slice
blocked, with the dependency owner and re-entry condition; do not close or
silently defer its product rows. No closing report/retrospective is created
before there is a slice to close.

## Applied guidance and author readiness

Arc01's pinned source `handleAjaxResponse`, `triggerEvent`, `xhr.onload` and
swap settlement code govern callback mutation/cancellation order. Testing's
Proportionate Proof and Real Substrate rules select two actual upstream cases,
not a new test framework or the simulated-XHR test suite. The generic JS
argument-mutation/copy advice yields here to htmx's explicit observable mutable
event contract; do not freeze, clone or replace that public surface with an ADT.
Lykn helpers use typed surface forms and expression `?`/`cond` appropriately.
Framework evidence strength keeps source-derived, CC-attested and independently
observed evidence separate. The source-grounded route is executable with the
pinned real core, accepted CLI and real Deno; no product design choice is
silently delegated. The held Arc02 input is explicit rather than guessed.

## Assignment history

- 2026-12-13: `cc-prompt.md`, initial reference/readiness assignment, superseded
  as current assignment by iteration01 and retained as binding scope.
  Product work held on the missing Arc02 input; five corrective iterations max.
- 2026-12-13: `cc-prompt-iteration01.md`, superseded as current assignment.
  Correct categorical sandbox
  blocking without an actual escalation attempt, distinguish explicit model
  dispatch from unavailable self-report, and recover inaccurately claimed
  AGENTS coverage. Original scope unchanged.
- 2026-12-13: `cc-prompt-iteration02.md`, completed reference/readiness
  refinement of iteration01,
  which is now superseded as current assignment. Root's actual positive
  browser run exposed HTTP 500 from unreturned fragment Responses. Preserve
  that failed run, repair Lykn returns and prove both real endpoints before
  restarting fresh counters for the two browser cases. Current assignment is
  iteration02; product scope and dependency are unchanged.

## Readiness result and actual blocker — 2026-12-14

The fresh Luna reviewer independently reconciled HC-01 and HC-02 in
[cdc-verification.md](cdc-verification.md). The two real upstream cases are
frozen in [the adoption/acceptance contract](artifacts/adoption-and-acceptance-contract.md)
and [reproduction record](artifacts/reproduction.md). Positive mutation swapped
the selected changed fragment and emitted swap/settle events; cancellation
kept the initial DOM and emitted no swap/settle through the 150 ms fixture
window. Each clean case made one request. Independent helper compilation
matched the actually served observer/server identities; root witnessed the
actual in-app results and independently hashed served core/observer bytes.
The failed HTTP 500 attempt, direct warm-ups and clean restart remain distinct.
The temporary server is stopped; no generated output was removed.

HC-03, HC-04 and HC-05 remain **open**. There is still no approved actual Arc02
response caller to assess or compare. The precise next input is its source
branch/worktree and immutable commit, response-owner path/ownership and the
intended request/response API. The Arc02 owner/Operator supplies that actual
work input; CDC then records the evidence-backed in-scope adoption or justified
no-op, without adding a new approval gate for the routine choice. Newly widened
Arc02 scope or material architecture/acceptance changes retain their approval
requirements. Once a product compiler pin is selected, replay affected
semantic/package/browser gates rather than silently inheriting the helper pin.

This slice is dependency-blocked, not closed, deferred or no-op. No separate
Arc02 implementation, product ADT, package candidate, paired product parity or
arc composition was invented. Do not repeat readiness collection while the
input is unchanged. No closing report or closing retrospective is due yet;
HC-05 preserves those obligations for actual slice closure. Routine preflight
and fixture failures, including the actual browser failure, are retained in
the reproduction record and preserved prompts. No source compiler/test files
changed and no broad `make check` was claimed.

## Version history

- 2026-12-13 v1.0 — Open the Operator-authorized Slice02 and bounded upstream
  oracle while retaining the actual Arc02 dependency and both model roles.
- 2026-12-14 v1.1 — Independently reconcile the readiness/reference portion;
  mark HC-01/02 done and retain HC-03..05 open on the missing approved caller.
  Preserve failed/clean runs, later release/planning observations and the
  routine-adoption authority clarification. Stop at the real dependency.
