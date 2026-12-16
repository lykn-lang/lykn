# Finalize the approved starter layout

The Operator approved the starter layout on 2026-12-13, including the
proposed factorial usage call wrap. Start from the exact local source
candidate `1045d122f993a55381782590b200074ce72519f1` in the existing managed
`lykn-project10-surface-examples/lang` worktree on
`codex/project10-surface-examples`. Read this prompt, the [initial assignment](cc-prompt.md),
[slice plan](slice-plan.md) and [ledger](ledger.md) in full. Retain the original
assignment and its verification constraints.

Change only the usage body in `examples/surface/factorial-cli.lykn` to:

```lykn
  :body
  (console:error
    "Usage: lykn run examples/surface/factorial-cli.lykn <integer 0–100>"))
```

This is a whitespace-only source change. Preserve the string, comments and
all other source bytes. Use the real pinned Lykn CLI and Deno 2.9.6 to run
check, lint, factorial 12 and a no-argument rejection. Compare compiled JS
before and after with the real Lykn compiler. Run `git diff --check` and
commit only the factorial source file locally with the two required trailers.
Return exact SHA, commands, exits and the resulting ST-01–ST-04 disposition.
CDC coordinates independent review and the final `make check`.

Use Lykn for authored research, helper, validation, evidence-processing,
orchestration, JSON and command-construction logic. Shell is for direct
invocations and simple lifecycle. No Python execution, new infrastructure,
mocks, fake harnesses, source integration, Git identity changes or external
actions. Planning and the #10 handoff are CDC-owned.
