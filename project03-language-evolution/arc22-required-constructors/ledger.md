# Required constructor lists · acceptance

[Plan](arc-plan.md) · [Survey](artifacts/impact.md)

Duncan settled the required clause and clean break on 2026-12-26.
[S01 review](slice01-declaration-grammar/closing-report.md) covers RC-01
and RC-02 locally. S02 completed RC-03. The [source review](artifacts/source-review.md)
extended RC-02 with reader intent. [All six checks passed locally](closing-report.md).
The [subsequent release integration](release-d0ef1e3d.md) passed both
hosted gates at d0ef1e3d and 5618abd.

| ID | Required observation | Status |
| --- | --- | --- |
| RC-01 | [S01](slice01-declaration-grammar/ledger.md) demonstrates one source grammar on both compilers, including single, multiple, zero-field, fielded and parametric examples. Construction, passing a constructor as a callback and matching produce the expected values. | Verified locally at 494b1cba |
| RC-02 | Malformed clauses fail at the right source location. Binding identity, nested payload validation, wrong-owner rejection, exhaustiveness and unrelated syntax survive on both routes. | [S01 verified](slice01-declaration-grammar/cdc-verification.md). [S02b locally accepted](slice02b-reader-intent/closing-report.md) at 4f0a55e1. |
| RC-03 | Source exports and imports, compiler-generated declarations and supported macro output work from clean inputs. Check native, Public and both browser entry points. Verify exported constructors, interface facts, intentional rejection on unsupported routes and no new runtime dependency. | [Verified locally at 2400fa8b](slice02-modules-and-generation/closing-report.md) |
| RC-04 | Formatter preserves comments and declaration structure on a second pass. First-party library builds, examples, embedded compiler, test corpus and tooling agree. Account for remaining textual matches by role and inspect snapshot changes. | [S03 accepted locally at 97cf6271 with test follow-up ecebfc3f](slice03-tooling-and-consumers/closing-report.md) |
| RC-05 | Guide-only authors can write a small and a parametric type. Record any misleading advice and fixes. Run current examples and Book checks against the candidate. Record Duncan's source-shape review separately. | [Verified locally](slice04-teaching-and-acceptance/closing-report.md) with [author trial](slice04-teaching-and-acceptance/artifacts/typed-examples.md) and [human review](artifacts/source-review.md). BK29 remains open. |
| RC-06 | Independent review on pinned compiler and Book revisions includes clean rebuild, focused positive and negative controls, `make check`, committed `make check-cited-paths`, pinned Deno 2.7.7 `make bundle-size-check` within 120 KiB gzip, and a handback to Arc21 and Project21. Distinguish local verification from promotion and hosted CI. | [Independently verified](slice04-teaching-and-acceptance/cdc-verification.md) at d0ef1e3d and 5618abd. [Handoff](slice04-teaching-and-acceptance/artifacts/composition-handoff.md). |
