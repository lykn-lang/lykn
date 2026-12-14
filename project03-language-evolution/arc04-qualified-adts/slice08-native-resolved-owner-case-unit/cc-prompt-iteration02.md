# S08 proof correction — native handle lifecycle

2026-12-13. First correction to delivery 01. Independent Sol review of
`b44b52effcdcffa55751f286337b031efa2cad2c` found missing evidence in the
explicit unit lifecycle oracle. The source architecture review has no
blocking production finding. Do this bounded correction in the existing
`.worktrees/contract-predicate-lowering` once root returns the source/build
lease. No release or planning edits.

Strengthen the existing
`owner_and_case_handles_are_scoped_to_their_analyzed_unit` test in
`crates/lykn-lang/src/analysis/local_types.rs`. Keep the change within
test code and preserve existing separate invalid-table atomicity oracles.

- Analyze two identical actual classified native units. Capture the owner
  and case from each, clone first-unit handles, then move the first
  `AnalyzedUnit` into a new binding and use the moved unit's own forms.
  Resolve the cloned first case with its cloned owner through the actual
  private case resolver. Assert the observed case name and field name or
  annotation. Verify the second unit resolves its own case with those same
  concrete assertions. Keep both foreign rejection directions and identity
  inequalities. The existing case resolver checks the owner-bearing
  reference, so a separate mutable owner API is unnecessary.
- Run actual `analyze` on the repeated owner unit and observe the
  duplicate diagnostic without a successful unit. Run actual `analyze`
  again on fresh valid forms. Verify the fresh owner and case identities,
  successful typed payload lookup and rejection of the earlier case
  handle. The table-only helper may still show that invalid records were
  not published.

Run exact focused local types and Clippy/fmt. Commit only this test
source path with the mandatory contiguous trailers and return the
source/build lease promptly. Sol will replay the corrected candidate and
run the exact canonical full gate. Preserve all prior evidence. Use the
same no-Python or substitute-helper policy as the initial assignment.
