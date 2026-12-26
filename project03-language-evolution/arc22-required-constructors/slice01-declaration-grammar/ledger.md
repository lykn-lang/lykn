# S01 · Declaration checks

[Slice](slice-plan.md) · [Arc evidence](../ledger.md)

| ID | Check | Status |
| --- | --- | --- |
| DG-01 | Trace both compilers, record the exact baseline, active declaration readers and writers, and identify the handoff to S02. | Open |
| DG-02 | Accept `(type Flag :constructors (Ready))`, two bare alternatives, one fielded alternative, mixed cases and both parametric examples from the arc. Preserve supported bare and parenthesised zero-field constructors. | Open |
| DG-03 | Reject missing, repeated or unknown clauses, positional tails, empty or non-list values, trailing forms and malformed fields. Check diagnostic category and offending span where available. | Open |
| DG-04 | Test construction, callback, match, nested fields, owner, arity, exhaustiveness and shadowing. Distinguish declaration from export reference, object key and quote. Confirm supported results and rejection across routes. | Open |
| DG-05 | Independent review of code, positive and negative runs, evidence and remaining module scope. Record findings and retrospective. | Open |
