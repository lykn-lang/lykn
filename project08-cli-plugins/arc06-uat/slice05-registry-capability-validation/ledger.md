# S05 ledger

[Plan](slice-plan.md). Three open outcomes. The independent reviewer is
`/root/arc06_composition_review`; CDC does not duplicate its verification.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A06-S05-01 | Registry-declared read/write scopes receive the existing consumer-FS validation before preparation or activation. | Inspect the production call and affected shared validator; run existing root-symlink rejection test, checking both modes/categories and unchanged consumer state. | correctness-grade | F01 / Operator fix request | open | | Same policy as local add; no runtime-root or public-v2 claim. |
| A06-S05-02 | Real regression coverage rejects the omitted check and preserves valid scoped paths. | Independently run the two carried native tests; inspect their old-code discriminator and config/`.`/nonroot-symlink positives, plus exact final author full-gate result. | correctness-grade | Missing regression coverage | open | | Real production functions with synthetic unit inputs; no substitute service. |
| A06-S05-03 | The shipped guide fully and accurately specifies the existing metadata contract. | Read the final guide against approved contract and production decoding/validators, including explicit env/net grammar, nonnull summary, duplicate fields and installer-only acknowledgment. | serious | F02 / Operator reference request | open | | No new schema or legacy input restrictions. |

Slice closure also requires the sole review verdict and root's ff-only merge
receipt into `codex/cli-plugin-onboarding` at the accepted tree. Original feature,
platform and human endpoints remain separate. S04 resumes only after this merge.
