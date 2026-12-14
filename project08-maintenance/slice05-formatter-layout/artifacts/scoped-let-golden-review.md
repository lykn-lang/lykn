# Formatter golden candidates after scoped let

Review pin `fe14d206619a58aa95d6a9949b249f931be1ae5d` on the local
`release/0.6.x` branch. It contains the 17 Project 10 lessons and
the scoped-let revisions. All 17 retain the exact observed stdout
of the release baseline. The [formatter plan](../slice-plan.md)
records the already approved versions and hashes.

## Comparison with the historical references

| Set | Count | Source paths under `examples/surface/` |
| --- | ---: | --- |
| Byte-identical to their approved goldens | 4 | `church-numerals.lykn`, `fizzbuzz.lykn`, `guessing-game.lykn`, `short-circuit-macro.lykn` |
| Candidates to replace approved goldens | 10 | `factorial-cli.lykn`, `collection-folds.lykn`, `geometry-and-units.lykn`, `in-memory-record-queries.lykn`, `account-transitions.lykn`, `closure-objects.lykn`, `goal-planning.lykn`, `fetch-sequential-and-concurrent.lykn`, `message-channel.lykn`, `message-counter.lykn` |
| Candidates for first adoption from the final Project 10 batch | 3 | `message-ring.lykn`, `fish-messages.lykn`, `handler-replacement.lykn` |

The first two rows were compared by Git directly against the four
approved historical pins, each using the paths owned by that
batch. The three host candidates were compared with the previously
reviewed host pin `d80b3d07`. All three now use scoped let. Approval of
those exact layouts is still open.

## Reproduced with the release formatter

`lykn fmt --check` exited 1 and reported all 17 authored files as
unformatted. The read-only command left the release worktree clean.
Read-only previews for factorial, Fetch and goal planning became
stable when checked again. Compilation of their authored files and
previews produced byte-identical JavaScript in all three comparisons.
The previews discarded each file's comments, including the
provenance and licence notices. They also split compact function
heads and labels, and packed a scoped binding list onto a single line
when it fit the formatter's byte budget. The CLI help exposes write
and check options. Its current line-budget constant is 80, with no
width setting exposed.

## Recommended review order

1. Keep the four matching anchors. Review the smallest new layouts
   first in `factorial-cli.lykn` and
   `fetch-sequential-and-concurrent.lykn`. They cover a named
   function with aligned sequential bindings and the previously
   approved indented async wrapper.
2. Review `collection-folds.lykn` for a comment between binding
   entries and `goal-planning.lykn` for nested scopes and long
   initializers. Add a typed/destructuring specimen using the
   existing Book form `(let ((array subtotal fee) pair :number total
   (+ subtotal fee)) total)` as the readable starting point.
   Confirm the narrow and wide render before freezing it.
3. Once those shapes are agreed, review the rest of the replacements
   and the three host candidates. Keep the existing #10 function
   head and short label/value acceptance case. Include explicit
   width policy, preservation of supported comments, and unchanged
   semantics in the formatter slice.

The approved hashes are preserved. Candidate adoption and formatter
implementation remain the decisions in the existing #10 plan.

## Reviewed candidate update

The following three candidates now use the authored bytes from
`904b13a5a8564793f2c248461407a534db5e0a64` on `release/0.6.x`.
The other candidate pins and the historical golden approvals retain
their recorded provenance.

| Source under `examples/surface/` | SHA-256 | Layout to preserve |
| --- | --- | --- |
| `collection-folds.lykn` | `369ea04333abea2f874f0f99353cf36a25f94ebda7625d33ab6d99f22b297cc9` | Keep the comment between bindings and align the reducer callback and seed as sibling arguments. |
| `in-memory-record-queries.lykn` | `27fedfa0641a5fbe1fa24e44f9070baa85f578a7c0ef3794765a0c0aaa772c7c` | Align the threaded stages under the pipeline input. |
| `message-channel.lykn` | `2450122102b7eece73e4db667e6a15847848d0b4334cf6a751f758d3eefea263` | Keep listener setup before send, scope the two awaited values together, and align `finally` as a clause of `try`. |

The same thread-stage alignment correction is committed in
`threading.lykn`. Use the runnable record query for this convention in
the golden set. The older threading lesson still has the recorded
`str is not defined` runtime failure and its indentation edits produce
the same compiled JavaScript.

The repository's 19 example integration tests passed on the reviewed
source snapshot. All four edited files passed `lykn check` and
`lykn lint`. The three candidate hashes refer to the authored source,
including comments.
