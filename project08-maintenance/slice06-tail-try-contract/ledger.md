# Tail-try contract ledger

Origin: [#12](https://github.com/lykn-lang/lykn/issues/12).

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| TT-01 | Operator explicitly chooses retained statement-only or implicit branch values | Dated semantic decision linked to DD-50.6/P03 completion design | correctness-grade | #12 | done | [2026-12-14 decision](slice-plan.md#semantic-decision--2026-12-14) | Duncan approved implicit tails plus necessary bounded checked-exit support; root clarified Lykn consistency rationale and JS finally precedence |
| TT-02 | Selected outcome composes with finally, transfers and function contracts | Exact issue witness and native/public value/effect/throw/return/finally controls | correctness-grade | #12 | open | | Preserve supported async/generator limits explicitly |
| TT-03 | Source or justified docs-only delivery is independently accepted and routed | Executable examples, affected source/full gates, independent row walk and guide/book handoff | serious | #12, Programme | open | | #8 remains separate closed history |

## Readiness review — 2026-12-14

At the initial review all three rows remained open. [Current source review and decision packet](slice-plan.md#current-source-review-and-decision-packet)
pins e4d431b7, distinguishes static findings from runtime proof and records the
two complete dispositions. TT-01 awaits Duncan's explicit choice; TT-02 retains
full finally/transfer/contract obligations and the bounded P03 protected-exit
prerequisite if implicit tails are chosen. TT-03 has no implementation, runtime
or independent acceptance evidence yet. No CC assignment/refinement has run.

Subsequent Operator decision resolves TT-01, with rationale and scope attributed
in the slice plan. TT-02 and TT-03 remain open for protected-exit design,
implementation and independent runtime/full-gate acceptance. No code or CC
dispatch is implied by semantic approval.

Initial [CC assignment](cc-prompt.md) now supplies the bounded implementation
and discriminating matrix for TT-02/TT-03. Both remain open until implementation
and independent source/runtime/full-gate verification; initial count 0/5.
