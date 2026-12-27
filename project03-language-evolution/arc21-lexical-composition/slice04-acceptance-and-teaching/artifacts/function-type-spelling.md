# Source review 6 · Function types

On 2026-12-27 Duncan chose `:->` as the preferred head of an exact
function type. Keep `:function` as a fully supported alias in that
position. Both spellings describe the same type.

```clojure
(:-> (:RetryError) :ConfigError)
(:function (:RetryError) :ConfigError)
```

The list groups the inputs. The last element is the result. Keep the
named declaration's `:returns` and the value threading form `->`.
Bare `:function` still promises only callability. For example,
`(:-> () :number)` promises a zero-argument function returning a number.
Omitting the signature makes neither promise.

## Implementation and teaching handoff

- Recognise the two heads in exact type positions in both compilers.
  Resolve them to the same signature before checking. Avoid global
  keyword rewriting. Preserve user spelling in source formatting.
- Test mixed spellings in parameters, returns, local bindings, nested
  signatures, generic callbacks and module boundaries. Compare emitted
  behaviour and type information. Keep arity, wrong argument, wrong
  return and malformed signature controls. Diagnose the failing type
  or call and preserve the source location.
- Preserve the [definition boundary](local-type-evidence.md) and the
  distinction between broad and checked callbacks. The
  [constructor callback finding](compiler-intake.md) needs separate
  verification even after the arrow parses.
- Teach `:->` first in the Book, Guide 06, the Lykn skill and runnable
  examples once verified. Show the supported alias alongside it. No
  deprecation, warning or migration is needed.

## Baseline before implementation

[Probe packet](arrow-review.tar.gz) with observer group `arrow-review`,
same [compiler and replay protocol](constructor-values.md) as review 3.
The source reference is `docs/guides/06-functions-closures.md` on
`codex/p21-a02-composition` at `2ee2cd78` in
`lang/.worktrees/p21-a02-composition`.

On release `87359a59`, native checked, stripped, public and browser each
ran the bare guard and exact `:function` programs and printed 42.
All four rejected the wrong argument with the exact signature. All four
rejected both arrow programs at the binding before checking the call.
The wrong argument in the arrow example therefore remains an unproven
control. This review records design approval only.

Packet SHA-256
`e4453bcecbea605ad25c80d4a63d7998c483c271b6279ecc9457ee28f63251ba`.
