# Arc06 Option, Result and propagation ledger

2026-12-23. [S01](slice01-local-result-design/ledger.md) is open for
RP-01 and the design/baseline portions of RP-06/07/08. No API
approval or propagation implementation is implied.

2026-12-20. [R1 and R2](../../project03-language-evolution/artifacts/parametric-delivery.md#library-and-language-consumers)
receive prelude migration and propagation. Preserve optional package
ownership and the unchanged file comparison separately.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| RP-01 | Optional API and local propagation contract are accepted | Actual concrete Result and filesystem/decoder cases, review of owner recognition, failure values, effect/return target and error conversion decisions | correctness-grade | DD-17, Arc02 proposal, Project07 operator discussion | open | — |
| RP-02 | Concrete Result propagation preserves lexical completion | Actual independent success/error cases including once-only evaluation, later effects skipped, correct callable target and applicable async/contracts/cleanup across native/public checked/stripped | correctness-grade | DD-17, observed Project07 probes | open | — |
| RP-03 | Canonical optional libraries have a coherent typed, package-level API | Real native/public consumers, typed payload transformations and callbacks, nominal module identity and declared optional package behavior | correctness-grade | Arc02 proposal, Arcs04–05 | open | — |
| RP-04 | Imported generic propagation preserves type and error relationships | Actual typed success/error paths and incompatible-result/explicit conversion controls in supported positions and async/compiler/module routes | correctness-grade | RP-02/03, Arc05 generic interfaces | open | — |
| RP-05 | File/decoder consumer composition satisfies the agreed language and library contract | Representative Project07 filesystem/JSON result pipelines, exact error/value/effect checks, optional delivery and independently reviewed Guide/Book and operator source feedback | serious | Operator, Project07 research goals | open | — |
| RP-06 | Propagation behaves like the reviewed explicit control | Replay the [matrix](arc-plan.md#propagation-contract) on local and imported owners, including nested returns, cleanup order, contracts, async rejection, lookalikes, exceptions and unsupported positions. | correctness-grade | S01–02 and S04, PG-07 | open | — |
| RP-07 | Optional imports replace phantom prelude assumptions | Pin the original D-2612-SOME result, name Project03 migration owner and test missing imports, local shadows, migrated examples and independent package graphs through real execution. | correctness-grade | S01 and S03, Project11 Arc01 | open | — |
| RP-08 | Typed file handling preserves the control's behavior and failure context | Replay unchanged AT-01 separately from sync and async typed applications. Compare own keys, destination bytes, write failures, missing/null/invalid data, exact error cases, paths and causes through all four teaching stages. | correctness-grade | Project07 AT-01, Project15, S05 | open | — |
