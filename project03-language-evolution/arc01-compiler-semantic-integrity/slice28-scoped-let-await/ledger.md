# Scoped let await ledger

| ID | Criterion | Evidence | Status |
| --- | --- | --- | --- |
| LA-01 | Statement and directly consumed scoped let preserve lexical scope, effects, suspension and source control targets across checked function contexts. | Seven actual routes reproduce original and nested statements, guarded loop transfers, early returns, checked results and prior explicit-return behavior. | done |
| LA-02 | Genuine scoped-let value regions support await in initializers, destructuring defaults and body; the final value and Promise identity survive with no extra suspension for nested functions. | Exact value, identity, timing and rejection oracles across seven routes, single-carrier reference, checked tail and raw declaration discrimination; seven raw diagnostic controls pass. | done |
| LA-03 | The repair composes with existing scoped let, async expression, S27 and S14 behavior. | Canonical and embedded parity pass, cold generator108 plus strict negative and scoped26 transport pass, DD-37 78,270 bytes and all 343 final evaluations pass. | done |

All rows independently reproduced at
`4be6c3ee307d674281461b81df7915fa13f943fc`.
[CDC verification](cdc-verification.md)
