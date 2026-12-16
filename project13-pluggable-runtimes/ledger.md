# Project13 verification ledger

All rows describe **future implementation acceptance** and remain open. The
[proposal](artifacts/runtime-selection-and-portable-api.md) is planner-authored
design, not evidence that a backend or portable operation exists. Design review
and implementation authorization are pending separately.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RT-01 | Deno default, project configuration and explicit CLI override select one application target consistently | Exercise both targets, standalone/workspace calls, precedence, unknown IDs, options before FILE and unchanged program arguments | correctness-grade | Selection contract | open | — | No silent fallback or module-level target mixing |
| RT-02 | Both backends launch the same useful Lykn file program | Actual text-file-to-stdout program under pinned Deno/Node versions, including missing executable, exact cwd/args/status and cancellation | correctness-grade | First usable increment | open | — | Report tested OS/version matrix and untested routes |
| RT-03 | Portable API v1 has the specified values, effects and failures on both hosts | Same-source byte/text/env/args/cwd/stdio/status and negative conformance fixtures; verify UTF-8, partial writes and permission denial | correctness-grade | Portable API contract | open | — | Equivalent promises, not identical host implementations |
| RT-04 | Runtime selection preserves explicit host access policy | Deno scoped grants/denials; reject Deno-only flags on Node before launching; no inferred grant or successful policy translation | correctness-grade | Permission boundary | open | — | Feature capabilities are not granted permissions |
| RT-05 | One selected adapter composes through the actual dependency graph without stale cross-target output | Imported/re-exported portable library, target switching, incremental rebuild, adapter-version conflict and linked dependency cases | correctness-grade | Static binding and cache contract | open | — | Do not globally replace import strings |
| RT-06 | No portable import means no added runtime library payload | Inspect final emitted graphs/artifacts for dependency-free programs; inspect targeted/selective imports and absence of inactive backend effects | correctness-grade | Opt-in library direction | open | — | No mandatory global runtime object or automatic prelude |
| RT-07 | Staged ESM artifacts run outside their source checkout on their declared host | Fresh relocated Deno and Node consumers with actual declared exports, files, dependencies and no accidental ancestor config | correctness-grade | Delivery contract; Project12 interface | open | — | No publish required; npm metadata alone is not Node compatibility |
| RT-08 | Application target does not silently retarget compiler hosts, CLI providers or Deno tests | Existing macro/provider/test regressions plus explicit unsupported Node-test diagnostic before execution | serious | Host separation | open | — | User macros may still need Deno at build time |
| RT-09 | Source and Lykn Book deliver the usable workflow and honest limits together | Per-slice paired revisions, executable commands/examples, rendered review, default-Deno migration and host permission explanation | correctness-grade | Project DoD | open | — | Edition and attributed human acceptance stay explicit |
| RT-10 | Accepted increments compose and all design decisions have a disposition | End-to-end workspace run/build/stage under both targets; reconcile open decisions, applicable compiler routes, source/release destinations and receiving owners | correctness-grade | Project composition | open | — | No release, push or independent acceptance inferred from proposal capture |
