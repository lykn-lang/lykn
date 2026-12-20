---
project: project03-language-evolution
arc: arc10-adt-subject-evidence
slice: slice04a-mutation-value-emission
status: complete
version: "1.1"
---

# Mutation operands are values

2026-12-20. The operator approved this prerequisite to [S05](../slice05-mutation-and-escape/dispatch-gate.md), then automatic continuation through S06. Start on clean S04 compiler `a38dcf43` and Book `c084a66e`. Preserve the held S05 drafts separately. Follow the [assignment](cc-prompt.md) and [ledger](ledger.md).

Restore value emission for ordinary assignments, symbol-key assignments, cell reset and cell update. Keep statement effects in order, preserve control flow, evaluate each operand once, and propagate exceptions. No target grammar, ADT analysis or general kernel changes. Keep D-2612-RSET and D-2612-LTHR separate. Pair the repair with an executable Chapter 13 lesson and a reader check in both editions. Close D-2612-MVAL only after the S05 witness also runs on the composed candidate.
