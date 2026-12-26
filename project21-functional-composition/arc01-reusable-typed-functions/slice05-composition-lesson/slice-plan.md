---
project: project21-functional-composition
arc: arc01-reusable-typed-functions
slice: slice05-composition-lesson
status: closed
version: "1.3"
---

# S05 — Teach threading, ordinary and Kleisli composition

Locally complete. See the [closing report](closing-report.md) for
commits, coverage, corrections and remaining Arc01 reader decisions.

[Arc assignment](../arc-plan.md) · [Reader decision](../../artifacts/design.md#composition-spellings) · [Ledger](ledger.md) · [CC assignment](cc-prompt.md)

Give a reader the choice between applying steps now and saving them,
then show why a fallible stage needs a different join. Close the lesson
by fixing a middle argument in `format-item` and using that technique
in the same problem. Deliver a full Chapter 13 section in the Book's
contents after nil-safe threading. Keep the existing threading anchor.
Use working local functions, preserve failure identity and distinguish
nil, None, Err, zero and false. No prelude, grammar, compiler or package
changes. Arc02 owns shared typed dispatch, imports and actual delivery.

Both clean, fetched task tips match the delivered S04 commits.
Source is `lang/.worktrees/p21-a01-callbacks` on `codex/p21-a01-callbacks`
at ab1706ab. Book is `.worktrees/p21-a01-book` on `codex/p21-a01-book`
at bf31620. Planning is `lang/.worktrees/planning` on `planning`.
The lead writes Book prose and checks the combined runnable examples,
full Book fences in both contexts, HTML and EPUB, fresh source checks,
historical routes and browser budget. Keep prior BK29 and UORD controls.
CDC independently runs the changed material, checks the conclusions and
records verification and retrospective. CC implements the source and
guides. No source changes outside named task homes, no pushes. Return
RF-05 for human review. Preserve all failed and corrected conditions.

During S05 Duncan chose `>>=` for general monadic bind and requested
language-level `>=>` for libraries. Teach the relationship with local
definitions. Keep [generic delivery](../../artifacts/design.md#shared-language-contract)
separate. Verify the function name, successful zero, exact skipped-call
trace and original error identity across all four routes.

The first full run exposed an existing exact-output assertion covering
the lesson. [Correction 02](cc-prompt-iteration02.md) extends only its
expected array with the four verified rows. Preserve the original failure
and require the full suite to pass again. The initial in-flight guidance
is in [correction 01](cc-prompt-iteration01.md).
