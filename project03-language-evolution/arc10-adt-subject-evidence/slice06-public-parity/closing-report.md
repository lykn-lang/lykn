# Strict Public coverage and delivery

2026-12-20. Private compiler `c2fdff160fb5e300373de03630dc3b5181bb5b9a` and Book `262e1d3e703366db39dd9feee9a5483d8db22d72`. [Verification ledger](ledger.md) · [Composition results](artifacts/accepted/composition.md) · [Independent checks](cdc-verification.md) · [Retrospective](cdc-retrospective.md).

## What the compiler knows

If a reader binds a `Delivery:Shipped` value to a name and matches that name, the compiler can prove that the value belongs to Delivery. It checks every declared sibling. The strict JavaScript route now follows the same local proof as the native route. It obtains evidence from the resolved declaration and the lexical binding that supplied the value. A matching property name or tag on an arbitrary object supplies none.

A value can still expose an alias even when its family cannot be proved. Consider a choice between a local value and null passed to a function. The unknown result prevents a closed-family diagnosis. The call can still expose the local value. Conversely, a call on one branch cannot invalidate a sibling's result on a path where the call never runs. A grouped mutation exposes its arguments after each assignment completes. The [review cases](artifacts/expanded-checks.md) distinguish those situations.

## What passed

* **PP-01.** The [initial census](artifacts/preflight.md) and [browser observations](artifacts/baseline.md) preserve what the previous Public compiler accepted.
* **PP-02.** On the [620-program comparison](artifacts/accepted/extended-built.json), strict Public and the browser entry reach all expected decisions. The native control for direct `:any` requires a fallback separately. Negative binding results are cached as well as positive results. Shared branches retain their own incoming edges. [The final review](artifacts/accepted/abrupt/README.md) caught a missed diagnostic when a throw made a later expression unreachable. The corrected compiler ignores that dead expression while retaining every alternative that can return.
* **PP-03.** The [production IIFE](artifacts/browser-verification.md), built and staged packages, macro expansion, embedded compiler and real consumer checks pass. The first integration run exposed four stale embedded modules. M6 passed after their contents were synchronized and rebuilt from a clean lykn-lang target.
* **PP-04.** [The Book checks](artifacts/accepted/reader/receipt.md) cover all changed lessons, the separate `:any` policy and exact diagnostics. [The extraction delta](artifacts/accepted/delta.json) shows the seven added negative programs. Guide 05 uses the Lykn fence tag. The Book uses Lisp fences.
* **PP-05.** The [integrated replay](artifacts/accepted/composition.md) covers both migration censuses, byte comparisons, the 90 KiB cap, actual build and dist, staged htmx and repository checks. No existing program required migration.

## Scope

This is the nonparametric local-family rule. A named binding carries no new evidence about imported results, generic arguments or the current type of a mutable payload. Direct `:any` remains its own native policy. The non-strict JavaScript route keeps its previous behavior. No integration or publication is part of this close.
