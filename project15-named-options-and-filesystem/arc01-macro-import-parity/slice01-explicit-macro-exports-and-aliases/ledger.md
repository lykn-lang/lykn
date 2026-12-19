# S01 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| EX-01 | Explicit exported direct and aliased names produce equivalent runtime output | Tiny exact echo and representative qualified fs alias, two distinct same-spelled owners and actual output | correctness-grade | Feasibility witness | done | [CDC reproduced](cdc-verification.md) native checked/stripped and public |
| EX-02 | Explicit modules keep private definitions private and reject invalid bindings | Mixed exported/private modules, missing names, malformed/duplicate aliases, scope and failure recovery; cache paths | correctness-grade | Public contract | done | [CDC reproduced](cdc-verification.md) privacy, alias, warm/cache and recovery controls |
| EX-03 | Supported legacy and surface macro consumers remain valid | Native legacy census/control, existing testing package, alias identity and runtime imports, documented compatibility limits | correctness-grade | Existing callers | done | [CDC bounded acceptance](cdc-verification.md); distinct same-name surface instance HOLD explicitly owned by S02 SI-01/02 |
| EX-04 | Source, delivery and guidance compose at exact candidate | Real native/Public source and package checks, full canonical check, browser size, cold materialization as relevant, guide changes | correctness-grade | Repo quality floor | done | [CDC reproduced](cdc-verification.md) full check, staged/embedded, example and DD37 |
