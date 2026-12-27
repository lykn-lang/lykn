# Arc22 · What to keep for the next language change

[Scope](arc-plan.md) · [Duncan’s source review](artifacts/source-review.md)

## Where the reader belongs

The two spellings `(array Case)` and `#a(Case)` made a useful test pair.
A grammar can allow two constructor names in the first form and still
reject the second. By the time the declaration decoder ran, the two
had the same children. Saving the origin on the list lets every
structural consumer ask the same question. Keeping that fact on a
child would misclassify a new list built from existing elements.

A local test at the final decoder would have missed import discovery.
For the next clause, trace discovery, expansion, binding, validation
and emission. Test whole forms passed through macros alongside lists
built afresh, and run ordinary scalar errors through the original and
candidate compilers. [S02b](slice02b-reader-intent/cdc-retrospective.md)
and [S03](slice03-tooling-and-consumers/cdc-retrospective.md) show
why both the successful routes and the diagnostic comparisons matter.

## How an example earns its place

A literal search for `(type` mixes declarations, references in exports,
quoted input, diagnostic fixtures and even prose. Review occurrences by
role and exercise the first-party consumers. A mechanically updated
assertion can pass after losing the ability to detect a real failure.
Removing the heading between two Book sections exposed that distinction.

Duncan found a nested field easier to read when the constructor and
its payload occupied different lines. The type stays first. Build the
annotation from a type parameter through an optional value to a result.
Then show how to construct a value. A fresh author wrote the grammar
correctly and still ran into a pre-existing type-evidence limit when
combining two local families. Retain that attempt alongside the working
example. Future composition trials should include a non-primitive
payload and record separately what is declared, constructed and inferred.
