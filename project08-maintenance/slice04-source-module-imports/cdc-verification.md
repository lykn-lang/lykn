# Independent verification

2026-12-13. Independent Luna 6/high reviewer, separate from the Luna 6/high
implementer. CDC transcribed and reconciled the result. Accepted exact
source `4e9cefec985ce54ab1a50a21c48d7bba9641bfba`, tree
`692c4e6ae2dfe4cd9263a2cac1a8e4fb72c5af14`, in the clean
`codex/lykn-11-source-module-imports` worktree.

| Row | Verdict | Independent evidence |
| --- | --- | --- |
| SI-01 | Verified | Literal resolution occurs at the actual codegen operand. Standalone constraints and public compiler spelling match the source. A computed `import(modulePath)` ran against its runtime `.js` path. The public writer's `Send + Sync` test passed. |
| SI-02 | Verified | Exact `source_module_imports` 10/10, including named re-export, `.lyk`, side effects, a safe cycle, staged Deno check/run, and `build --dist`. CDC reran the original issue input through all four CLI routes and a separate fresh Deno consumer against the reviewer's frozen binary. |
| SI-03 | Verified | Real controls for absent targets, traversal, source symlink escape, collisions and nested boundaries passed. Handwritten JavaScript symlink behavior stayed usable. Before/after real warm macro replay confirms only the child's own dist contains its compiled files. `plugins_project` 8/8 and `publishing_build_each_kind` 6/6. |
| SI-04 | Verified | The updated guides distinguish workspace, standalone and compiler-only behavior, and preserve historical evidence. Project 09 already passed its independent package gate using a `.js` sibling and owns `lib/` plus the selective exports. Exact full `make check` passed independently in the space-free checkout. |

## Review history

- The initial candidate `d3d6eaee` satisfied the original source graph
  and the emission-position controls. Independent review kept SI-01 and
  SI-03 open after reproducing a direct cross-member import under a
  nested declared member. An isolated earlier `cross_compiler` test
  attempt could not fetch its locked npm tooling in that environment;
  the final full gate passed the Rust and Deno suites.
- [Iteration 01](cc-prompt-iteration01.md) fixed the nested runtime and
  tooling routes and the colliding plugin fixture. At `dce44d8b`,
  independent review reproduced a warm macro stage with stale output
  under the wrong member.
- [Iteration 02](cc-prompt-iteration02.md) fixed that distinct staging
  route. The exact final candidate passed the repeated macro witness,
  affected focused suites and the full gate. CDC independently checked
  the source and tree IDs, source diff, and the original and warm source
  cases using the frozen binary. All four ledger rows are accounted for.

The [reproduction record](artifacts/reproduction-and-verification.md)
contains the tool versions, binary identity, exact revisions and full
terminal-transcript hash. It is the sole supporting artifact.
CDC reconciled the ordered assignments with the reviewer verdict and the
[implementer closing report](closing-report.md).

## Bubble-up check

This locally accepted commit delivers the #11 source suffix contract.
Integration decisions remain separate. The historical P02 Arc16/S03
workspace routing scope remains accurately described in the slice plan
and CLI guide. Project 08 owns the baseline-reproduced unreferenced
artifact finding with a concrete re-entry trigger. The other issues,
Project 09's package gate, and release integration retain their own
acceptance records.
