# Promoted baseline, 2026-12-21

Compiler `b6f4a512d730f91c4ab7049bf8dfa5bf4c29aca9`.
Book `08118b458ec1de3945dfab12214e896e5fba1a2c`.
The [arc migration census](../../artifacts/migration-census-close.md)
covers the inherited compiler routes and source migration risks.

Independent CDC ran six Lykn sources through native, Public and browser.

| Witness | Observed across the three routes | Slice target |
| --- | --- | --- |
| Complete nested result | `0 g` | Preserve runtime and prove the selected number |
| Omitted inner empty case | Compiles, then unmatched at runtime | Static case path `Result:Ok Option:None` |
| Nested number passed to string sink | Compiles, then runtime argument TypeError | Reject the incompatible typed use statically |
| Failed guard after a write | `guard 7` then `after changed` | Preserve real field reread |
| Later arm uses old number fact after write | Compiles, then runtime argument TypeError | Reject stale typed use |
| Once-only opaque subject with fallback | `0` then `calls 1` | Preserve runtime control with no new opaque inference |

The inherited pinned browser measurement is 99,803 bytes. The approved
limit is 100,352 bytes, leaving 549 bytes at entry.
