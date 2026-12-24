# S01 verification

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| LR-01 | Explicit local selection and sequencing | Actual map, map-error, and-then, fold, defaults, callback counts, exceptions and falsy inputs | correctness-grade | RP-01 | verified | [29 per route](artifacts/helpers.lykn) and [independent replay](cdc-verification.md) |
| LR-02 | Typed reader preserves failures | Real files, parse, path, field, cause, missing/null/value, validation and skipped effects | correctness-grade | RP-01/08 | verified | [Source](artifacts/local-result.lykn), [observed outcomes](artifacts/reader.txt) and [cause checks](cdc-verification.md) |
| LR-03 | Propagation has a precise control | Explicit matching and lexical return reproductions, exact single evaluation, target, identity, mapping, cleanup, contracts, async and negative matrix | correctness-grade | RP-01/06 | verified | [Decision draft](artifacts/contract.md) and [twelve baseline fixtures](cdc-verification.md). Implementation held. |
| LR-04 | Prelude migration baseline | Replay pinned source and current program, inventory analysis vs runtime, shadows and downstream R1 | serious | RP-07 | verified | [36 outcomes and R1 handoff](artifacts/prelude.md) |
| LR-05 | Independent disposition and human choice | Replay packet, review findings, present source and separate unapproved decisions | correctness-grade | RP-01 | open | [CDC review](cdc-verification.md) complete. [A/B/C](artifacts/contract.md) await Duncan. |
