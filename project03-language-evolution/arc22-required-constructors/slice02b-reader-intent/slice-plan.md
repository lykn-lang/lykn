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

## Additional baseline evidence

The [independent baseline](artifacts/lead-baseline.md) records 175
observations. The [role matrix](artifacts/reader-intent-design.md) separates syntax
grouping from ordinary data. The lead reproduced the same failure for
all four quote-family prefixes. For example, `'Ready` in the clause
declared both `quote` and `Ready`. Include those synthetic containers
in the same check. Preserve actual macro operations, ordinary quoted
data and explicit lists headed by quote. Check that the required
parentheses after #a and #o cannot be supplied by a second prefix.
[Assignment clarification 01](cc-prompt-iteration01.md) records this
scope extension during the initial implementation before candidate review.

[Correction 02](cc-prompt-iteration02.md) is the first frozen-review
correction. The first candidate missed two named import groups. The
lead confirmed ten admissions across five routes. Preserve that
candidate's patch, outputs and review separately from the correction.
