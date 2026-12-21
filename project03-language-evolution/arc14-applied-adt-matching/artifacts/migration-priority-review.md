# L3 migration priorities · review before Slice 01

The [completed census](migration-census-close.md) found no verified
production source rewrite in the bounded population. The compatibility
question concerns observable compiler behavior. The [initial replay](migration-census.md)
and the supplemental return-context receipt pin the distinctions below.

| Witness | Promoted behavior | Recommended Slice 01 disposition |
| --- | --- | --- |
| Typed formal, complete qualified match in a statement-bearing explicit return, primitive result | Both compiler families and profiles accept it. All emitting routes print `14`. | Preserve the accepted program and its result. Supply applied field and coverage proof for the same match position. |
| Same input and complete match as an implicit tail | Public and browser emit `14`. Native rejects the generic pattern as a constructor or owner escape. | Preserve the accepted Public/browser result and admit the native form with the same checks. |
| Omit `Reading:Missing` | Explicit return compiles and reaches the unmatched runtime branch. Public/browser implicit tail has the same gap. | Deliberately reject statically when the subject has a proved family. Report the missing sibling in both assertion modes and profiles. |
| Return a number-shaped field through a string return annotation | Checked output raises a return `TypeError`. Stripped native output prints `7`. | Reject the incompatible typed use at the arm's use site. |
| Reflectively replace the field before matching | Ordinary checked builds raise a return type error and ordinary stripped output can return the replacement. Frozen output retains the original value at that slot. | Retain the writable mutation control before accepting typed projection. Give a frozen outer slot only the stability supported by its producer. |
| Return an applied `Option` from the matched arms | Both explicit and tail forms stop at earlier L2 construction or escape diagnostics in all five probe routes. | Count as new admission and exercise it at the existing applied-result composition checkpoint. |

## Why the two positions split today

In native L2 construction analysis, the explicit `return` in the
statement-bearing body is treated as abrupt completion when the
callable's declared return is primitive. The traversal does not inspect
that operand through the same path as an implicit tail expression.
The implicit match traversal reaches generic case heads and reports
them as constructor or owner escape.

Public's L2 callable rewrite takes a different path for a primitive
return annotation. Both callables can reach ordinary runtime
brand-and-tag matching without an applied argument proof for the
selected field. An applied return annotation operates under
additional construction checks and rejects both forms in the
supplemental probe.

These results support using the same proof obligations for the match
operand in the two positions. Keep their control-flow semantics and
source locations. Preserve the compiler's defensive unmatched branch
while diagnosing missing siblings in proved closed families.

The preserved witness uses an eligible direct local call with a
checked construction. A nominal owner token or an applied formal
annotation alone cannot establish the current state of an erased
payload. Require the admitted local instance evidence for concrete
field types. Keep owner-family coverage, argument evidence and
current field evidence distinct through writes and unknown calls.

## Sequence within the approved arc

1. **Protect accepted behavior first.** Run the complete explicit-return
   and Public/browser tail witnesses as positives with both producer
   profiles. Keep the monomorphic, structural and open host fallback
   controls in the same suite.
2. **Make typed use and coverage decisive.** Admit the native tail and
   planned statement, binding and argument positions with the same
   local applied evidence. Require the missing-sibling and wrong-field
   witnesses to fail at compile time in checked and stripped builds.
   Include the ordinary writer control before any claim about field
   proof across a write.
3. **Keep the later gates visible.** Nested and recursive field proof,
   guard effects and nested coverage belong to Slice 02. Wider escapes,
   validation/reconstruction and package composition belong to Slice 03.
   Conditional forms, opaque return inference, and imported applied
   evidence keep their separate scope decisions.

For Book §§10.3 and 10.8, teach the complete applied match and one
removed sibling together. Show the same result from an explicit
return and an implicit tail. Pair the mismatch repair with a short
explanation of how the local instance determines the arm payload type.
Keep the existing concrete shipping example runnable.

The recommended decision is to treat compile-time rejection of the
already incomplete and incompatible programs as an intentional
compatibility tightening. The complete runtime-positive witnesses
are preservation gates. The census and this recommendation are
ready for review before Slice 01 opens.
