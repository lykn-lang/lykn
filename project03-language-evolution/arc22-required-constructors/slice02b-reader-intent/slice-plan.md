# S02b · Preserve reader intent in structural lists

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md) · [Finding](../../../backlog/discoveries.md#d-2612-rlit--reader-shorthand-inside-a-constructor-clause)

Duncan authorised a general repair before S03. Start at 2400fa8b.
A data literal in a position requiring a syntax list must not silently
introduce an identifier. Both readers currently lower #a and #o to
forms indistinguishable at this boundary from ordinary lists headed by
array and object. Preserve the origin through processing that retains
the form, including expansion. Use the distinction where syntax
requires a list. Preserve intentional data and pattern semantics.

Inventory the affected roles before implementing. Use paired examples
in each class. Include empty literals, type heads, constructor lists
and alternatives, formals, binding groups and macro forms. Check the
public reader, quotation, formatting, diagnostics, generated lists,
source modules, native CLI and browser. Document which contexts
deliberately accept a literal and why. Keep syntax metadata out of
emitted programs. S03 owns the corpus refresh and S04 the Book and
guides. Retain the original S01 observations as baseline.
