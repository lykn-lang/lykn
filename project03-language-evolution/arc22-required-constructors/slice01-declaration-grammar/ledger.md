# S01 · Declaration checks

[Slice](slice-plan.md) · [Arc evidence](../ledger.md)

Verified locally at `494b1cba` on 2026-12-26 after one test correction.
[Lead checks](closing-report.md) · [Independent checks](cdc-verification.md)

| ID | Check | Status |
| --- | --- | --- |
| DG-01 | Trace both compilers, record the exact baseline, active declaration readers and writers, and identify the handoff to S02. | Verified. [Trace and scope](closing-report.md#surface-and-implementation) |
| DG-02 | Accept `(type Flag :constructors (Ready))`, two bare alternatives, one fielded alternative, mixed cases and both parametric examples from the arc. Preserve supported bare and parenthesised zero-field constructors. | Verified. Product tests and [independent controls](cdc-verification.md) |
| DG-03 | Reject missing, repeated or unknown clauses, positional tails, empty or non-list values, trailing forms and malformed fields. Check diagnostic category and offending span where available. | Verified. Native span tests, Public categories and [corrected fixture](cc-prompt-iteration01.md) |
| DG-04 | Test construction, callback, match, nested fields, owner, arity, exhaustiveness and shadowing. Distinguish declaration from export reference, object key and quote. Confirm supported results and rejection across routes. | Verified. [Four-route replay](closing-report.md#verification) and CDC role checks |
| DG-05 | Independent review of code, positive and negative runs, evidence and remaining module scope. Record findings and retrospective. | Verified. [Review](cdc-verification.md) and [retrospective](cdc-retrospective.md) |
