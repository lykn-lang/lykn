# Named generic functions and local type inference

**Accepted by the operator on 2026-12-20.** This settles PT-03/05/06/07
as design requirements. It supersedes the proposal status of the
[reviewed contract](callable-contract.md) and [matrix](callable-matrix.md).
The [S02 construction rules](../../slice02-type-constructors-and-parameters/artifacts/construction-matrix.md)
and [typed bind](../../slice02-type-constructors-and-parameters/artifacts/syntax-decision.md)
continue unchanged. No feature has shipped.

```lisp
(func (identity A) :args (:A value) :returns :A :body value)
(bind (:function (:number) :number) copy-number identity)
```

* Quantify explicitly at the outermost named function head. Check bodies
  once with rigid parameters, including unused definitions, all normal
  exits and callbacks on skipped branches. Direct calls instantiate afresh.
  Recursion retains the same parameters. A stored or passed callback has
  one instance. Rank one supports higher-order map, map-error, and-then and
  fold. Higher ranks, implicit generalization and polymorphic or mutually
  recursive generic groups are deferred.
* Infer locally in both directions using the initializer, normal alternatives,
  immediate expected type, arguments and callback results. Check known
  conflicts first and report both origins. A throw supplies no type. A hole
  needs explicit context, never implicit `:any`, a speculative union or
  later uses. No whole-program inference or call-site type operands yet.
* `(:function (:A :B) :C)` has two inputs and one result. Use fixed
  positional arity and exact agreement initially. Keep broad `:function`
  distinct. Test threaded calls after real macro expansion. Preserve the
  error slot across sequencing and convert errors explicitly. All normal
  fold results agree. A callback type says nothing about purity.
* Mutable generic instances are invariant. Reject provably incompatible
  writes. Invalidate affected facts after opaque calls, captures, writable
  alias escape and intervening argument effects. Distinguish owner, case,
  static instance and current field evidence. A primitive snapshot can
  survive a write. A shared reference can still change. Re-establish facts
  by validating the observed value and rebuilding as needed.
* Keep static judgments in checked and stripped builds and on both compiler
  paths. Erase type arguments. Use the existing evaluated owner and singleton
  model. A runtime assertion removed by stripping establishes no surviving
  runtime guarantee. Keep open JS fallback rules and import proof gates.
* [Constraints](../../../artifacts/where-constraints.md), effect tracking
  and ownership are future work. [S03a](../../slice03a-immutable-adt-defaults/slice-plan.md)
  investigates default immutability before S04. Neither freezing nor
  covariance is approved. Preserve both [migration findings](release-controls.md).
