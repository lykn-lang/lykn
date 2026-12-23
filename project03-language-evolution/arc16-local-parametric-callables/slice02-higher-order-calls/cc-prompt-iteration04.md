# Correction 04 · show where the callback constraint came from

The full gate passed on `d39045be`. Review still found a missing origin
under [the callable contract](../../../project11-adt-research/arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-contract.md#normal-exits-and-joins).
Native correctly rejects a callback whose computed result conflicts
with the expected type but omits where that type came from. See
`first-bad`, `last-bad` and `wrong-error` in the [replay](artifacts/teaching/README.md)
and the independent computed String control. A separate Public example
also had an invalid constructor inside the handler. Isolating just its
input disagreement shows both origins already.

Luna native CC owns a diagnostic-only correction in
`crates/lykn-lang/src/analysis/parametric_construction.rs`. Keep
the existing later diagnostic. Include relevant result parameter names,
types and earlier source positions, plus the callback's argument position.
Do not re-evaluate callbacks, match message text or change admission.
Preserve the distinction between context and the cause of an error.
Include focused regressions. Work in scratch until clearance. Apply
the [original tooling rules](cc-prompt.md). No Git or publication
changes by CC. Rerun the coordinator and independent Sol checks on
the final candidate, including the retained prior controls.
