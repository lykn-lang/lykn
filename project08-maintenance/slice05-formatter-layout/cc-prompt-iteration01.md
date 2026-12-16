# Iteration 01 — preserve CRLF across a long-form wrap

## Intake and scope

Read this complete prompt, the initial `cc-prompt.md`, the active slice and
ledger rows FL-P1/FL-P2, and source AGENTS.md. Carry forward the collaboration,
Rust, testing and real-substrate guidance from the completed intake. Recheck
the exact task worktree, branch, clean status, and relevant source ranges
before editing. Send a short source-cited readback and scope any new material.

Use the existing task branch at exact `a6fa00b956f7f4a70fc9659319925f1a2589f619`. This is the tree
reviewed at `b1a71651f72e8998e4addb4c79478146aa825aa9` with only Git
trailer formatting corrected. Own only `crates/lykn-cli/src/formatter.rs`
and `crates/lykn-cli/tests/formatter_source_preservation.rs`. Preserve
other work, the initial prompt, and all unaffected source.

## Reproduced gap and corrective design

A long one-line ordinary list followed by CRLF has no carriage return
inside its parsed form span. The real candidate `lykn fmt` reflows the body
with new LF bytes and copies the original CRLF suffix. Both CDC and the
independent reviewer observed the mixed output. The positive long-form CLI
test checks for any newline, so the original terminal newline could satisfy
it without any reflow.

Prevent introducing conflicting line endings. Recommended checkpoint policy
is to preserve an overlong body's exact bytes when a proposed rendering
adds LF breaks in input containing carriage-return line endings. Keep useful
single-line spacing normalization in the same file when it introduces no
new line ending. Compute the condition once per source, reuse the existing
lexical before/after proof, and retain all original bytes in protected
multi-line bodies. A consistent same-EOL implementation is also acceptable
if the behavior and tests cover homogeneous and mixed inputs without
normalizing authored newline bytes. Keep ordinary LF reflow and the current
protected-form contracts. Width/configuration, general mixed layout policy,
reader/grammar, source examples and remote actions are outside this repair.

Use a real CLI integration control with an overlong one-line form ending
with CRLF and another short ordinary list in the same input. The candidate
must preserve its CRLF bytes, introduce no isolated LF, remain idempotent,
and support the short-list cleanup. Add a mixed-ending control for retaining
both original terminator kinds without introducing extra incompatible ones.
Strengthen the existing ordinary LF test to require internal wrapping or
exact expected line structure, beyond the original terminal newline.
Verify check/write paths and repeat writes in the real CLI. In the return,
show the actual pre-change mixed-EOL failure and final corrected result,
focused tests, format and diff checks, clean exact local commit and both
contiguous trailers. CDC reruns the full and formatted-runtime gates, and
the reviewer adjudicates retained evidence from the initial candidate.

No Python execution is permitted. Use Lykn for authored helper, script,
orchestration, validation, evidence-processing, JSON or command-construction
logic. Actual Rust product integration tests stay Rust. Shell is for
direct commands and simple filesystem lifecycle. Use only the real
compiler and CLI. No fake substrate, new dependency, privilege expansion,
Git identity change, source integration or publication.
