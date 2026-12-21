# Can we promise the same type twice?

**Accepted on 2026-12-20.** See the [operator decision](artifacts/callable-decision.md)
and [additional independent replay](cdc-replay.md). The historical return follows.

**Design return · 2026-12-20.** [Option A and typed bind](../slice02-type-constructors-and-parameters/artifacts/syntax-decision.md)
are settled. The following **callable** decisions are proposed for operator
review. No compiler change, package, published chapter or S04 decision
is part of this return.

[Independent review](cdc-verification.md) of planning `9cb6871e` and
Book `21528e6` found no blocker to discussion. See the [ledger](ledger.md)
and [retrospective](cdc-retrospective.md). The independent release
preflight and final review used separate Sol 6.1/high contexts.

```lisp
(func (identity A) :args (:A x) :returns :A :body x)
(bind count (identity 42))
(bind drink (identity "tea"))
(bind (:function (:number) :number) copy-number identity)
```

## Recommendation

1. **Check the definition before any call.** Replacing x with 42 violates
   the promise for A even if every call so far uses numbers. Quantify at
   the named head only. A direct call gets a fresh solution. A function
   stored as a callback needs one complete instance, as in `copy-number`.
   Keep higher ranks, inferred generalization and polymorphic recursion
   out. The examples need none of them.
2. **Give callbacks an input list and an answer.** Use
   `(:function (:A) :B)`. Apply exact agreement at the first delivery,
   including invariant mutable containers. Safe subtyping directions are
   recorded for future use. Broad `:function` establishes callability alone.
   A callback must type-check even when an Err bypasses it.
3. **Solve the whole local call.** Pool constraints from normal paths,
   inputs, callbacks and the expected answer. Never infer a missing E
   from a throw. Translate each error explicitly with `map-error` before
   chaining steps with different failures. A typed bind checks its value.
   `:any` can opt out only where written.
4. **Keep call effects separate.** The [captured writer](artifacts/independent/probes/captured-alias.lykn)
   takes a number and returns a number. It still changes a payload through
   another name. Invalidate affected facts across calls and argument
   evaluation. A type argument is erased. A surviving owner token doesn't
   establish the current contents. Validate the observed value and rebuild
   from a stable snapshot where needed.

The [contract](artifacts/callable-contract.md) and [counterexamples](artifacts/callable-matrix.md)
expand each choice. The [CC return](artifacts/cc-return.md) records the
proposal before integration. The [Book companion](artifacts/book-receipt.md)
lets a reader compare four nested matches with the converted pipeline.
Keep [`:where`](../../artifacts/where-constraints.md) separate. No special
treatment of an existing data keyword is needed.

## What the release actually did

The [17-input run](artifacts/release-controls.md) and the
[independent 13-input preflight](artifacts/independent/replay.md) measure
release behavior. Neither models a generic checker. Changing only `f`
to `(f A)` in a primitive declaration panics in the native binder. Public
rejects the function name. Fix safe rejection before enabling generic
heads. A list return also retains the earlier cross-route discrepancy.
Actual bad callback and return values can escape when assertions are
stripped. The proposal therefore requires equal static judgments across
routes without promising equal runtime checks.

## Who takes what next

| Owner | Acceptance input |
| --- | --- |
| [Arc04 PA-01/03/05](../../arc04-local-parametric-adts/ledger.md) | S02 arity, typed application and construction matrix, D-2612-RLST, nested and partially determined constructors |
| Arc04 PA-06/07 | Mutable aliases, rejected widening, validated reconstruction, one evaluated owner with shared erased cases |
| [Arc05 PG-01/02/05](../../arc05-parametric-callables-and-modules/ledger.md) | D-2612-FHED, abstract bodies, fresh calls, callback arity and four helper relations with incompatible and skipped callbacks |
| Arc05 PG-03/04/06/07 | Real installed consumers, declarations, trusted identity, module versioning, capture effects and independent native/Public comparison |
| [Arc06 RP-07](../../arc06-option-result-and-propagation/ledger.md) | Explicit package imports and current prelude discrepancy |

After language review, S04 must reconcile delivery with Project03's
compiler scopes and LI-01 before claiming imported evidence. Carry
the five runnable Book controls forward. Convert design examples at
their actual feature gates. Keep the working comparison of explicit
versus implicit evidence before reopening future constraints.
