# Independent compiler verification

The separate Luna/high reviewer approved
`14eb713b51593692358bb3108045bfdbcf8b4225` after staged and native checks.
Native and public/browser execution preserved completed writes through a
throw and skipped the later clause. Both printed `1 0 0 [ 1 ]`. Native
statement branch and loop and a public effect-only callback executed.
Native and browser rejected an initializer and explicit return that consumed
a group. Shadowed public heads compiled as calls.

The browser exercises a staged `lang/` package. A first observation used
stale warmed artifacts and was withdrawn. Fresh candidate `lykn build` and
source/staged comparisons established artifact identity before retry.
Matching embedded files and an actual materialized-compiler CLI test passed.
The corrected native grouped-only binding probe emitted no warnings.
Focused native tests passed 4/4, public/browser 9/9 and component Clippy
passed. Both scope visitors now track executable grouped operands.
The full source and Book composition gates belong to S03.
