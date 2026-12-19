# S02 JSON file authoring ledger

2026-12-18 split: FM-01 and FM-02 remain in S02. FM-03 and FM-04
are transferred unchanged to [S03](../slice03-json-module-authoring/ledger.md).
FM-05 is divided into FM-05F below and FM-05M in S03; both are required
for the original combined criterion. Each original criterion was open
at transfer. Arc02 AE-02–06 remain open until their full scope is verified.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| FM-01 | JSON file edit changes only n in the value tree and retains exact keys | Successful read/write plus parsed original/output and complete J-08 key comparison | correctness-grade | AT-01, J-01/08 | open | — |
| FM-02 | Expected read/parse failures preserve an existing destination | Malformed/missing input, exact result and pre/post physical file bytes under declared permissions | correctness-grade | AT-01, J-03/17 | open | — |
| FM-05F | Original file authoring, formatting, assertions and references survive | Original AT-01 response and source, fixed file matrix, actual loaded references, source check/lint and paired formatting/behavior with default/stripped conditions | correctness-grade | Original FM-05, AE01, L-06/07 | open | — |
