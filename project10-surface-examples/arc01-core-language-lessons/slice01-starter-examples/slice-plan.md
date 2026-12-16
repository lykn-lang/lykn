---
project: project10-surface-examples
arc: arc01-core-language-lessons
slice: slice01-starter-examples
status: closed
planned-release: null
depends-on: []
---

# Starter surface examples

Deliver FizzBuzz, Church numerals and factorial CLI as three self-contained
surface Lykn files. This assignment ends with the tested, committed candidates
and their proposed layout review. Operator acceptance is required before their
use as #10 goldens. No source integration or external publication is authorized.

## Assignment and pins

- Autonomous Mode authorization on 2026-12-13. CDC selection GPT-6.1 Sol/high.
  Separate CC implementation and independent review use GPT-6 Luna/high.
  Record independent verification in `cdc-verification.md`, with actual role
  attribution. Planning edits and reconciliation belong to CDC.
- Source base is the refreshed upstream `release/0.6.x` tip
  `641618012a3fe7b9f3d097431be9963ff621d2e6`. Source branch is
  `codex/project10-surface-examples` in managed worktree
  `lykn-project10-surface-examples/lang`. LFE source pin stays
  `0aa820e93bb592a821fe0a50b1db7e8926e56b30`.
- [Issued CC assignment](cc-prompt.md) specifies design and verification.
  Only the three named new source files belong in the candidate commit.
  Keep exact local launch commands, behavior and formatter observations.

## Review boundary

The hand-authored sources are the layout proposal. Review compact calls,
function name placement, :args and :returns pairs, short and nested :body
values, indentation in match clauses and closures, and comments. Preview
the current formatter in stdout mode. Preserve the source bytes. Compare
actual readability and behavior before adopting the examples as goldens.
The formatter slice retains width policy, full coverage and test wiring.
The [ledger](ledger.md) keeps execution evidence separate from that decision.

## Initial candidate at the layout review gate

Candidate `1045d122f993a55381782590b200074ce72519f1` passed independent
focused verification and the full repository gate from a space-free
checkout. Read the [implementation return](closing-report.md),
[independent verification](cdc-verification.md) and
[layout comparison](artifacts/layout-review.md). The Operator layout
decision remains open. The candidate is still local on its task branch.

## Version history

- 2026-12-13 v1.0. Opened the three local source examples through layout review.
- 2026-12-13 v1.1. Recorded candidate and independent evidence for the layout
  review, including the space-free full-gate rerun.
- 2026-12-13 v1.2. Closed the starter slice after the Operator accepted the
  layouts and the approved wrap passed independent and full validation.
  [Final assignment](cc-prompt-iteration01.md) delivered
  `256a11fa993d11cf66654225fadef647913f4241` on the local task branch as the
  first #10 golden source revision.
