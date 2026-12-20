# Replaying the independent controls

Use the release, CLI, Book and Deno pins in the [release baseline](../baseline/README.md).
The [census](../census/README.md) identifies the isolated test-only observer.
Use a fresh scratch directory with the built language checkout at `release/`
and empty `fixtures/` and `target/` directories. Copy the Lykn helpers
here to that scratch root. Compile them with the release CLI and run their
outputs under Deno with the release project.json. Give the drivers access
to their own scratch files and the two real executables. All directory and
executable arguments are absolute. The original scratch paths in the receipt
identify the run and can be replaced with this layout.

1. Run [replay](replay.lykn) with scratch root, CLI and Deno paths. The
   default run writes 42 fixtures and summary.json. Run again with fourth
   argument `let-emission` to create the nine focused controls separately.
   This checks compile decisions. The [semantic assertions](assert-results.lykn)
   take the scratch root. Expect [two failures](semantic-oracle.txt) on the
   pinned compiler. Both native modes fail the shadow-value control with
   the wrong exception. Read the actual [dispatch results](../statement-let.md).
2. Run [request generation](make-observer-request.lykn) with the scratch root.
   It adds seven control sources and the built-in region suite. Run
   [CLI readback](check-observer-inputs.lykn) with root and CLI. Run the
   patched native test with LYKN_S25_NATIVE_REQUEST set to the resulting
   target/cdc-native-request.json. Run [review](review-observer.lykn) with
   the root. Compare [before correction](observer-review-before-repair.txt)
   with [the final result](observer-review.txt) and [counts](cdc-observer-review.json).
3. Only after freezing that request, copy
   [the macro probe](census-macro-span-shadow.lykn) into fixtures.
   [Generate a separate request](make-span-request.lykn) using the scratch
   root. Replay target/span-request.json using the same patched test.
   [Expected result](span-report.json) is unresolved-qualified-binding.
4. [Remap documentation](remap-extraction.lykn) to a second release and
   Book copy for independent CLI replay. [Prepare the population replay](prepare-population-replay.lykn)
   to keep the original IDs and write separate output files. Both take
   the new scratch root and original baseline scratch root. Use the
   original baseline directory as the first census argument and this new
   target directory as the second. The resulting two tables must match
   byte for byte. No prior generated output is a compiler input.
