# Keep ordinary names in the teaching examples

This refinement records CDC's direction to the original CC before layout
review. Start with candidate `d1c0fc4e16be806843af762b8e6c3fdf92f7a903`
on the same task branch and worktree. Read the initial assignment, slice plan
and ledger, including their source, provenance and review rules.

Use ordinary ADT names `Temperature`, `Shape` and `GuessStatus` in
`geometry-and-units.lykn` and `guessing-game.lykn`, with meaningful
annotations at their call boundaries. The pinned compiler's unused-type
advisory was reproduced with these names despite a clean `lykn lint`.
Keep the instructional names and record the advisory in the candidate's
evidence. In `in-memory-record-queries.lykn`, use an ordinary parameter
name and call Map entries through the supported computed-member syntax
`((get employee-map "entries"))` if the real CLI validation passes.
Keep all four specified stdout results, the prior three frozen sources,
notices and example scope. Keep normal compiler diagnostics visible.

Only geometry, guessing and the Map example may change. Use the real
release Lykn/Deno paths from the initial prompt to rerun check, lint,
run and formatter stdout previews for affected files. Preserve stderr and
exit codes. Run `git diff --check`, commit the exact paths locally with
both repository trailers and report the SHA promptly. CDC runs the full
gate and independent review on the final revision. The Operator layout
gate stays pending.

Use Lykn for any authored helper, validation, evidence-processing,
orchestration, JSON or command-construction logic. Shell is for direct
invocations and simple lifecycle. No Python execution, new infrastructure,
mocks, fake harnesses, Git identity changes, external actions or use as
#10 goldens.
