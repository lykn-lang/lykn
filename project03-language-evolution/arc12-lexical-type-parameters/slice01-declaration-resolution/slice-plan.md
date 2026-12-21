---
project: project03-language-evolution
arc: arc12-lexical-type-parameters
slice: slice01-declaration-resolution
status: complete
version: "1.1"
planned-release: null
---

# Lexical declaration resolution

[Verified privately](closing-report.md) on 2026-12-21.

Begin with the actual release reader, formatter, classification and
analysis paths. Census existing declarations and expression lookalikes.
Exercise both checked and stripped builds, Public strict and browser
compilation, legacy controls and source locations. Keep each compiler's
resolved identities observable to real tests before erasure.

1. Register owner identities and arities first. Bind each parameter by
   exact spelling and declaration slot. Allow unused slots and shadowing
   of another owner. Reject empty lists, duplicates, qualified names,
   keywords, wildcards, builtins and the declaring owner's own name.
2. Resolve each field recursively. Accept acyclic forward references,
   explicit `:any` and regular self references. Diagnose free variables,
   bare generic owners, wrong kinds and arities, `:void` fields, changed
   self arguments and cross-owner cycles at the offending syntax.
3. Preserve roles during expansion. Leave quoted data and existing
   monomorphic units alone. Reject unsupported nested declarations,
   exports and executable use without emitting generic factories.
4. Pair the guides with Book §§10.2 and 10.8. Teach the lexical choice,
   regular recursion, failure and repair, and the current staging limit.
   Execute positive fences and check negative examples separately.
5. Require independent replay, integrated repository validation and
   rendered Book review. Report gaps explicitly. Stop before L2.

See the [assignment](cc-prompt.md) and [ledger](ledger.md).
