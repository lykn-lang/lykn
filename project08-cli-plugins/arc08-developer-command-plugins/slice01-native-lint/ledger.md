# S01 native lint ledger

[Plan](slice-plan.md). Opened2026-12-14: 8 open, 0 done/deferred/no-op.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
|A08-S01-01|Lint is a real native parser/handler returning through shared host.|Registered catalogue.execute unit invokes real lint and regains control on 0/1/2; inspect removal of Commands::Lint/dispatch/cmd_lint.|correctness-grade|Architecture|open|||
|A08-S01-02|Text/json/findings behavior and lint engine stay compatible.|Existing p11 16-entry seeded/clean controls, existing method-rule engine coverage (17 live rules), plus literal exact stdout/stderr/status assertions for small fixtures and JSON.|correctness-grade|Public lint contract|open|||
|A08-S01-03|Discovery and failure semantics remain intact.|Recursive sorted files, multiple operands, duplicate retained, .lyk exempt, no paths/unknown format/missing/wrong extension/parse error/read failure statuses2 and exact stable diagnostics.|correctness-grade|Existing cmd_lint|open|||
|A08-S01-04|Native paths/cold installation preserve invocation context.|Copied current binary/no project/empty PATH relative Unicode-space files; explicit NativeInvocation cwd differs from process cwd, retained display paths and no external JSON/global mutation.|correctness-grade|Native contract|open|||
|A08-S01-05|Catalogue/static help/protection and other routes remain intact.|Inventory native fmt+lint/legacy9/core3/help; literal alphabetic help, typed lint help/invalid flags and selected protected-host/external controls.|correctness-grade|Arc07 preservation|open|||
|A08-S01-06|Usable source guidance matches shipped lint.|Narrow README/CLI-guide alignment, actual examples, package list includes new Rust module; no book write.|serious|User workflow|open|||
|A08-S01-07|Required focused and full checks complete on delivered source.|Actual focused tests plus canonical make check completed native object/full raw/counts; all failures/limitations retained.|correctness-grade|Quality floor|open||Linux/final delivery owned by arc.|
|A08-S01-08|Independent review, closing row walk and retrospective/bubble-up complete.|CDC reproduces affected public/architecture claims; reconcile 8 rows, artifacts, correction count and next-slice implications.|serious|Closure|open||CC proposed-done is not acceptance.|
