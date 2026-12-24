# S02a acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| BS-01 | Full compiler fits unchanged 112 KiB | Pinned DD-37 gzip ≤ 114,688 bytes; raw/min/gzip compared with functional 115,097 and each isolated predecessor. Retain failures/warnings. | correctness-grade | Duncan size decision, ST-06 | open | — | No metric, entrypoint, dependency or feature trick. |
| BS-02 | Evidence and scope behavior are identical | Same finite/proven/unproved/arm states, independent environment copies, binding/shadow/group/match/alias/effect outcomes and diagnostic locations/messages. Existing focused suites and unchanged 120 core / 80 scope replay. | correctness-grade | S02 invariants | open | — | ST-04 remains open and unchanged. |
| BS-03 | Any classifier reduction preserves its contracts | If touched, compare default/rest/spread and object alias output, Fn/genfn header/capture/yield/tail-try behavior with relevant existing tests. Otherwise justify no-op. | correctness-grade | Lead size design | open | — | No S02b syntax or propagation changes. |
| BS-04 | Packaging and real routes remain coherent | Source/embedded cmp, matching fresh CLI payload/cache, focused tests and lead full/citation/144 replay gates at final checkpoint. | correctness-grade | M6, source/package gates | open | — | Cache implementation remains separate. |
| BS-05 | Change is reviewable and preserves history | Inspect complete diff, each isolated size/check witness and readable justification; independent verification, row walk, bubble-up and retrospective. | serious | Framework 3.2, RF-05 | open | — | No source integration/promotion authority. |
