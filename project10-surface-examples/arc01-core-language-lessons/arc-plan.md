---
project: project10-surface-examples
arc: arc01-core-language-lessons
status: closed
planned-release: null
depends-on: []
---

# Core language lessons

Deliver the portable core-language lessons under `examples/surface/`.
The [source inventory](../source-inventory.md) names the full arc's lessons.
The Autonomous Mode assignment covered the first slice through its reviewed
layout proposal. The Operator accepted the three layouts for #10 on
2026-12-13. The remaining lessons stay at roadmap level.

| Slice | Useful increment | State |
| --- | --- | --- |
| [01 · Starter examples](slice01-starter-examples/slice-plan.md) | FizzBuzz, Church numerals and a factorial CLI, validated and approved as the first #10 golden source set | Closed locally |
| [02 · Data and collections](slice02-data-and-collections/slice-plan.md) | Geometry and units, collection folds, scripted guessing, and in-memory record queries | Closed locally |
| [03 · State and macros](slice03-state-and-macros/slice-plan.md) | Closure objects, account snapshots, local macros and a small goal planner | Closed locally |

The first increment establishes the authoring and verification convention.
Later work can reuse that convention. The
[arc ledger](ledger.md) records composition obligations.

## Version history

- 2026-12-13 v1.0. Opened the initial examples through their layout review gate.
- 2026-12-13 v1.1. Closed the initial slice locally and pinned its approved
  layout for #10. The remaining slices retain the existing roadmap scope.
- 2026-12-13 v1.2. The Operator authorized the remaining portable examples
  in Autonomous Mode with Sol 6.1/high and Luna 6/high. Opened the data and
  collections batch. Review each batch before adopting its #10 goldens.
- 2026-12-13 v1.3. Closed the data batch at its approved golden revision
  and opened the final core-language batch through its layout gate.
- 2026-12-13 v1.4. Closed Arc 01 at the approved eleven-file revision
  after independent composition. Opened the host-idioms arc.
