---
project: project08-maintenance
slice: slice06-tail-try-contract
status: planned
planned-release: null
depends-on: []
---

# Tail-position try return contract

Primary owner of [GitHub #12](https://github.com/lykn-lang/lykn/issues/12).
Planned, no CC assignment. Apply the [programme contract](../project-plan.md).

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

- 2026-12-13 v1.0: Assigned #12's decision and both conditional delivery outcomes.
