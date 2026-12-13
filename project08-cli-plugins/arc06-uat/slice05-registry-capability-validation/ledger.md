# S05 ledger

[Plan](slice-plan.md). Closed: three done outcomes. The independent reviewer is
`/root/arc06_composition_review`; CDC does not duplicate its verification.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A06-S05-01 | Registry-declared read/write scopes receive the existing consumer-FS validation before preparation or activation. | Inspect the production call and affected shared validator; run existing root-symlink rejection test, checking both modes/categories and unchanged consumer state. | correctness-grade | F01 / Operator fix request | done | [Sole review](cdc-verification.md), reproduced at36279014. | Same policy as local add; no runtime-root or public-v2 claim. |
| A06-S05-02 | Real regression coverage rejects the omitted check and preserves valid scoped paths. | Independently run the two carried native tests; inspect their old-code discriminator and config/`.`/nonroot-symlink positives, plus exact final author full-gate result. | correctness-grade | Missing regression coverage | done | [Sole review](cdc-verification.md), two independent1/1 passes; exact9c full gate inspected/retained. | Four negatives/twelve positives inside two real component tests. |
| A06-S05-03 | The shipped guide fully and accurately specifies the existing metadata contract. | Read the final guide against approved contract and production decoding/validators, including explicit env/net grammar, nonnull summary, duplicate fields and installer-only acknowledgment. | serious | F02 / Operator reference request | done | [Sole review](cdc-verification.md), reconciled against source/approved contract at36279014. | No new schema or legacy input restrictions. |

Root observed ff-only merge0 into `codex/cli-plugin-onboarding` at accepted
36279014/tree5b1755c1, clean; [merge receipt/bubble-up](closing-report.md#final-independent-acceptance-and-integration).
Original feature/platform/human gates remain separate. S04 may now resume.
