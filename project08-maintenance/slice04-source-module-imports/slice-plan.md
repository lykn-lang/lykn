---
project: project08-maintenance
slice: slice04-source-module-imports
status: planned
planned-release: null
depends-on: []
---

# Source-module imports through project workflows

Primary owner of [GitHub #11](https://github.com/lykn-lang/lykn/issues/11).
Planned, no executable assignment. Apply the [programme contract](../project-plan.md).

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
No implementation prompt is issued; CDC must make its recipe/source tests ready.
Evidence goes in `artifacts/` only when needed. Exit requires all [SI rows](ledger.md),
independent fresh-consumer verification at the final source revision and a
correction/addendum to the older broad relative-import claim. Integration and
GitHub closure remain explicit later actions.

## Version history

- 2026-12-13 v1.0: Own #11's source-suffix gap separately from accepted run routing.
