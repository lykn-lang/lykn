# Ring, fish and handler ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RH-01 | Three genuine portable adaptations with accurate notices | Inspect scoped exact delta against the three LFE originals and verify fourteen accepted golden files remain byte-identical | correctness-grade | SE-01, Operator | done | [Verification](cdc-verification.md) | No dependencies or new infrastructure |
| RH-02 | Native ring, fish messages and handler replacement produce the required results | Real Lykn check, lint and run, actual port and closure tracing, finite termination and exact stdout | correctness-grade | SE-02 | done | [Verification](cdc-verification.md) | Both native port demos close all ports. Existing compiler advisories recorded. |
| RH-03 | Hand-authored layouts receive Operator review before golden adoption | Compare real formatter previews to exact authored files and confirm hashes and user decision | correctness-grade | SE-03, Operator | open | [Layout candidate](artifacts/layout-review.md) | Read-only comparisons verified. Operator decision pending. |
| RH-04 | Exact local candidate passes normal and composed checks | Diff and history checks, full make check and all seventeen direct runs at one pin | serious | SE-04 | done | [Verification](cdc-verification.md#cdc-runtime-and-repository-gates) | Canonical gate and seventeen-example composition passed. |
