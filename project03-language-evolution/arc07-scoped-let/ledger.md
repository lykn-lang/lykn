# Scoped let and binding guidance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SL-01 | Standalone `let` binds sequentially, supports existing destructuring, and produces a scoped body value | Real native and public JS fixtures for ordering, exactly-once effects, destructuring/defaults/discards, single-binding scope and invalid inputs | correctness-grade | Operator 2026-12-13 | done | [Surface contract](artifacts/scoped-let-design.md#surface-contract) | Reuse the existing reader |
| SL-02 | Legal shadows, closures, and completion preserve source meaning | Test outer-name reads in initializers, same-source/different-emitted names, permitted macro/form shadowing, rejected identifiers, no scope escape, and real completion/async controls | correctness-grade | Operator 2026-12-13 | done | [Kernel and lowering](artifacts/scoped-let-design.md#kernel-boundary-and-lowering-constraints) | Separate same-list duplicate policy from outer shadowing |
| SL-03 | Existing declarations and explicit kernel behavior survive the new surface dispatch | Reproduce untyped, typed, grouped and destructured `bind` and raw and escaped kernel declarations in supported contexts. Verify backend parity and full `make check` | correctness-grade | Operator 2026-12-13, DD-58 | done | [Kernel boundary](artifacts/scoped-let-design.md#kernel-boundary-and-lowering-constraints) | Kernel `let` remains a JavaScript declaration |
| SL-04 | Repository examples, docs and Lykn skill follow the new binding guidance | Reconcile all audited surfaces and affected invocations, re-run changed lessons and docs, verify any golden pin handoff and review retained scope justifications | serious | Operator 2026-12-13 | done | [Source audit](slice02-source-guidance/artifacts/source-guidance-audit.md) | 17 Project 10 lessons exercised |
| SL-05 | The book teaches the new scope narrative and its examples execute against the accepted compiler | Review Chapter 4 and book-wide dispositions, run the whole book doctest gate and the mdBook build, and verify links and source/book pins | serious | Operator 2026-12-13 | done | [Book verification](slice03-book-guidance/cdc-verification.md) | Exact Book and compiler pins |

SL-01–03 rest on the [original compiler verification and trailer
repair](slice01-surface-compiler/cdc-verification.md) and the
[independently accepted release composition](slice02-source-guidance/cdc-verification.md#compiler-composition).
SL-04 and SL-05 completed with exact local source and Book
revisions. [Arc closure](closing-report.md) records the evidence
and the legacy threading follow-up.
