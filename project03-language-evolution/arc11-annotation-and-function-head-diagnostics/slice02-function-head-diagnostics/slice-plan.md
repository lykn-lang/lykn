---
project: project03-language-evolution
arc: arc11-annotation-and-function-head-diagnostics
slice: slice02-function-head-diagnostics
status: complete
version: "1.1"
planned-release: null
---

# L0b · head diagnostics

[Closed privately](closing-report.md). The direct lesson is in §7.1
where the reader learns the declaration. §10.2 handles return types.

Reject malformed function names before they reach the native binder. Retain valid ordinary heads, aliases, exports, kernel escapes and definitions produced by macros. Check named function variants and parity with strict Public. Preserve diagnostic source location.

[Assignment](cc-prompt.md) and [gates](ledger.md). Pair Chapter 10
with the existing function lesson, showing a failing input and its
working correction. Preserve release and preview boundaries.
