# Compatibility baseline acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HB-01 | The frozen surface and upstream tests form a complete, versioned definition of parity | Independently reconcile manifests, source/docs/test rows, explicit version and release-form decisions | correctness-grade | HT-01 | open | | Finite denominator with reverse links to cases and owners. |
| HB-02 | The real comparison substrate distinguishes wrong output and preserves browser behavior | Reproduce the same upstream flow on pinned browsers, observe real request, swap and SSE lifecycle, and show a changed expected result is rejected | correctness-grade | HT-02/03 | open | | Pin recipes and observed results. Record any browser matrix gap. |
| HB-03 | The planned source, interop and publication shape is executable on Lykn | Check bounded compiler/build specimens and actual staged imports or document an actionable dependency before Arc02 | serious | HT-04 | open | | Resolve dual browser distribution, effect and optional graph questions. |
| HB-04 | Real `lib/htmx/` workspace builds and stages a package with usable root and `./sse` entrypoints | Run actual Lykn build/dist, exercise a compiled sibling and both exports in a fresh staged consumer, inspect three import graphs and a failing control | correctness-grade | HT-04, Operator 2026-12-13 | open | | Arc01 exit and Arc02 entry gate. #11 scope and a lib-specific gap get separate dispositions. |
