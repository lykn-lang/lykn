# CLI cleanup batch ledger

Planning/intake only: **0 done/5 open**. Read the [arc plan](arc-plan.md).
The CLI plugins project owns delivery; links to proposals do not close rows.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| CCU-01 | The reported mdify and help findings retain one primary delivery owner, actual scope and no lost requirements. | Reconcile CLI-01/02, P08-17/20/21 and actual selected owning slices, including generated setup and affected chapter paths. | correctness-grade | Duncan's2026-12-14 review | open | | Initial intake is recorded; delivery has not occurred. |
| CCU-02 | The complete CLI help catalogue and shipped nested help are alphabetical. | Inspect real rendered help with core, shipped and registered project commands; verify generated help placement and static no-provider-execution controls. | polish | CLI-02 | open | | Primary implementation P08-17/Arc07; no source change here. |
| CCU-03 | The documented mdify workflow supplies the two requested commands through supported generated setup. | Execute `lykn mdify input.md` and `lykn mdify input.md -o output.html`, assert HTML/stdout/file bytes and relevant argv/cwd/permission controls. | correctness-grade | CLI-01 | open | | Primary implementation P08-20/Arc11; own-project support is not implemented at intake. |
| CCU-04 | CLI and mdify guidance agree with actual accepted delivery. | Read Chapter30 and Chapter36 setup/CLI/conclusion plus affected deployment/cross-references; follow the actual workflow and inspect normal rendered book. | correctness-grade | Both findings and requested chapter rewrite | open | | Primary delivery P08-21/Arc12; no prose-only normalization of tooling gaps. |
| CCU-05 | This finite cleanup batch composes, residuals have owners, and UAT/human decisions remain explicit. | Independent batch row walk against current owning-project source/docs evidence and Duncan's feedback; record close and parent bubble-up without inferring UAT acceptance. | serious | Maintenance programme composition | open | | CLI conversion and UAT resumption are not authorized by this intake. |
