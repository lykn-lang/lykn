---
project: project08-maintenance
slice: slice04-source-module-imports
status: closed
planned-release: null
depends-on: []
---

# Source-module imports through project workflows

Primary owner of [GitHub #11](https://github.com/lykn-lang/lykn/issues/11).
Active in Autonomous Mode. Apply the [programme contract](../project-plan.md).

## Useful result and preserved scope

The two-file `a.lykn` importing `./b.lykn` and calling exported `greet` must
work through supported source-run and staged-package workflows without manually
changing the source to `.js`. Today's issue retest at 2d0470ea reports the suffix
still survives into generated a.js and cannot resolve; the .js workaround works.

[P02 Arc16/S03](../../project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice03-cli-scaffold-package-runway/slice-plan.md)
already delivered recursive traversal and workspace run routing. Do not erase
its original acceptance or treat that as proof of source-suffix resolution.
[P02 Arc06/S05](../../project02-language-toolchain-alignment/arc06-cross-project-dep-ergonomics/slice05-n1-test-resolution/ledger.md)
protects registry/bare/subpath specifier preservation. Both are compatibility
inputs, not a reason to leave this report unowned.

## Design decisions and verification

CDC must settle the source-to-output module contract against current source:
compile graph versus source-aware import rewriting; relative .lykn/.lyk support;
workspace/member boundaries and standalone entrypoints; nested paths, static
reexports and dynamic-import policy. Preserve unknown/external .js/.ts, bare,
registry and macro specifiers; do not blindly replace string suffixes. Resolve
extension ambiguity, traversal outside package roots, missing targets and cycles
with deterministic diagnostics and no successful broken staged artifacts.

Deliver the selected minimum useful route, tests and docs together. Required
acceptance: original two-file fixture prints `hi` via workspace `lykn run`,
`lykn build`, `lykn dist`, and the still-supported deprecated `build --dist`
alias; staged code checks and runs in a fresh consumer. Add nested/transitive
and missing-target controls, preserved .js/registry imports, graph/cycle policy
tests, and consistent compiler-path behavior wherever transformation occurs.
Standalone support must be tested or explicitly diagnosed/documented; silently
claiming it from workspace success is not acceptable. If sizing needs separate
workspace and standalone slices, retain every criterion under named child owners
before issuing implementation. Keep compiled output under target/.

Out: general package-manager redesign, imported ADT ABI, arbitrary bundling,
changing external import semantics or silently dropping a supported command.

## Re-entry and exit

Select after source-contract decisions and overlap review with CLI/package work.
The current implementation assignment is recorded below.
Evidence goes in `artifacts/` only when needed. Exit requires all [SI rows](ledger.md),
independent fresh-consumer verification at the final source revision and a
correction/addendum to the older broad relative-import claim. Integration and
GitHub closure remain explicit later actions.

## Parallel handoff for Project 09

**First executable result.** On the refreshed `release/0.6.x` baseline,
capture the issue's relative `.lykn` failure beside the `.js` sibling
control in a scratch workspace. Then deliver the approved workspace mapping
through run, build and dist, with the source unchanged and a fresh staged
consumer. Extend the same solution through the existing SI ledger rather
than taking workspace success as standalone proof.

**Likely ownership.** CLI source-to-output routing, package staging and
focused run/build/dist consumer tests. Inspect `crates/lykn-cli/src/dist.rs`
and the current run/build dispatch before choosing the common point that
knows source and output identity. Prefer resolving against actual known
workspace source targets and preserving external imports. Resolve
standalone, dynamic-import and diagnostic policy during source-ready design.
Keep any shared CLI/config edits coordinated with #10. #9 owns compiler
pattern internals separately.

**Project 09 handoff.** Report whether the ticket fixes a gap consumed by
Project 09's real `lib/htmx` fixture. Keep the source suffix result distinct
from `lib/` staging and selective package exports. Suggested task branch
`codex/lykn-11-source-module-imports`.

## Active assignment, 2026-12-13

The Operator selected #11 in Autonomous Mode with GPT-6.1 Sol/high for CDC
and separate GPT-6 Luna/high implementation and independent review. The
isolated source branch is `codex/lykn-11-source-module-imports` at upstream
`release/0.6.x` base `641618012a3fe7b9f3d097431be9963ff621d2e6`. The managed
task worktree is `lykn-11-source-module-imports/lang`. Planning stays here.
Project 09 is executing separately. Local source commit and verification are
in scope. Release integration, push and ticket closure have separate authority.

CDC reproduced the exact two-file failure at that source using Rust 1.97.0
and Deno 2.9.6. Both build and dist emitted `./b.lykn` in `a.js`. Workspace
run failed with module not found. Changing only the source suffix to `.js`
printed `hi` and preserved the valid staged import.

The [assignment](cc-prompt.md) defines the source/output boundary. Workspace
run, build and dist support static relative Lykn imports and re-exports within
one member. ESM cycles keep their normal semantics. Standalone source run
reports an actionable error when it encounters a relative Lykn module it
cannot build. Standalone compilation and the in-memory public compiler
continue to emit the written specifier. Preserve supported JS, TS, bare,
registry and compile-time macro imports. For computed runtime specifiers,
document that callers must use a runtime-resolvable path.

## Assignment history

| Date | Assignment | Predecessor | Disposition and evidence |
| --- | --- | --- | --- |
| 2026-12-13 | [`cc-prompt.md`](cc-prompt.md) | Initial | Returned at `d3d6eaee` and lint follow-up `20a2dabf`. The original source graph, fresh consumer, and referenced warm-removal checks pass. Independent review reproduced a nested cross-member bypass. The full gate exposed a same-stem collision in the existing real plugin provider fixture. |
| 2026-12-13 | [`cc-prompt-iteration01.md`](cc-prompt-iteration01.md) | `cc-prompt.md` | Returned at `dce44d8b`. Nested runtime routes and plugin fixtures passed. Independent review reproduced one stale child copy through macro-only warm staging. |
| 2026-12-13 | [`cc-prompt-iteration02.md`](cc-prompt-iteration02.md) | `cc-prompt-iteration01.md` | Accepted at `4e9cefec`. The warm macro regression and complete gate passed. |

The final assignment was `cc-prompt-iteration02.md`. Luna 6/high independently
verified the final commit and CDC reconciled the four ledger rows.
The locally committed candidate is
`4e9cefec985ce54ab1a50a21c48d7bba9641bfba` on
`codex/lykn-11-source-module-imports`. See the [closing report](closing-report.md),
[independent verification](cdc-verification.md), and
[retrospective](cdc-retrospective.md). Release integration and closing
GitHub #11 require separate authority.

## Version history

- 2026-12-13 v1.0: Own #11's source-suffix gap separately from accepted run routing.
- 2026-12-13 v1.1: Prepared the isolated parallel handoff for Project 09.
- 2026-12-13 v1.2: Opened Autonomous Mode delivery with a reproduced baseline and a scoped source-to-output contract.
- 2026-12-13 v1.3: Issued iteration 01 for declared nested-member ownership and the collision exposed in the live plugin fixture.
- 2026-12-13 v1.4: Issued iteration 02 for the warm macro-staging duplicate found during independent review.
- 2026-12-13 v1.5: Closed the locally verified candidate after independent review, a clean full gate and a fresh Deno consumer replay.

## Release integration, 2026-12-13

The Operator approved merging and pushing #11 to GitHub `release/0.6.x`
and closing the issue. The branch contains
[`f0504067`](https://github.com/lykn-lang/lykn/commit/f0504067475ba9772b7a861082e1bab8774624e3)
with a fresh passing exact-merge gate. See the
[release verification](artifacts/reproduction-and-verification.md#release-integration-2026-12-13).
