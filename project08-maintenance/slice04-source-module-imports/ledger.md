# Source-module imports ledger

Origin: [#11](https://github.com/lykn-lang/lykn/issues/11).

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SI-01 | Source/output resolution contract covers supported routes and rejects unsupported ones explicitly | Current source design, workspace/standalone/suffix/cycle/reexport/dynamic policy | correctness-grade | #11 | open | | No unapproved namespace/ABI redesign |
| SI-02 | Original two-file and nested/transitive cases work in actual run/build/dist consumers | Value hi, staged check and fresh-consumer run, deprecated alias where supported | correctness-grade | #11 | open | | Do not use the .js workaround as the positive witness |
| SI-03 | External imports and failure safety remain intact | JS/TS/bare/registry/macro controls, missing/escaping targets, cycle policy and artifact checks | correctness-grade | #11, P02 Arc06 | open | | No blind global text substitution |
| SI-04 | Documentation, historical scope and delivered integration are truthful | Independent row walk and P02 Arc16 handoff, affected full/package gates | serious | Programme | open | | Split before issue if actual work exceeds one context |
