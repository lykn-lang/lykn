# S09 delivery 02 — close source alias initializer roles

Start from the clean held candidate `29ef52d9cd5b055dd74856d029a86841a738be8e`
(tree `a6480cfe7a0d88026c2725353573f0aa9d414634`) on
`codex/adt-public-owner-unit`. Luna 6 High is CC and Sol 6.1 High
will review the exact correction independently. Continue the
[delivery 01 contract](cc-prompt-iteration01.md), preserving the
[PO-01 acceptance](cdc-verification.md#initial-delivery-po-01).

## Correct

- Query an immutable scalar alias from the actual admitted initializer
  after its ordinary source expansion has produced a direct atom, using the
  scope captured before the initializer and before its binding is introduced.
  A macro returning a plain owner name must behave like the same direct
  source value, and must run once. Existing computed, call/member/index,
  dynamic, default, property and data values keep their normal roles.
  An exact identifier referring to an earlier alias is still a lexical read.
  Use the exact source binding dispatch, including direct and grouped
  bindings, inline exports, and sequential scoped let. Reuse the existing
  initializer/lowering path without a second expansion, speculative macro
  work, a source-intent kernel rescan, or reliance on emitted JS naming.
- Match the actual value writer on literal and special atom roles. In
  the existing legacy admission `(type true TrueCase)`, a later
  `(bind alias true)` is an ordinary value, so it blocks the alias from
  becoming a private owner. `true`, `false`, `null` and contextual
  `this`/`super` cannot supply a lexical owner read. Preserve legitimate
  exact lexical binding behavior for shadowable identifier spellings.
  Keep legacy source admission, output, guards, evaluation, and the
  existing private annotation and pattern results unchanged.
- Apply builtin precedence to keyword annotations only. A value RHS can
  use exact lexical owner names such as `number`, `string`, `array`,
  `any`, or `promise` in legacy-admitted declarations. Keep a builtin
  `:number` annotation on its current path while `(bind alias number)`
  uses the actual lexical owner where one exists. Prove all three role
  distinctions with identical-looking spellings in actual Source.

## Verify

Use the independent exact-candidate negatives and real prepared-unit
positive controls. Verify alias and owner/case membership, a real macro
RHS producing a plain identifier, exactly one macro invocation on the
existing path, grouped pair and following sibling visibility, scoped let
init and restoration, real lexical shadow/barrier, and ordinary literals.
Verify no policy change for current guards, flat runtime or writer output.
Run the existing focused public tests, exact frozen baseline replay,
mirror bytes, cold M6 with the actual derived census, canonical
`make check`, and cited-path/whitespace checks. Preserve held and retry
evidence. Root fetches latest `release/0.6.x` before the source
commit, named paths only, both contiguous repository trailers.
Return exact source/build lease after verification and commit. S09 closes
only after independent replay. S10 and S11 keep their recorded scope.
