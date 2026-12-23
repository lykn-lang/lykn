---
project: project03-language-evolution
arc: arc14-applied-adt-matching
slice: slice03-producer-boundaries
status: complete
version: "1.1"
planned-release: null
---

# L3.3 · producer boundaries and composition

The Operator opened Slice 03 on 2026-12-22. Start from the
[promoted Slice 02 pair](../slice02-nested-evidence-guards/artifacts/promotion-receipt.md),
compiler `36da0b14` and Book `92919b4`. Use Sol 6.1/high for CDC and
independent verification and Luna 6/high for CC. Work on
`codex/p03-a14-s03-producer-boundaries` and its paired `-book` branch.
The approved temporary browser cap is 108 KiB.

## Delivery order

1. Check the same Source with the ordinary writable producer and
   `frozen-outer-v2` selecting one exact local owner. Test direct and
   aliased writes, an opaque callback, the frozen own slot and a
   separately mutable child. Exercise authentic cases and a copied or
   host-authored plain tagged value with an explicit fallback. Test the
   typed use and runtime read as separate controls. Preserve existing
   monomorphic and conditional-pattern behavior.
2. Pin a captured-value validation and reconstruction example before
   adding any checker treatment. A numeric check must test JavaScript
   type and exclude NaN. Execute accepted and rejected inputs with
   assertions both checked and stripped. Reconstruction establishes
   fresh evidence for the new value. Earlier aliases keep their own
   proof state. Ask before changing the proof or syntax contract beyond
   the existing arc plan.
3. Pair Book §10.8 and Chapter 14 with the verified behavior. Teach
   stable outer fields, mutable referents, structural fallback, and
   the exact supported validation boundary. Distinguish an explicit
   check that remains in the generated code from a generated assertion.
4. Compose both producer profiles with erased JavaScript, actual
   declaration consumers, legacy forms, and real package build/dist
   outputs. Retain the Slice 01 and 02 controls, run `make check`, and
   rerun the pinned browser gate before any close.

Keep imported and generic package evidence with the separate module
milestones. Promotion and wider proof or representation changes retain
their own authorization. Start with the producer boundary checks.

## Assignments

- [Initial CC brief](cc-prompt.md)
- [Ledger](ledger.md)
- [Iteration 06 · native frozen wrapper](cc-prompt-iteration06.md).
  The Operator assigned OpenAI Luna 6 High CC and Sol 6.1 High CDC
  in Autonomous Mode for this repair and independent validation.
  Continue on the task branch above at `725bccc4`. CDC reviews the exact
  diff in a detached checkout and records the verdict under
  `artifacts/native-wrapper/` on `planning` in `.worktrees/planning`.
  Local commits only. Keep promotion, Book and slice closure separate.
- [Iteration 07 · ordinary writable alias](cc-prompt-iteration07.md).
  The Operator selected OpenAI Luna 6 High CC and Sol 6.1 High CDC in
  Autonomous Mode for the native repair and independent validation,
  continuing at `ade5f1bc` on the same branch. Separate CDC checkout,
  exact diff review and replay under `artifacts/ordinary-alias/` in
  the planning worktree. Same local commit and promotion boundaries.
  The [standalone-call comparison](cc-prompt-iteration07-public.md)
  reproduced the same alias issue on both JS entries. A second Luna 6
  High CC covers their shared checker and tests in the same task tree,
  disjoint from native Rust. Sol 6.1 High CDC verifies both patches.
- [Iteration 08 · composition](cc-prompt-iteration08.md). Two Luna 6
  High CC contexts own separate ABI and cross-route evidence. Sol
  6.1 High CDC verifies independently. The coordinator records Book
  and combined results under `artifacts/composition/` on planning.
- [Iteration 09 and conditional 10](cc-prompt-iteration09.md). The
  Operator authorized Autonomous Mode for the native cross-arm repair,
  independent validation, then typed match results only after green.
  OpenAI Luna 6 High CC implements. OpenAI Sol 6.1 High CDC independently
  reviews. The coordinating session owns gate decisions and local commits.

### Compiler integration after iteration 10

The Operator authorized a linear refresh, release fast-forward to the
verified candidate, validation, GitHub push if green and exact-commit
CI monitoring. Autonomous Mode, collaboration-framework 3.2.0. The
initial fetch matched local `release/0.6.x` at `36da0b14`. The clean
compiler task tip `5b895dcd` is ten commits ahead without merges.
Planning started clean at `bbaa0996`.

The coordinator owns the release checkout `lang/.worktrees/0.6.x`,
full check, pinned size, planning records and publication decision.
OpenAI Luna 6 High CC owns a fresh behavioral replay and publishing
tests in the task checkout. OpenAI Sol 6.1 High CDC independently
reviews the range and validates the integrated revision in a detached
checkout. Use AGENTS, the [accepted evidence](artifacts/typed-match/README.md)
and the [prior repair](artifacts/cross-arm/README.md). No Python
execution is permitted. Use Lykn for authored helpers and validators,
with shell limited to direct CLI invocation and file lifecycle.
No source edits, Book or planning push, package publication or slice
closure in this integration.

### Iteration 11 · teaching and historical coverage

The Operator authorized Autonomous Mode to review the Book, resolve
the historical regression evidence gap and close Slice 03 only if
green. The [current assignment](cc-prompt-iteration11.md) uses
OpenAI Luna 6 High for CC and OpenAI Sol 6.1 High for independent
CDC. Stop at the slice boundary. Local Book and planning commits only.

Completed December 22, 2026. The [report](closing-report.md) and
[CDC acceptance](cdc-verification.md) cover the released compiler
branch and unpromoted Book candidate. The original 31-source packet
remains unavailable. The accepted replacement tests the documented
behavior at both compiler revisions.
