# Tail-try guide/book and completion handoff — 2026-12-14

Delivery owner remains Project08 maintenance/Slice06, GitHub12. Current local
source is independently integrated/pushed release/0.6.x at
8f04d5276434de6ac61282ad630032b995be5243, with all six exact-revision
[CI jobs green](https://github.com/lykn-lang/lykn/actions/runs/49461314485).
Earlier local c251364f and first integration bf508434 are retained by recovery
refs; current source preserves the formal-projection/hoist work through308a.
This packet routes the changed contract; source integration and completed
GitHub12 closure are verified, while book edits, human release acceptance and
package publication remain unperformed.

## Delivered source teaching and exact delta

Source guides00 (try syntax/result tails),03 (cleanup precedence),05 (contract
ordering),06 (function tails/local scope/async operand rules) and the repository
Lykn skill now teach the result. Their examples and the committed runtime/macro
fixtures are the executable reference. The separate book must consume the same
contract, not infer JavaScript implicit returns:

```lykn
(func try-tail :args (:number x) :returns :number :body
  (try (+ x 3) (catch error 0) (finally 99)))
(try-tail 39) ;; 42
```

- Function-result-tail try/catch selects its final branch value, including the
  implemented tail if/do/let/match/cond/pattern branches, LAST logical operand,
  terminal return and already-whitelisted kernel result wrappers, plus
  macro-generated try. Earlier logical operands remain value-tested, not tails.
  Normal finally preserves it; ordinary cleanup expressions do not supply it.
  Abrupt cleanup replaces completion with source return/throw/loop targets intact.
- In affected checked clauses, surviving prefix/terminal returns are checked
  after finalizers, type before post, once. Operand evaluation/catch identity,
  local post capture/TDZ and explicit awaited post stay in their original scope.
  A raw async source operand is checked before ordinary async adoption; no
  universal new Promise-annotation policy is promised.
- Reachable checked NoValue remains diagnostic, distinct from explicit undefined.
  Ordinary statement try, general value/argument/initializer try and generator
  tail/yield policy are not newly generalized. Broader P03 I4 checked-exit
  obligations outside affected tail-try clauses remain open.
- DD-50.6 is amended by dated record in [CC execution](cc-execution.md), not by
  rewriting its historical prompt. Other statement-only rules retain their owner.

## Real recipient homes and re-entry

[P03 Arc01](../../../project03-language-evolution/arc01-compiler-semantic-integrity/arc-plan.md)
owns S07's actual API/doc/LLM/book/human impact register and conditional S08
documentation work; these remain roadmap rows, not fabricated new slice homes.
Its S04 retains wider completion composition. This candidate supplies a bounded
protected-exit result for later composition, not acceptance of all I4/CV rows.

[P02 Arc16](../../../project02-language-toolchain-alignment/arc16-book-0.6.0-edition/arc-plan.md)
is the real historical edition/coordination home; newer work uses its existing
coordinated-extension mechanism, preserving historical closure. P02 release
coordination and Duncan own scheduling the next book delta. Do not reopen the
historical edition or invent a parallel book project. Refresh actual chapter
paths in the assigned separate book checkout before a concrete assignment.

Re-entry: before a book/0.6.0 release candidate incorporates this language
change, consume this delta in the function/error/contract teaching and affected
JS-overlap examples. Run affected and whole-book fence tests with the accepted
compiler (`lykn test --docs ... --fence lisp` where that book tag applies),
normal HTML/EPUB and visible rendered-code/navigation checks, and designated
human acceptance. Those are the book recipient's gates, not tests run here.
Project08 programme retains this handoff until the recipient records consumption.

## Existing residual boundaries, not #12 delivery claims

The existing public non-tail binding try path can emit invalid statement-only
expression JS. The existing legacy top-level bare catch `(try 1 (catch))`
panics in unchanged codegen; the new tail adapter's panic is separately repaired
and verified under CDC-01. Exact observed scope is in [CDC review](../cdc-verification.md).
No general expression-try/parser repair or closed8 reopening is claimed.
Programme intake owns these residuals; re-enter when generic try shape validation
or expression diagnostics is authorized, refreshing grammar/error policy first.
