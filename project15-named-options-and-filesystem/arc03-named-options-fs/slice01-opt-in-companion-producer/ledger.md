# Optional library companion producer ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| CP-01 | Explicitly pinned producer command compiles and stages a self-contained companion | Fresh source/helper workspace, real lykn build/native esbuild/lykn dist, actual emitted JS and manifest, both compilers, relocated consumers | correctness-grade | Arc03 independent preflight | HOLD | cdc-verification.md F3/F4 entry readiness and notices |
| CP-02 | One producer and source helper works across independently authored macro packages | Distinct companion sources consuming one shared ordinary helper; helper-only change and source-removal freshness; actual independent results | correctness-grade | Generalization | done | cdc-verification.md bounded fixture/generalization/freshness at 6dc9b1f1 |
| CP-03 | Producer failure and optional boundary are explicit and dependable | Missing/wrong tools, invalid source/path/collision, broken helper, intentional compiler/bundler/dist failure, no active stale delivery; no new runtime or default tool requirements | correctness-grade | Portability and dependency boundary | HOLD | cdc-verification.md F3/F5 readiness and manifest receipt |
| CP-04 | Producer is maintainable and usable with current source | Lykn check/fmt and source guidance exact command, isolated proof, unchanged default canonical gates, independent exact candidate and eventual composition | correctness-grade | Operator scope | HOLD | cdc-verification.md F1/F2 explicit selected manifest and package identity |
