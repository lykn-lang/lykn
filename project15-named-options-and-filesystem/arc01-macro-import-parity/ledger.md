# Arc01 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| MI-01 | Portable explicit macro exports and direct/qualified aliases work | Real native/public compilation and runtime; exported vs private helper and unknown/duplicate aliases | correctness-grade | Tiny echo and fs probe | done | [S01 CDC](slice01-explicit-macro-exports-and-aliases/cdc-verification.md), exact source 26d98639 |
| MI-02 | Existing import and macro-module behavior remains coherent | Real legacy native and surface-macros consumers, module/cache/transitive/runtime import and repeat/fail/recover controls; explicit dispositions | correctness-grade | AGENTS, project preservation | done | [Arc composition](cdc-verification.md) at ee3ee6e4; S02 independently replayed ownership/cache and prior S01 controls |
| MI-03 | Accepted import contract reaches package and docs boundaries | Actual source/CLI/staged consumers, relevant guide corrections, canonical check and independent composition | correctness-grade | Arc01 handoff | done | [Arc composition](cdc-verification.md) current-source staging, cold materialization, actual example and guide |
