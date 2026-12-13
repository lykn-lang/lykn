# Source-module imports ledger

Origin [#11](https://github.com/lykn-lang/lykn/issues/11). Verified local
candidate `4e9cefec985ce54ab1a50a21c48d7bba9641bfba`.
[Independent verification](cdc-verification.md) and
[reproduction evidence](artifacts/reproduction-and-verification.md).

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SI-01 | Source/output resolution contract covers supported routes and rejects unsupported ones explicitly | Current source design, workspace/standalone/suffix/cycle/reexport/dynamic policy | correctness-grade | #11 | done | Independent exact-source tests and compiler review | Same declared member for literal source paths and a standalone diagnostic. |
| SI-02 | Original two-file and nested/transitive cases work in actual run/build/dist consumers | Value hi, staged check and fresh-consumer run, deprecated alias where supported | correctness-grade | #11 | done | Independent focused suite plus CDC fresh consumer using the frozen reviewed CLI | Original source pair and real baseline-warm build replayed. |
| SI-03 | External imports and failure safety remain intact | JS/TS/bare/registry/macro controls, missing/escaping targets, cycle policy and artifact checks | correctness-grade | #11, P02 Arc06 | done | Independent focused suite, warm macro replay and exact full gate | Referenced and cross-member cases covered. General warm orphan output tracked by [Project 08](../project-plan.md#follow-up-from-source-module-imports). |
| SI-04 | Documentation, historical scope and delivered integration are truthful | Independent row walk and P02 Arc16 handoff, affected full/package gates | serious | Programme | done | Independent review and CDC full gate on exact source | Documentation updated. Local verification accepted. Release integration and issue closure require separate authority. |
