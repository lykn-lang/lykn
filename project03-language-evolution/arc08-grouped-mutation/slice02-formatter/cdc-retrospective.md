# Formatter slice retrospective

The original formatter already preserved well-formed hand-written groups.
A compact input at narrow width revealed the new format case by wrapping
sibling clauses inconsistently. The small shape-specific formatter path now
handles it while preserving its existing safeguards, including comments and
quoted material. It also gates on the clause shape so it does not consume
unexpected extra operands. Exact narrow/default goldens and runtime comparison
make the format rule and its bounds readable from the tests.
