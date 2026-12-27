# S03 · Tooling and first-party consumers

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

Start after the independently accepted S02b reader checkpoint. Own RC-04 in the
compiler task worktree. Preserve the existing test intent, including
negative cases that target deeper rules. The new grammar must not mask
the diagnostic under test. The skill, guides and Book belong to S04.
Use the [assignment](cc-prompt.md) against S02b instead of S02 for the
corpus diff. Recheck both the declaration structure and the literal
prefixes in formatted source. Preserve intentional reader test controls.

Lead pinned 4f0a55e1 after independent S02b review. [S03 accepted locally](closing-report.md)
at 97cf6271.

[Correction 01](cc-prompt-iteration01.md) narrows the origin checks for
ordinary non-lists after four pre-existing Rust assertions caught a
diagnostic regression. Preserve those assertions. Track the classifier
change apart from fixture edits. The Rust API doctest must also construct
the new list field. Preserve the first full run, including test-environment
failures, and use an external temporary root for the authoritative run.

[Follow-up 02](cc-prompt-iteration02.md) restored a separate Book fence
isolation assertion after initial acceptance. Verified at ecebfc3f.
