# Grouped mutation compiler acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| MC-01 | Both grouped forms preserve ordinary write semantics | Real native and public compilation and runtime traces against expanded programs | correctness-grade | GM-01 | done | [Independent review](crc-verification.md) | Compare target and value/updater order, repeated targets, arguments and partial effects after throw. |
| MC-02 | The statement and syntax contract is enforced | Malformed groups and targets, actual value uses, effect-only function bodies, typed returns, macro/shadowing and ordinary-op controls | correctness-grade | GM-02 | done | [Independent review](crc-verification.md) | Exercise actual source positions and native complex targets where ordinary swap accepts them. |
| MC-03 | Affected compiler consumers compose | Existing focused integration tests plus real public browser/compiler and native embedded macro path evidence where consumed | serious | GM-02 | done | [Independent review](crc-verification.md) | Reconcile the materialized embedded copy according to repository practice. |
