# M2 S02 · From the definition to the counter

A direct call to `sell` now works as the second exercise in
`examples/surface/imported-receipts`. The application for each call
depends on that call's arguments. Both results require coverage of
Issued and Pending. Choosing a branch at runtime does not change the
static obligation.

| Row | Evidence |
| --- | --- |
| CT-01 | Guides 05, 06 and 15, the original exercise printing paid and the new one printing paid and zero. Book Chapters 10, 14, 16 and 34. |
| CT-02 | [Independent implementation checks](../slice01-verified-helper-results/cdc-verification.md) and [staged checks](cdc-verification.md) on the private pair. Existing JS open-subject and native erasure limits remain explicit. |
| CT-03 | Compiler, Book and local publishing gates passed. Cost recorded in both entries. PG-07 receives bounded evidence and stays open through M3. |

[Replay](replay.md) · [Lessons](cdc-retrospective.md) · [Arc](../closing-report.md).
No branch promotion, hosted run or registry publication for M2.
