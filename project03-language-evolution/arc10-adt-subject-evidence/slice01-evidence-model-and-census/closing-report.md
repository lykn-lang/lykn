# Slice 01 · Evidence model and migration census

2026-12-19 · Investigation on lang release/0.6.x `746202ca` and Book
main `33abd069`. The [opening assignment](cc-prompt.md) was committed
at planning `072aa923`. Findings are preserved at `3a805e13`, `aacebbb2`
and `1767536b`. No production compiler, Book, browser or release change.

## Decision

Start with the owner of an immutable, qualified local fielded value.
Require every case even if the initializer names only one. The protected
owner and tag survive a proved payload-only write. Never infer the current
payload type from that fact. Keep legacy writable tags, unknown effects,
unsupported binding forms, imported helpers and generic arguments outside
the first proof.

**Hold S02 for D-2612-QLTM.** Native statement-position let can silently
select Alpha for a Beta value even with complete coverage or a wildcard.
An earlier qualified construction makes the namespace available and reveals
wrong dispatch. Without it a missing namespace can fail first. This
pre-existing emission bug changes the order of work. A dedicated correctness
increment before S02 is proposed for operator discussion. Preserve this
baseline when repeating the census after repair.

## Row walk

| Row | Evidence and disposition |
| --- | --- |
| EM-01 | [Route matrix](artifacts/routes/em01-book-analysis.md) and [independent controls](artifacts/review/README.md). The native direct Beta subject rejects the missing Beta arm. Bind and alias accept in both modes and reach the runtime throw. Selecting Alpha can hide the omission. Public, static diagnostics, runtime values and declarations were separated. [Scoped dispatch](artifacts/statement-let.md) records the materially different failure. |
| EM-02 | [Transfer contract](artifacts/evidence-model.md). Reviewed owner and value aliases, later invalidation, grouped and scoped forms, same-spelled families, guarded arms, direct :any and the legacy-root check. Use lexical identity in production. The inventory's span correlation cannot establish it. |
| EM-03 | [Cold baseline](artifacts/baseline/README.md) and [native census](artifacts/census/README.md). 430 tracked units and 975 extracted inputs yield 144 retained sites. Four plausible qualified bindings in two inputs, all already covered or with fallbacks. No exact migration count until the candidate compiler runs. The independently replayed CLI exceptions and both joined tables compare byte for byte. |
| EM-04 | [Independent review](cdc-verification.md) and [retrospective](cdc-retrospective.md). The observer's initial false negatives and synthetic-span collision were corrected before accepting the matrix. The separate typed arrow-object specimen is recorded against D-2612-AROB. Scope, residual issues and downstream obligations follow. |

## Handoff

- **Proposed correctness prerequisite.** Trace statement-let owner discovery,
  pattern resolution and emitted namespace/tag/payload operations. Verify
  actual branch results, both arm orders, fallback, payloads, namespace alias,
  shadowing, sequential initialization and scope exit in both native modes.
  Keep strict Public as a control. Repeat the census and check paired Book
  examples. Leave S02's expanded diagnostic policy out of this repair.
- **S02 and the Book.** Pair §§10.6–7 and binding lessons with guide 05.
  Show the same complete and missing-case matches after naming and aliasing
  in call, return and initializer positions. Preserve direct :any teaching
  and the runtime throw. [Guide and chapter analysis](artifacts/routes/em01-book-analysis.md)
  distinguishes current behavior from proposed teaching.
- **Project11.** PT-04/07 consume the model and the [dispatch counterexample](artifacts/statement-let.md).
  PA-03/06 need invariant write and erased-owner tests. PG-07 and Project03
  Arc06 LI-01 must establish imported result provenance separately. Generic
  design work can continue. A passing type-level test does not prove which
  arm executed. The option/result library and propagation stay downstream.
- **Scope.** Sol 6.1 High independently verified Luna 6 High's route and
  test-only compiler work. The primary arbiter built the pinned CLI,
  reproduced the failure, ran both populations, authored the join and
  integrated the evidence. All observer changes live in an isolated clone
  and a replay patch. No changes were promoted or pushed.
