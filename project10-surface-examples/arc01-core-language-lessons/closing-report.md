# Core language lessons close

Arc 01 delivered eleven runnable, human-reviewed Lykn examples at local
source revision `80fe82097e211a8db8aefca6ca54f0c012f8cb84` on
`codex/project10-surface-examples`. They use the existing toolchain.
The Operator accepted the final batch's macro shorthand and planner
indentation and authorized continuing into host idioms.

| Slice | Delivered capability and approval |
| --- | --- |
| [01 · Starter examples](slice01-starter-examples/closing-report.md) | FizzBuzz, Church numerals and factorial CLI. Three approved source files pinned at `256a11fa`. |
| [02 · Data and collections](slice02-data-and-collections/closing-report.md) | Geometry, folds, scripted guessing and native record querying. Four approved source files pinned at `9be05b5f`. |
| [03 · State and macros](slice03-state-and-macros/closing-report.md) | Closure objects, account snapshots, short-circuit macro and bounded goal planner. Four approved source files pinned at `80fe8209`. |

## Composition and verdict

CDC ran unmodified `make check` at the exact final pin from a space-free
checkout. It passed build/lint/Rust, 1,592 suite tests with 73 steps, and 482
documentation tests. CDC then ran all eleven standalone examples from that
checkout, using argument `12` for factorial. Each command exited zero and
matched its expected stdout. A separate Luna 6/high reviewer reproduced the
eleven-example corpus at the same source pin. The exact source contains the
seven previously accepted files with matching bytes plus four new approved
files. This closes [CL-01 through CL-03](ledger.md).

The known compiler unused-binding advisories are visible in the affected
runs. The current formatter previews differ from the approved layouts.
The seven earlier golden files and the four new golden files are pinned by
the corresponding layout records. Issue #10 owns formatter behavior,
width policy and fixture wiring.

## Bubble-up to Project 10

The three slices supply every portable core-language lesson allocated to
this arc. No candidate needed new infrastructure. The source pivots were
the exact bounded teaching examples in the slice plans. The
[arc history](arc-plan.md#version-history) records their approval sequence.
Arc 02 can use the same direct-run, provenance and layout-review method
with native host APIs. The project roadmap keeps its original scope.
The local source branch and #10 golden reference handoff are the delivered
integration state. [CDC retrospective](cdc-retrospective.md)

The separate Luna 6/high reviewer used a private space-free Git archive
with real Lykn 0.6.0 and Deno 2.9.6. Eleven checks, eleven lints and eleven
runs exited zero, and all stdout matched. Six runs emitted the known
compiler unused-binding advisories. The macro used the scoped Deno launch
path. The reviewer confirmed the seven earlier golden paths were unchanged.
