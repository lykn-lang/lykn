# S04 · Fresh guide-only author packet

Assigned author: fresh OpenAI Luna 6 High context, forked without conversation
history. CDC has supplied no syntax examples or reference solution. This is
an authorship/validation witness, not guide implementation or acceptance.

Worktree: `/Users/oubiwann/lab/lykn/lang/.worktrees/p03-a22-constructors`.
Use the freshly built CLI at `target/release/lykn`. Read repository AGENTS
instructions, then `skills/lykn/SKILL.md` and the guides it references under
`docs/guides/`. Those are the only language references for this task. CLI help
and compiler diagnostics are allowed. Do not read implementation, tests,
examples, Book, planning, other agents' scratch/evidence, memory or outside
language documentation. Do not ask other agents for syntax or code hints.

Using only those references, independently choose names and write three small
fresh runnable Lykn programs:

1. An ordinary algebraic data type with a fielded alternative.
2. A parametric algebraic data type used with a concrete payload.
3. A nested payload that composes types rather than stopping at a primitive.

Exercise construction and inspection/selection of actual values. Choose
expected observable results before running. Check and run the source through
the documented Lykn workflow with the provided CLI. Preserve every first
attempt, diagnostic, correction and exact command/result. If a reference is
unclear, report the passage and use only these references/diagnostics to
proceed; no coaching will be supplied before your first result is frozen.
Do not copy a complete worked example unchanged or invent language support
to make a case pass.

Write only under `target/a22-s04-cdc/guide-author/`. Preserve programs,
expected outputs, actual stdout/stderr, read-path/line citations and a concise
author report there. Do not edit guides or product files. No Git writes,
dependencies, publication or other agents. No Python execution, Ruby, Fennel,
handwritten JavaScript helpers, Node or research tools in another language.
Any new helper logic must be Lykn-only ignored scratch; direct CLI/file
operations are sufficient. Generated compiler output may be retained.

Return the files read, exact commands/exits, expected versus actual results,
failed attempts and unresolved ambiguities. Freeze the first report and
programs before receiving feedback. The report must distinguish observed
execution from your interpretation of guide quality; CDC/lead own acceptance.
