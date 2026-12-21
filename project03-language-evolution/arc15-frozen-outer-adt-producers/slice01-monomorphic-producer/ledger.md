# F1.1 verification ledger

| ID | Acceptance criterion | State |
| --- | --- | --- |
| F1.1-01 | Select one exact private monomorphic producer with identical checks in the admitted native, Public and browser routes | [Verified](cdc-verification.md) |
| F1.1-02 | Real case is completely frozen at first escape. Outer writes fail, while a mutable payload referent stays shared | [Verified](cdc-verification.md) |
| F1.1-03 | Known direct and aliased outer writes reject statically. Shadowed and unrelated values keep their established behavior | [Verified after the lexical correction](cdc-verification.md#corrected-finding-and-final-source-review) |
| F1.1-04 | Candidate and default output remain isolated. Default emission bytes, compiler support and stage routes are preserved | [Verified](artifacts/gates.md) |
| F1.1-05 | Both ordinary and frozen outcomes in paired §§10.2 and 14.4 execute on their pinned builds and render in HTML and EPUB | [Verified](artifacts/gates.md) |
| F1.1-06 | Full repository suite, actual browser bundle and the 96 KiB size gate pass at the independently verified pin | [Verified](artifacts/gates.md). 97,948 bytes gzip |
