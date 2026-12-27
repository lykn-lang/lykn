# S03 follow-up 02 · retain the opt-in section-boundary oracle

S03 was accepted at `97cf6271` after reader repair `d7b8da60`, tree
`ddbaa45152e6869ac6ddb7bb4ea2a49ac42ee563`. Preserve that acceptance and
all earlier evidence. During final report readback CDC found one instruction
that had not reached the final expected text. Lead authorises this separate
test-only follow-up while S04 teaching continues. Lead owns Git.

## Exact finding and repair

In `crates/lykn-cli/src/doctest.rs`, function
`test_generate_test_file_opt_in_continue_resets_at_section` (~1430–1450),
the Markdown input now declares the new Color form, but its last assertion
still looks for absence of `Color Red Green Blue)\n(bind x 1)`. That old
substring cannot occur even if sections accidentally accumulate. The adjacent
ordinary-fence test already checks the complete new source correctly.

Change only the stale negative oracle to the complete current declaration,
followed by an actual newline and the second binding:

```rust
assert!(!result.contains("(type Color :constructors (Red Green Blue))\n(bind x 1)"));
```

The `\n` in the Rust source string must denote a newline in the generated
text comparison, not the two characters backslash/n. Keep the lisp fence,
section headings, two positive assertions and all original test coverage.
No generator/production behavior, new public API or broader fixture update.

## Discriminating control and return

Preserve the original source/assertion and final one-line diff in
`target/a22-s03-cc`. First run the corrected filtered test with its real section
boundary and require success. Then isolate that exact test input: temporarily
remove only its `## Section B` heading, leaving both continue fences in one
section. Run the same corrected assertion and require it to fail. Use a
temporary captured print of generated text, if necessary, to retain the actual
newline and combined source in evidence; restore that instrumentation and the
heading afterward. The final product diff remains only the intended oracle
change. Record this as deliberate mutation evidence, not an unresolved failure.

Restore the final input and rerun all doctest unit tests. Confirm the ordinary
fence and lisp-fence section resets both pass, then return the exact delta,
commands/exits/denominators and control log. Preserve the earlier accepted
candidate and CDC's missed final readback in the record. No helper reruns.

Coordinate the warm Cargo cache/profile with lead before building; do not
recreate a second cold cache under the disk limit. Refresh the actual release
CLI for final S04 checks through lead's build ownership. S04 authoring continues
in its assigned worktrees, but do not run overlapping source checks during the
temporary input mutation. No Git writes, promotion, push or publication.

No Python execution is permitted. New research orchestration/helpers remain
Lykn-only bounded ignored scratch; no Ruby, Fennel, handwritten JavaScript
helpers, Node or new dependencies. The temporary mutation is an existing
product-test input, not a new research program or shipped conversion tool.
