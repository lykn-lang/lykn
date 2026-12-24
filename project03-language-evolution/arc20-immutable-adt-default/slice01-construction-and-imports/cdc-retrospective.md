# Review notes

A frozen runtime value can conceal a missed compile-time diagnostic.
Checking reflective mutation alone would have missed native delete and
whole-cell writes. Keep separate checks for compilation and observable
effects. Include a legal nested cell in any future write matrix.

Use explicit control profiles for old fixtures that exercise a specific
producer identity. Inspect actual JS and declarations together when the
default changes. Keep generated test edits out of active full builds.
