# M1 entry and design accepted · December 22, 2026

On compiler `5ddf0e40` and Book `b89c3c2`, the existing explicit producer
exports its namespace, owner token and cases. A renamed ESM value works.
The barrel loses its typed members and its ABI aliases. Native imported
patterns fail, and the Public and browser compilers ignore even an invalid
interface version. Independent [replay](cdc-verification.md) confirms the
distinction. See [CC evidence](artifacts/cc.tar.gz), including report.md,
the original trial and both runner corrections. SHA-256
`450bd7348f740e60cf38fb4ef3965ea42fa2569a170f703056953270bfc07d1a`.

Accept [the decision](artifacts/v2-interface-decision.md) and
[compatibility matrix](artifacts/compatibility.md) as the basis for
implementation. The Operator assigned [LI-01](../../arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/slice-plan.md)
first. Resume M1 with the mixed readers only after that independent gate.
Neither helper trust nor managed package selection follows from the graph.
See the [retrospective](cdc-retrospective.md).
