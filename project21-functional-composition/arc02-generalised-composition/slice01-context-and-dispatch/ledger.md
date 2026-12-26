# First comparison

[Plan](slice-plan.md) · [Review](cdc-verification.md) · [Lead disposition](closing-report.md)

| Row | Evidence required | Status |
| --- | --- | --- |
| CT-01 | An explicit-implementation reference exercises three different contexts in a single program without dispatch by text, JS reflection or global mutable state. | Verified [execution control](artifacts/contexts.lykn) |
| CT-02 | Confirm order, deferred execution, reuse, successful zero, None, error identity, no second call on failure and distinct behaviour of a third type. | Verified for the execution control and its mutant. Typed wrapper identity remains separate. |
| CT-03 | Test precise type signatures separately, including wrong contexts, payload and error. Distinguish direct, saved and inferred evidence. | Verified [comparison](closing-report.md) including divergences |
| CT-04 | Compare static selection to explicit selection, retain both backends and record a narrow design or dependency and owner. | [Comparison](artifacts/selection.md) verified. Public decision open. |
