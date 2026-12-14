# Source guidance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SG-01 | Scoped compiler composes with the release containing Project 10 | Linear pins and scoped diff, full make check, real overlap/compatibility checks | correctness-grade | SL-01–04 | done | [Compiler composition](cdc-verification.md#compiler-composition) | Isolate composition from editorial edits |
| SG-02 | Examples and guidance follow the agreed scope policy | Full audit dispositions, all 17 Project 10 examples, docs, READMEs and skill | serious | SL-04 | done | [Final verification](cdc-verification.md#final-example-and-guidance-disposition) | Preserve historical golden revisions |
| SG-03 | Edited lessons retain behavior and validation | Actual baseline and candidate check/lint/run or applicable real recipe, exact oracle, full docs gate | correctness-grade | SL-04 | done | [Final verification](cdc-verification.md#final-example-and-guidance-disposition) | Record special-input and host cases |
| SG-04 | Independent review accepts the exact candidate | Reproduced evidence, clean linear source, Git trailers, closing report and retrospective | serious | SL-04 | done | [Final verification](cdc-verification.md#final-example-and-guidance-disposition) | Handoff compiler to the book |

The first release composition exposed two real raw declaration
regressions under the native lexical owners pass. The exact release
baseline passes both. [Iteration 01](cc-prompt-iteration01.md) owns
the focused repair and repeat of the composition gate.
