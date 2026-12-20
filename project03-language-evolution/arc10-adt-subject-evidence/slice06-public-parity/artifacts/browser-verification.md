# Production browser verification

2026-12-20, in-app browser. Loaded the five files made by [the page builder](reader-web.lykn) from a [loopback-only server](serve.lykn) on port 18342. After the independent review of unreachable let results, repeated the entire exercise on compiler `c2fdff160fb5e300373de03630dc3b5181bb5b9a`. The production IIFE served in the final run had SHA-256 `12d0ed5b41c3dba5260df4bd397161019452c1c40a465a89c31da20cc48d9b50`. A fresh optimized CLI rebuild of `lykn build --browser` produced byte-identical output. All servers were stopped after observation.

The page used [the 620-case input](expanded-checks.md) and [the matrix](browser-matrix.lykn), including fresh frames for macro definitions. The visible result was 280 accepts, 332 missing-case diagnostics, eight owner diagnostics, zero other errors and zero differences from the scoped contract.

[The runtime panel](browser-check.lykn) compiled first and then executed accepted programs. Compare with the [pre-change panel](baseline.md).

| Example | Observed result |
| --- | --- |
| Complete | 23 |
| Omitted sibling | Missing `(Reading:Missing)` |
| Direct | Missing `(Reading:Missing)` |
| Covered singleton | 0 |
| Incomplete singleton | Missing `(Reading:Value _)` |
| Different owner | Constructor `Missing` belongs to another type, expected `Record` |
| Branches | Missing `(Reading:Missing)` |
| Complete branches | 0 |
| Open choice | 7 |
| Checked payload access | changed |
| Escaped | 5 |
| Foreign | Runtime error `match: no matching pattern` |
| Explicit fallback | 17 |

Five programs now stop before execution. The remaining eight preserve their results, including the runtime defense for foreign data. The changed payload is a plain field read. No typed boundary was invoked in that check.
