---
project: project03-language-evolution
arc: arc07-scoped-let
slice: slice01-surface-compiler
status: closed
planned-release: unassigned
depends-on: []
---

# Surface let in both compilers

An ordinary Lykn program can evaluate a sequential, immutable local
`let`, with existing binding patterns and a private body. The native
CLI and public JavaScript compiler preserve existing declaration, kernel,
macro and completion behavior. The surface reference and repository
skill teach the resulting contract at this revision. The [design](../artifacts/scoped-let-design.md)
owns syntax, semantics, editorial scope, and book sidebar.

## Execution preflight

- The Operator selected Autonomous Mode on 2026-12-13 for the first
  compiler slice. The endpoint is this slice's independent acceptance.
  The broad example and book work remains in the later increments.
- Coordination is Operator-selected Sol 6.1/high. Implementation and
  independent review are Operator-selected GPT-6 Luna/high in distinct
  contexts. The independent reviewer consumes an immutable candidate
  and reproduces evidence separately from the implementer.
- Source home is `.worktrees/scoped-let`, checked out as
  `codex/scoped-let` at `0ad9890341de5350f9da662a52d8a9bd0f91ac70`.
  This is the inspected local `release/0.6.x` base. The release branch
  and the Project 09, Project 10 and Issue 13 task homes have other
  owners. The planning home is branch `planning` at
  `.worktrees/planning`. No external integration or CI trigger is
  part of this slice.
- The binding-list grammar reuses untyped and typed grouped entries,
  with zero or more bindings and one or more body forms. Same-list
  duplicates carry forward the grouped diagnostic. Legal outer
  shadowing and the existing reserved-name rules apply.
- Source ownership is the implementer alone in the dedicated task
  worktree, with separate review snapshots. See [assignment](cc-prompt.md)
  for implementation paths, focused oracles and the allowed receipts.
  CDC owns this planning open set. [Slice ledger](ledger.md)

## Readiness and closure

The assignment ties the source form, binding target projection,
scope traversal, emission before target visibility, and compatibility
checks to the inspected native and public compiler entry points.
Nested lexical regions are the worked emission recommendation. The
implementation must verify that its use of those regions handles
typed bindings and existing result/control-flow positions. Those
semantics are acceptance criteria independent of lowering strategy.

Deliver a scoped local commit, real compile and execution witnesses,
the canonical `make check` result, and an independent disposition
against the exact candidate. CDC owns the closing retrospective.
The distinct kernel, guides, examples and book gates remain visible
in [the arc ledger](../ledger.md).

## Resumed assignment

The Operator resumed the first compiler slice in the same Autonomous
Mode with Sol 6.1/high coordination and separate Luna 6/high
implementation and review. Source was clean at the original base
when work paused and remains at that pin on resumption. The full real
baseline `make check` completed successfully (1,660 corpus tests,
75 steps and 482 documentation tests, plus Rust, build and lint).

[Iteration 01](cc-prompt-iteration01.md) supplements the original
assignment with the approved built-in expansion. The source contract,
files and execution endpoint are those of the initial slice.

[Iteration 02](cc-prompt-iteration02.md) corrects a name in the
shadowing oracles. The existing reserved rules make `do` a rejection
control. Positive controls are `bind` and `array`.

## Candidate and dispatch correction

Candidate `15196ca1` passed focused checks. Its full gate exposed an
old strict-mode expectation for the bare scalar JavaScript declaration.
Test-only follow-up `0065d26f` updates that assertion. Independent review
then confirmed a real defect at `15196ca1`. A valid surface binding list
starting with `array` or `object` overlaps the legacy kernel-shape probe.
[Iteration 03](cc-prompt-iteration03.md) narrows surface dispatch to the
actual source grammar and retains the kernel paths. Both earlier
commits and any gate outcomes are historical evidence. The release
branch advanced separately. Review remains on the original task base.

[Iteration 04](cc-prompt-iteration04.md) batches a second confirmed
defect into the current correction. A zero-binding `let` must still
own a lexical region. CDC reproduced public JS statement leakage and
value failure, and native direct-tail redeclaration, at `15196ca1`.

[Iteration 05](cc-prompt-iteration05.md) adds the reproduced macro
default-expression regression to this same correction. The native and
public source paths must expand the executable leaves of binding patterns.
The dispatch correction's raw-kernel controls now include patterned
`.lyk` declarations and patterned numeric `for` initializers in
`.lykn`, both reproduced on the old and initial candidate compilers.

The corrected candidate `634e41263056528994c99130ba1a1ef94c162acf`
passed the implementer's focused gates and mirror checks.
[Iteration 06](cc-prompt-iteration06.md) repairs a Clippy error in
the raw role-walk loop found by the canonical gate.

[Iteration 07](cc-prompt-iteration07.md) addresses the JavaScript
results at exact `3cc670e35edf0d1c42ddb93477f0af65d1ccd22c`.
The full gate passed Rust and lint, then reported three JavaScript
failures. Two involve prior bare-kernel syntax and diagnostic tests.
One is a real loss of a sanctioned kernel mark during role traversal.

## Accepted compiler behavior

The final independently accepted source is
`28e5a22b0a91a69957d54d9fbbb1b209af76f8bf`. Build, lint, Rust,
1,673 corpus tests, 484 documentation tests and exact runtime controls
are green. [Verification](cdc-verification.md#final-independent-feature-disposition)
records the three real gate runs and [retrospective](cdc-retrospective.md)
records process observations. SC-01–04 pass. SC-05 retains an open
earlier source-commit trailer issue under the repository's Git
requirements. The source and verification pin remain the dedicated
task branch. No later increment has opened.

## Closed compiler increment

The Operator approved the local trailer repair and the remainder of
the arc on 2026-12-14 in the same Autonomous Mode. SC-01–05 are
complete. The accepted compiler tree is identical at the reworded
pin `b04652364e570cc1ca846c5f52fccae36e24caf6`.
[Commit and tree verification](cdc-verification.md#local-trailer-repair-and-close)
records the exact comparison. The release composition and source audit
continue in [Slice 02](../slice02-source-guidance/slice-plan.md).
