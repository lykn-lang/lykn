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
