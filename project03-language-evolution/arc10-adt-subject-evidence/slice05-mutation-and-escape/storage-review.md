# S05 review · expression identity through storage

2026-12-20. The [first resumed build](cc-prompt-iteration01.md) passed the earlier 471 programs and mixed-reset runtime check. Independent challenges found two opposite problems in its effect handling.

- A name-only walk reached inside a conditional's scoped let. It discarded the outer `x` when an unrelated inner `x` was stored in an object or symbol property. The partial outer match must still diagnose its missing sibling.
- A value passed as an extra argument to a `swap!` updater escaped without consuming its proof. All arguments finish evaluation before the call, and a later grouped clause observes the preceding call.

Keep the original 471 observations intact. The [independent supplement](artifacts/accepted/replay-storage-supplement.lykn) adds 72 units covering the six storage forms, direct and bound alternatives, shadows, unrelated origins, condition reads, complete runtime examples, evaluation order and singleton recovery. Before testing the repair, all predecessor expectations passed on the repaired S04a compiler. Driver SHA-256 `9c61f684db6dbd0fc7451f22d6aa3cd0ff629c788da0ef8a122ff28c204fae07`. The original, path-bearing baseline receipt had SHA-256 `f97d074862900fccdeb74e1f1deb52b7e040ba607bd09053a054553308fae929`.

A provisional change to use evaluated origins consistently (binary `6bf9c674`) corrected the original examples but lost array storage. The existing array-alias probe and both new direct and bound array controls rejected a partial match after the escape. Retain these failures as regression evidence. Require all three to accept, the unrelated-origin controls to retain their diagnostics and [the native replay](artifacts/accepted/extend-storage.lykn) to agree before close. See the [ledger](ledger.md).
