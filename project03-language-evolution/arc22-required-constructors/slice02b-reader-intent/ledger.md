# S02b · Reader intent checks

[Plan](slice-plan.md) · [Arc checks](../ledger.md)

| ID | Required evidence | Status |
| --- | --- | --- |
| RI-01 | Classify reader and expansion paths, structural consumers and genuine data/pattern uses on both compilers. Establish baseline examples. | Verified against [design and inventory](artifacts/reader-intent-design.md) and [baseline](artifacts/lead-baseline.md). |
| RI-02 | Distinguish #a and #o at list-only sites including ADTs and independent forms. Check empties, nested cases and useful diagnostics. Explicit array and object names remain legal. | [Verified after import correction](cdc-verification.md) |
| RI-03 | Preserve value semantics, quote, legitimate patterns, reader API and generated forms. Compare macro input, expansion and fresh modules. | [Verified with API changes recorded](closing-report.md) |
| RI-04 | Independent replay on native, Public and both browser profiles, focused regression suites and pinned browser budget. Preserve failures, review and retrospective. | [Accepted locally at 4f0a55e1](closing-report.md) |
