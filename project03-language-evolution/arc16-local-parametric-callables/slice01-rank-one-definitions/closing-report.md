# C1 · named local generic functions

Accepted on private compiler `4c124abfc76759fdeacb4bb2e174676fe4f6971c` and Book
`94724827f3424b7f4a59a4379353147858e67f95` after [correction 03](cc-prompt-iteration03.md).
The parent is the [Arc04 repair](../../../project11-adt-research/arc04-local-parametric-adts/closing-report.md)
at `7afe1df8`. See the [six criteria](ledger.md), [review](cdc-verification.md)
and [lessons for C2](cdc-retrospective.md).

## What a caller can rely on

```lykn
(func (identity A) :args (:A value) :returns :A :body value)
(bind :number grams (identity 42))
(bind :string label (identity "tea"))
(bind (:function (:number) :number) copy-weight identity)
(console:log (copy-weight grams) label)
```

The definition must work for any A. Replacing the body with 42 is
an error even in a module that never calls it. Each direct call chooses
its own A. The stored function has one fixed signature. A typed result
can supply the missing parameter of an empty Option. Stripping runtime
assertions preserves static errors and emits one function for identity.

This covers fully annotated synchronous top-level named functions with
fixed positional arguments and supported bodies. Same-instance self
calls work with proved arguments. General arithmetic inference, mutual
generic recursion, higher-order callback inference, generic exports and
imported proof remain outside this increment. Rust consumers matching
`SurfaceForm` exhaustively should account for the new `GenericFunc`
variant. The emitted JS takes no extra type arguments.

The paired guide and Book examples cover both successful use and
repairable failures. This closes the local definition and direct-call
work. C2 still owns skipped callbacks, result transformations and
threaded calls. Standard Option and Result, propagation and library
adoption remain downstream. Neither release branch changed.
