# Data and collections independent verification

Exact source candidate `9be05b5fac0b6baf5cfa204ca99512560b3863cc` on
`codex/project10-surface-examples`, in the managed
`lykn-project10-surface-examples/lang` worktree. Independent review by
`p10_starter_review` (Luna 6/high), separate from CC `p10_starter_cc`.
CDC compared the source and previews and ran the full gate. The initial
assignment and the two preserved iterations identify each reviewed change.
The Operator layout disposition is open.

| ID | Disposition and evidence |
| --- | --- |
| DC-01 | Pass. Exact scope adds the four named files. Source provenance and notices match the four LFE origins. The three starter golden files remain byte-identical. Standalone paths use existing surface forms and native host APIs. |
| DC-02 | Pass. The reviewer used real Lykn and Deno 2.9.6 in pinned scratch snapshots. Check, lint and run matched the assignment for all four paths. Prior reviewed results for byte-identical sources carry forward over the final one-line `:Shape` annotation. Geometry and guessing emit the existing unused-type advisories while their stdout and exits match. |
| DC-03 | Ready for Operator review. The [layout comparison](artifacts/layout-review.md) shows the actual source layout and baseline divergences. `fmt --check` exited 1 for the four candidates on the current formatter. Hashes matched before and after the read-only comparisons. |
| DC-04 | Pass. `git diff --check 256a11fa HEAD` verifies the scoped source diff. Unmodified `make check` at the exact final commit passed from a space-free clone. |

## Behavior and gate receipts

The focused matrix is real `lykn check FILE`, `lykn lint FILE` and
`lykn run FILE` for all four source paths. The witnessed JSON outputs
match [the four example oracles](cc-prompt.md#four-runnable-specimens).
CDC appended direct function calls to private scratch copies of the exact
geometry and game sources. Direct calls for 100 °C and 212 °F printed
`[212,100]`. A scripted guess sequence with an invalid string after the
correct guess printed `["too high","correct"]`, showing the loop never
classifies the trailing entry. Source files remained untouched.

CDC ran `make check` from a temporary exact checkout with Rust 1.97.0
and Deno 2.9.6. It exited 0 with Rust, build and lint gates passing,
1,592 suite tests with 73 steps, and 482 documentation tests. The earlier
managed-path bug is documented in the starter slice. This gate used the
same space-free path as that successful retry.

## Review boundary

All four examples are reviewable at this pin. The exact source set remains
the layout proposal. The existing unsupported-infrastructure dispositions,
original golden source pin and later arc roadmap retain their scope.

## Operator disposition

On 2026-12-13 the Operator accepted the reviewed layouts at the exact
verified pin. CDC confirmed the source tree remained clean and the four
golden hashes matched the reviewed files. The three previously frozen
sources retain their bytes. No additional source revision was needed.
The DC-03 layout gate is closed.
