# Arc17 · M1 acceptance · December 23, 2026

The [four rows](ledger.md) satisfy the [M1 delivery requirement](../artifacts/parametric-delivery.md)
for the supported source-backed interface. The final consumer and Book
changes are accepted privately at `c73f176c` and `e95e09c`.
The compiler release is still [86eccc36](producer-promotion.md).
Book main is still [4f85bf6](artifacts/reader-promotion.md).

| Evidence | What it establishes |
| --- | --- |
| [S01](slice01-interface-contract-and-entry/closing-report.md) | An explicit version decision separates interface format from runtime representation and fixes the compatibility obligations |
| [S02](slice02-versioned-graph-readers/closing-report.md) | Exact v1 and v2 readers, mixed graphs, scoped binders, substitution, callable shapes, invalid and unsupported inputs |
| [S03](slice03-producer-verification/closing-report.md) | Actual producer output and named forwarding, installed identity and stale controls without executing producers |
| [S04](slice04-imported-consumers/closing-report.md) | Both compiler families consume the installed types, preserve aliases and reject cross-installation substitution. Chapter 16 demonstrates both outcomes |

Read the [integration boundary](slice04-imported-consumers/integration.md)
before using the opt-in routes. The host must supply the actual resolution
and install matching bytes. Proof of a type definition does not prove
what an arbitrary imported function returns.

[Project11 Arc05](../../project11-adt-research/arc05-parametric-callables-and-modules/ledger.md)
receives PG-03 and PG-06 evidence. Keep both open through M3. M2 still has
to establish helper guarantees at every normal exit. M3 separately owns
the compatibility and migration rehearsal. Neither begins here. No
release policy, runtime default, registration or publication changed.
