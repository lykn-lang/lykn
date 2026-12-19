# Arc03 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| NO-01 | Reusable named-option schema/validation works across operations | Real compile-time parser sharing, defaults, explicit modes and diagnostics with two consumers; source-only and both engines | correctness-grade | Operator generalization | done | S02 closing report, accepted 5af89fb9; actual fs composition remains |
| NO-02 | Read-file selects the requested direct host read and returns the selected value | Four literal combinations, default, runtime path expression once, lexical async validation, actual files/bytes/errors, emitted direct output | correctness-grade | Original fs macro proof | done | S03 independently accepted composed 52172fdf |
| NO-03 | Write-file and read/edit/write workflow compose | Distinct existing/new destination, required data and path, text/bytes, mode, read/parse failure preservation and native errors; no unrelated claims | correctness-grade | Project07 consumer | done | S04 verified source 77db2b42, 66 AT01 evaluations |
| NO-04 | Package staging and opt-in build behavior are actually usable | Real package artifacts/manifest/imports, fresh consumer, no-import output control, emitted file and size measurements, existing canonical repo checks | correctness-grade | No batteries/micro-deployments | done | S03/S04 actual composed and cold staged package proof, final 77db2b42 |
