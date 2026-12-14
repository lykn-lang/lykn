# Guard usefulness acceptance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| GU-01 | Guarded prior rows do not falsely make later guarded or unguarded rows unreachable | Rust regressions plus native false-guard check/compile | correctness-grade | Project11 EX-04 / NE-C13 residual warning | open | | Current guarded rows remain checked |
| GU-02 | Authentic subsumption warnings, incomplete errors and runtime progression remain correct | Unguarded→guarded and duplicate warnings; guard-only rejection; real runtime fallback/first; structural controls | correctness-grade | Existing native contract | open | | Structural/public corrections held |
| GU-03 | Book chapter10 §4 teaches delivered behavior with paired evidence | Defined authored source/output/negative witness; focused lisp fences; mdBook and actual reader review at pinned source/Book revisions | correctness-grade | Project11 Book delivery | open | | No wider coverage promises |
| GU-04 | Required source gates and independent review pass without drift | make check, exact source/generated review, separate CDC replay, local source/Book commits and scoped clean state | correctness-grade | AGENTS / Autonomous | open | | No integration/publication |
