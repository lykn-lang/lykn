# Starter examples ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ST-01 | All three authentic adaptations are self-contained and attributable | Compare exact diff and notices against pinned LFE files and inspect invocation and dependency paths | correctness-grade | Operator, SE-01 | done | [Independent verification](cdc-verification.md) | Only three new example paths |
| ST-02 | The compiled examples produce the specified outputs and CLI errors on a real runtime | Reproduce the exact matrix in the assignment with the pinned Lykn/Deno toolchain | correctness-grade | Operator, SE-02 | done | [Independent verification](cdc-verification.md) | Explicit check, lint and run |
| ST-03 | The proposed layouts and baseline formatter differences are ready for Operator review | Read source bytes and paired stdout previews, record concrete changes, and verify source remained byte-exact | correctness-grade | Operator, SE-03 | open | [Independently reproduced comparison](artifacts/layout-review.md) | Layout proposal ready. Operator decision remains pending before golden adoption. |
| ST-04 | Local candidate gates and narrow review boundaries are accounted for | Exact source commit, `git diff --check`, full `make check` and independent reproduction or explicit unresolved gate | serious | SE-04 | done | [Independent scope check and CDC gate](cdc-verification.md) | Full gate passed on exact candidate in a space-free checkout. Managed-path failure remains recorded. |
