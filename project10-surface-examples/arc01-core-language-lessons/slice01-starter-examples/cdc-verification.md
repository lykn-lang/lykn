# Starter examples independent verification

Review context `p10_starter_review`, GPT-6 Luna/high, separate from
`p10_starter_cc`. CDC reconciled the review and owned the full repository
gate. Candidate `1045d122f993a55381782590b200074ce72519f1`. Assignment
`cc-prompt.md` from planning commit `0252c19a`. The independent reviewer
extracted the committed source into a space-free scratch checkout and ran the
real pinned Lykn CLI with Deno 2.9.6 and a private Deno cache.

| Row | Evidence and disposition |
| --- | --- |
| ST-01 | Compared exact committed files and origin notices to the four pinned upstream sources. Three standalone files, with built-in Deno and JavaScript APIs. |
| ST-02 | Reproduced check/lint and direct runtime outputs for FizzBuzz and Church numbers. Reproduced 0, 12, 25 and 100 factorial successes and the seven rejection classes, including trailing whitespace independently of CC’s leading-whitespace control. |
| ST-03 | Reproduced all three formatter differences and byte preservation across stdout previews. [Layout proposal](artifacts/layout-review.md) is ready for Operator review. Golden adoption remains pending. |
| ST-04 | Inspected the narrow candidate commit and ran `git diff --check`. CDC's exact-candidate rerun of `make check` passed in a temporary clone. |

CDC's initial `make check` from the managed worktree exited 2 at
`scaffold_runway`. Its message showed a macro import using
`Application%20Support` as a filesystem component. CDC reran the unchanged
gate from a space-free scratch clone at the exact same commit. The scaffold
test passed there, and the entire gate exited zero, including Rust tests,
1,592 suite tests with 73 steps, and 482 documentation tests. This is
evidence of the exact candidate on the tested path. The managed-path failure
remains recorded.

CDC independently used `(func exact :args () :returns :bigint :body (BigInt 1))`
and called `exact` with the pinned compiler and real runtime. It exited 1 with
`return value expected bigint, got bigint`. Changing the return annotation to
`:any` printed `1` and exited zero. The lesson uses the working annotation.

## Review boundary

The runtime candidate, source scope and layout evidence are ready for Operator
review. Arc 01's first layout decision and adoption as #10 goldens are still
open. Planned subsequent lessons, width policy and tooling remain separate
delivery items. No change to the arc roadmap was required.
