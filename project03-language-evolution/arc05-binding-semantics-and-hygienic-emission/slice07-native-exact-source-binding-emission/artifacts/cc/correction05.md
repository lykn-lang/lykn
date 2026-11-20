# S07 correction05 CC handoff

## Pin and ownership

- Source checkout: `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`
- Branch: `codex/qualified-adt-core`
- Commit: `c6baa9899a3ab42670223de0854a1155b2b64dbf`
- Tree: `43f9e4a1120e7f7c019a87ab3252a10be9bad132`
- Parent: correction04 `7ea1951d4c14fc4d22e4bc09db9823ff25f41b2c`
- Tree was clean after commit and remains clean after canonical gates.
- Exact source paths: `crates/lykn-lang/src/codegen/emit.rs`, `crates/lykn-lang/src/emitter/runtime_names.rs`, `crates/lykn-cli/tests/generated_name_hygiene.rs`.
- Commit used `git commit --only -F`; contiguous Codex and Billo AI coauthor trailers verified using `git interpret-trailers --parse`.

## Correction results

- Added the native `emit_list` structural-head census adjacent to the writer; private planner census compares sorted sets in a unit test. Role visitors model template concat and ICU value interpolation, tagged template's consumed first two operands, regex/debugger inert slots, first-only dynamic import, and directly consumed default/rest/alias pattern forms. Unknown ordinary calls stay on call dispatch; writer-only `alias` is excluded from public JS kernel dispatch. Foreign selected `array` uses an inert same-physical alias after public JSON serialization; foreign `->` remains literal and public/runtime output is `threadFirst`.
- Contextual bracket selection now obtains the ordinal from the balanced quote-aware source ranges and selects the same ordinal in the emitted identifier. Existing quoted/nested/structural controls pass.
- Catch collection follows the raw writer's legacy `(key value)` roles. Direct nested object/array and spread stay in legacy mode; actual default/rest/alias nodes pivot to ordinary pattern semantics. Shorthand rewrites retain the matching mode. It covers atom, keyword and string keys, nested default/alias, object discard, array `_`, and public JSON consumer execution.
- The native/public policy fixture now uses the exact same `foreign_test.lyk`: native `check` and `compile` reject its free protected `Reflect.apply`, public `test --compile-only` accepts its own kernel route, and the normal public test route observes exact output line `9`. The separate native free-root negative remains.

## NI dispositions proposed by CC

All ledger rows remain open pending independent CDC/CRC and root reconciliation. These are CC evidence dispositions only.

| NI | CC evidence and status |
|---|---|
| NI-01 | Proposed satisfied by exact-source/physical-identity runtime witnesses in `runtime_names.rs` and the 17 CLI `generated_name_hygiene` cases: foreign-vs-local, escaped physical collisions, same exact shadowing and actual returned values. Independent acceptance remains open. |
| NI-02 | Proposed satisfied by existing writer-lifetime, hoist, defaults/var coupling, callable, catch, loop/switch and class tests; new catch pair/default pivots execute. Full suite passes. Independent acceptance remains open. |
| NI-03 | Proposed satisfied by existing shorthand/import/export/DTS/live update, property/data key and label controls plus the focused ordinary-vs-legacy catch shorthand modes. Full generated-name suite is green. Independent acceptance remains open. |
| NI-04 | Proposed satisfied for this correction by quote-aware contextual bracket runtime/control tests, exact versus physical names, existing opaque diagnostics and protected-host suite. The user-selected opaque diagnostic policy is retained. Independent acceptance remains open. |
| NI-05 | Proposed satisfied by native CLI and public JSON consumers, exact mixed native/public `.lyk` phase witness, template package build, serialized legacy catch and tagged foreign `array`/`->` runtime. No public schema, compiler policy or dependency was changed. Independent acceptance remains open. |
| NI-06 | CC gates are green on immutable commit: `make test-rust`, canonical `make check` including docs once, current citation check, 15 M6 canonical/embedded/materialized byte comparisons, M6 strict public 78/78, and bundle-size budget. Independent reproduction/review remains open. |
| NI-07 | Open and not claimed. Root owns the retrospective, downstream BS-07/LC/QA/API/guide/research routing, and ledger disposition after independent close. |

## Exact gates and receipts

All product commands used `DENO_DIR=/Users/oubiwann/Library/Caches/deno` and owned `/private/tmp/s07-correction05/{tmp,xdg,npm,evidence,logs}` roots; `LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR=/private/tmp/s07-correction05/evidence`.

- Focused planner suite: `cargo test -p lykn-lang emitter::runtime_names::tests:: -- --nocapture`, 22/22 including the actual public JSON catch consumer and native runtime roles.
- Quoted bracket regression: `cargo test -p lykn-lang emitter::runtime_names::tests::opaque_index_conflict_is_diagnosed_but_structural_and_quoted_reads_execute -- --exact --nocapture`, 1/1.
- Catch/discard regression: `cargo test -p lykn-lang --test discard_bindings`, 23/23.
- Actual same-source policy and normal public replay: `cargo test -p lykn-cli --test generated_name_hygiene actual_lyk_policy_and_test_preflight_use_exact_source_root_names -- --exact --nocapture`, 1/1 after rebuilding the release `lykn` binary.
- Formerly failing package build test: `cargo test -p lykn-cli --test publishing_build_each_kind build_project_recurses_runtime_sources_and_preserves_ownership_boundary -- --exact --nocapture`, 1/1; it is also covered in full `make test-rust`.
- Final pre-pin `make test-rust`: green at default concurrency, 1,250 lykn-lang unit tests, 194 CLI library tests, generated-name CLI 17/17, discard-bindings 23/23, macro dependencies 14/14 including M6, all remaining listed integration suites and doctests. Full receipt: `/private/tmp/s07-correction05/logs/test-rust-correction05-final.log`.
- Canonical `make check`: green, complete stream `/private/tmp/s07-correction05/logs/make-check-c6baa989.log`. Includes dependency freshness, cited paths (64 current documents, 601 historical citations accepted), release build, Clippy, format, Lykn syntax, lint (188 files), Rust suite, test corpus and docs exactly once. `make check` ended `482 passed | 0 failed` documentation tests and `All checks passed`.
- M6 receipt directory: `/private/tmp/s07-correction05/evidence/`. The test started with cold owned XDG and a standalone cwd without canonical fallback, checked all 15 `m6-embedded-delivery-*.comparison.txt` records for canonical=embedded=materialized bytes, and executed strict public tests for 78/78. Status, command, config, stdout/stderr and each comparison are retained under `m6-embedded-*`.
- Bundle gate: `make bundle-size-check` log `/private/tmp/s07-correction05/logs/bundle-size-check-c6baa989.log`; current gzip 50,162 bytes (49.0 KiB), within the 80 KiB limit. Baseline 27,630 bytes; delta +22,532 bytes (+22.0 KiB). Deno/esbuild printed the existing astring package conditional-export warnings and completed successfully.

## Preserved failures and reruns

- Before role fix, named package build failed on `unsupported structural role template` at `/private/tmp/s07-correction05/logs/package-before.log`; the final package test/full suite passes.
- Initial default `make test-rust` exposed a shared cold-XDG materialization collision: `compile_source_bound_macro_result_head_dispatches_as_call` returned `Io(NotFound)`. The isolated focused retry initially used an incorrect `--exact` filter (0 matched), then `--test-threads=1` passed 1/1 and primed ordinary XDG. Logs: `macro-focused-before-recovery.log` and `macro-focused-before-recovery-rerun.log`. Final full command retained default concurrency and passed.
- The first full suite after catch-role edits found two `unsupported object binding pattern` failures. Corrected the collector to preserve writer-owned incomplete/unknown members and the final full suite passed. Receipt: `/private/tmp/s07-correction05/logs/test-rust-correction05-prepin.log` (first red); `/private/tmp/s07-correction05/logs/test-rust-correction05-replay.log` (green before final Sol pivot); `/private/tmp/s07-correction05/logs/test-rust-correction05-final-prepin.log` (stale release compiler caused by source mtime change while that run was active); the release CLI was rebuilt and exact policy test passed, then final stable run passed at `test-rust-correction05-final.log`.
- Early focused catch/template attempts had invalid object syntax and a test-only lambda without explicit return; those fixture issues were corrected before the final focused suite, and their complete outputs remain in terminal receipts/logs where recorded.

## Remaining boundary

This is a proposed CC candidate, not slice acceptance. No planning files, release metadata, public JSON schema, public compiler policy, dependencies or downstream documentation were changed. All NI rows remain open for Sol's independent immutable-pin replay and root's ledger/retrospective decision.

## Root receipt archive

The full [make check stream](correction05-run/make-check.txt.gz),
[stable pre-pin Rust stream](correction05-run/test-rust-prepin.txt.gz),
[bundle measurement](correction05-run/bundle-size-check.txt) and
[materialized compiler and strict child receipts](correction05-run/m6/)
are preserved byte-for-byte on decompression where archived as gzip.
The 194 CLI unit results include both
library and command-binary targets. The
[independent replay](../cdc/correction05.md) separately holds the candidate
for the canonical nested catch spread case.
