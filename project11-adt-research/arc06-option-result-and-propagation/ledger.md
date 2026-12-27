# Arc06 Option, Result and propagation ledger

2026-12-27. [LD-04 and LD-05](../../project03-language-evolution/arc23-local-type-derivation/ledger.md) own the
payload and constructor cases. [PV-02 and PV-05](../../project03-language-evolution/arc24-polymorphic-values-and-partial-application/ledger.md)
own singleton and partial preservation. These are separate from the
open package and propagation decisions below.

2026-12-27. [Final source decision](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md) supersedes the hold below.
Drop `and-then-with`. Keep conversion explicit in the next stage.
The policy for constructor callbacks is settled. Implementation evidence
and the remaining RP decisions are outstanding.

2026-12-27. [Source review 1](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/adapter-review.md)
settles the example's two concrete error types and the distinct generic
reader. Apply the caller and domain principle to future library design.
Checked constructor callbacks remain under discussion.

2026-12-27. [Project21 returns the applied comparison](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/project11-handoff.md).
Keep RP-01 and RP-03 open. A typed adapter inside the next stage
works. The generic constructor callback and ordinary payload proofs
still need compiler work. The three-argument helper remains on hold.

2026-12-23. RP-01 and RP-03 retain [the FP comparison](../../project21-functional-composition/artifacts/design.md)
as design input. Hold `and-then-with`. Review the typed retry case
when Project21 returns. Keep every RP row open.

2026-12-23. [S01 controls](slice01-local-result-design/ledger.md)
verified. The [decision draft](slice01-local-result-design/artifacts/contract.md)
remains unapproved. All parent criteria remain open.

2026-12-23. [S01](slice01-local-result-design/ledger.md) is open for
RP-01 and the design/baseline portions of RP-06/07/08. No API
approval or propagation implementation is implied.

2026-12-20. [R1 and R2](../../project03-language-evolution/artifacts/parametric-delivery.md#library-and-language-consumers)
receive prelude migration and propagation. Preserve optional package
ownership and the unchanged file comparison separately.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| RP-01 | Optional API and local propagation contract are accepted | Actual concrete Result and filesystem/decoder cases, review of owner recognition, failure values, effect/return target and error conversion decisions | correctness-grade | DD-17, Arc02 proposal, Project07 operator discussion | open | [A/B/C approval pending](slice01-local-result-design/artifacts/contract.md) |
| RP-02 | Concrete Result propagation preserves lexical completion | Actual independent success/error cases including once-only evaluation, later effects skipped, correct callable target and applicable async/contracts/cleanup across native/public checked/stripped | correctness-grade | DD-17, observed Project07 probes | open | — |
| RP-03 | Canonical optional libraries have a coherent typed, package-level API | Real native/public consumers, typed payload transformations and callbacks, nominal module identity and declared optional package behavior | correctness-grade | Arc02 proposal, Arcs04–05 | open | — |
| RP-04 | Imported generic propagation preserves type and error relationships | Actual typed success/error paths and incompatible-result/explicit conversion controls in supported positions and async/compiler/module routes | correctness-grade | RP-02/03, Arc05 generic interfaces | open | — |
| RP-05 | File/decoder consumer composition satisfies the agreed language and library contract | Representative Project07 filesystem/JSON result pipelines, exact error/value/effect checks, optional delivery and independently reviewed Guide/Book and operator source feedback | serious | Operator, Project07 research goals | open | — |
| RP-06 | Propagation behaves like the reviewed explicit control | Replay the [matrix](arc-plan.md#propagation-contract) on local and imported owners, including nested returns, cleanup order, contracts, async rejection, lookalikes, exceptions and unsupported positions. | correctness-grade | S01–02 and S04, PG-07 | open | [Explicit controls](slice01-local-result-design/cdc-verification.md) only |
| RP-07 | Optional imports replace phantom prelude assumptions | Pin the original D-2612-SOME result, name Project03 migration owner and test missing imports, local shadows, migrated examples and independent package graphs through real execution. | correctness-grade | S01 and S03, Project11 Arc01 | open | [Baseline](slice01-local-result-design/artifacts/prelude.md) only |
| RP-08 | Typed file handling preserves the control's behavior and failure context | Replay unchanged AT-01 separately from sync and async typed applications. Compare own keys, destination bytes, write failures, missing/null/invalid data, exact error cases, paths and causes through all four teaching stages. | correctness-grade | Project07 AT-01, Project15, S05 | open | [Reader](slice01-local-result-design/artifacts/reader.txt) only |
