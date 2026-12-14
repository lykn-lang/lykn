# Scoped let compiler slice ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SC-01 | One sequential, body-scoped surface form works in native, public JS and applicable embedded paths | Exact runtime value/effect oracle, nested and single/empty lists, typed entries and destructuring defaults/rest/discards, normal users' CLI paths | correctness-grade | SL-01 | open | | One grammar and reader |
| SC-02 | Initializers, body, nested closures and diagnostics respect binding identities | Real outer-shadow result, no temporal dead zone from lowering, legal form names, reserved names, same-list duplicate diagnostic and no scope leak | correctness-grade | SL-02 | open | | Include colliding emitted names and initialization order |
| SC-03 | Completion and kernel compatibility survive | Actual early return and loop transfer in supported positions, async where supported, existing declarations and kernel escape/kernel loop paths | correctness-grade | SL-02, SL-03 | open | | Inspect real generated code only as secondary evidence |
| SC-04 | The immediate guides and skill describe the exact tested immutable contract | Read docs against compiler behavior and canonical docs tests | serious | SL-04, Operator | open | | Book and broad source audit are later increments |
| SC-05 | Source is scoped, linear, and verified independently at its exact revision | Diff, mirrored source check, focused real check/compile/run and canonical make check, review and retrospective | serious | SL-01–04 | open | | Task branch delivery |
