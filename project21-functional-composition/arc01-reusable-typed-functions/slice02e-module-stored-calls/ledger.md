# S02e acceptance

[Plan](slice-plan.md) · [Parent](../slice02-stored-function-signatures/ledger.md) · [Baseline](../artifacts/ls06-composition.md)

| ID | Criterion | Verify | Significance | Origin | Status |
| --- | --- | --- | --- | --- | --- |
| MC-01 | Reproduce the missing checks | Freeze exact inputs and tool identities. Compare 25 sources × four routes and 25 native checks with the lead baseline. Distinguish direct, unconsumed, initializer, host and local contexts. | correctness-grade | D-2612-MCAL, ST-02 | open |
| MC-02 | Reject invalid calls regardless of selection | Require 80 intended rejections with input/arity diagnostics and 20 successful executions. Native check must independently accept five and reject twenty at the right site. Check selected and skipped expressions, typed and plain initializers, and nested and generic neighbours. | correctness-grade | ST-02 | open |
| MC-03 | Preserve lexical identity and flow | Exercise valid aliases, shadowing, quoted data, a prior or later declaration, scoped let, skipped mutation, live effects once and both reachable branches. Confirm no duplicate diagnostics, invented result or post-module facts. | correctness-grade | ST-03, ST-04 | open |
| MC-04 | Demonstrate composition | Independent reproduction, focused regression tests on both compilers, fresh mirrors, full checks, committed citations, pinned DD-37 ≤122,880 gzip bytes and 1,560 prior observations with individually reviewed deltas. Check lesson, skill, Guide and Book impact. | serious | ST-05, ST-06 | open |
