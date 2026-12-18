# Scoped let await ledger

| ID | Criterion | Evidence | Status |
| --- | --- | --- | --- |
| LA-01 | Statement and directly consumed scoped let preserve lexical scope, effects, suspension and source control targets across checked function contexts. | Original statement, nested conditional and early return witnesses; existing direct and synchronous controls. | open |
| LA-02 | Genuine scoped-let value regions support await in initializers, destructuring defaults and body; the final value and Promise identity survive with no extra suspension for nested functions. | Native checked/stripped, public/browser, native kernel writer and fresh materialized runtime value and error/timing controls, typed return and raw declaration discrimination. | open |
| LA-03 | The repair composes with existing scoped let, async expression, S27 and S14 behavior. | Canonical, embedded parity, actual cold transport, bundle and retained exact replay. | open |
