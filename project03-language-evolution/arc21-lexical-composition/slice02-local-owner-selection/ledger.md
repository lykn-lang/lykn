# LC-02 acceptance

[Plan](slice-plan.md) · [Arc ledger](../ledger.md)

| ID | Evidence required | Status |
| --- | --- | --- |
| LO-01 | Current checked implementations and negative controls across three owners. Name the exact proof obligations and implementation boundary. | [Review input verified](artifacts/owner-selection-interim-verification.md) at d0ef1e3d. [Reviewed rule](artifacts/owner-review.md). CORD was open at intake and [replayed at close](closing-report.md). |
| LO-02 | Duncan reviews mapping, dispatch and diagnostics on actual examples. | [Direction approved](slice-plan.md) on 2026-12-26. [Implemented diagnostics checked by CDC](cdc-verification.md). |
| LO-03 | Implement local selection in both compilers. Prove identity, payload substitution and invariance, forward reference and scope. Reject missing, duplicate, ambiguous, unproved and conflicting evidence. | [Verified](cdc-verification.md) at 9bfb6d09 |
| LO-04 | Independent adversarial checks, integration with GC-02, cost and standard gates. Preserve shift semantics, single evaluation and no registry. | [Verified locally](closing-report.md) |
