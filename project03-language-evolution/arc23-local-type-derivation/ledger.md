# Arc23 acceptance

[Plan](arc-plan.md) · [Project](../ledger.md) · [S01](slice01-definition-boundary/ledger.md)

| ID | Composed requirement and verification | Origin | State |
| --- | --- | --- | --- |
| LD-01 | Classify definition-local proof, declared schemes, missing facts and contradictions. Pin check, emission and execution by route against unchanged inputs. | Source decisions 4, 5, 8 | [Verified at 249ab927](slice01-definition-boundary/cdc-verification.md) |
| LD-02 | Prove direct callable eligibility with unrelated neighbours and genuine escapes (S02a). Named and closure readers must agree with the annotated control (S02b). No successful check reaches an unselected emit. Reject wrong input and owner. Respect lexical masking. | CSEL, NJON | Open |
| LD-03 | Preserve valid unrelated facts with and without a generic neighbour. Compare actual mutable escape and nominal closures separately. | BLOS, APNG | Open |
| LD-04 | The same ordinary payload reaches a generic ADT locally and from a fresh consumer. Reject wrong owner and stale or conflicting metadata. | LBDG, IBDG | Open |
| LD-05 | A checked constructor callback equals the explicit adapter. Compare cause identity, earlier error bypass, field order, inferred slots and invalid uses. | TCRF, GC-04 A2 | Open |
| LD-06 | Both exact signature spellings agree on check, formatting and exported evidence. The bare guard cannot supply a signature. | Review 6 | Open |
| LD-07 | Suggestions follow the checked local proof. Compare preview, diagnostics, no-write mode, saved result, idempotence and runtime effects against untouched source. | Review 9 | Open |
| LD-08 | Reproduce the combined readers across supported routes, inspect diagnostics and code cost, and verify current examples, Guide, Book, independent review and integration receipts. | LC-04, GC-04 | Open |

Each correctness claim needs both a positive and a discriminating negative.
Record separate dispositions for held controls, regression fixes and delivery.
