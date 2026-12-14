# Scoped let and binding guidance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SL-01 | Standalone `let` binds sequentially, supports existing destructuring, and produces a scoped body value | Real native and public JS fixtures for ordering, exactly-once effects, destructuring/defaults/discards, single-binding scope and invalid inputs | correctness-grade | Operator 2026-12-13 | done | [Surface contract](artifacts/scoped-let-design.md#surface-contract) | Reuse the existing reader |
| SL-02 | Legal shadows, closures, and completion preserve source meaning | Test outer-name reads in initializers, same-source/different-emitted names, permitted macro/form shadowing, rejected identifiers, no scope escape, and real completion/async controls | correctness-grade | Operator 2026-12-13 | done | [Kernel and lowering](artifacts/scoped-let-design.md#kernel-boundary-and-lowering-constraints) | Separate same-list duplicate policy from outer shadowing |
| SL-03 | Existing declarations and explicit kernel behavior survive the new surface dispatch | Reproduce untyped, typed, grouped and destructured `bind` and raw and escaped kernel declarations in supported contexts. Verify backend parity and full `make check` | correctness-grade | Operator 2026-12-13, DD-58 | done | [Kernel boundary](artifacts/scoped-let-design.md#kernel-boundary-and-lowering-constraints) | Kernel `let` remains a JavaScript declaration |
| SL-04 | Repository examples, docs and Lykn skill follow the new binding guidance | Reconcile all audited surfaces and affected invocations, re-run changed lessons and docs, verify any golden pin handoff and review retained scope justifications | serious | Operator 2026-12-13 | open | [Teaching policy](artifacts/scoped-let-design.md#teaching-policy) | Coordinate Project 10 and #10 |
| SL-05 | The book teaches the new scope narrative and its examples execute against the accepted compiler | Review Chapter 4 and book-wide dispositions, run the whole book doctest gate and the mdBook build, and verify links and source/book pins | serious | Operator 2026-12-13 | open | [Book revision](artifacts/scoped-let-design.md#audit-and-book-revision) | Book changes belong in the book repository |

SL-01–03 are verified against the first slice's exact task-source
review. [Final runtime evidence](slice01-surface-compiler/cdc-verification.md#final-independent-feature-disposition)
records the acceptance, known diagnostic boundary, and remaining
slice Git metadata issue. SL-04 and SL-05 retain the wider source
and book obligations.

The compiler slice closed after the
[trailer repair](slice01-surface-compiler/cdc-verification.md#local-trailer-repair-and-close).
Slice 02 updates the audit to include the 17 surface lessons now
in the release branch. The historical #10 golden snapshots stay
pinned. Any adoption of revised examples as formatter expectations
has its own owner and acceptance.
