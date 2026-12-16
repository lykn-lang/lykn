# State and macros independent verification

Exact source candidate `80fe82097e211a8db8aefca6ca54f0c012f8cb84`
on `codex/project10-surface-examples`, in the managed
`lykn-project10-surface-examples/lang` worktree. Independent review
context `p10_starter_review` (Luna 6/high) is separate from CC
`p10_starter_cc`. CDC independently ran the real CLI and owned the full
repository and core-corpus gates.

| ID | Disposition and evidence |
| --- | --- |
| CM-01 | Pass at the corrected pin. Only four known files are added. The independent review identified an incorrect closure attribution at `48a64b1a`. [Iteration 01](cc-prompt-iteration01.md) corrected that header and separated the PAIP original-source and MIT notice dates in the account and planner. Reviewed comments match the pinned provenance. The seven previously approved goldens are byte-identical. |
| CM-02 | Pass. The actual Lykn CLI `check`, `lint` and `run` produced the defined outputs on the existing compiler and Deno runtime. The final refinement changed comments only. Existing compiler unused-binding advisories on member-use bindings and the macro-only helper remained visible. |
| CM-03 | Ready for Operator review. Real stdout formatter previews differ and all SHA-256 source values were unchanged. The [layout comparison](artifacts/layout-review.md) captures splitting and reader shorthand changes at the reviewed revision. |
| CM-04 | Pass. The exact source pin and scoped diff checked cleanly. Full `make check` exited zero from the space-free checkout. |

## Runtime and composition receipts

The three files with corrected provenance produced byte-identical compiled
JavaScript before and after the comment-only refinement.
CDC verified each of the four files through the real `lykn check` and
`lykn lint`. The Deno-backed same-file macro stage required the approved
shell escalation in this environment. The exact same CLI and source ran
with the ordinary entry points and no permission flags added to Lykn.
The full gate at the final pin counted 1,592 suite tests with 73 steps and
482 documentation tests, with build, lint and Rust tests passing.

In the same checkout CDC ran all eleven Arc 01 examples through
`bin/lykn run examples/surface/<example>.lykn`, passing `12` for the
factorial CLI. Every command exited zero and each stdout line matched its
accepted or proposed oracle. This includes the new macro's exact
`["false first","true first","true second","first body","second body"]`
trace. User review of the four proposed layouts is still open.

Additional actual-source controls on the pre-comment revision used
private copies of the affected examples. A caller mutated its child-ID
array and the fish's captured count stayed 1. Withdrawing -1 rejected
and left the balance at 10000. An operation whose second prerequisite
deleted the first was rejected; the input facts still contained only
the seed. Code and these outcomes carry forward through the comment-only
correction.

## Review boundary

The four core lessons are ready for layout review. Arc 01 has the
combined runnable source candidate and retains the existing infrastructure
boundary. Golden adoption and Arc 01 closure await the Operator's
layout decision.

## Operator decision

The previously open layout gate closed when the Operator accepted the
four exact layouts at `80fe8209` on 2026-12-13. The source pin and
hashes were rechecked. The approval applied to the reviewed revision,
including the checked provenance correction.
