# CC assignment · Arc08 S02

Work only on the formatter and its fixture/test files in the existing
Lykn source task worktree. This slice follows accepted S01. Read this prompt,
the slice plan and its ledger in full, then the parent plan's Surface proposal
and the #10 formatter baseline scope. Load Lykn guidance and applicable Rust
and testing guides. Read `render_source_expr_at_limit`, the existing source
preservation and comment paths, and the relevant formatter CLI integration
tests before edits. Return the exact candidate commit and tested commands,
outputs and limits. Independent review is a separate context.

Use the normal source-preserving formatter. Retain a compact group on one
line when it fits. In a wrapped group prefer one clause per line, with
sibling clause opening parentheses aligned. A long value or updater may
wrap within its clause. Preserve useful existing manually broken lines and
all comments, literal spellings and groups. Keep the two new forms symmetric.
Use existing layout helpers and change only the minimal grouped-form
path needed. Verify malformed input handling through the usual formatter
parser and respect quoted and macro-data protections already in the formatter.

Add focused actual formatter CLI or unit goldens at the default and a narrow
width with a compact group, wrapped clauses, long nested updater/value,
an inline/list comment and extra updater arguments. Include a grouped form
in a callback. Check two writes converge, check-mode exit and read-only
behavior, and real compilation and runtime equivalence for valid before
and after input. Execute the existing formatter preservation suite and
keep established example goldens.

You own formatter paths only; other contributors share the repository.
Commit explicit paths using both trailers without changing Git identity.
No external actions. Research tooling is authored in Lykn. Use shell and
CLI only for direct invocation and simple filesystem lifecycle. No Python
execution or alternative scripting-language research tools are authorized.
