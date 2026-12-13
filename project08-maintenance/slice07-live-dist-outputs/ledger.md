# Live dist outputs ledger

| Row | Criterion | Verify | Status | Evidence |
| --- | --- | --- | --- | --- |
| LD-01 | A warm ordinary stage excludes unreferenced removed source outputs and their declaration stubs | Real runtime build, source removal and direct dist, with warm cache witness | done | Independent CLI regression and CDC prior-release warm build replay on exact candidate. |
| LD-02 | Staging ownership is consistent for tooling, plugin and macro paths | Shared runtime/tooling behavior plus warm macro control and existing real plugin and package-kind suites | done | Independent suite plus full gate. Direct warm macro fixture retains its current sibling. |
| LD-03 | Current source outputs, handwritten JS, assets and authored exports remain usable | Body and declaration assertions, staged consumer or existing equivalent, focused docs and full check | done | Exact authored bytes at older source mtime and fresh Deno package consumer resolving root/subpaths. |

[Independent review](cdc-verification.md) and
[reproduction evidence](artifacts/reproduction-and-verification.md).
