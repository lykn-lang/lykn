# S02e — exact stored calls in module expressions

**Status** — active after [both CI runs](../artifacts/release-48c6660e.md).
Duncan selected Autonomous Mode, Sol 6.1 High CDC directing and independently
reviewing Luna 6 High CC. Work on codex/p21-a01-callbacks at 48c6660e.
Lead owns Git, full checks and higher-scale review. No new release push.
Parent [ST-02](../slice02-stored-function-signatures/ledger.md) and
[RF-02](../ledger.md) remain open. Implement before returned closures.
The initial preparation made no compiler changes.

## Why this needs its own check

```lisp
(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))
(? false 42 (step "tea"))
```

Changing only the last line changes the diagnostic on d1c82ab8.
Native check, checked compile and stripped compile accept this selected
invalid argument. The checked program throws. With assertions stripped,
it runs to completion. Both JS compilers reject the call. Make the
condition true, put the expression in a module `bind`, and **all four**
accept the invalid skipped call. Put that same conditional in a
`console:log` call or an ordinary function and all four reject it.
The old six LS-05 observations are still fixed.

[Evidence](../artifacts/ls06-composition.md) ·
[Inputs, outputs, scorer and original failures](../artifacts/ls06-composition.tar.gz)
· [Acceptance](ledger.md). Baseline is the release d1c82ab8 and the
teaching-only successor 48c6660e. Verify a fresh checkout and recheck
the release tip before assignment.

## Design for a small repair

An exact call has an argument and arity obligation wherever it occurs in
executable source. Condition selection determines result and effects.
It cannot excuse a bad call. Keep three operations distinct.

1. Use the live lexical environment at the point of use. Native
   `crates/lykn-lang/src/analysis/parametric_construction.rs` dispatches
   initializers and host calls separately. Inspect the remaining surface
   variants before the default invalidation and follow
   `check_stored_function_uses`, `check_initializer` and `infer_if`.
   Extend the existing use check at the missing entry points. Preserve
   binding roles and local shadowing. Do not seed a second module walk
   with the facts at end of file.
2. In `packages/lang/expander-core.js`, inspect the module initializer
   path that skips `checkValueTree` when inference obtains a fact.
   A known result for the selected path need not cover the other path.
   Validate missing uses in the incoming environment. Keep already
   visited calls single, including their diagnostics and effect handling.
3. For a statically skipped path, check uses with isolated facts and
   discard its effects, returns and mutations. Preserve each reachable
   path's outgoing state. Carry the LS-05 scoped-let and opaque-host
   controls along with alias, quote, shadow, local and ordinary-result
   controls. Add a nested condition and a generic neighbour. If other
   callable or module policies are needed, separate them first.

Use the existing product test homes, refresh the embedded compiler when
the public source changes and compare fresh native and staged builds.
Use Lykn for additional probes, scorers and orchestration. Retain baseline
and failed attempts. Include checked, stripped, Public and browser results
and native check independently. A one-route failure cannot stand in for
the others. Require independent review and [all checks](ledger.md).
Lead owns Git and full gates. Retain the same CDC/CC split at assignment.

## Boundary

No widening policy change (D-2612-EXBR), factory proof, generic expansion,
new syntax or import semantics. No budget change. Keep NE-C05 and the
known ordered module observations separately identified. Return to
parent acceptance with explicit dispositions. Any future promotion
requires its own release check.
