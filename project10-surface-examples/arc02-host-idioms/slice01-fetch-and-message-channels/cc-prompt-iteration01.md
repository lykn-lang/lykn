# Apply the Operator's nested async layout

The Operator selected a standalone async wrapper with its complete func
indented beneath it on 2026-12-13. Preserve the [initial assignment](cc-prompt.md)
and apply the requested layout to all three async functions in
`examples/surface/fetch-sequential-and-concurrent.lykn` at exact candidate
`45af7b2273aaf519f7d677eed8fa84c8c8287d8e`. Use the existing managed source
worktree and branch `codex/project10-surface-examples`. Edit only this file.

Use the following shape. Preserve tokens, comments, strings and blank-line
structure, and leave no trailing spaces.

```lykn
(async
  (func read-body
    :args (:string url)
    :returns :string
    :body
    (bind response (await (fetch url)))
    (await (response:text))))
```

Indent other forms relative to their parent exactly as in the existing
bodies. Compare compiled JS before and after with the pinned real CLI,
and rerun real check, lint and run with Deno 2.9.6. Expected stdout is
unchanged. Use git diff --check and commit only the one source file with
the two required trailers and normal hooks. Send exact candidate SHA
and observed exits. CDC handles independent review and the full gate.
The batch remains a layout proposal until the Operator confirms adoption.

Use Lykn for authored helper, validation, evidence-processing,
orchestration, JSON and command-construction logic. Shell is for direct
invocations and simple lifecycle. No Python execution, mocks, fake
harnesses, new infrastructure, Git identity changes or external actions.
