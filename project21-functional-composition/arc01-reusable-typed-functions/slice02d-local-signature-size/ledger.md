# S02d acceptance

| ID | Criterion | Status | Evidence |
| --- | --- | --- | --- |
| SZ-01 | Exact functional source/binary/patch/size input preserved before refactor; isolated changes have reproducible hashes and measurements | open | [Frozen input](../artifacts/ls04-functional.md) captured; per-change measurements still required |
| SZ-02 | Coherent readable sharing preserves ordinary/local/generic behavior, diagnostics, effects, lexical identity, APIs and all four routes | open | Source review, focused regressions, independent positives/negatives and lead replay required |
| SZ-03 | Official pinned DD-37 gzip is at most 114,688 with unchanged inputs, cap and measurement | open | Reported provisional 114,941 fails by 253 bytes |
| SZ-04 | Mirrors/package contents match; independent/full/citation/replay gates and retrospective complete | open | Lead owns full gates/Git; no promotion while any required gate is open |

S02b LS-04/05/06 and the parent S02 obligations are not closed by a size claim.
