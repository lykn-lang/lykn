# Source review 7 · Partial application preserves polymorphism

On 2026-12-27 Duncan adopted this language principle.

> Partial application preserves the polymorphism of the original function.
> Supplied arguments fix the type parameters they determine. Unconstrained
> parameters remain parametric wherever sound.

The following design sketch uses the [configuration library example](adapter-review.md).

```clojure
(bind wrap (partial ConfigError:InvalidValue "retries"))
```

The constructor takes a string path and a reason of type E. Fixing the
path leaves the full type scheme `∀ E. E → ConfigError E`. Every use of
`wrap` can instantiate E independently. Deleting any use leaves the
definition unchanged. A typed closure taking only `(:BoundsError :number)`
is a deliberate specialisation with a narrower domain.

Preserve the [definition boundary](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/local-type-evidence.md).
Only carry forward quantifiers justified by the original signature and
the checked application. Preserve constraints shared by remaining slots.
A parameter fixed by a captured argument cannot vary at the next call.
Do not generalise arbitrary unknowns or let shared mutable state acquire
incompatible types. Check both independent uses and conflicting fixed
arguments in future implementation work.

This records design approval. The [existing closure examples](../../../arc01-reusable-typed-functions/artifacts/s04-composition.md)
remain the implementation baseline. Syntax and compiler support for
first-class partial application still need design and verification.

## Source review 8 · Open question about immutable values

Should a direct immutable alias of the [zero-field constructor](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/constructor-values.md)
`Option:None` retain the constructor's scheme `∀ T. Option T`?
Each use would instantiate T separately without changing the singleton.
An annotated binding would still commit to its stated type.
This would revise the bare-binding example in review 5 while preserving
its definition boundary. The current diagnostic and historical observations
stand pending a separate decision.
