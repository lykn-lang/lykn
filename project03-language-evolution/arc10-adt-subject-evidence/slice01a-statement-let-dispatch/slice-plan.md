---
project: project03-language-evolution
arc: arc10-adt-subject-evidence
slice: slice01a-statement-let-dispatch
status: closed
version: "1.1"
---

# Restore qualified dispatch inside statement let

2026-12-19. Operator approved the focused D-2612-QLTM repair before S02.
[Defect and witnesses](../slice01-evidence-model-and-census/artifacts/statement-let.md)
at release/0.6.x 746202caef35ea18e27a3a20d7bff6b9fd4a3076 and Book main
33abd0697ae2aba797a30240b2accbb018ab1ee6. Upstreams refreshed. Start on
clean isolated codex/p03-a10-adt-subject-evidence and
codex/p03-a10-adt-subject-book branches at those exact pins.
Retain S01 as the before image. [Prompt](cc-prompt.md) and [ledger](ledger.md)
govern work under the [arc authority](../arc-plan.md#operational-scope).

First fail a real runtime test on the release. Trace owner discovery,
lexical visibility, pattern occurrence and emitted dispatch. Reuse existing
semantics. Keep sequential lexical scopes, generated names, owner identity,
shadows, evaluation order and scope exit sound. Check every branch by value.
Pair a small Book lesson with the fix, checking both native modes, strict
Public and the rendered editions. Repeat the release population comparison
and verify all changed decisions. Defer expanded evidence transfer, new
fallback policy, generic typing and unrelated discoveries. Stop on serious
issues or necessary scope changes. No release integration or push.

2026-12-19 v1.1 · [Local close](closing-report.md) at compiler
`4c39dd12` and Book `948f2436`. The paired census adds one complete
Delivery match to the original 144. AE-02 owns the next proof.
