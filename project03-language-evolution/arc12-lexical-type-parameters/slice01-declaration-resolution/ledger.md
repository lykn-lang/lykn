# PA-01 · declaration checks

See the [paired lesson](../artifacts/book.md), [replay instructions](../artifacts/replay/README.md)
and [iteration findings](../artifacts/replay/iteration-notes.md).
The [independent review plan](../artifacts/independent/final-verification-plan.md)
keeps the final source pin separate from those development observations.

| ID | Claim | Evidence needed | State |
| --- | --- | --- | --- |
| LT-01 | The change preserves existing source | [Real baseline census](../artifacts/preflight/preflight.md), quote and macro controls, reader and formatter | Baseline verified. Candidate pending |
| LT-02 | Both analyses preserve owner and slot identity | Direct graph tests, shadow, forward, nested and recursive declarations | Active |
| LT-03 | Malformed and unsupported uses fail safely | Positive and negative cross-route replay including stripped output and L0 | Active |
| LT-04 | The implementation fits its delivery routes | Repository gates, independent checks, browser bytes, real package | Open |
| LT-05 | The lesson describes the checked behavior | Guide examples, Book fences, negative replay, HTML and EPUB | Open |
