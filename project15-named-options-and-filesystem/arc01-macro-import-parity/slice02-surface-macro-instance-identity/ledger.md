# S02 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| SI-01 | Distinct surface macro modules retain implementation identity under exact local aliases | Original S01 two-module witness and reversed-order/same-directory controls on actual native/public compilation and runtime | correctness-grade | S01 EX-03 finding | done | [CDC reproduced](cdc-verification.md), 30 exact ownership/lifecycle records |
| SI-02 | Module registrations and cache/lifecycle are isolated and coherent | Same-module directives, repeated/cached import, repeated process and failure recovery; existing testing surface package and ordinary macro controls | correctness-grade | Native global name collision | done | [CDC reproduced](cdc-verification.md), original/cached/callback/unknown handle and recovery |
| SI-03 | Source, delivery and user contract compose | Targeted and canonical gates, real staged/embedded and unchanged legacy/browser inputs, independent review; public API and guide/Book impact disposition | correctness-grade | Arc01 MI-02/03 | done | [CDC reproduced](cdc-verification.md), 36 S01 and three staged controls plus full canonical checks |
