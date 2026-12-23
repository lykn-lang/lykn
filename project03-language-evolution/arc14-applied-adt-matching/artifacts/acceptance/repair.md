# Proposed repair · typed bindings before the last expression of do

**Queued for Arc14 re-entry.** The [review](../../acceptance-review.md)
records the reproducer. This is an existing proof obligation and requires
no new Lykn syntax or runtime contract.

At `5b895dcd`, inspect `packages/lang/expander-core.js` around lines
3915–3936. The `inferExpression` branch for an authentic `do` copies the
environment, visits prefixes, then infers the final form. Its special
binding path only handles the three-element unannotated form. A typed
prefix can take the generic effect path and miss the compatibility check.
The direct tail already diagnoses this mismatch.

1. Reproduce the direct and composed failures in the compiler regression
   suite. Include the numeric prefix and rejected tail controls. Keep
   the same selected evidence and change only binding position or type.
2. Share the existing local typed-binding check with prefix processing
   where applicable. Respect binding identity, lexical shadowing, source
   location, effects and abrupt completion. Check the initializer in the
   pre-binding scope, then advance the local environment exactly once.
   Preserve legitimate dynamic checks and unknown evidence. Avoid a
   special case for Option, Result or a particular field name.
3. Test both profiles, a typed alias used in the tail, same-spelling
   shadowing, a nested block, a preceding effect and a non-returning
   prefix. Retain the original host-write ordering independently of the
   static rejection test. Check genuine form heads and once-only effects.
4. Require static rejection on every supported route for both bad
   prefixes, correct execution for good prefixes and unchanged tail
   behavior. Compare native check, checked and stripped output, strict
   Public and browser on real build and dist, and classic. There is no
   separate Public stripped gate. Refresh generated or embedded inputs
   through the normal build. Repeat the [retained replay](composition/README.md),
   full checks, pinned 108 KiB measurement, paired Book cases and
   independent review against the exact candidate. Reconcile PA-03
   and PA-04 before proposing closure.

Do not infer fresh facts through intervening effects to make a positive
fixture pass. Keep unrelated [Slice 03 limitations](../../slice03-producer-boundaries/closing-report.md)
with their existing owners.
