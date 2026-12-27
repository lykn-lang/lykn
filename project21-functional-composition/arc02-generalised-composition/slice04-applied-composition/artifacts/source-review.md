# Applied composition · source review disposition

On 2026-12-27 Duncan completed the joint GC-04 and LC-04 walkthrough
and **dropped `and-then-with`**. The private control remains in the
[comparison](project11-handoff.md). It supplies no extra sequencing
behaviour in the reviewed case. There is no public three-argument
helper, additional overload or deferred implementation assignment.

Keep the conversion in the stage that knows what its error means.
For example, adapt validation failures inside `check-count`. If
`lookup` already failed, preserve that same error and skip validation
and conversion. Use `(>>= (lookup key) check-count)` for an answer now
and `(>=> lookup check-count)` to save a reader for later. A library
author can expose value-first `and-then` and name it once in
`:implements ((>>= and-then))`. Neither consumer needs an extra argument.

## What Duncan approved

1. [Keep domain errors concrete](adapter-review.md). Parameterise the
   reason when the caller chooses it.
2. [Fielded constructors](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/constructor-values.md)
   are functions with checked signatures derived from their declarations.
3. Zero-field constructors are immutable singleton values. Calling one
   is an error.
4. [Derive only a unique answer](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/local-type-evidence.md).
   Explain missing and conflicting evidence separately.
5. Resolve a definition from its own evidence. Later uses cannot type it.
6. [Prefer `:->`](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/function-type-spelling.md)
   for exact function types. Retain the exact `:function` alias and
   the distinct bare callable guard.
7. [Partial application](partial-polymorphism.md) fixes what the supplied
   arguments determine and preserves sound remaining polymorphism.
8. An immutable alias of `Option:None` can retain the declaration's
   polymorphism. This supersedes rejecting an unspecialised alias.
   An explicit specialisation stays fixed.
9. [Optional assistance](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/return-assistance.md)
   adds only proven missing returns. Preserve parameters, explicit contracts
   and the distinction between reporting, preview and writing.

The [named and saved reader](named-reader.md) belongs in the Book.
The [compiler findings](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md)
still require implementation and independent replay. This records reader
judgement for A5 and T4. A2, broader project acceptance, package delivery
and the remaining Project11 propagation decisions stay open.
