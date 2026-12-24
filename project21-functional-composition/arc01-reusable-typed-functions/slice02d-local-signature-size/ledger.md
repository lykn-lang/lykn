# S02d acceptance

| ID | Criterion | Status | Evidence |
| --- | --- | --- | --- |
| SZ-01 | Exact functional source/binary/patch/size input preserved before refactor; isolated changes have reproducible hashes and measurements | met | [Frozen input](../artifacts/ls04-functional.md), [CC trials](artifacts/cc-execution.md), [CDC packet](artifacts/cdc-final-replay.tar.gz); policy-only diff a16cbc38 retained |
| SZ-02 | Coherent readable sharing preserves ordinary/local/generic behavior, diagnostics, effects, lexical identity, APIs and all four routes | met | [CDC](cdc-verification.md): source proof, 182 tests/24 steps, 120 assertions, 30+48 snapshots, macro 2/2 and 47-file parity; [lead replay](../artifacts/ls04-amended.md) |
| SZ-03 | Official pinned DD-37 gzip is at most 122,880 under explicit temporary policy; baseline/comparator/tooling unchanged and prior 112 KiB failure preserved | met | Independent policy-only 114,734 and restored 114,735 gates exit 0; 8,145 margin. Original 112 KiB failure retained; row uses Duncan's amendment |
| SZ-04 | Mirrors/package contents match; independent/full/citation/replay gates and retrospective complete | met | [Lead](../artifacts/ls04-amended.md): 2,465 Rust/70, 1,976 suite/121, 501 docs, 66 committed citations/archive replay; source 0c440763 matches tested patch; [retro](retrospective.md) |

S02b LS-04/05/06 and the parent S02 obligations are not closed by a size claim.

Policy amendment: original SZ-03 limit 114,688 was NOT met. Duncan explicitly
approves temporary 120 KiB (122,880) for Project21 Arc01 delivery, with review
at Arc01 closing/before further increase. Threshold only changes; bytes and
failed gates remain evidence. See [policy assignment](cc-prompt-budget-policy.md).
The [closing report](closing-report.md) records the separate policy and
classifier measurements and acceptance at 0c440763.
