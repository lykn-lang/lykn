# S02 local binding controls

[Arc01](../arc-plan.md) · [S02 ledger](../slice02-stored-function-signatures/ledger.md) ·
[Baseline](s02a-initialization.md)

Before the local refactor the lead ran 16 additional programs on four routes
from the corrected export of codex/p21-a01-callbacks at 27b34b68 plus the
11-file snapshot. The worktree is lang/.worktrees/p21-a01-callbacks. The same
release-mode CLI and fresh staged Public and browser trees were used. These
64 records test equivalence for S02a. They are not 64 desirable outcomes.

## A concrete wrong result

```lisp
(bind by 2)
(bind (:function (:number) :number) add-local
  (fn (:number n) (do (bind (array by) (array "tea")) (+ n by))))
(console:log (add-local 40))
```

Native check succeeded. Both native compiles returned code that printed
`40tea`. The checked build guarded the numeric input. Its function-valued
binding check established only that the binding held a function. Public
and browser rejected the result proof. The object alias pattern
`(object (alias :value by))` gave the same difference. Without outer
`by`, all four rejected the array version. Binding `other` instead left
the outer numeric fact intact and all four printed 42.

In the corrected snapshot, the native check_initializer in
crates/lykn-lang/src/analysis/parametric_construction.rs returns at a
non-atom pattern before clearing the outer finite-number fact around
lines 1970–1975. The generated binding does shadow the outer name. For
S02b, evaluate the initializer in its incoming scope, then clear stale
evidence at every actual binding site, including aliases and nested
patterns. Preserve sibling names, excluded property keys and discards.
Do not infer a component's type solely from its enclosing value. A
numeric callback must reject this program in checked and stripped modes.
Keep the unaffected-name success as a control.

## Other differences and controls

| Programs | Native checked and stripped | Public and browser |
| --- | --- | --- |
| do-array, do-object | Incorrectly print 40tea | Reject |
| do-array-no-outer, let-array, let-shadow, let-erased, alias-bad | Reject | Reject |
| do-array-untouched, do-grouped, do-local, alias-good | 42 | 42 |
| let-literal, let-number | Reject | 42 |
| let-shadow-outer | Reject | 43 |
| do-erased | Reject | 42 |
| do-destructure | Unsupported pattern at emit | Unsupported pattern at emit |

The last row is the initial malformed `(by)` control. Native check alone
accepted it. Keep it outside evidence for valid destructuring. Earlier
8- and 12-program exploratory runs are preserved separately.

The same native file explicitly returns no evidence for a whole scoped
let at lines 3814–3820 after checking inside it. Review the bounded
callback case before widening that rule. For do-erased, a declared
`:any` must not prove numeric capture merely from its initializer.
Compare the corresponding let-erased rejection. Keep these distinctions
visible under ST-03 and ST-04 before S02 is accepted.

## Comparison check

The Lykn comparison reads all route records, emitted JavaScript and
diagnostics. It normalizes only per-run root paths in the JSON records.
A negative control replaced only the checked do-array output in a scratch
copy with that of do-array-untouched. The checker failed on exactly
do-array.lykn-native after accepting the other three populations.
