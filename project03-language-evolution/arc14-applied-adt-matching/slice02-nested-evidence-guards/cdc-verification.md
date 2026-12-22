# Independent Slice 02 verification

The assigned Sol 6.1/high CDC accepted the reviewed technical proof at
compiler `09e7f233` and Book `92919b4`. The observer used the exact
release binary `c4af77a8` and real staged Public expander `204babdb`.
No compiler or Book source was edited in the review lane.

The separate 27-source pre-correction candidate run reproduced 270
actual observations. Further controls exposed the named opaque failed
guard's stale native proof and then over-invalidation of a protected
native scalar. The final candidate passed 24 targeted native outcomes.
That included six frozen-Option positive gates, six ordinary stale
rejections, and twelve stale nested-reference rejections. Four real
staged Public/browser nested negatives also passed. The final generic,
monomorphic and product literal controls still reject. The depth-32
native check completed on the same generated input.

The technical acceptance preserves the guarded-direct-formal proof
limit in the [verification receipt](artifacts/verification-receipt.md).
The overall acceptance remains held by the approved 98 KiB budget.
