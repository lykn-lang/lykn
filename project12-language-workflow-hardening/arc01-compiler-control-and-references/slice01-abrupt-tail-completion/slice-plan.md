# S01 — Abrupt tail completion

Status: closed10/10 including amended remote delivery; version1.3;
2026-12-16. Owner: Project12 Arc01. Original delivery:
independently reviewed local source/Book candidate commits, with integration
reserved to Duncan at issuance. The later explicit Operator amendment selected
release/0.6.x and Book main; its completed delivery is recorded below and in CDC
verification, without rewriting the original local checkpoint.

## Goal and scope

An ordinary typed function may finish by throwing its original Error; a value
match with a throwing fallback must compile and run both the selected successful
arm and selected abrupt arm. Return type and postcondition checks observe actual
normal returns, after existing finalizers, without replacing a thrown Error or
executing postconditions on a throw. Checked and stripped builds preserve source
effects, order, lexical scope and identity. See [ledger](ledger.md), eight rows.

Bounded ownership is D-2609-JSCF/DX04 plus the retained 2026-12-15 value-match
fallback. Wider constructor/control specimens remain Project07; try guard role
repair is S02 and member-use diagnostics S03. No new ADT/reader semantics,
dependency/config/stager fix, application/renderer or Chapter39 work. Preserve
accepted tail-try, anonymous-body, checked-exit, hygiene and genuine consumed
no-else rejection contracts.

Source `/private/tmp/lykn-p12-a01-source`, `codex/p12-a01-source`, baseline
`c12e0da7373079be16b7f06a6cf45687a486242c`; Book
`/private/tmp/lykn-p12-a01-book`, `codex/p12-a01-book`, baseline
`28d1e050a36a82c6ee5f4fc3f08737a522fae30d`. Both were created clean from
verified homes. CC is exclusive mutation/index owner while implementing;
CDC independently reviews after explicit handoff. Only CC may author the
source/Book repair; CDC does not self-accept repairs. Models/settings and
Arc01-only authority are in the [arc preflight](../arc-plan.md#execution-authority-and-current-preflight).

## Source-grounded design and readiness

CDC inspected native `emitter/forms.rs` direct-tail adapter (2613–2869),
`has_tail_try`/TailNormal (4841 onward), checked-exit capture (5100–5210),
single-clause wrapping (5361–5566), and multi-clause wrapping (5635–5760).
Typed/postcondition ordinary tails currently feed a statement to a `const`
initializer; stripped typed tails can feed `throw` to `return`. Existing
direct-tail emission already distinguishes value/statement/control transfer;
the checked exit adapter observes surviving returns after finalizers.

CDC inspected public `classifier.js` `mayHaveTailTry`, `deferredExitSpec`,
`buildSingleClauseFunc` and multi-clause hooks, plus `expander-core.js`
`expandDeferredExitBody`, `exitShape` and `captureExit`. The ordinary checked
adapter's `!affected` branch still captures a direct transfer as a value.
Affected detection therefore needs to recognize abrupt result tails and avoid
that fallback, as well as deferring their syntax at classification.
Use these existing adapters with a precise result-tail predicate; retain
NoValue diagnostics. Do not execute source macros during syntax detection or
search nested callables/call arguments. This is a recommended mechanism, not a
new public API; contract-preserving alternatives need justification on return.

The source-grounded full implementation recipe and test oracles are in
[the initial prompt](cc-prompt.md#implementation-recipe). It includes native,
public, browser, public JSON and embedded delivery paths, an independently
observable runtime fixture and explicit preservation controls. Build outputs
are ignored `target/`; no generated JS/maps may be edited.

CDC fully inspected the five planned Book pages at28d1e050, Book AGENTS,
Makefile and book.toml. All five pages need a bounded correction/lesson:
functions, normal-return-only contracts, stripped throws, exception completion
and compiler phase description. Preserve existing useful examples and navigation.
Use `lisp` fences, small complete examples, explicit failure/runtime controls,
candidate-local `lykn test --docs` and normal HTML/EPUB build/render review.

Applied guidance: Rust anti-pattern AP-02 (borrowed AST slices), AP-06
(private invariants), AP-05 CONSIDER (explicit multi-arm completion match is
appropriate); JS Error Handling ID-01/04 (preserve actual Error, do not wrap it),
Deno Testing ID-01/03/04 (real asynchronous executions, restricted permissions,
await results); testing Proportionate Proof and observation-population rules
(reuse real routes and report nonzero denominators); work-verification
independence (CC attestation is proposed-done). Repository philosophy overrides
generic skill runtime/config defaults. No new abstraction/dependency is needed.

Author readiness: source-grounded, design-complete for this bounded contract,
guideline-applied, executable and reviewable; test oracles/negative controls,
paired Book ownership, delivery state and constraints are resolved in the
prompt. No unsettled public API or semantics is delegated. Infrastructure
availability remains an execution prerequisite, not an accepted limitation:
mdbook-epub absent from initial PATH; Deno exists at the pinned temporary path;
existing shared Deno cache has npm/remote entries but availability must be tested.
No additional investigation tranche is commissioned.

## Verification and artifacts

S01-01–08 in the ledger are the complete exit contract. Run focused real runtime
routes and ordinary checks, then `make check` (includes docs), citation and
affected package/delivery gates. Record all failures, warnings, selected counts,
exact commands and revisions. Independent CDC reproduction plus source/prose/
render review is required before any row is accepted. No gate bypass/automatic
snapshot acceptance. Stop affected work for scope/semantic ambiguity or missing
required prerequisites; report concrete evidence and next-action owner.

`artifacts/cc-evidence.md` is the allowed intake/command/evidence log; it serves
reproducibility and per-row review without a file per command. Significant
long outputs may be retained under ignored source `target/p12-a01/` with salient
results recorded here. CC authors `closing-report.md` only when returning its
implementation attempt, walks all eight rows as attested and preserves failures.
CDC authors separate verification and retrospective at actual review/closure.
No Python execution is permitted; authored helper/script/validator/JSON/
orchestration/command-construction logic must be Lykn. No npm/Node or Elixir.

## Assignment history

| Assignment | Date | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| `cc-prompt.md` | 2026-12-16 | none | Initial complete implementation and paired Book assignment | accepted; final current assignment |

Actual refinement passes: 0/5. Initial implementation is not a refinement pass.

## Version history

- 2026-12-16 v1.2: Duncan added mandatory slice-close remote checks,
  necessary rebase, fast-forward lang release/0.6.x, Book main and planning,
  normal pushes and actual CI/Pages/rolling-EPUB outcomes. Original
  eight-row local implementation acceptance remains valid; new S01-09/10 are
  pending catch-up under the project's integration amendment. No new source
  repair or refinement pass has occurred; target/publication approval is resolved.

- 2026-12-16 v1.1: Independently accepted source dd3f45ad / Book222035bf,
  eight/eight rows, full gates and paired rendered examples. [Verification](cdc-verification.md)
  and [retrospective](cdc-retrospective.md) complete. S02 receives the exact
  native legacy catch-role boundary; no scope reduction or refinement pass.

- 2026-12-16 v1.0: Opened the bounded abrupt-tail/fallback slice under Arc01
  Autonomous authority with source-grounded recipe, eight-row ledger and paired
  Book delivery/verification contract.
