# Native await precedence ledger

| ID | Criterion | Evidence | Status |
| --- | --- | --- | --- |
| AP-01 | Await applies to the complete intended operand and preserves branch laziness, resulting values and error identity. | Released red witnesses and shared conditional/logical/assignment/arrow/yield regressions, including nested expression and plain call controls. | open |
| AP-02 | Enclosing member/call, constructor and exponentiation use the resolved value with correct grouping and receiver. | Shared actual generated JavaScript and runtime comparisons through checked and stripped native and the public writer. | open |
| AP-03 | The repair composes with accepted async lowering and S14. | Independent checks, six materialized test populations, cold transport and bundle gate, original S14 witness/oracles. | open |
