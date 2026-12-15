---
project: project08-maintenance
slice: slice06-tail-try-contract
status: blocked
version: "1.1"
planned-release: "0.6.0"
depends-on: []
---

# Tail-position try return contract

Primary owner of [GitHub #12](https://github.com/lykn-lang/lykn/issues/12).
Readiness reviewed, awaiting Operator semantics; no CC assignment. Apply the
[programme contract](../project-plan.md). The original planning-only authority
is superseded only by the bounded authorization recorded here.

## Current authorization and frozen inputs — 2026-12-14

Duncan requested review against the changed source, updated plans and bounded
issue work in Autonomous Mode. The endpoint is this slice's independently
verified local candidate, ledger reconciliation and closing retrospective;
no other slice/arc, integration, push, remote CI, publication or GitHub mutation
is authorized. Duncan targets this issue before 0.6.0; that is release intent,
not authority to ship. TT-01 still requires his semantic decision before code.

The selected two-contributor arrangement is separate OpenAI contexts: CDC
`/root/cdc_tail_try`, requested `gpt-6.1-sol`/high; future CC requested
`gpt-6-luna`/high. These are Operator dispatch selections, not proof of backend
identity. No model substitution is authorized. CDC owns planning and independent
review; one fresh CC will exclusively own implementation after a preserved,
source-ready handoff. Maximum five refinement attempts, retaining failures and
counts; no refinement has run and no prompt has been issued.

Source home: the attached task worktree
`tail-try-contract/lang` under the Codex-managed worktree root, branch
`codex/tail-try-contract`, frozen clean baseline
`e4d431b7612c785ee624df5e69434d41926de7db` (observed release/0.6.x tip).
Consult source guidance there, not in planning. Canonical planning remains
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch `planning`, initial
HEAD `97c92950253f8d49bc8cf4b5cf4e04c4991bd1e7`. Preserve other contributors'
P03 typed-boundary and CLI-plugin changes/evidence. Sibling task and release
changes do not alter this frozen baseline and are not integration authority.

Apply governing AGENTS, collaboration-framework, engineering-methods Autonomous
Mode, agent-coordination, project-management and work-verification. Before any
CC assignment, complete prompt-authoring and Rust, JavaScript/Deno and testing
guidance with the actual recipe. Authored helper, script, validator, JSON and
command-construction logic must be Lykn; native shell/CLI is direct invocation
only. No Python execution is permitted. Generated outputs stay under ignored
`target/`. Durable evidence, if needed for reproduction/review, belongs in this
slice's `artifacts/`; no additional evidence files are needed for this static
readiness review.

## Current source review and decision packet

This is source inspection, not a fresh runtime reproduction or implementation
acceptance. Deno 2.9.6 is available. No task compiler was built or invoked and
the installed `lykn` binary was not treated as evidence of this pinned source.

At the local immutable task baseline `e4d431b7612c785ee624df5e69434d41926de7db`
in the source home above (public remote reachability has not been verified):

- `packages/lang/surface-helpers.js:33-75` still classifies `try` as
  statement-only; `wrapReturnLast` preserves it without an implicit return.
  `packages/lang/classifier.js:986-1145` rejects a final statement-only form
  in checked `:returns`/`:post` handling and otherwise uses that wrapper.
- `crates/lykn-lang/src/emitter/forms.rs:872-923` emits try/catch/finally
  children in statement context. `emit_direct_tail` has no try destination
  adapter. `emit_func_single` at lines 4323-4503 uses direct returns only when
  there is no post, no void return and no checked return type; other paths
  reject a final statement-only try or capture a final expression for checks.
- Existing `test/forms/try-catch.test.js` and `try-catch_test.lykn` cover try
  syntax/output and malformed missing clauses, not the issue's tail runtime
  value. `docs/guides/00-lykn-surface-forms.md` shows syntax without specifying
  implicit tail values. The old DD-50.6 statement-only classification remains
  relevant despite substantial completion work since the issue baseline.
- P03/S04's current plan retains I4 checked outgoing results/finally/deferred/
  async composition as open. Its accepted design section 4 requires checks
  after settled finalizers, return operands evaluated once in the original
  catch scope and preservation of post body-local scope/TDZ. Previously accepted
  I1–I3 work does not establish this protected checked-exit capability.

CDC recommends **implicit selected-branch values in function tail position**:
the exact issue witness should yield 42, and a selected catch may supply its
last value. This composes naturally with existing value tails. Normal finally
preserves the selected result; abrupt finally replaces it; explicit returns
and throws keep their accepted source targets and identities. This is a
recommendation, not TT-01 approval or general expression-valued try policy.

Two complete dispositions remain reviewable:

1. **Retain statement-only.** The issue witness remains undefined; document
   explicit returns, checked-tail diagnostics and actual supported limits with
   executable native/public controls. Record the rejected/deferred implicit
   alternative and independently verify the docs-only disposition.
2. **Adopt implicit tails with the necessary protected checked-exit support.**
   Amend the plan explicitly before dispatch. In addition to direct tail
   try/catch lowering, deliver the bounded P03 I4 prerequisite for affected
   semantic function clauses: settled outgoing values checked once after user
   finalizers; correct nested cancellation/replacement; source return/break/
   continue targets and uncaught throw identity; post predicates retaining
   body-local lexical capture and TDZ. Coordinate this subset with P03; do not
   take all I4 or unrelated completion work. Native homes are semantic roles
   and emitter function/direct-tail helpers; public homes are classifier,
   surface helpers and existing private completion adapters, with refreshed
   actual embedded/browser payloads where affected. A concrete scope-preserving
   continuation/region recipe is still required before this option is ready.

A control-bearing IIFE, synthetic catchable return token, single global pending
flag or one unconditional exit label is not a sufficient recipe. Unchecked-only
tail delivery cannot close TT-02/TT-03 or this issue. If the necessary protected
exit subset does not fit one bounded slice, return the exact sizing/amendment
decision to Duncan rather than silently narrowing the contract. Empty/no-value
branches, checked/stripped/void distinctions and supported async/generator
boundaries remain explicit readiness decisions for the selected option.

## Decision and useful result

Resolve whether tail-position try returns the selected branch's final value.
The issue is a follow-up to closed #8, not a claim the invalid-JS bug remains.
At the issue's 2d0470ea reproduction, `(try (+ x 3) (catch e 0))` as the final
function form returns undefined; explicit branch returns work.

[DD-50.6](../../project01-mvp/arc15-implicit-return/artifacts/dev/0016-dd-50.6-implementation-prompt-for-cc.md)
records the existing statement-only rule. [P03 completion design](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice04-completion-value-flow-integrity/artifacts/incremental-completion-design.md)
already owns uniform transfer targets and finally replacement semantics.
This slice owns the new implicit-value question, not competing completion policy.

CDC presents two concrete choices to the Operator before code:

- Retain statement-only try: preserve the current behavior, specify annotated
  return diagnostics, document explicit returns with executable examples, and
  record why the alternative is rejected/deferred.
- Adopt implicit branch values: specify successful try/catch values, empty
  branches, finally normal/abrupt precedence, explicit return/throw identities,
  nested function boundaries, type/post checks, supported async/generator limits
  and expression versus tail contexts. Prepare a source-ready bounded delivery
  and update DD-50.6 by dated amendment rather than silently rewriting history.

The planning request chooses neither semantic option. Accepted uniform transfer
meaning must survive either; if the adoption needs P03 protected-exit work,
name the exact accepted prerequisite and coordinate ownership, not all of Arc01.

## Verification and boundaries

Use the issue's exact try-tail(39) witness with chosen expected result, selected
catch, explicit-return controls, normal and overriding finally, thrown-object
identity/effects and nested boundaries. Test native/public paths and actual
delivery where affected. Return-contract/postcondition and async cases must
follow supported policy, not invent one in a test. A docs-only disposition still
needs executable examples and independent confirmation of the retained behavior.
Out: broad completion refactoring, reopening #8, or changing unrelated return rules.

## Re-entry and exit

Select after Operator semantic disposition and overlap review, then issue the
appropriate source/docs assignment with required source readiness. Evidence
defaults to `artifacts/` if needed. Exit requires all [TT rows](ledger.md), the
attributed policy decision, implementation or justified documentation outcome,
independent regression review, and P03/P02 guide-book handoff. No code begins here.

## Version history

- 2026-12-14 v1.1: Reviewed frozen e4d431b7 task source, recorded bounded
  Autonomous authority and model selections, retained TT-01 semantic gate and
  identified the exact protected checked-exit dependency of complete implicit
  delivery. Both complete dispositions remain unselected; no CC dispatch.
- 2026-12-13 v1.0: Assigned #12's decision and both conditional delivery outcomes.
