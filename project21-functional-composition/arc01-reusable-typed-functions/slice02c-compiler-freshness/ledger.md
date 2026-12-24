# S02c acceptance

[Plan](slice-plan.md) · [Evidence before change](../artifacts/embedded-compiler-freshness.md)

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| CF-01 | Source and package agree | Change, add, remove and restore a file. Exercise direct Cargo and Make. Check concise path guidance and no silent source updates. | correctness-grade | D-2612-EMCF | open | — |
| CF-02 | A rebuilt compiler uses its own files | Same-version A/B/A and concurrent calls, changed JS with equal metadata, full tree byte comparisons and a compiler-sensitive witness. | correctness-grade | D-2612-EMCF | open | — |
| CF-03 | Cache damage recovers locally | Missing JS, stale JS, metadata, cold lock and sibling controls. Confirm stable warm reuse and observe cost. | correctness-grade | M4, M6 | open | — |
| CF-04 | Delivery works outside the workspace | Verify packaged lykn-lang offline when possible, copied CLI and macros, complete embedded manifest. | correctness-grade | DD-54 | open | — |
| CF-05 | Developer workflow is usable | Verify concise instructions, focused and full checks, citations, independent review and exact commit scope. | serious | Duncan | open | — |
