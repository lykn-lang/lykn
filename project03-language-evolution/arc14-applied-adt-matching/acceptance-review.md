# Arc14 acceptance review · 2026-12-22

**Held on PA-03.** A selected payload has a known type, but strict
Public and browser compilation can defer an incompatible typed binding
to runtime. The [arc contract](arc-plan.md) requires static rejection.
This also prevents full PA-04 parity. The [three slice results](ledger.md)
stand for their tested cases. Leave the arc open and withhold the L3
handoff to Project11.

The released compiler branch contains `5b895dcd23c02cd6c585ded44525483c4b51ed63`.
The [Book publication](artifacts/acceptance/publication.md) put
`9c769baf9405f0ae01360d013f4afa51acae874e` on main and verified Pages
and the EPUB. Both lessons remain valid. No compiler changes, new
language forms, budget amendments or subsequent arcs were authorized
by this review.

## Smallest failing case

```lisp
(type (Option T) (Some :T value) None)
(bind (:Option :number) reading (Option:Some 0))
(console:log (match reading
  ((Option:Some grams) (do (bind :string wrong grams) wrong))
  (Option:None "none")))
```

`grams` is a number, including when it is zero. The type error belongs
at the use of `grams`, before emission. Native check and both emission
modes report the conflict at 4:48. Strict Public, the browser API and
the classic bundle emit JavaScript that throws
`TypeError: bind 'wrong': expected string, got number`. Both the ordinary
and selected frozen profiles reproduce it. The example has no alias,
mutation, guard, host value, nested pattern or unresolved type argument.

Putting the same bad binding directly at the end of the arm makes
every compiler reject it. Changing the prefix annotation to `:number`
works and prints `0`. The [coordinator replay](artifacts/acceptance/prefix.tar.gz)
repeats the native and strict dist Public comparison. See the
[independent matrix](artifacts/acceptance/independent/README.md) for
the additional routes and the composed example.

## Decision by claim

| Claim | Decision and evidence |
| --- | --- |
| Entry | Met. [Census](artifacts/migration-census-close.md), [priorities](artifacts/migration-priority-review.md) and [producer pins](../arc15-frozen-outer-adt-producers/artifacts/promotion-receipt.md) still apply. |
| PA-03 · typed fields | **Held.** The mismatch above violates the selected-arm typed `bind` contract. A runtime exception cannot substitute for this check. |
| PA-03 · coverage and guards | Supported within the [Slice 02 scope](slice02-nested-evidence-guards/cdc-verification.md). The [retained controls](slice03-producer-boundaries/artifacts/closure/README.md) establish behavior with 28 replacement sources and surviving probes. Historical identity of the missing 31 sources remains unknown. |
| PA-06 · boundaries | Supported within the [Slice 03 scope](slice03-producer-boundaries/cdc-verification.md). Moving a host write before the reconstructed Option goes into Result conservatively loses the applied fact. No stale admission was observed. Preserve that order as a separate control. |
| PA-07 · erased ABI | Supported. Fresh [consumer replay](artifacts/acceptance/consumers.tar.gz), [cost comparison](artifacts/acceptance/cost/README.md) and pinned compiler size pass. Selected unused frozen output still costs bytes. |
| PA-04 · composition and teaching | **Partial.** Publication, repository checks and [retained composition](artifacts/acceptance/composition/README.md) passed. Independent composition found the same PA-03 miss inside a nested Result. Parity remains open. |

## Re-entry

The [repair brief](artifacts/acceptance/repair.md) defines the smallest
next increment and its regression checks. Repeat the failed claims
and rerun the affected gates on the resulting pair before closing.
Keep the [verification record](cdc-verification.md) and historical
receipts intact. C1 may use its existing entry prerequisites. Its L3
acceptance dependency remains open. No general Result propagation,
imported generic evidence or library acceptance follows here.
