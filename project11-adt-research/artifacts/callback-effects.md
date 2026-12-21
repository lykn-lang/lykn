# Callback effects and higher ranks · future research

2026-12-20. The [callable decision](../arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md)
deliberately leaves these extensions out. Use the [captured writer](../arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/independent/probes/captured-alias.lykn)
and [nested reference experiment](../arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/probes/book-7.lykn)
when deciding whether a new feature buys a stronger, useful guarantee.

## Could map promise purity?

```lisp
;; Thought experiment only. The unconditional claim below is unjustified.
(func (map-result A B E)
  :effects (:pure)
  :args ((:Result :A :E) result (:function (:A) :B) transform)
  :returns (:Result :B :E)
  :body ...)
```

An Ok can invoke a callback that writes an unrelated sensor. Err skips
the callback body, but argument evaluation may already have produced
effects. What would pure mean for exceptions, divergence, mutation,
allocation identity, getters, logging, promises and foreign calls?
Compare a restricted pure callback with a function whose effects include
those of its callback. The latter is the question of effect polymorphism.
Keep the syntax illustrative. No reservation or accepted effect system.

Reopen with a useful program rejected by conservative invalidation.
Try an explicit snapshot or reconstruction first. Compare an effect
summary with alias or ownership restrictions, including how to verify
the promise across separately compiled modules and untyped JavaScript.
A declaration alone cannot authenticate a foreign function. Require
both positive examples and a captured-write counterexample. Carry the
distinction into the [Book](../arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/book-receipt.md).

## Who chooses the instance?

Rank one permits a fresh `identity` for each call to map. A hypothetical
`use-twice` that requires the *same* callback to preserve a number and a
string in one invocation asks for `(∀ A. A → A) → void`. A callback
using `:any` loses the required relation. Reopen higher ranks only with a
consumer requiring internal choice of instances that cannot be expressed
clearly by ordinary parameters or separately selected instances.

Neither question follows from [future `:where` constraints](where-constraints.md).
An ordering requirement tells us which operation is available. It doesn't
say what the operation does to other state or who chooses its type.
