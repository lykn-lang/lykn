# Arc20 · Immutable ADTs by default

## Scope

[First promotion](../arc19-module-compatibility/promotion.md) completed
on GitHub. Both checks were green before implementation. This arc
changes the task branches only. It introduces no distribution or
0.5 compatibility commitment.

| Target | Promoted base | Implementation branch | Local tip |
| --- | --- | --- | --- |
| Compiler | `9640eba2` | `codex/p03-a20-immutable` | `438fdc2a` |
| Book | `4befccc` | `codex/p03-a20-immutable-book` | `d805d824` |

## Evidence

- IA-01. [Construction and writes](slice01-construction-and-imports/closing-report.md)
  and [independent compiler verification](slice01-construction-and-imports/cdc-verification.md).
  The case freezes before escape. Nested ordinary values remain shared.
  Static checks catch attributable writes. JavaScript reflection verifies
  the actual object guarantee.
- IA-02. Module manifests without a profile, emitted declarations,
  exports and forwarded values agree. Preserve explicit producer
  controls and reject stale required evidence. Keep the broader
  Project11 PG-07 fallback question separate.
- IA-03. [Seven package rebuild and teaching](slice02-rebuild-and-teaching/closing-report.md)
  and [library verification](slice02-rebuild-and-teaching/cdc-verification.md).
  No package source edits were necessary. Default 0.6 and v1 inputs
  remain distinguishable during verification.

The [ledger](ledger.md) covers this bounded default, not all ADT or
library research. The next integration must refresh both upstreams
and rerun the fixed browser gate. No registry release was requested.
The existing Book and compiler on GitHub still describe M3.

## Replay

Verify both archives from this directory with
`shasum -a 256 -c sha256.txt`. Extract into a clean scratch directory.
See native/report.md, public/report.md, cdc/report.md and
library-final/evidence.md for the attempts and commands. The
[checksums](sha256.txt) bind the packets. The mixed-spelling,
object-return and unused-binding findings remain in the
[discovery register](../../backlog/discoveries.md).
