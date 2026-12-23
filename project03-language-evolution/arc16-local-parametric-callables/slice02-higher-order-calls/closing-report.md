# C2 · Local higher-order calls

The [independent review](cdc-verification.md) accepts the six
[criteria](ledger.md) on private compiler `5ddf0e405e4b9738146d3cb3ae55472082373c78`
and Book `b89c3c2dbbb442986743f3417035db473fdc4b70`. Their bases are
the [published C1 pair](../artifacts/promotion-receipt.md). See the
[worktrees](slice-plan.md) and [correction history](artifacts/verification-history.md).

## Try it

Run `bin/lykn run examples/surface/result-pipeline.lykn` in the compiler
worktree. A scale reading of 42 becomes `42 g`. Replace the input with
`(Result:Err 7)` to see `error: scale fault 7`. A reading of −1 gives
`error: negative weight`. The example declares its own Result. It changes
the error slot once, keeps that type through validation and formatting,
then folds both cases into a string.

## What the compiler checks

- **C2-01.** A signature such as `(:function (:A) :B)` relates input
  and output to the enclosing generic definition. Each direct use
  instantiates afresh. A stored instance keeps its chosen types.
  Typed inline handlers, proven stored functions and checked generic
  names supply evidence. A bare `:function`, a foreign value or an
  ordinary declaration alone cannot establish the relationship.
- **C2-02.** `map-result` changes success, `map-error` converts failure
  and `and-then-result` requires the same error type. Both the selected
  and skipped handlers have obligations. Wrong nominal owners, argument
  types and unconverted errors fail.
- **C2-03.** `fold-result` requires a common normal output. A throwing
  path supplies no evidence. Expected types and the other arguments
  can constrain an application. Missing or contradictory evidence
  remains a diagnostic even under stripping.
- **C2-04.** Direct and threaded calls agree. Native expansion and
  emission use the same argument insertion for `->` and `->>`.
  Only the selected handler runs, once. Throws escape. Opaque calls
  can invalidate alias evidence, including on failed guards. An
  earlier mutable argument can lose its proof while a later argument
  is evaluated, even when the earlier value is inside a new wrapper.
- **C2-05.** The [verification record](cdc-verification.md) covers
  native, Public, browser, classic, package staging, erasure, earlier
  programs, diagnostics and the unchanged browser limit.
- **C2-06.** Guide 06 and Book §§10.8 and 14.4 teach the relationship,
  the unselected handler and the host boundary. [Replay](artifacts/teaching/README.md)
  uses the actual teaching sources, including fault paths.

## Boundaries

Local rank-one fixed positional calls only. Arithmetic evidence in the
tested callback subset includes proven numbers offset by a finite
literal. Unsupported arithmetic and unresolved aliases can require a
different expression or a checked boundary. This does not extend the
existing nested constructor rules or promise every threading macro.
No module proof, generic library installation, automatic conversion,
`try!` propagation, version change or runtime-default change follows.
[Project11](../../../project11-adt-research/arc05-parametric-callables-and-modules/ledger.md)
retains module and end-to-end acceptance.
