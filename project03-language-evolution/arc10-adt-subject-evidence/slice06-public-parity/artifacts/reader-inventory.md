# S06 reader inventory on the retained S05 Book

Read-only inventory of exact Book head `5d259dc438b749dec4602919fc841e1df139ee21`.
No Book source was changed. The S05 source commit is retained while the S05
compiler gate finishes.

## Exact pages and reader specimens

| Book page | Existing / new specimen | Current purpose and expected outcome | S06 reader action after acceptance |
| --- | --- | --- | --- |
| `src/part2/chapter10/6-match-expression.md` | Existing fielded `Delivery:Shipped` through local grouped bindings; match omits `Collected` | Native check/compile/stripped reject with missing `Collected`; strict Public did not yet provide this local-family check | Replace the source-only `text` specimen with `lisp,compile-fail` only after the exact source throws through strict `lykn(source)`. Keep native diagnostic wording in prose/receipt. |
| `src/part2/chapter10/7-exhaustiveness.md` | Existing fielded `Collected` value through `original`/`named`; missing `Collected` | Same native-only family diagnostic; alias path | Convert to `lisp,compile-fail` after strict Public rejects. |
| `src/part2/chapter10/7-exhaustiveness.md` | Existing singleton `Reading:Missing`; omits `Reading:Value` | Native requires the fielded sibling and reports missing `(Value _)` | Convert to `lisp,compile-fail` after strict Public rejects. The singleton still counts as an origin and the sibling remains in its family. |
| `src/part2/chapter10/7-exhaustiveness.md` | Existing `Record:Missing` subject with same-spelled `Reading:Missing` pattern and `_` | Native rejects the foreign owner despite the fallback | Keep as a distinct owner-identity compile-fail control. Only annotate after strict Public rejects this exact source; `_` must not be described as suppressing the owner error. |
| `src/part2/chapter10/7-exhaustiveness.md` | Existing same-owner conditional `if` with `Shipped` and `Waiting`; match omits `Collected` and `Waiting` | Native reports both family cases missing even when condition is literal `true` | Convert to `lisp,compile-fail` after strict Public rejects. Check both missing labels natively. |
| `src/part2/chapter10/7-exhaustiveness.md` | Existing conditional with a `Shipped` branch and a throwing branch; omits `Collected` and `Waiting` | Native treats the throw as no normal result, then requires the full family from the returning branch | Convert to `lisp,compile-fail` after strict Public rejects. Keep this separate from the two-returning-branch join. |
| `src/part2/chapter10/7-exhaustiveness.md` | **New S05 recovery negative:** fresh `Reading:Value 41`, match includes only `Value` | Exact native specimen in S05 text reports `non-exhaustive match: missing 'Missing'`. Strict Public execution of partial family coverage was not promised by S05. | Convert this exact isolated Lykn source to `lisp,compile-fail` after strict Public rejects. Record the native diagnostic separately. |
| `src/part2/chapter10/7-exhaustiveness.md` | **New S05 positive:** escaped/mutated `reading`, source `typeof` recovery to `41`, fresh `Reading:Value observed`, complete match | Native checked and stripped produce `41`; strict Public `lisp,run` produces `41` | Keep executable. It teaches payload validation followed by new construction, not proof recovery for the escaped object. |
| `src/part2/chapter10/7-exhaustiveness.md` | **New S05 positive:** cell stores `Reading:Missing`; complete match plus wildcard | Native checked/stripped and strict Public produce `empty` | Keep executable. The re-read value is open; the explicit fallback remains. Do not add a family-proof claim for a cell read. |
| `src/part3/chapter14/4-interop-spectrum.md` | **New S05 positive:** aliased payload mutation, typed `display`, then `typeof` guard | Checked output prints the caught `display` argument error then `invalid amount`; stripped output prints `value changed` then `invalid amount`. Strict Public runtime doctest checks its checked output. | Keep executable. Do not turn generated argument checks or payload validity into a family-coverage claim. Preserve page-level link to Chapter 10. |
| `src/part2/chapter10/2-type.md` | S05 construction-time validation explanation | Constructor assertion checks the payload when constructed; later alias mutation can invalidate it | Keep the scope. The note points readers to Chapter 14.4 and does not assert new match parity. |
| `src/part2/chapter6/5-conditional.md` | Existing S04 positive same-family branch example | Demonstrates `?`, nested `if`, and `cond` results followed by a complete match | Keep and run through the strict Public docs route as a positive route control. Do not weaken the all-branches rule because one condition is literal. |

The S05 native source fixtures and outputs are recorded under
`/private/tmp/lykn-p03-a10.ibqxv6jL/s05/reader/`; the receipt is
`reader-receipt.md` in that directory. The compact new negative source is
`native/recovery-partial-book.lykn`. Its expected native result is exactly
`non-exhaustive match: missing 'Missing'`.

## Wider route wording to revisit

The explicit “native differs from JavaScript/Public” statements for these
qualified subjects are concentrated in `src/part2/chapter10/7-exhaustiveness.md`:

1. The opening alias paragraph says `lykn(source)` does not perform local
   alias coverage and can emit a runtime throw for an omitted case.
2. The wrong-owner singleton paragraph says `lykn(source)` does not apply the
   singleton-origin check.
3. The conditional-join diagnostic says `lykn(source)` does not apply the
   conditional join checks.
4. The new S05 recovery diagnostic says it stays native-only until the
   JavaScript compiler applies the local-family check.

After the matching strict Public cases are independently accepted, replace
these lag statements with route-neutral rule wording. Keep native CLI commands
and native diagnostic details named as native where appropriate. The broader
positive wording in `part2/chapter10/3-match.md` and
`part7/chapter33/5-maranget.md` describes the native implementation; it does
not itself claim that Public disagrees. Review for consistency, but do not
rewrite implementation descriptions solely to imply a new cross-route promise.

The direct `:any` rule in §10.7 is a separate policy. The explicit
`:any`-subject fallback and guarded-fallback text blocks do not describe a
qualified local ADT origin and must not be converted as part of this parity
work. S06 must not claim that the Public compiler gains the native direct
`:any` fallback rule. Leave these diagnostics and their separate scope intact.

## Gate semantics and limits

`lykn test --docs <page> --fence lisp` runs the strict JavaScript `lykn(source)`
API. A bare `lisp` block asserts successful compilation. `lisp,compile-fail`
asserts only that this Public API throws; it does not assert diagnostic text or
run the emitted program. `lisp,run` executes emitted JavaScript only when an
adjacent `text` fence supplies expected output. A `text` source specimen is
not a compiler test. Keep exact native `lykn check`, checked compile, stripped
compile, and runtime receipts beside the Public gate; preserve browser route
verification separately when the S06 plan requires it.

The S05 source examples are positive controls across Public/native modes. The
new partial fresh-match specimen is the only S05 addition that should become a
Public compile-fail test. The cell example already has a fallback and should
stay a positive runtime test. The direct `:any` cases remain out of this
qualified-subject parity claim.
