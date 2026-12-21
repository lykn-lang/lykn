# Diagnostics handoff

| Gate | Acceptance | Status |
| --- | --- | --- |
| L0a | [Return annotation](slice01-list-return-diagnostics/ledger.md) | Verified privately, RA-01–04 |
| L0b | [Function head](slice02-function-head-diagnostics/ledger.md) | Verified privately, FH-01–04 |
| Pair | [Composition](closing-report.md), [independent review](cdc-verification.md), [Book](artifacts/book.md), [replay](artifacts/replay.md) | Verified on `ee48ef22` and `c711761` |
| Integration | [GitHub CI, Pages and rolling EPUB](artifacts/promotion-receipt.md) | Both verified commits promoted on 2026-12-21 |

Retain the [failed review](artifacts/independent/review-d80e2426.md)
as a distinct result. A passing suite alone missed the class method and
object key. See the [retrospective](cdc-retrospective.md).
