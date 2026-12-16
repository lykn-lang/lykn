# Real htmx logging adoption ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CA-01 | Accepted real Lykn htmx caller uses consl while preserving public logger and error contracts | Pin accepted caller, inspect actual logAll/logNone/custom/error code and argument/effect boundaries; compare pinned upstream | correctness-grade | Arc08 CL-05 | open | [Missing caller](artifacts/caller-gate.md) | Re-entry owner Arc03 Slice09; no synthetic implementation |
| CA-02 | Logging and errors match upstream through actual HTTP and in-app browser | Real paired transitions, native output, event/element/detail identity/order, suppression and custom logger behavior | correctness-grade | Arc08 CL-05 | open | | Blocked by CA-01 actual caller |
| CA-03 | Actual staged htmx and consl compose in ESM/classic without unintended root/SSE payload | Real build/dist/fresh metadata-derived consumers, native browser, import graphs, full source gate and independent replay | correctness-grade | Arc08 CL-04/05 | open | | No standalone demonstration substitutes for product composition |
