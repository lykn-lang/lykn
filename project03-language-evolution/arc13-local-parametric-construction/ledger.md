# Arc13 verification ledger

| Gate | Evidence | State |
| --- | --- | --- |
| Temporary cap | Original pinned bundle, unchanged recipe, 96 KiB policy | Local baseline passes at 92,144 bytes |
| C1 | [First browser checkpoint](artifacts/first-browser-checkpoint.md), constructors, typed bind, ambiguity and runtime identity | Verified. First size 93,629 bytes |
| C2 | [Nested instances and joins](artifacts/first-browser-checkpoint.md#c2-follow-up), [final independent reachability cases](cdc-verification.md) | Verified |
| C3 | [Independent parameter and return replay](cdc-verification.md), including actual checked output and runtime guards | Verified |
| Pair | [Slice ledger](slice01-local-construction/ledger.md), [final compiler and paired Book](artifacts/gates.md) | Verified privately. Final size 95,848 bytes |
| Release | [Joint L1/L2 promotion, CI and deployment](artifacts/promotion-receipt.md) | Promoted |
