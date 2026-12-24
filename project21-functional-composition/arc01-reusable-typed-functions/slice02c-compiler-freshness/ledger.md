# S02c acceptance

[Plan](slice-plan.md) · [Evidence before change](../artifacts/embedded-compiler-freshness.md)

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| CF-01 | Source and package agree | Change, add, remove and restore a file. Exercise direct Cargo and Make. Check concise path guidance and no silent source updates. | correctness-grade | D-2612-EMCF | met | [CDC review](cdc-verification.md), [lead parity replay](artifacts/lead-replay.md) |
| CF-02 | A rebuilt compiler uses its own files | Same-version A/B/A and concurrent calls, changed JS with equal metadata, full tree byte comparisons and a compiler-sensitive witness. | correctness-grade | D-2612-EMCF | met | [Lead cross-build replay](artifacts/lead-replay.md), [CDC review](cdc-verification.md) |
| CF-03 | Cache damage recovers locally | Missing JS, stale JS, metadata, cold lock and sibling controls. Confirm stable warm reuse and observe cost. | correctness-grade | M4, M6 | met | [Independent focused proof](artifacts/cdc-observations.md), [lead recovery/cost](artifacts/lead-replay.md) |
| CF-04 | Delivery works outside the workspace | Verify packaged lykn-lang offline when possible, copied CLI and macros, complete embedded manifest. | correctness-grade | DD-54 | met | [Independent M6](artifacts/cdc-observations.md), [offline package and standalone](artifacts/lead-replay.md) |
| CF-05 | Developer workflow is usable | Verify concise instructions, focused and full checks, citations, independent review and exact commit scope. | serious | Duncan | met | [Final exact-commit reconciliation](cdc-verification.md), [history](artifacts/cc-execution.md), [retrospective](cdc-retrospective.md) |
