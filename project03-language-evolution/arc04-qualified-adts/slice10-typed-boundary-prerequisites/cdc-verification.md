# S10 independent verification

## Initial assignment — builtin runtime predicates

Sol 6.1 High independently verified source
`30269f238d9f354453903ee9e19579a30cadc84a`, tree
`9acb009097dce65be3628f6acfcb52182128b753`, directly based on
published `7a5db687`. Before publication the task commit message was
corrected so both required co-author trailers are contiguous. The
current task checkpoint is `683a1cc4edf2a6f9be2020825daded2604c0331c`,
with the same tree, parent and byte-identical source. Sol's original
checkout and test receipts retain their `30269f23` source identifier.
The independent evidence below is restricted to
checked boundary predicates. Native now recognizes primitive symbol
and bigint values. The public compiler uses the existing private
Promise constructor reference for its predicate. A tagged object,
wrong primitive, null and a plain thenable follow the appropriate
checked rejection paths. The thenable getter stays unread, an
ordinary local Promise name cannot change the predicate, and named
flat structural guard behavior carries forward.

[Independent source review](artifacts/builtin-cdc-review.md) and
[raw replay packet](artifacts/builtin-cdc-replay.tar.gz).
Replay SHA-256 is
`ccadf0a72a4a45178882fd1914a1bddd380db59de9f948c1eacfe0c920b48509`.
The packet retains CC's initial sandbox-denied attempt as an excerpt
and the independent canonical run as complete logs.

- Independent full canonical verification passed with 1,731 JS/Lykn tests,
  78 steps and 485 documentation tests. The 31-case fixture passed native
  checked and stripped and checked public/browser. Cold materialization
  preserved the existing 103-case census and passed a separate
  one-test, two-step matrix. The 20 materialization mirror receipts
  passed. Twelve additional default/rest observations matched native,
  public and browser on the checked path. The native stripped controls
  all retained the expected unguarded negative input behavior.
- The separate baseline overload probe keeps its original split.
  The native selector on a symbol-typed clause reports no matching
  clause and the public route selects it. Existing dispatch and
  overlap rules are a separate concern for the callable roadmap.
- A Book-facing field witness constructs `Pending` with a real
  Promise and prints `42`. A plain thenable at that field prints
  `TypeError`. The candidate public output matches the exact
  published native baseline for this witness. Chapter 10 §2 can
  use that result when the paired S10 Book work lands.
  [Book-facing replay](artifacts/builtin-book-witness.tar.gz)

## Delivery 01 — selected clause-body object projection

Sol 6.1 High independently verified `d3e130c0e8bf1681f69748800d3829ebae5b083c` (tree
`22b5cdff5bde672d2f5bffb9fa29e0ebd73aaf1d`) atop the accepted builtin-guard checkpoint. This
accepts the part of TB-02 that binds arguments inside an already
selected multi-clause `func` body. The parent guard now receives the
actual value selected by the object key. Declarations and defaults
stay in the same clause block and in their existing initialization
order. Guards remain after initialization. The native stripped mode
keeps the original parameter patterns for this path.

The exact canonical gate passed with 1,732 JS/Lykn tests, 80 steps
and 485 documentation tests. The native checked and stripped fixture
and the public and browser fixture each passed nine observations.
The cold copied-CLI verification retained its 103-test, six-step
population and separately passed the builtin and nested tests with
two steps each. Twenty materialized mirror comparisons passed.

The independent clause, order, iterator and wrong-selected-value
replay passed 16 candidate executions. Getter and default order,
TDZ, iterator closing and the thrown object's identity survived.
Four native stripped outputs match the release baseline. A
[separate repeated-selector witness](artifacts/nested-clause-distinct-values.tar.gz)
returned different values on successive reads. Native checked, public
and browser all read twice and reject the first selected number
before the user body. Native stripped retains both reads and the
original body result.

[Independent review](artifacts/nested-clause-cdc-review.md) and
[raw replay](artifacts/nested-clause-cdc-replay.tar.gz) record the
exact source and observed outcomes. Replay SHA-256 is
`579fc225a85bba41c97d7c796903e48742ed7dc904c91713ccaa2e8a30ed43ba`.
The earlier
[design intake](artifacts/nested-projection-design.md) and
[frozen baseline](artifacts/nested-projection-baseline.tar.gz)
remain evidence of the original behavior and the scope decision.

TB-02 remains open for affected selectors in actual callable
parameter signatures and paths that cross array iterators. Those
paths need parameter-initialization lowering that retains call-time
generator defaults and original iterator advancement and closing.
TB-03 and the full TB-04/05 composition, Book and handoff work remain
with S10. Qualified and nominal activation remains in S11.

## Resumption evidence and early Book leg

Sol 6.1 High independently accepted the corrected
[representative formal inventory](artifacts/formal-inventory-acceptance.md)
at the rebased D08 composition `70db112d`. The selected-value generator and
supported iterator-crossing failures remain open. The later comparison does
not yet supply an accepted production design.

The [early Book acceptance](artifacts/book-lessons-acceptance.md) records
Book `dad3b23de` against source `70db112d`, CDC's focused eight-block gate
and runtime checks, and root's separate module, configured-render and actual
in-app observations. Final source re-pin remains required. The
[void proposition](artifacts/void-placement-decision.md) remains a separate
pending admission decision. No additional ledger row is closed.

## D16 host primitive and production hold

Sol 6.1 High independently compiled and ran the exact setter witness through
native and public routes, reproducing twenty observations with all commands
exiting zero. Root independently reproduced the same outcomes. The
[checkpoint](artifacts/evidence-phase-checkpoint.md) records the accepted host
primitive, remaining source-binding and generator design gaps, pending void
admission and exact local source/Book heads. Neither a production mechanism
nor another ledger row is accepted by this evidence.

## D30 and D31 final composition

Sol 6.1 High independently accepted compiler
`04e89752b1b0fa517665731d75d209c429f30e41` and Book
`1161cce6ca3f29926ef32b8105f6f0a61c9dec3c`. The compiler's sole parent
is published D29 `2f15f7cb`, containing D27. The
[independent successor review](artifacts/d27-d28-independent-review.md)
records the repeated transport, Source, effect-ordering and held-shape
controls. The [joint verification receipt](artifacts/d27-d28-composition.md)
adds root's exact canonical suite, cold routes, Book execution and
configured renders. The [close](closing-report.md) disposes all five
rows and carries the unfulfilled TB-02 criterion to Arc04.

## Published D28 and paired Book

Sol 6.1 High independently verified the patch-equivalent deployment pair,
compiler `538b90af` and Book `37cf4340`. The
[promotion receipt](artifacts/d28-promotion.md) binds the exact ref
readbacks, compiler CI, deployment, and independently reproduced Book
verification to these pins.
