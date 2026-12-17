# Dependency-add reconciliation ledger

Origin: [#5](https://github.com/lykn-lang/lykn/issues/5).

## Dated receiving queue — 2026-12-17

| ID | Residual/input | Evidence and re-entry trigger | Status |
| --- | --- | --- | --- |
| AD-SP01 / D-2612-ACSP | Valid compact project.json is corrupted by add's existing imports text splicer; [exact before/after witness](../../project12-language-workflow-hardening/arc02-dependency-config-and-native-setup/slice01-owning-project-resolution/artifacts/baseline-and-residual.md#p08-ad-sp01--d-2612-acsp-receiving-witness) | P12 CDC baselinec1b accepts the valid one-line input, then splice_imports repeats non-whitespace prefix as indentation. Reproduce exact bytes on pinned current add/upsert, specify multiline/compact editing preservation and failure controls, then issue bounded source/Book correction with independent gates. No format/symlink workaround counts as repair. | open under AD-02/03; not repaired by P12 owning-context work |

This receiving subrow changes none of the three existing reconciliation criteria
or P08 #6/#7 lifecycle decisions. It records an incidental concrete baseline
defect, not a new audit or implementation authority.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| AD-01 | Existing feature and current supported syntax are reconciled to every issue proposal | Current help/source/docs versus complete issue checklist and accepted DD-63 | correctness-grade | #5 | open | | Explicitly dispose shorthand/ranges/dry-run, not just happy-path existence |
| AD-02 | Supported registry additions preserve project state and resolve correctly | Owned JSR/npm/macro/runtime fixtures, exact pins, idempotence, invalid/network controls | correctness-grade | #5, P02 Arc06 | open | | Historical host acceptance is an input, not a fresh run |
| AD-03 | Remaining requests have real owners and truthful docs/issue recommendation | Independent row walk, documentation diff or justified no-op, #6/#7 links | serious | #5 | open | | No automatic ticket closure; no lost D-2607-9PLC |
