# Independent verification

2026-12-13. Luna 6/high reviewer independently accepted the clean local
candidate `1a1cb0520ea81b7576bc9bd1604023aba33d951a`, tree
`a34da68a649cd8f98d397211d2bce86194e293d9`. A separate Luna 6/high
context authored the regression. CDC recorded the verdict and reconciled
the separately reproduced full gate and delivery evidence.

| Row | Verdict | Evidence |
| --- | --- | --- |
| EA-01 | Verified | Fresh actual native runtime and public semantic-role checks return the same full oracle from both fixtures. Reviewer independently reproduced the release baseline. The old native failure and current paired controls show why the regression discriminates. |
| EA-02 | Verified | Native recursive/nested/zero/guard and export-registration tests passed, as did native local ownership and six public per-call isolation tests. Public embedded ADT and language runway passed 17 combined. The source diff is confined to the two fixtures and their Rust and Deno registrations. |
| EA-03 | Verified | Reviewer inspected real staged package, IIFE and materialization stdout receipts from the exact candidate. CDC separately ran the production package and cold compiler routes and exact `make check`. The existing Type and Match reference and Project Structure ID-19 support the guide no-op. |

The public semantic-role run passed 15 tests and 45 steps independently.
Reviewer checked that the fixtures differ on the first line alone and
the new match enters the issue's original unannotated function path.
Both observe 42, field values and one read each in declaration order,
and the negative guard fallback.

The first full gate stopped on a stale release-binary diagnostic. A
scoped rebuild of the disposable CLI artifacts restored the normal
gate. CDC reran the full gate on the same committed source and obtained
a complete pass. Actual staged, cold and gate receipts are in the
[reproduction record](artifacts/reproduction-and-verification.md).

The EA row walk accounts for the [assignment](cc-prompt.md) and
[implementer return](closing-report.md). Arc04 keeps its local ownership
and qualified-type work. Arc06 owns imported interfaces. P07 and Project
09 can use this verified local exported pattern behavior at the pinned
release. The source regression candidate and planning close are local.
