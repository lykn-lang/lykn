# F1.3 verification ledger

| Claim | Required proof | State |
| --- | --- | --- |
| Applied producer selection | Authored private generic owner in both compilers, existing check and profile routes, generic export rejection, F1.2 compatibility | Done. [Independent verification](cdc-verification.md) |
| L2 replay | Original 24-cell matrix plus ten branch/ABI rows and held routes under both profiles with exact diagnostics and runtime oracles | Done. [Matrix receipt](artifacts/gates.md#l2-matrix) |
| Erasure and reference behavior | Cases share an owner across type arguments, one None per declaration, recursion, outer descriptors, direct and reflective writes, shared referents | Done. [Independent verification](cdc-verification.md) |
| Packages and browser | Real workspace and dist inputs, classic bundle active in-app, full suite and unchanged size gate | Done. [Runtime and compiler gates](artifacts/gates.md#distribution-runtime-and-compiler-gates) |
| Paired Book | §10.8 exact examples under both profiles, baseline fences, HTML/EPUB preview | Done. [Book receipt](artifacts/gates.md#paired-book) |
| F1/L3 handoff | Independent verification, exact profile pins, F1 composition receipt and L3 entry state | Done. [L3 handoff](artifacts/l3-handoff.md) |
