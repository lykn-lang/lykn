# GC-02 acceptance

[Plan](slice-plan.md) · [Arc ledger](../ledger.md)

| ID | Evidence required | Status |
| --- | --- | --- |
| TF-01 | Reproduce checked named functions and mismatch controls under the new grammar. Separate automatic selection from explicit calls. | [Verified comparison](artifacts/comparison.md) at d0ef1e3d. Staged examples pass on all four routes. Original order diverges under CORD. |
| TF-02 | Compare the type-local contract for Option, Result and Writer with Duncan. | [Direction approved](slice-plan.md) on 2026-12-26. |
| TF-03 | Same two operator names in one scope for all three owners, typed success and failure, saved-stage order and error preservation. | [Verified](artifacts/automatic-trial.md) at 9bfb6d09 |
| TF-04 | Cross-backend comparison with rejection, ordinary shift and lexical controls. Independent review and cost handoff. | [Verified locally](closing-report.md) with [independent replay](cdc-verification.md) |
