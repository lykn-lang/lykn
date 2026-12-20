# Same-owner choices preserve a closed family

2026-12-20. Accepted locally on compiler `a38dcf43` and Book
`793d9e03` with the EPUB link correction at `c084a66e`.
The release branch, Book main and remote refs were not advanced.

## What the rule buys

Suppose one branch returns a shipped parcel, another a parcel awaiting
collection and the remaining branch throws. Every normal result still
belongs to Delivery. A match must handle the **entire declared family**,
including a case the particular expression never selects. A foreign
alternative or an implicit fallthrough breaks the proof. The compiler
checks both alternatives even when the example uses a literal condition.

Escaping the result of a choice can expose any of its sources. Escaping
one source can invalidate the choice without exposing an unrelated
alternative. The implementation keeps these directions separate, including
through nested joins. Pattern safety considers each possible case and
uses the qualified declaration for field lookup. A field available on
just one possible case is insufficient. Unknown conditions and opaque
JavaScript do not become proofs. See the [reader example](artifacts/reader/fixtures/conditional-choice.lykn)
and [independent checks](cdc-verification.md).

## Verification

- Compared compiler `1cd0abf8` to the final rebuild on 430 source inputs
  (387 accepted, 43 rejected) and 979 documentation programs. All 948
  emitted modules matched. Only ordering changed in 77 diagnostic streams.
  The [paired delta](artifacts/delta.json) retains all existing examples
  and adds two successfully compiled lessons. Optimized replay agreed on
  all 981 examples and 950 emitted modules. The [final page link correction](artifacts/book-link-delta.json)
  preserved the compiler inputs.
- Full `make check` passed, including workspace Rust, 1,818 test cases
  with 121 steps and 491 documentation tests. Real build and dist passed.
  Deno checked staged htmx. Source and staged runs agreed exactly on
  80 alias observations and [139 singleton and choice observations](artifacts/routes.tsv).
  Passed 21 expansion controls, five singleton package checks, the
  [five conditional package checks](artifacts/package-after.tsv) and
  [12 effect checks](artifacts/branches.tsv).
- Guide 05 and Book §§6.5, 10.6 and 10.7 are paired. All 12 chapter checks
  passed. [Reader receipt](artifacts/reader/reader-receipt.md) and
  [retrospective](cdc-retrospective.md) cover the HTML and EPUB checks.
  Sol rebuilt and replayed 87 choice controls and 169 prior controls
  independently, plus the six Book examples and mutations.

## Dispositions

Review caught a mutable borrow during branch merging, incomplete nested
origin tracking, reliance on the legacy registry for qualified shapes,
and dead tails after explicit throws. Each has a passing regression.
[The separate initializer case](artifacts/independent/limitation-minimal-throw-in-initializer.lykn)
reproduces without ADTs on the predecessor and is routed as D-2612-LTHR
in the [register](../../../backlog/discoveries.md). This slice makes no
general abrupt-control or expression-emission guarantee.

S05 owns remaining escapes through cells and call arguments, including
an unbound choice with a foreign alternative. S06 owns strict Public and
actual browser coverage. Here their historical behavior is a control.
