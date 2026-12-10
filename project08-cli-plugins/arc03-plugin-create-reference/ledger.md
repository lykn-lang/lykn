# Arc03 ledger

Plan: [arc](arc-plan.md). Opened2026-12-10 UTC. S01 independently accepted
9/9 at edc54b6d; A03-01done, six arc rows open pending S02/final composition.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A03-01 | Bundled create slice independently closes all rows and retrospective. | Review S01 ledger/close/independent verification against actual source. | serious | Arc03 breakdown | done | S01 CDC Review02/ledger9done/close/retrospective; independent edc focus/package/full gate. | Two minor wording precision items explicitly owned by S02; no whole-arc acceptance. |
| A03-02 | Public staged reference slice independently closes all rows and retrospective. | Review S02 ledger/close/independent verification. | serious | P08-12/13 | open | | Detail near assignment. |
| A03-03 | A cold shipped binary creates a usable source-only child without checkout/cache/self-install. | Independent empty-cwd/fresh-DENO_DIR create, normal build/test/dist, output/config inspection. | serious | Bootstrap contract | open | | Deno execution dependency disclosed. |
| A03-04 | Actual one-child staged bytes compose with a separate public consumer after original source removal. | Independent create→build/test/dist→relocate→link→invoke/context→unlink; negatives and strict one-child bound. | serious | P08-12/13 canonical witness | open | | No hidden lock/cache or registry claim. |
| A03-05 | Existing host/package contracts and selected platform gates remain intact. | Current-product macOS and actual Linux full make check, focused populations and final tracked diff. | serious | Regression/platform gate | open | | Linux external action currently unauthorized. |
| A03-06 | Guidance/reference and bubble-up truthfully describe bootstrap, permissions, staging limits and remaining owners. | Review source guidance, parent rows, all findings and warning/exclusion disposition. | correctness-grade | Public teaching / PM | open | | No generic dist relocation claim. |
| A03-07 | Fresh independent final composition verdict and all required close/retrospective records reconcile the same candidate. | Actual-source/primary-evidence fresh reviewer return plus final row walk. | serious | Autonomous higher-scale gate | open | | No next arc/project closure. |
