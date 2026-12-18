---
project: project03-language-evolution
arc: arc04-qualified-adts
slice: slice14-generator-iterator-typed-discard
status: closed
version: "1.1"
depends-on: [slice10-typed-boundary-prerequisites]
---

# Generator typed discard through one iterator

Duncan authorized the deferred generator typed-discard case in
Autonomous Mode on 2026-12-17. Luna 6 High implements the native
and public paths. Sol 6.1 High independently validates the combined
commit. Source work is on `codex/generator-iterator-typed-discard`
in `.worktrees/contract-predicate-lowering` from published
`90c0a9a6bc436c348019ff4b9d32701f6a1bbe8c`. Planning is in the
canonical `planning` worktree.

The requested D28 release and Book work was already present on
GitHub. The published compiler delivery `538b90af` is an
ancestor of `90c0a9a6` and was delivered with its own validated
composition. The patch-equivalent Book `248ddff` is an ancestor
of `adf82b6`. Its §21.3 bytes match the earlier rebased chapter.
Both local default checkouts fast-forwarded to the current refs.
[Published D28 evidence](../slice10-typed-boundary-prerequisites/artifacts/d28-promotion.md)

Admit one fixed explicitly typed positional discard beside one
existing typed selected parent in one array formal of the existing
one-selection generator lane. Preserve call-time iteration, the
exact private discarded value and selected object, first-resume
guard ordering, and all existing callable and held-shape decisions
outside that geometry. An explicit `:any _` reads the value and
needs no resume guard. A bare elision advances without reading it.

The [S10 close](../slice10-typed-boundary-prerequisites/closing-report.md)
retains its original dispositions. This slice owns this one residual
TB-02 shape. It leaves the other deferred shapes with Arc04.
The [compiler assignment](cc-prompt.md) defines the source and
runtime cases. The [ledger](ledger.md) tracks independent acceptance.

On 2026-12-17, Sol 6.1 High independently accepted exact source
`2872d6a518b68d7f093417050f5f626d7f58e320` and closed GD-01 through
GD-03. The [delivery record](artifacts/generator-iterator-typed-discard-delivery.md)
contains the validation details, replay and the separate native await
finding. The [retrospective](cdc-retrospective.md) records the
authoring corrections and independent review.

The [release promotion receipt](artifacts/promotion-receipt.md)
records patch-equivalent `16b2ff53` on `release/0.6.x`, independent
actual-release checks and all six successful hosted CI jobs.
