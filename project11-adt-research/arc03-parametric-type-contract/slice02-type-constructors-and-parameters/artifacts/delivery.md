# From a known owner to a known instance

Consider a parcel decoder with two exits. A success supplies a tracking
number. A failure supplies a message. One expression can settle both
arguments before it binds the result.

```lisp
;; Proposed. Assume found is a boolean supplied by the caller.
(type (Result T E) (Ok :T value) (Err :E error))
(bind delivery (if found (Result:Ok 42) (Result:Err "missing")))
(match delivery
  ((Result:Ok id) (+ id 1))
  ((Result:Err reason) 0))
```

The normal alternatives agree on Result. Their payloads together give
`(:Result :number :string)`. Replace the error branch with an explicit
throw. The throw contributes no error type. A successful call no longer
determines E. Give the binding the full type or diagnose the missing E.
Replace the throw with another numeric success and E is still missing.
Replace it with a string success and the first error is a disagreement
about T. Reversing the branches changes the diagnostic locations, never
the solution. The [construction matrix](construction-matrix.md) makes
these distinctions reviewable before a compiler exists.

## What the pattern may assume

| Evidence | What follows | Counterexample |
| --- | --- | --- |
| A resolved declaration and a trusted value from that family | The checker can require every sibling, even after an immutable alias. | `Other:Ok` belongs to a different owner. A tag copied into a JS object does not create either owner. |
| The same static owner and pairwise equal arguments | Values have the same invariant instance. | Joining a previously typed `Result<number,string>` with a previously typed `Result<number,boolean>` fails even if both currently contain Ok. |
| A validated payload for this instance on this path | The corresponding arm can use the substituted type. | If foreign code writes a string into the numeric slot, the payload proof is lost. Preserve owner evidence only where the existing escape analysis permits it. |
| A deliberate dynamic argument | Use the dynamic operations admitted by the boundary contract in that position. | A known `Box<number>` passed as `Box<any>` would permit a string write and break another alias. Reject the conversion in both directions. |

Reconstruct a new Result through a validated projection to regain trust.
Checking only its tag cannot recover an argument. Checked guards and
stripped output need distinct runtime tests. A static arity, substitution
or known payload error must survive stripping. Neither route may fabricate
a runtime descriptor for an erased type parameter.

For `Option:None`, create two independently annotated bindings, one
`(:Option :number)` and one `(:Option :string)`. Within one evaluated
declaration they select the same frozen singleton. Assigning the first
*binding* to the second type is still invalid. A fresh reference to the
case can be checked afresh. Re-evaluating the producer yields a distinct
owner token. A separately compiled copy with identical source is no proof
of a shared runtime instance.

## Acceptance handoff

| Receiver | Required next check |
| --- | --- |
| [Arc03 PT-03, PT-05–07](../../ledger.md) | S03 must check a named identity body with an abstract parameter before any calls, then instantiate independently. Preserve E across map and and-then, preserve A across map-error, check both fold exits and settle dynamic interactions, validation and callable constraints. PT-06 needs the matrix repeated under callable expectations. PT-07 needs a real mutable alias and foreign write. |
| [Arc03 PT-04](../../ledger.md) | S04 reconciles both compiler routes, migration, diagnostics, declarations and representation, with explicit Project03 owners. The list-return hazard must have a reviewed outcome before supporting these forms. |
| [Arc04 PA-01–07](../../../arc04-local-parametric-adts/ledger.md) | Implement local binders and type slots before cases, then construction, substitution in patterns and the same-owner joins. Compare one and many applications of a declaration. Count emitted factories, tokens and singletons. Keep existing non-generic and stripped programs as controls. |
| [Arc05 PG-01–07](../../../arc05-parametric-callables-and-modules/ledger.md) | Check identity and transformations with real callers. Separately establish trusted interfaces, versioning, alias and re-export identity and the result of an imported helper. A known name alone cannot close an imported match. |
| [Arc06](../../../arc06-option-result-and-propagation/ledger.md) | Only an actual optional package can supply the reader's constructors. Carry the missing-import control into the file decoder and distinguish missing, null, invalid and valid data. |

## Book and guide lessons for delivery

The comparison pair is compiler `c2fdff16` and Book `262e1d3e`.
Each receiving implementation slice names its author and independent
reviewer, records its actual feature and Book revisions before the gate,
and updates the lesson alongside the feature. No current Book example
should rely on this proposal.

| Reader location in the Book repository | Walkthrough and failure to teach |
| --- | --- |
| `src/part2/chapter10/2-type.md`, Guide 00 and Guide 05 ID-03 | Start with a monomorphic parcel, then vary the success payload while retaining a string error. Contrast the number of parameters with the number of fields in Ok. Repair a wrong application arity. |
| `src/part2/chapter10/6-match-expression.md` and `7-exhaustiveness.md`, Guide 05 ID-04 | Work through the two branches above. Remove one pattern, repair it, then change only the type of an existing error. Show why owner coverage and argument equality are different checks. |
| `src/part3/chapter13/2-cells.md` and `chapter14/4-interop-spectrum.md` | Use a real alias and foreign mutation. Trace a payload before and after validation and contrast the two runtime modes. |
| `src/part2/chapter7/5-higher-order.md`, Guide 05 ID-01 and ID-02 | Teach the uncalled bad identity, independent uses, then a map that accidentally changes the error type. Show actual diagnostic timing. Keep D-2611-RTCK distinct. |
| `src/part2/chapter10/8-option-result.md` and `src/part3/chapter16/6-module-design.md` | Replace prelude assumptions only with an actual package and typed consumer. Show how a real decoder handles a missing field differently from an invalid one. |

Run changed Lisp fences and Guide 05 Lykn fences with the receiving CLI,
inspect the exact errors, run positive examples on native checked,
native stripped and strict Public output, and compare both rendered
editions. Read the lesson cold in sequence. A reader should be able to
predict the next diagnostic and explain the repair before seeing it.
