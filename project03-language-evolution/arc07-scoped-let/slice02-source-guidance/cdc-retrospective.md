# Source guidance retrospective

The Project 10 merge changed what an adequate source audit meant.
Pinning the actual release tree before editing made its 17
examples first-class inputs and let the original compiler slice
keep an exact, source-identical historical proof.

A clean cherry-pick missed an interaction between raw declaration
normalization and the release's lexical-owner checks. Running both
named tests on the exact release baseline and the composed source
isolated it. Future changes that share a kernel/surface spelling
should test names in both roles, including a kernel pattern and a
following sibling, on the actual integration baseline.

Separate native and in-app execution caught different kinds of
drift. The complete 17-output comparison protected message and
await order. The legacy threading example failed before its new
blocks, so the edit was withheld and the existing discovery gained
a concrete witness. The Gate's standard target layout and the
required macOS subprocess approval were necessary for real
execution. Metadata assertions should parse the resulting commit
objects before assigning their revision pins to review.
