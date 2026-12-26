# Module-level use sites on 48c6660e

[Plan](../slice02e-module-stored-calls/slice-plan.md) · [Inputs and results](s02e-baseline.tar.gz)
· [Release and CLI identity](release-48c6660e.md)

## Minimal contrast

```lisp
(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))
(? true 42 (step "tea"))
```

The call is in executable source and its argument is wrong. It never
runs. Replace the last line with any one of these alternatives.

| Final expression | Native checked and stripped | Public and browser |
| --- | --- | --- |
| Original | Both accept | Both reject |
| `(? false 42 (step "tea"))` | Checked throws at runtime. Stripped executes. | Both reject |
| `(bind x (? true 42 (step "tea")))` | Both accept | Both accept |
| `(console:log (? true 42 (step "tea")))` | Both reject | Both reject |

The lead used the release export with fresh CLI and staged JS from the
integration gate. The first 25 inputs came from the archived LS-06 packet.
Its original scorer reproduced the exact failure list. Two additional
families test composition using the same observer. Each program has
four compile observations and one distinct native check. Every emitted
program ran in Deno. The counts below report the compile routes apart
from the native checks.

| Family | Sources | Valid executions | Required rejections seen | Misses | Separate | Native check misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original (bare) | 25 | 20 | 56 | 24 | 0 | 10 |
| Paired controls (contrast) | 40 | 80 | 36 | 44 | 0 | 16 |
| Order and effects (ordered) | 15 | 34 | 12 | 12 | 2 | 6 |

The paired controls repeat twenty programs with and without a generic
neighbour. The order controls distinguish a later declaration from an
already visible binding, a `do` scope from subsequent uses, and a selected
mutation from a skipped one. The dynamic controls must print `42 7`
and `2 8`, respectively. The two separate observations are the existing
Public/browser failure to prove `x` introduced earlier in the same grouped
binding in group-good. Both native routes print 42. Preserve that
discrepancy for its own review.

## Replay

Packet SHA-256 `80bfc49802468bb8d49b1ac1e8078fa788918cdc81291fe2e99f090c8c437931`.
From a fresh extraction the following commands each exit 1 and reproduce
score-before.log and score-order-before.log respectively.

```sh
deno run --no-config --allow-read=. score.js baseline contrast-before
deno run --no-config --allow-read=. score-order.js ordered-before/observations.json
```

The initial order scorer attached a native check failure to all four
routes, doubling the apparent number of compile misses in that family.
Its output remains under initial-order. The corrected scorer counts
native check separately. No input was removed or weakened. The target
is 134 valid executions, 184 intended rejections and two retained JS
limitations in the 320 rows, with all 80 native checks scored separately.
