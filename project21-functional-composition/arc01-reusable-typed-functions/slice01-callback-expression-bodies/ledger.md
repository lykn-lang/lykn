# S01 acceptance ledger

[Plan](slice-plan.md) · [Arc criteria](../ledger.md) · [Project criteria](../../ledger.md)

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CB-01 | Concise callback objects return their values | Runtime empty object, one-field `value:7` and two-field `left:7,right:9`; native checked/stripped, Public/browser supported routes. Preserve the original undefined and parse failures as baseline evidence. | correctness-grade | RF-01, FP-01, D-2612-AROB | open | — | Syntax-only success cannot close the one-field case. |
| CB-02 | Sync, async and nested arrows preserve expression context | Run nested sync/async callbacks and object receiver/member, binary, conditional/default starts; exact returned values. Inspect generated JS. | correctness-grade | RF-01 | open | — | Classify actual emitted starts, not only direct object heads. |
| CB-03 | Blocks, normal expressions and lowering state remain correct | Real explicit blocks, multi-statement bodies, ordinary expressions and lexically bound form heads retain behavior/text as applicable; host invocation/reference/resolver controls stay green. | correctness-grade | RF-01, AGENTS.md, source invariants | open | — | No double emission or detached writer. |
| CB-04 | Shipped collection fold remains usable on supported routes | Exact complete JSON: `{"range":[-2,9],"single":[7,7],"empty":null,"date":"240207"}`; native checked/stripped and Public/browser. | correctness-grade | RF-01, FP-01 | open | — | Existing example remains the real consumer. |
| CB-05 | S01 source and teaching delivery satisfy gates | Focused regression tests, independent diff/runtime review, lead full `make check`, committed citation gate and 36-case replay with expected S01 deltas; Guide 06/skill/Book impact disposition and readability review. | serious | RF-05, FP-06/07 | open | — | Higher-scale composition and Duncan acceptance are separate. |
