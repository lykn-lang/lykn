# Size options for the compiler

[Arc01](../arc-plan.md) · [Early observations](s02-early.md) · [Decision](../slice02-stored-function-signatures/cc-prompt-iteration01.md)

Duncan retained the 112 KiB hard cap. Complete the S02 functionality
and measure the candidate first. If it fits, leave the work below dormant.
If it does not, open a separate focused size increment before S02 acceptance.
Keep the entry point, module and runtime contracts and existing measurements.
The cost of exact signatures belongs to ordinary compilation. Moving them
to the optional graph reader would change the user-facing language.

## Preflight

I inspected repeated sections of 12 compiler files at f388e149 on
lang/.worktrees/p21-a01-callbacks, codex/p21-a01-callbacks. The
[Lykn scan](repeated-lines.lykn) reports overlapping six-line windows
after trimming indentation, using a length threshold and excluding
several common comment markers. This identifies code to read. It cannot
establish bundle inclusion, equivalent semantics or expected savings.
Gzip often compresses repetitions efficiently already.

From the source root, compile the scan with the real release binary to
target/p21-lead/repeat.js, then run

```text
deno run --no-config --allow-read=packages/lang target/p21-lead/repeat.js packages/lang/{expander-core,compiler,classifier,reader,surface-helpers,surface-type-context,binding-projection,binding,protected-host,source-binding-transport,type-interfaces,lexical-regions}.js
```

The scan against a fresh export of f388e149 reproduced the staged leads.
Prioritize the smallest coherent change with a credible independent test.

1. **Stored callable facts in expander-core.js.** Review repeated signature
   registration, preparation of fixed parameters, exact vs generic
   invocation and typed local binding checks. Prefer one representation
   of a proven fixed signature. Keep fresh generic instantiation separate.
   Preserve lexical environments, abrupt exits, effect invalidation,
   annotation provenance and the two-origin error diagnostics.
2. **Callable preparation in classifier.js.** Compare Fn and anonymous
   generator setup at lines 859 and 1027. Share parameter preparation
   where identical, while retaining yield instrumentation, capture order
   and ordinary tail-return handling. Also review the two recursive
   default/rest pattern cases in literalizeDiscardAliasKeys, around
   1519 and 1542. Only object alias keys receive normalization.
3. **Other leads only if needed.** IfLet and WhenLet at 787 and 822
   share their first binding steps. Keep the two branch result rules
   and source-specific errors distinct. Scope and sequence handling
   under try at expander-core.js 1025 and 1337 must preserve the
   difference between structural catch/finally and ordinary child uses.
   Avoid a general expansion rewrite.

## Evidence to require

Freeze the exact functional input, including a diff if still uncommitted.
Compare each isolated change with its immediate predecessor and with the
whole functional candidate using the existing pinned DD-37 check. Keep
the 27,906-byte historical reference separate from the S01 and S02 inputs.
Keep improvements only when readable and justified. Never trade diagnostics,
source maps, safety checks, known call routes, declaration identity,
dependency policy or tested semantics for bytes. No metric adjustment,
obfuscation, precompression or shipping work to a hidden dependency.

Use unchanged positive and negative cases, aliases and captures. Compare
emitted output, error locations/messages, operation order, and runtime
behavior. Include relevant existing regression suites for any touched
form, full make check, committed citations, the 144 observations and
independent remeasurement. Report raw, minified and gzip. A green cap
alone cannot settle functional acceptance.
