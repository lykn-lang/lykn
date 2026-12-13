# Dependency lifecycle composition ledger

Origins: [#6](https://github.com/lykn-lang/lykn/issues/6),
[#7](https://github.com/lykn-lang/lykn/issues/7). All rows are open.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| DL-01 | Project lock ownership, format/delegation and lifecycle are explicitly settled | Operator-approved contract for pins/transitives/integrity, workspace, update, commit and frozen behavior | correctness-grade | #7 | open | | New lock format is not assumed; plugin/compiler locks do not suffice |
| DL-02 | Optional cache command has a complete deliberate disposition | #6 accept/reject/defer decision; implementation/docs if adopted, rationale/workflow otherwise, owner/trigger if deferred | serious | #6 | open | | Deferred issue stays open; cleanup excluded |
| DL-03 | Lock semantics deliver cross-machine reproducibility and safe negative behavior | Independent roots/caches, stale/missing/corrupt/integrity/offline/update controls, auditability | correctness-grade | #7 | open | | Actual resolved inputs, not only direct specifier text |
| DL-04 | Selected cache workflow really prepares supported dependencies without weakening safety | Cold preparation then offline consumption, failure/permission/local-overlay controls, conditional on adopted policy | correctness-grade | #6 | open | | Justified no-op requires accepted no-wrapper disposition |
| DL-05 | Accepted increments compose through ordinary project tools and reach documentation | Arc-level fresh consumer/build/run/test/CI contract checks, independent composition and P03/P02 handoff | correctness-grade | #6/#7, programme | open | | Does not itself authorize triggering/fixing remote CI |
