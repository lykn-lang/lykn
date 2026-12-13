# Native semantic preparation baseline

The coordinating CDC ran the accepted release CLI from `.worktrees/0.6.x`
at `8a9a4e74db06e3e1ae5e2ceea7a469e53fa0f43a`. The existing tested binary
`bin/lykn` had SHA-256
`991f5d6359731578f309f2275321d33f838e5de68919b5c2b5002cec0e369e77`.
Each fixture was a separate scratch `.lykn` file. Commands were
`bin/lykn check <path>` and `bin/lykn compile <path>`, with a new
`XDG_CACHE_HOME` and the seeded user Deno cache. The archive preserves
fixtures, stdout and stderr.

| Fixture | Check exit | Compile exit and observation |
| --- | --- | --- |
| Bare type with an incomplete top-level match | 0 | 1, missing `(Text _)` with a wildcard suggestion |
| Inline exported type with the same incomplete match | 0 | 1, unknown constructor `MissingField` |
| Inline exported type with a complete top-level match | 0 | 1, unknown constructors `MissingField` and `Text` |
| Direct typed bind with an incompatible literal | 0 | 1, annotation `:number` incompatible with string literal |
| Bare type with complete top-level match | 0 | 0, existing unused type-name warning |
| Inline exported type with a match nested inside a call | 0 | 0, existing nested check boundary |

The final control distinguishes a successful compile unrelated to the
missing registry entry from an actual checked top-level match. No
qualified semantics were exercised.

The [baseline sources and receipts](baseline-replay.tar.gz) have SHA-256
`10bf8cadb2df7306b6981f37bc492e0f90d650c0ec15c23f48181d396e9b2bf2`.
