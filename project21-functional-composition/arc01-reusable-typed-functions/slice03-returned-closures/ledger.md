# S03 acceptance

[Plan](slice-plan.md) · [Arc RF-03](../ledger.md) · [Prompt](cc-prompt.md)

| ID | Criterion | Verification and observable result | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| RC-01 | Concrete precise returned closure | Local immutable finite add-two factory and returned local exact slot; plain/explicit/alias and ordinary local uses; four routes plus native check. Calls 40 and 3 return 42 and 5, preserving construction/call effects. | correctness-grade | RF-03 | open | — |
| RC-02 | Fixed generic capture | Rigid capture/keep definitions; independent numeric/text factory instantiations and aliases; one stored instance cannot be rebound or called at a contradictory type. Wrong rigid literal/B/shadow and missing evidence reject at source. | correctness-grade | RF-03, FP-02 | open | — |
| RC-03 | Checked uses and results | Wrong source/result/input/arity, ordinary return mismatch, computed fresh call, selected/skipped invalid calls and incompatible/unproved return arms reject with relevant diagnostics, also stripped. Plain/explicit/alias and standalone/generic-neighbour contexts agree. | correctness-grade | RF-03, ST-02 | open | — |
| RC-04 | Lexical and soundness boundaries | Scope/parameter/let/match shadows and mutation do not reuse false capture facts; selected effects occur once. Separate rigid definition proof from retained capture stability: scalar success and mutable/alias rejection; preserve abstract-value invalidation across opaque effects. Preserve Infinity/unrestricted-number rejection, broad erasure/no-narrowing and broad guarded runtime control. Explicitly disposition module capture, static finite guard and NE-C05 terminal controls. | correctness-grade | RF-03, offsets-and-scope | open | — |
| RC-05 | Useful teaching and preserved behavior | Runnable returned-closures example, Guide06/skill assessment/update and named Book task assessment/update agree with final behavior; no removal of broad/stateful teaching. Independently execute changed examples and retain existing S01/S02e/callable/ADT/import profiles with individually reviewed deltas. | serious | RF-05 | open | — |
| RC-06 | Current delivery composes | Fresh CLI, public/embedded/staged mirror, independent replay/focused proof, lead full make check, committed citations/source pin, historical comparison and pinned DD-37 ≤122880 bytes. Lead Book/fence/render gates as affected; no hidden retries or excluded failures. | serious | RF-05 | open | — |

All rows are open at assignment. CC's proposed-done requires independent CDC
review and reconciliation with the lead's final committed/full gates. No source
pin is invented in advance. Five substantive corrections maximum; current zero.
