# CC report: S08 native lexical field owner capture

Date: 2026-12-13

## Candidate

- Source branch: `codex/adt-native-owner-unit`
- Exact clean base: `345cdfcd30edd6e26a16e7713780d64ab6df9433`
- Committed candidate: `792bd5c597c7be3984b67cc8beaf201f3e1bc08f`
- Commit: `feat(lang): capture native lexical field owners`
- Scope: six named Rust files under `crates/lykn-lang/src/analysis/`, `emitter/dts.rs`, and `resolver.rs`.
- Source/build lease returned clean at the candidate pin. No planning or release edits, GitHub operations, or Python execution.

## Implementation

The first native type collection pass now builds an exact raw-name forward owner catalog from successfully registered local declarations. The existing source-ordered analysis pass observes each top-level form and keeps the visible owner-or-ordinary-binding frontier only during preparation. Direct scalar binds and sequential grouped pairs can capture plain atom initializers; direct inline exported binds use the same rule. Ordinary bindings, imports, raw kernel declarations, member/index/computed initializers, unresolved and later aliases, and exact-spelling mismatches remain barriers or raw fallbacks. Declared fields capture their incoming owner before the declaration introduces its own owner.

Only successful field `OwnerRef` facts, keyed by source form/case/field ordinals, are retained in the sealed `AnalyzedUnit`. Owner names are read back through the paired unit's validated local type table. The shared `BuiltinDtsType` parser preserves the existing low-level DTS mapping. The module DTS path uses captured names for tagged-union fields and exported constructor parameters. JS and kernel JSON behavior remain unchanged. No runtime namespace, qualified construction/pattern, nested-scope, type-inference, or public API behavior was added.

A local macro test runs real Deno macro expansion and verifies the expanded form is an actual top-level `(bind alias Label)` before analysis and DTS projection.

## Validation

- Focused: `cargo test -p lykn-lang --lib analysis::lexical_owners::tests -- --nocapture` — 5 passed, 0 failed. Full output is `focused-tests.log`.
- Canonical: `make check` with task-owned `TMPDIR`, XDG/npm caches, and the copied Deno cache — exit 0. It passed dependency/cited-path checks, release build, Clippy, format check, Lykn syntax/lint, workspace Rust tests (including 1,261 `lykn-lang` unit tests), full test suite, and documentation tests (482 passed, 0 failed). Full output is `canonical-make-check.log`.
- The first normal-network canonical attempt stopped only at two cold JSR plugin tests because Deno could not load `https://jsr.io/@lykn/lang/meta.json`. The task-authorized network retries of both tests passed; the final canonical run passed them too. Details and preserved scratch receipt paths are in `cold-jsr-receipt.md`.
- `make check` included committed-head citation validation: 64 documents scanned, 601 historical citations accepted, no dangling paths.
- Baseline executable was built from the exact base commit and matches the frozen artifact SHA-256 `c835adeb55be01947fc2b5f866be99862944f22f0f3022ad2313d3de431ddcfa`. Candidate release executable SHA-256: `bde7a46341c515d19a5726ad3d0f09633578267889ddf8e3875c95f57cd95f0e`.
- Direct, grouped-forward, lowercase/shadow, late-alias, ordinary/raw/import barriers, member/index/computed, direct inline export, macro-expanded, case-name-only, and ordinary member-control fixtures use the actual file compile route. Baseline-vs-candidate JS and kernel JSON `cmp` passed for all ten inputs. DTS deltas are limited to the captured owner spellings in the direct, grouped-forward, pre-shadow, inline-export, and macro fixtures; all other fixture declarations retain their original field spellings. A constructor named `Label` alone did not create an owner fact. The ordinary member control ran and printed `7`.

## Review boundary

This is CC proposed-done evidence, not independent acceptance. Sol's exact-tree review/replay remains pending; NO-03, NO-04, and NO-05 retain their recorded open proof scopes. No claim is made for runtime namespace activation or qualified case expressions/patterns.

## Replay files

`lexical-owner-replay.tar.gz` contains baseline inputs and outputs, candidate JS/DTS/kernel-JSON outputs, file-check receipts, and ordinary runtime control evidence. The exact baseline and candidate executable hashes and expected DTS differences are documented above.
