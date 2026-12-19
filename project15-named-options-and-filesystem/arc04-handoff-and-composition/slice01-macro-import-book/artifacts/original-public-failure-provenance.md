# Original public observer failure

Report-only transcript excerpt from the original tool result in the author
session. No separate raw stderr file was captured for that first attempt.
The original invocation used `deno run -A --no-config
/private/tmp/p15-book-lesson/public-check.mjs`. It exited 1. The tool result
displayed the following output verbatim.

```text
error: Import "astring" not a dependency
  hint: If you want to use the npm package, try running `deno add npm:astring`
    at file:///private/tmp/p15-book-lesson/public/packages/lang/expander-core.js:9:26
```

The original observer is preserved as public-check-original.txt. The later
successful Lykn-authored observer and its generated output have separate
receipts. No new dependency was installed.
