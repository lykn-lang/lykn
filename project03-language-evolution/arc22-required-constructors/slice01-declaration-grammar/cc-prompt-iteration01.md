# S01 correction 01 · focused diagnostic fixtures

Execute this refinement of [the initial assignment](cc-prompt.md), then
return evidence to Sol CDC. The original arc, slice and DG-01–05 ledger
remain binding. Lead preserves candidate 1 in the index, tree
`db4b15a50cd58cc4838ed1caf57bec64b9049bca`; leave this correction unstaged.
No Git writes are delegated. This is correction pass 1 of the five-pass limit.

## Reproduced findings and exact repair

1. Lead ran `cargo test -p lykn-lang --lib -- 'classifier::'
   'binding::tests::'` with the task Cargo profile. It produced 312 passed,
   1 failed (`target/a22-lead/all-classifier-binding.log`).
   `classifier/forms.rs:5094` still builds a positional type fixture in
   `test_void_value_annotations_are_rejected_but_return_void_is_allowed`.
   Its actual error is now `type requires :constructors (First Second)`,
   masking the intended `:void is only supported in :returns` assertion.
   Wrap that test's existing constructor with the required keyword and list.
   Preserve the exact specific `:void` diagnostic assertion. Do not change
   production semantics or sweep other fixtures.
2. `test/forms/required-constructors.test.js` has three owner, arity and
   exhaustiveness controls that assert only `Error`. Assert their actual
   relevant diagnostic strings as well. Preserve the sources and prove that
   they fail for the intended ownership/arity/coverage reason.
3. Its quote/export/object test checks only a generic output string and
   `typeof output`. Separate the controls enough to prove the export
   reference remains a reference, the inline declaration still exports its
   established binding, and `:type` / `:constructors` object keys retain
   their values. Inspect intended generated export bindings and execute the
   object witness through existing test facilities. Verify the quoted
   positional payload remains unchanged and never becomes a declaration.
   Standalone quote currently emits `quote(type(Legacy, First, Second))`;
   it has no demonstrated standalone runtime semantics. Compare its emitted
   payload with the baseline, or use a supported macro witness. Do not add
   quote runtime semantics or execute an undefined `quote` as a positive.

CDC inspected these actual tests and the lead failure. Candidate 1's six JS
tests and narrow 9+1+1 native tests plus the CLI test independently passed;
that evidence remains valid for production code while the directly affected
fixtures and assertions need fresh verification. The broader classifier
failure is a real uncorrected focused test failure, not an acceptance waiver.

## Readback, validation and return

Read this prompt, the named failing test and the relevant focused JS tests
fully. Reconfirm source branch and frozen index identity with read-only Git
commands, state the intended fixture/assertion repairs in your own words,
then proceed. Reuse loaded original domain/testing guidance; reload anything
not reliably available. The Rust parser must remain fallible for malformed
source, and tests must retain specific diagnostic expectations.

No Python execution is permitted. All authored research/evidence tooling must
be Lykn; no Ruby, Fennel, handwritten JS research helpers, Node or new
dependencies. Existing Rust and JS product-test languages remain allowed.
No legacy grammar, conversion code, broad fixture refresh, module composition
or teaching changes. Only the exact focused test repairs above are authorised.

Run `cargo fmt --all -- --check` after any needed formatting, the complete
classifier plus binding filters together, the focused CLI test, and all six
focused JS tests. Use `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0
CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR=target/a22-cc`; serialize heavy
builds with the lead and CDC. Use the existing Deno config/import map. Report
exact commands, exits, counts and new diagnostic assertions, preserve failures,
and freeze the corrected candidate without staging it. Return production-code
unchanged confirmation and the correction diff identity. Lead owns plan/ledger
closure and all Git writes; CDC independently reviews this correction.
