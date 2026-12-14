---
project: project10-surface-examples
status: active
version: "1.3"
planned-release: null
depends-on: []
blocks: []
related: [project08-maintenance, project07-core-library-research]
---

# LFE-inspired Lykn surface examples

Build a set of runnable, hand-formatted lessons in `examples/surface/` by
adapting the portable parts of LFE's example collection to surface Lykn and
the JavaScript host. The same authored files will be the default-width
formatting reference for [Lykn #10](https://github.com/lykn-lang/lykn/issues/10).

The [source inventory and port design](source-inventory.md) records the
disposition of all 22 tracked LFE example files, pins both source baselines,
and maps each included lesson to a target and observable result. The
[project ledger](ledger.md) defines the checks across both arcs.

## Scope and definition of done

- Deliver the selected examples as readable surface Lykn programs with a short
  explanation, a reproducible Lykn CLI invocation, and an observable result.
  Retain upstream path, revision, authorship and applicable notices for adapted
  material. Identify intentional semantic changes, especially where JavaScript
  numbers, errors, collections or scheduling differ from Erlang.
- Use the existing Lykn toolchain, surface forms and standard JavaScript or
  Deno APIs. Each lesson must run on its own with deterministic inputs or a
  finite demonstration. A candidate that needs new infrastructure is discarded.
  That includes a compiler or formatter fix to make the example run, new
  dependencies, services, package scaffolding, compatibility layers, runtimes,
  test infrastructure, and an Erlang VM at execution time. Native in-process
  objects, promises, ports and data URLs are available building blocks.
- Supply a first hand-reviewed reference set early. Across the corpus, cover
  compact forms, typed function heads, keyword/value grouping, multiline values,
  multi-clause functions, nested patterns and calls, templates, Unicode comments,
  quasiquote and splicing. Keep an instructive reason for every form in its
  example. Attribute observed formatter problems to the relevant specimen.
- At a pinned source revision, independently reproduce the documented behavior
  of every accepted example, check their syntax, and run the existing
  `make check` gate. Keep exact commands and outcomes in the closing evidence.
  Hand the accepted corpus, formatting observations and pinned revisions to
  [Project 08 Slice05](../project08-maintenance/slice05-formatter-layout/slice-plan.md).
  That slice owns formatter behavior, width policy, write/check verification
  and formatter test wiring.

## Roadmap

| Arc | Capability and intended destination | Inputs and completion |
| --- | --- | --- |
| [Arc 01 · Core language lessons](arc01-core-language-lessons/arc-plan.md) | Runnable functions, data, closures, macros and a small CLI in `examples/surface/`. First useful increment is FizzBuzz, Church numerals and the factorial CLI. | Refresh the source pins, confirm provenance for adapted material, then review the first examples for behavior and layout before handing them to #10. Continue with the other Arc 01 inventory entries. |
| [Arc 02 · Host idioms and corpus handoff](arc02-host-idioms/arc-plan.md) | Runnable Fetch and in-process messaging lessons in `examples/surface/`, followed by a combined corpus review and #10 handoff. | Build on the Arc 01 conventions. Confirm the examples demonstrate real host behavior without new infrastructure. Review all accepted files as a set and hand off the exact source revision and coverage map. |

## Workflow and current status

Planning lives in `.worktrees/planning` on `planning`, under
`project10-surface-examples/`. Arc 01 began in Autonomous Mode with its first
three examples. Arc 01 closed with eleven approved goldens. Arc 02 is active.
Source integration and release target are pending. The
[starter slice](arc01-core-language-lessons/slice01-starter-examples/slice-plan.md)
records the implementation, independent review, source pins and layout gate.

The Operator renewed Autonomous Mode for the remaining portable examples in
both arcs on 2026-12-13, with Sol 6.1/high CDC and separate Luna 6/high
implementation and review. Review each batch with the Operator before
adopting it as #10 goldens. Projects 08 and 10 retain their separate source
responsibilities. The current batch is the
[final Arc 02 batch](arc02-host-idioms/slice02-ring-fish-handler/slice-plan.md),
which brings the verified runnable corpus to seventeen examples. The final
three layouts await Operator review and #10 adoption.

When authorized, use the standard Two-Contributor Workflow unless the
Operator selects another arrangement. Plan the next arc in detail when it
approaches execution. Independent verification uses `cdc-verification.md`
under that default arrangement. For separate issue lanes, keep this project's
source edits under `examples/surface/` and coordinate the reference revision
with the #10 owner. Compatibility layers, formatter fixes, changes
to the existing example corpus, distribution, release promotion and GitHub
actions are outside this plan's delivery scope.

## Version history

- 2026-12-13 v1.0. Created the roadmap, LFE dispositions and #10 handoff.
- 2026-12-13 v1.1. Opened the first three examples in Autonomous Mode through
  Operator layout review before #10 golden adoption.
- 2026-12-13 v1.2. Recorded renewed scope for the remaining portable examples
  in both arcs, with individual golden review gates.
- 2026-12-13 v1.3. Closed Arc 01 at its approved source pin and opened
  the first of two native host batches. The source inventory remains
  the project-wide scope reference.
