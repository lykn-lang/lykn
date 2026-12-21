# F1 producer handoff to L3

The verified private compiler pair is `51bc61c1399a39a6bac515b865c99489242cccda` and Book
`cbe9970732d2a6f570c2abfdf5af66794b8f5370`. Use both the ordinary profile and the selected
`frozen-outer-v2` profile on that compiler. The older baseline for writable
release comparisons is `c11e41bf` with Book `60da4c0`. F1.2
`9ff3fcae` is the monomorphic pre-admission comparison.

| Evidence to reuse | Boundary for L3 |
| --- | --- |
| Authentic local cases share one owner token and empty singleton across erased type arguments. | Read the ordered type arguments from supported local construction evidence. A runtime token sets owner identity only. |
| A selected case freezes its own payload fields before escape. A case from another owner remains writable. | Treat stability as a fact about the producing declaration and the particular proved field slot. |
| The stable slot can hold a mutable object or another owner's writable case. | Check nested field evidence separately and invalidate it after writes or opaque effects along that reference. |
| The original writable constructions and deliberate write fixtures are executable on the same source pin. | Keep both profiles in the L3 suite, including mutation controls with identical owner/case spellings. |
| Monomorphic v2 exports and readonly declaration sidecars still work in the isolated package mode. | Generic producer evidence is local. Managed/imported profile evidence belongs to M1/M3. |

Existing trial CLI flags are `--adt-producer-profile frozen-outer-v2`
and `--adt-producer-owner NAME`. Use stdout compilation for a private
applied owner. A complete typed `bind` or an admitted constructor/call
context remains responsible for selecting type arguments. Native checked
and stripped output share the same outer freeze.

Use the [matrix and composed gates](gates.md) as the handoff receipt.
The paired lesson is Book §10.8 at the pin above.
The receiving [L3 plan](../../../arc14-applied-adt-matching/arc-plan.md)
retains the fresh expanded source and migration census and the Slice 01
implementation approval. F1 and L3 promotion remain explicit integration
steps.
