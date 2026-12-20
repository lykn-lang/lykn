---
project: project11-adt-research
arc: arc03-parametric-type-contract
slice: slice02-type-constructors-and-parameters
status: closed
version: "1.2"
---

# Type constructors and parameter binding

2026-12-20 v1.2. [Option A and typed bind accepted](artifacts/syntax-decision.md).
The prior review remains the record of the evidence available at that point.

2026-12-20 v1.1. [Design investigation complete](closing-report.md).
The [independent review](cdc-verification.md) covers TC-01–04 at
`9fb8ee0c`. Language adoption remains open. No implementation began.

## Original scope · v1.0

2026-12-20. Start from the [S01 controls](../slice01-current-types-and-consumer-witnesses/closing-report.md)
and [promoted local proof](../../../project03-language-evolution/arc10-adt-subject-evidence/artifacts/promotion-receipt.md).
Planning `5df4c6a8` is the reconciled baseline on `github/planning` at
`a1cc9f4c`. Its tree `f2fa7d905cff97be3989e9d3dcb074dd75ed5e9b` is
identical to the pre-replay snapshot `54eeee4e`. Eighteen unpublished
commits remain local.

## Authority and delivery

The operator authorized Autonomous Mode through this design slice.
OpenAI Sol 6.1/high coordinates, challenges the proposal, independently
verifies the [ledger](ledger.md) and writes the retrospective. OpenAI
Luna 6/high owns the [assigned design and proposed close](cc-prompt.md).
The primary arbiter owns syntax selection for the recommendation, current
compiler observations, source comparisons and canonical planning integration.
Home is `lang/.worktrees/planning`, branch `planning`. No implementation
branch is needed for a research record. Inspect `lang/.worktrees/0.6.x`
at `c2fdff16` and Book `main` at `262e1d3e`. No compiler, package,
guide or Book edits. No Python, mocks, new dependencies or remote writes.
Preserve serious conflicts for operator discussion. Design review is separate
from the operator's language decision. No authority to open S03.

## Question and checks

How can a reader name the error type when only the success case is present?
Compare language precedents with the actual reader, annotations and pattern
forms. Use the [PT-02 requirement](../ledger.md), the four-by-six
construction cases, recursive and nested instances, lexical substitution,
ambiguous payloads, invariance and mutation. Keep PT-03–07 assignments
visible. Distinguish syntax the release reads, behavior it implements,
and the proposed contract. Prefer small examples that can disprove a rule.

Future paired Book author and independent reviewer belong to each receiving
implementation slice. Plan lessons for `src/part2/chapter10/2-type.md`,
`6-match-expression.md`, `7-exhaustiveness.md`, `8-option-result.md`,
`src/part2/chapter7/5-higher-order.md` and Guide 05. Use the pins above for
comparison and the future paired revisions for actual delivery. Require
positive and rejected examples, both compilers, checked and stripped runs,
diagnostic inspection, rendered HTML and EPUB and a readability review.
