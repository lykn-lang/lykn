# PA-02 and PA-05 · construction

The [final gates](../artifacts/gates.md) and [independent replay](../cdc-verification.md)
apply to compiler `c11e41bf` and Book `60da4c0`.

| ID | Claim | Evidence | State |
| --- | --- | --- | --- |
| AC-01 | Constructor use and expected instances agree | Local literals, typed bind, missing arguments, wrong owner and payload | Verified |
| AC-02 | Runtime identity and output survive type erasure | Singleton identity, qualified owner/case, actual execution, eight declarations | Verified |
| AC-03 | Local evidence composes | Nested substitution, recursive tail, reuse, normal and throwing branch joins | Verified |
| AC-04 | Unsupported escapes and existing programs behave safely | Lexical and macro controls, legacy routes, foreign and mutable evidence | Verified |
| AC-05 | Package and browser remain within scope and budget | 93,629 bytes at C1, 95,848 final, real build/dist, full checks | Verified |
| AC-06 | The paired Book teaches working local programs | 17 fences, deliberate failures, HTML and EPUB, in-app rendering and navigation | Verified |
| AC-07 | Direct local callable contexts supply the declared instance | Parameter and return cells of the 24-case matrix, consumed checked output | Verified |
