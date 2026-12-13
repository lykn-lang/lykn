---
project: project10-surface-examples
arc: arc01-core-language-lessons
slice: slice02-data-and-collections
status: closed
planned-release: null
depends-on: [slice01-starter-examples]
---

# Data and collections examples

Deliver four portable examples: geometry and units, collection folds, a
scripted guessing game, and in-memory record queries. This is the second
review batch. Preserve the first accepted goldens from 256a11fa.

On 2026-12-13 the Operator authorized the remaining portable examples in
Autonomous Mode with Sol 6.1/high for CDC and separate Luna 6/high CC and
reviewer. Use the existing managed `lykn-project10-surface-examples/lang`
worktree on `codex/project10-surface-examples` at
`256a11fa993d11cf66654225fadef647913f4241`. LFE origins are pinned to
`0aa820e93bb592a821fe0a50b1db7e8926e56b30`. These examples use only existing
surface syntax and native host APIs. No new infrastructure.

The [issued assignment](cc-prompt.md) gives exact observable outcomes.
Use the [ledger](ledger.md) and independent `cdc-verification.md`. Present
actual hand-authored layouts plus formatter observations to the Operator
before closing the layout gate or adopting any of these four as #10 goldens.
The remaining batches stay in the arc and project roadmaps. Local task work
does not grant release integration or publication.

## Candidate ready for layout review

The exact local source revision is
`9be05b5fac0b6baf5cfa204ca99512560b3863cc`. See the
[implementation return](closing-report.md),
[independent verification](cdc-verification.md) and
[layout comparison](artifacts/layout-review.md). The original assignment and
two small refinements remain preserved
([names and notices](cc-prompt-iteration01.md),
[Shape annotation](cc-prompt-iteration02.md)).
Operator disposition is pending before #10 golden adoption.

## Version history

- 2026-12-13 v1.0. Opened the data and collections batch through layout review.
- 2026-12-13 v1.1. Recorded the four runnable candidates at their exact
  layout review pin, with the existing compiler advisories disclosed.
- 2026-12-13 v1.2. The Operator accepted the four hand layouts.
  Closed the slice at its existing verified pin `9be05b5f` and handed it to #10.
