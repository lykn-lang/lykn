# Tail-try contract ledger

Origin: [#12](https://github.com/lykn-lang/lykn/issues/12).

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| TT-01 | Operator explicitly chooses retained statement-only or implicit branch values | Dated semantic decision linked to DD-50.6/P03 completion design | correctness-grade | #12 | done | [2026-12-14 decision](slice-plan.md#semantic-decision--2026-12-14) | Duncan approved implicit tails plus necessary bounded checked-exit support; root clarified Lykn consistency rationale and JS finally precedence |
| TT-02 | Selected outcome composes with finally, transfers and function contracts | Exact issue witness and native/public value/effect/throw/return/finally controls | correctness-grade | #12 | done | [Final independent acceptance](cdc-verification.md#correction02-final-independent-acceptance--2026-12-14), [runtime matrix](artifacts/cc-proposed-done.md#runtime-matrix-and-oracles) | c251364f; supported async/awaited-post and unchanged generator limits retained |
| TT-03 | Source or justified docs-only delivery is independently accepted and routed | Executable examples, affected source/full gates, independent row walk and guide/book handoff | serious | #12, Programme | done | [Independent close/bubble-up](cdc-verification.md#final-row-walk-and-programme-bubble-up), [handoff](artifacts/guide-book-handoff.md), [closing report](closing-report.md) | Local candidate accepted; #8 remains separate history; no integration/GitHub closure authority |
| TT-04 | Accepted result integrates linearly with current release and passes exact-revision local/hosted gates | Rebase recovery/provenance, cross-feature checks, release full gate and all six exact-SHA CI jobs | correctness-grade | Operator 2026-12-14 | done | [Integrated verification](cdc-verification.md#integrated-release-and-exact-ci-accepted--2026-12-14), [CI49461314485](https://github.com/lykn-lang/lykn/actions/runs/49461314485) | Exact release8f04; formal projection/body hoists retained, no force/merge commit |
| TT-05 | After green CI, issue12 closes with evidence and own updated planning is published | Live completed closure, selective normal planning push and remote record verification | serious | Operator 2026-12-14 | done | [Verified publication](cdc-verification.md#selective-planning-publication-verified--2026-12-14), [completed issue](https://github.com/lykn-lang/lykn/issues/12) | Actual source/CI/closure snapshot dbac040c published/verified; foreign shared history/files protected |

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

## Independent candidate review — 2026-12-14

CDC reproduced focused4/4 and full make check on80152444, but
[CDC-01](cdc-verification.md#blocking-finding-cdc-01--new-tail-adapter-input-slice-can-panic)
requires a narrow malformed-catch guard in newly added native lowering. TT-02
and TT-03 remain open; [correction01/5](cc-prompt-iteration04.md) is active.
Earlier positive evidence retains its actual source revision and does not
silently accept the repaired candidate. Operator semantics/TT-01 unchanged.

Correction01 is independently resolved on ef8598bc: focused5/5, full make check,
browser build and package-list reproduced. CDC-02 then exposed an existing
logical last-operand Return composition missed by admission (compile0 emits
invalid JS; Deno2.9.6 runtime1). [Correction02/5](cc-prompt-iteration05.md) is
current, including the finite existing-adapter/NoValue census. TT-02/TT-03 remain
open; no prior green evidence is transferred silently to the next source.

## Final reconciliation — 2026-12-14

All3 opening rows are done, none deferred/no-op or dropped. CDC independently
accepted clean c251364f after correction02/5: focused6/6, full make check
Rust2106/55 groups, JS/Lykn1738/80 steps, docs486, all0 failed; committed
citations, actual browser/package and3 cold-payload byte comparisons passed.
Exact saved logical failure now compiles/executes42. Programme owns the real
guide/book/P03 handoff and separately disclosed legacy residual triggers.
This closes the authorized local candidate, not source integration or GitHub.

## Expanded endpoint — 2026-12-14

Duncan explicitly authorized release integration/full checks/push/CI, then issue
closure and planning publication. TT-01–03 remain done with original local pins;
new TT-04/05 are open for that expanded result under iteration06. The earlier
three-row close is preserved, not silently reinterpreted as integrated delivery.

Pre-fast-forward target refresh: bf508434 passed author full gates and CDC's
own focused7/7, but release advanced to308a before integration. TT-04/05 remain
open; iteration07 preserves/rebases onto that actual target and revalidates the
new var-pattern/header composition. No stale branch was integrated or pushed.

Integrated release8f04 passed independent full/bundle/cold/delivery gates and all
six exact-SHA CI jobs. TT-04 is done. Issue12 is actually CLOSED/COMPLETED after
green (closedAt2026-12-15T04:18:02Z); TT-05 remains open ONLY for verified own
planning publication, which will be reconciled after an actual push.

Actual normal planning push to dbac040c was read back from GitHub; fetched
commit-presence and byte-equality gates against canonical6d9a9132 each exited0.
TT-05 is done. All5 expanded rows are accounted for and done, with no deferred/
no-op/dropped row. Final status reconciliation uses the same selective transport.
