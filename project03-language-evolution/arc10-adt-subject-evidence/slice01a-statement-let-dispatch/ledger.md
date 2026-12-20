# Qualified let correctness

| ID | Acceptance | State |
| --- | --- | --- |
| QL-01 | Red before green. Explain the trace and reproduce wrong arm, missing namespace and payload, including wildcard, against real native and strict Public. | [done](artifacts/verification.md) |
| QL-02 | Focused repair. Cover both orders, owner identity, scope exit, namespace aliases, shadows, defaults or destructure, sequential evaluation, partial throw, block and expression controls in checked and stripped output. | [done](cdc-verification.md) |
| QL-03 | Replay 430 source and 975 extracted baseline inputs with pinned diagnostics and actual runtime controls. Review new or changed sites separately. Verify build/dist including htmx and canonical make check. | [done](closing-report.md#verification) |
| QL-04 | Paired Book lesson with real executions and HTML/EPUB verification. Keep the S02 coverage boundary accurate. | [done](closing-report.md#verification) |
| QL-05 | Sol independent replay, diff review, regression sensitivity, limitations, retrospective and cross-project handoff. | [done](cdc-retrospective.md) |

## Red checkpoint · 2026-12-19

At 746202ca the two new native CLI tests fail on missing Alpha payload
and missing Choice namespace. The arbiter's 14 sources give 22 unexpected
native results out of 28 and all 14 strict Public outcomes agree with
expectations. Sol separately observed 36 native failures over 21 inputs.
Both active-choice and active-fallback exit successfully with the wrong
literal. Preserve those results independently of exceptions and warnings.
The repeat-release CLI comparison agrees on all 1,405 decisions and 944
emitted documentation programs. Diagnostic group order varies on rerun.

## Local close · 2026-12-19

The final regression consolidates the early cases into a table with four
scenarios in both modes. [42 runtime observations](artifacts/dispatch-after.tsv)
and [60 diagnostic results](artifacts/diagnostics.tsv) agree with expectations.
The independent reviewer added two annotation controls to the original
21 inputs. The expanded replay has 38 failed assertions on the release
and zero on the candidate. [S02 handoff](closing-report.md#handoff-to-slice-02).
