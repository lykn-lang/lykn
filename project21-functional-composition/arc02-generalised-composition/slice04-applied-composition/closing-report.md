# GC-04 · Typed retry and Option comparison

**Subsequent disposition.** [Duncan approved the source and dropped the helper](artifacts/source-review.md).
The [integrated check](../../../project03-language-evolution/arc21-lexical-composition/release-249ab927.md) corrected
the standalone consumer instructions. A2 remains open. The original review follows.

[Plan](slice-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Gates](artifacts/gates.md)

2026-12-27. The release branch compiler at 87359a59 executes the
examples. Language task 274e9c35 includes 9298e3a2. Chapter 13 has a
dedicated section on Book task 39b85e5. These commits are local.

- A1 verified. Zero calls the next function. None skips it. Explicit
  matching, a lifted ordinary composition, direct bind and saved
  contextual composition agree on the exercised inputs.
- A2 partial. The [trace](artifacts/trace.md) preserves both earlier
  and later causes, numbers and limits. A concrete constructor callback
  works. A checked generic bare constructor and ordinary nominal payload
  still fail. Keep [these limits](artifacts/typed-boundaries.md) visible.
- A3 verified. A fresh detached checkout reproduced 24 route outcomes.
  All new Book examples and the four-expression table ran independently.
  One [shared correction](cc-prompt-iteration01.md) covered both lanes.
  D-2612-BK29 remains a known standalone Book issue.
- A4 delivered. [Return to Project11](artifacts/project11-handoff.md)
  with map-error inside the next stage. Retain and-then-with on hold.
  A decision on packaging or propagation has not been taken.
- A5 awaits Duncan. Compare the type of wrap, the matching direct
  constructor in the concrete example, and the final two-line joining
  code. Review whether the current evidence requirement makes the
  source harder to read than necessary.

The [CDC archive](artifacts/independent.tar.gz) has SHA-256
`6e6268a387a219dced1d79edd230b22f40a76ca78a93cd72761440bf29e2de2e`.
In a fresh extraction of teaching, preserve observed as captured and
create a fresh observed directory. Supply candidate-lykn and build from
the verified release as in the [lead trial](artifacts/typed-boundaries.md).
Run `deno run --config project.json --cached-only --allow-run=./candidate-lykn,deno --allow-read=. --allow-write=observed observe.js`.
The lead matched final-research-comparison.log byte for byte for 26
sources across four paths. From imported, captured scoring with
`deno run --no-config --allow-read=data score.js` confirmed 12 more
outcomes. The separate eight selection observations reproduce a gap.

FP-04 and FP-07 remain open for the broader error design and human
review. FP-06 has technical evidence for the compiler-only delivery.
FP-08 has a concrete handback for discussion. Do not count these as
project acceptance or open GC-05 on this authority.
