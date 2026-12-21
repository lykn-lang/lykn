# F1.2 verification ledger

| Gate | Required proof | State |
| --- | --- | --- |
| Versioned exports | Exact v2 owner/case names, real ESM projections, default/mixed v1 controls and collisions | Done. [Independent replay](cdc-verification.md) |
| Private artifact pair | Actual compiled JS and d.ts, fresh directory only, private package manifest, rejected selection leaves destination untouched | Done. [Native package replay](artifacts/gates.md#native-package-and-consumer-replay) |
| JavaScript consumers | Actual writes, shallow identity, aliases, forwarding and distinct module evaluations | Done. [Independent replay](cdc-verification.md) |
| TypeScript consumers | Real generated declarations, strict positive narrowing and readonly/owner diagnostics through direct and package resolution | Done. [Independent replay](cdc-verification.md) |
| Composition | Full compiler suite, actual build and stage, Public and browser parity, browser budget and independent replay | Done. [Composition gates](artifacts/gates.md) |
| Paired Book | Chapters 14.4 and 16.6, runnable producer and real consumer checks, rendered HTML and EPUB | Done. [Book gates](artifacts/gates.md#paired-book) |
