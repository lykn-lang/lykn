# L1 · private declaration acceptance

On 2026-12-21 the paired implementation passed [the integrated gates](../artifacts/gates.md).
The [native](cc-return-native.md) and [Public](cc-return-public.md)
implementation reports precede that final run. The final graph
assertions executed successfully on the pinned compiler.

The two compilers recognize ordered, lexical parameters. A field may
refer to its own parameter, a visible concrete owner, a builtin, or a
fully applied local family. Repeated names in distinct owners stay
independent. Parameter names use their original spelling. The graph
checks regular self recursion without unfolding it. Inter-owner cycles,
unknown types, malformed parameters and missing or extra arguments
fail during declaration checking.

The private boundary admits direct strict type-declaration modules.
Parameterized families disappear from JavaScript and declaration
output. Their concrete neighbors keep their ordinary behavior. This
boundary leaves no unchecked factory for a caller to extract by alias,
dynamic property or export. Macro calls in ordinary value positions
still expand. See the [control programs](../artifacts/replay/README.md)
and [earlier failures](../artifacts/replay/iteration-notes.md).

[Book §§10.2 and 10.8](../artifacts/book.md) connect the declaration
rules to real runnable concrete examples. No implicit library or
generic value API is introduced. Hold publication.
