# S03 composition · verification at 11a59fa8

**Hold Slice 03.** The [independent CDC review](cdc/review.md)
reproduces two blockers. This is the [iteration 08](../../cc-prompt-iteration08.md)
verification pass against the private compiler and Book `c4db3d1`.
No product, release or publication changes. [Detached receipts](cdc/review.tar.gz)
contain the reviewer's inputs, observations and failed attempts.

## Repair in this order

1. Restore native [recursive matching](retention/README.md).
   `List:Cons` in a later alternative loses its typed payload after
   an earlier, mutually exclusive body calls `use-number`. Nothing writes
   to the list. The original promoted witness breaks for frozen List.
   Naming the tail exposes it for both profiles. The first failing
   checkpoint is `ade5f1bc`. In
   `crates/lykn-lang/src/analysis/parametric_construction.rs` around
   lines 1605–1699, review how invalidated nested paths survive when
   the binding maps are restored. Isolate effects of mutually exclusive
   bodies. Retain effects from failed guards that reach later rows and
   merge reachable effects after the match. Pin both positives and the
   stale-child negatives before changing this analysis.
2. Support [typed applied results](matrix/fixtures/result-join.lykn)
   at [arc checkpoint 3](../../../arc-plan.md#acceptance-checkpoints).
   Both backends still reject the complete context
   `(:Result :number :string)` for `match`. Equivalent `if` arms give
   `7 missing`. A [conflict](matrix/fixtures/result-conflict.lykn)
   is rejected at the outer binding before the bad error payload is
   diagnosed. The [earlier scope](../../../slice01-local-qualified-arms/artifacts/corrective-gates.md)
   deferred this capability. Native filters applications near line
   1731 of the same file. Public excludes owner facts in
   `packages/lang/expander-core.js` near line 4190. Review the existing
   negative test in `test/forms/parametric-type-construction.test.js`
   before changing it. Require the same lexical declaration, invariant
   arguments and valid field evidence on every normal path. Keep
   unmatched, abrupt and unproved paths distinct. Preserve coverage,
   alias invalidation and precise diagnostics. No wider trust is assumed.

## Recorded gates

- [Retention](retention/README.md) compares 28 sources with the promoted
  release. Nine of 280 observations regress per stage. The historical
  31-source packet remains unavailable. Exact recovery or a decision
  on equivalent coverage remains open.
- [Composition](matrix/README.md) reproduces 276/276 observations per
  stage, sharing 46 classic observations. The forward requirement
  fails 24/36 per stage. A successful replay includes known failures.
  Failed guards, legacy conditional patterns and stale applied arguments
  behave as recorded. The [CC limitations](matrix/handoff.md) include
  primitive callback assertions and conservative rejection of an
  independent child. A runtime throw cannot satisfy static rejection.
- [Erasure and consumers](abi/README.md) passed in the supported local
  and monomorphic export scopes. A handwritten JS attempt violated
  the helper rule and is excluded. CC replaced it with compiled Lykn.
  The coordinator and detached reviewer reproduced the corrected run.
- [Book](book/README.md) passed 24 enabled fences with four skips,
  48 paired runtime observations, HTML, EPUB integrity and live
  navigation. CDC separately reproduced 70/70 teaching observations
  per stage. The current examples construct via `if` and consume via
  `match`. Revisit teaching once the new result position is supported.
- [Build logs](build.tar.gz) and [official size](size.log) cover this
  revision. The pinned bundle is 103,381 gzip bytes under the temporary
  108 KiB cap. The [prior full gate and replay](../ordinary-alias/README.md)
  stand at this unchanged compiler revision. No fresh full gate is
  claimed here. Repeat after repairs before any acceptance decision.
