# Option A and typed bind

**Accepted by the operator on 2026-12-20.** This records a source design.
Ship it only with the receiving compiler and documentation gates.

```lisp
(type (Option T) (Some :T value) None)
(type (Result T E) (Ok :T value) (Err :E error))
(bind (:Result :number :string) answer (Result:Ok 42))
```

The operator could read the parameterized head immediately. It keeps
every case in the same place as an ordinary declaration. A type
application such as `(:Option (:Result :number :string))` occupies one
annotation slot. In a typed bind the order is type, name, initializer.
The annotation supplies context and must check the initializer. It
cannot turn an incompatible value into a compatible one.

Keep the [reviewed binding rules](contract.md) and [24 contextual
cases](construction-matrix.md) as the S03 input. A success alone cannot
choose E. A normal error alternative can supply it. Failing to resolve
E calls for a diagnostic rather than implicit `:any`. Keep calls and
patterns qualified. The [alternatives](precedents.md) remain design
history. No new `the` form, angle syntax or trailing type operands.

Reserve the **design position** after the complete head for a possible
[`:where` clause](../../../artifacts/where-constraints.md). Existing
keyword data stays valid. No grammar change, keyword ban, constraints,
generic function syntax or dispatch mechanism follows from this decision.
S03 proposes callable syntax separately. Preserve the
[list-return migration controls](release-controls.md) and the
[Book handoff](delivery.md).
