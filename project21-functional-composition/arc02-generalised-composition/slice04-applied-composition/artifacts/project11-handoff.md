# Project11 handback · adapting the next step

[Arc06](../../../../project11-adt-research/arc06-option-result-and-propagation/arc-plan.md) · [Trace](trace.md) · [Typed boundaries](typed-boundaries.md) · [Compiler intake](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md)

2026-12-27. Return to the API discussion with a working comparison.
Keep RP-01 and RP-03 open. No standard Option or Result package,
propagation form or release decision is implied.

## Start with one application

Use the explicit generic implementation and the type-local mapping in
`examples/surface/applied-result-composition.lykn` on the language
task at 274e9c35. Run it from a clean checkout using the release branch
compiler at 87359a59 with
`bin/lykn run --no-prompt --cached-only examples/surface/applied-result-composition.lykn`
after building. This example starts from decoded values. It leaves
parsing and actual file I/O to their existing owners.

```lykn
(bind (:function ((:RetryError :number)) (:ConfigError (:RetryError :number))) wrap
  (fn ((:RetryError :number) problem)
    (ConfigError:InvalidRetries problem)))
(bind (:function (:number) (:Result :number (:ConfigError (:RetryError :number)))) check-count
  (fn (:number n) (map-error (validate n) wrap)))
(bind run (>=> lookup check-count))
```

This excerpt uses the preceding declarations and the lexical operator
import. Lookup returns a number or a configuration error. Validation
can fail with a retry error. Map that one error to the configuration
type inside check-count. The caller can now join these stages without
knowing how either one represents failure. The type of run is string
to Result of number and ConfigError of RetryError of number.

## The smaller API

- Keep one value-first and-then implementation per owner. Expose
  it with the owner for checked source consumers. Declare
  `:implements ((>>= and-then))` once. Offer the lexical operator
  import for immediate bind and derived composition. No separate
  owner-specific composition operation is needed here.
- Keep map-error for explicit adaptation and ordinary map for changing
  successes. Use ordinary composition when the next function should
  inspect the entire wrapped answer. Preserve the separately reviewed
  fold and eager and lazy fallback decisions.
- [Drop `and-then-with`](source-review.md). A private three-argument research control
  `(adapt-next (lookup "high") validate wrap)` produced exactly the
  same outputs and calls as the two-argument method, selected bind
  and saved composition on all four routes. Its implementation still
  needs to choose which branch receives the wrapper. The named adapter
  can instead be reused for a single value and a saved chain.
- Keep the direct constructor spelling as a design target. A concrete
  callback including the original cause works. Removing the typed
  wrapper from the generic example does not. The additional parameters
  in these teaching ADTs are evidence of the current checked subset,
  not a commitment to make every error generic.

See `data/special/inputs` in the [delivery trial](delivery.tar.gz).
The four whole-program outputs for the three-argument candidate are
15,488 / 10,489 / 14,490 / 14,490 raw bytes in native, stripped,
Public and browser order. The two-argument control measures 13,341 /
9,485 / 12,988 / 13,046. These sizes include local definitions and
differing generated identifiers. They cannot predict a library bundle.
The language-level import itself has [separate cost evidence](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/api-and-cost.md).

Duncan's review remains open. Compare the typed wrapper with the
concrete constructor in Chapter 13. Decide how much type annotation a
reader should need at this boundary. Retain the previous Book outline
on bifunctors. Handle the generic compiler gaps before promising the
shorter spelling to JSON or YAML consumers.
