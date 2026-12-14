# State and macro examples ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CM-01 | Portable source and accurate LFE/PAIP provenance | Inspect exact four-file delta, notices and starter/data golden bytes. Verify all demos use the existing substrate. | correctness-grade | SE-01, Operator | done | [Independent verification](cdc-verification.md) | Provenance corrected on the final candidate. |
| CM-02 | Four examples reproduce the behavioral witnesses | Independently run real Lykn check, lint and run for the four authored sources. Prove the short-circuit side effect and planner failures. | correctness-grade | SE-02 | done | [Independent verification](cdc-verification.md) | Default and scoped behavioral controls passed. |
| CM-03 | Layout candidates are reviewed before #10 adoption | Read proposed source and formatter previews, verify unchanged bytes and record Operator disposition. | correctness-grade | SE-03, Operator | done | [Approved layouts](artifacts/layout-review.md#approved-golden-source) | Operator accepted the exact source on 2026-12-13. |
| CM-04 | The final local candidate passes the existing gate | Exact commit and diff check, independent review and full make check from a space-free checkout. | serious | SE-04 | done | [Independent scope check and CDC gate](cdc-verification.md) | Full gate and combined eleven-example run passed. |
