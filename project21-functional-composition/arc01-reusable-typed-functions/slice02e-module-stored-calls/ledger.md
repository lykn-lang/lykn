# S02e acceptance

[Plan](slice-plan.md) · [Parent](../slice02-stored-function-signatures/ledger.md) · [Baseline](../artifacts/ls06-composition.md)

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| MC-01 | Reproduce the missing checks | Freeze exact inputs and tool identities. Compare 25 sources × four routes and 25 native checks with the lead baseline. Distinguish direct, unconsumed, initializer, host and local contexts. | correctness-grade | D-2612-MCAL, ST-02 | done | [Baseline](../artifacts/s02e-baseline.md), [CC](artifacts/cc-execution.md), [independent review](cdc-verification.md); exact inputs and native/route denominators retained. |
| MC-02 | Reject invalid calls regardless of selection | Require 80 intended rejections with input/arity diagnostics and 20 successful executions. Native check must independently accept five and reject twenty at the right site. Check selected and skipped expressions, typed and plain initializers, and nested and generic neighbours. | correctness-grade | ST-02 | done | CDC final 100/25 reproduces 20 executions, 80 relevant rejections and five/twenty native check split; broader 544/136 and supplemental controls agree at 72d9a31c. |
| MC-03 | Preserve lexical identity and flow | Exercise valid aliases, shadowing, quoted data, a prior or later declaration, scoped let, skipped mutation, live effects once and both reachable branches. Confirm no duplicate diagnostics, invented result or post-module facts. | correctness-grade | ST-03, ST-04 | done | [Independent final review](cdc-verification.md): ordered, admission, argument/fn-shadow, match/payload, guard, inline and scope controls; all four substantive corrections and known limits retained. |
| MC-04 | Demonstrate composition | Independent reproduction, focused regression tests on both compilers, fresh mirrors, full checks, committed citations, pinned DD-37 ≤122,880 gzip bytes and 1,560 prior observations with individually reviewed deltas. Check lesson, skill, Guide and Book impact. | serious | ST-05, ST-06 | done | [Lead committed receipt](../artifacts/s02e-composition.md), [CDC](cdc-verification.md), [close](closing-report.md); 72d9a31c, full 2473 Rust/1985 suite/502 docs, citations 66/601, pinned 115984 gzip, 1556 unchanged plus four reviewed quote reports. |

## Execution history — superseded checkpoints

Current assignment is [initial prompt](cc-prompt.md),
[ordered/effect supplement](cc-prompt-iteration01.md) and
[substantive correction 1](cc-prompt-iteration02.md). Lead retains the
[baseline](../artifacts/s02e-baseline.md) and reproduced preview regressions.
The first intended 320-row matrix passed, but quote/unrelated generic-value
admission and host diagnostic order regressed; this is not accepted. All four
rows remain open. CC owns task Cargo/staging until product freeze; MC-04 and
final disposition await lead full/replay/size and committed source pin/citation.

Current correction count: **2** after lead review1 reproduced ten JS normal-
argument/fn-shadow mismatches on patch `19908bcb`. [Iteration03](cc-prompt-iteration03.md)
was issued as a pre-reproduction supplement; its original count is retained as
history. The actual reproduced invocation regression is counted substantively.
The additional `in-order` error at a different skipped call site is legitimate
new coverage when the original first error remains at 2:28.

Current assignment additionally includes [correction 3](cc-prompt-iteration04.md).
First freeze patch `ce5d5492` passed CDC 320/80, 48/12, 56/14, 68 teaching,
67 focused and 59 fences, and lead full/size, but match scope review reproduced
missed/reversed JS checks and lost proved payload positives. Those green
populations are historical evidence, not final acceptance. All rows stay open.
CC source/Cargo/staging ownership is reopened until the next freeze, followed
by fresh independent and lead composition checks on the changed bytes.

Current substantive correction count: **4**, [iteration06](cc-prompt-iteration06.md).
Correction-3 patch `c5e4716b` still falsely rejected proved inline numeric
subjects when skipped; lead confirmed selected success and release preservation.
Full check also stopped at rustfmt. Restore existing inline subject proof on
scratch facts, pair string rejections and reuse existing controls. No further
scope expansion is authorized. CC task source/Cargo/staging is reopened until
the next explicit freeze and final-source build; no final row disposition yet.

## Final disposition — 2026-12-26

All four rows are independently accepted and reconciled at
`72d9a31c11f9f20fe49f2b92927ad72bfa254110`. Committed diff matches frozen patch
`a6b0486f` byte for byte; source is clean. Four substantive corrections were
required; tool retries and supplemental witnesses were not hidden or counted
as product repairs. [Retrospective](cdc-retrospective.md) records follow-through.
The earlier open/held checkpoints above remain historical evidence. The
[cumulative S02 disposition](cdc-verification.md#cumulative-s02-independent-disposition-at-72d9a31c)
returns the repaired capability to its parent; lead owns higher ledgers and arc
records. No release integration, S03, publication or Operator arc acceptance
is implied by this slice close.
