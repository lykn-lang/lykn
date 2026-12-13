# S08 initial native increment return

- Source worktree: `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`
- Branch: `codex/adt-native-owner-unit`
- Source pin: `d8e75d817d9e66eba6839c8ff6c5d12f23914140`
- Tree: clean after commit; no planning worktree or release Git mutations.
- Lease: returned to root for Sol 6.1 High independent review.

## Changes

- Added private `prepare_source` in `crates/lykn-cli/src/compile.rs`; check, standard compile, and compile-with-DTS share read, effective import map, one macro expansion, resolver, existing compile validation, classification with the caller's options, and semantic analysis. `AnalysisFailure` display preserves error-only diagnostic formatting.
- `check_strict` now consumes the semantic result without emission. `cmd_check`'s raw reader/count and empty-source report are unchanged. Check does not print analysis warnings; compile still prints them before output.
- Native analysis now registers one direct `Export(Type)` wrapper through the existing TypeDef/constructor path and spans. It introduces constructor bindings only for that inline type; the exported type namespace is not introduced. Other wrappers remain shallow/unvisited.
- Updated CLI help and `docs/guides/15-lykn-cli.md` to describe semantic checking, output-file behavior, and compile warnings.
- Added one compact CLI regression module covering routes, runtime, DTS, raw `.lyk`, a macro-produced direct export, prelude shadowing, duplicate constructors and a real temporary workspace dist package. The dist match is top-level and its staged JS/DTS shape is asserted.

## Validation

- Focused native integration module: 4 passed, 0 failed. Final replay log: `native-semantic-focused-final.log`.
- Existing compile validation parity: 3 passed, 0 failed.
- `compile::tests`: 53 passed, 0 failed.
- `cargo test -p lykn-lang analysis::`: 115 passed, 0 failed.
- `make check-cited-paths` on committed HEAD: passed, 64 documents and 601 historical citations.
- Canonical `make check` on the same source tree: passed. Rust aggregate: 1,956 passed across 51 result rows, 0 ignored; complete test suite: 1,660 passed across 73 steps, 0 failed; documentation: 482 passed, 0 failed. Clippy, format, syntax/lint and cited-path checks passed. Log: `make-check-final-clean-rebuild.log`.
- Canonical gate used `DENO_DIR=/Users/oubiwann/Library/Caches/deno`, scratch `TMPDIR=/private/tmp`, `XDG_CACHE_HOME=/private/tmp/lykn-s08-native-owner/xdg`, and `npm_config_cache=/private/tmp/lykn-s08-native-owner/npm`. After the release freshness guard found that the new test file was newer than the cached binary, only generated `lykn-cli` release artifacts were cleaned and the release compiler was genuinely rebuilt before the successful run.

## Behavior receipts

- `(bind :number amount "wrong")` fails check, checked and stripped stdout compile, kernel JSON, and file compile. The diagnostic includes the source location and suggestion. Existing JS and `.d.ts` sentinels remain byte-for-byte unchanged on file rejection.
- Bare `(type Outcome Accepted Rejected)` plus a standalone incomplete top-level match fails check and both compile modes with `non-exhaustive match: missing 'Rejected'` and the wildcard suggestion.
- Inline `(export (type Outcome Accepted Rejected))` with a complete top-level match checks and compiles; the built module executes the `Accepted` branch. Its JS exports both constructor values, and DTS declares the Outcome tagged union and constructor constants.
- Inline incomplete match has the same missing-case diagnostic as the bare type. Duplicate constructor rejection and existing prelude shadowing remain intact.
- The macro control expands to a direct inline exported type before analysis; `.lyk` strict exemption remains.
- Workspace dist stages the named exported type and its exhaustive match, exposing both constructor JS exports and the expected generated DTS re-export stub.

## Scope and open limits

This closes NO-01/02 only. Typed OwnerRef/CaseRef identities, lexical/captured source occurrences, nested reconstruction, qualified construction and pattern support remain open in S08/Arc04. Direct inline registration handles only one `Export` around a `Type`; it does not recurse into async wrappers, nested forms, quotes or raw lists. Independent review and root acceptance remain pending.

## Preserved attempts

- `make-check-attempt1.log`: normal sandbox run reached Rust tests; two existing cold JSR child cases failed fetching `https://jsr.io/@lykn/lang/meta.json`.
- `make-check-escalated.log`: aborted before running after a fixture correction was identified.
- `make-check-final.log`: stopped at the formatter gate on a new test assertion wrap; corrected with `cargo fmt`.
- `make-check-final-rerun.log` and `make-check-final-with-lykn-bin.log`: gate reached generated-name tests but freshness guard found the release compiler older than test source; no timestamp workaround was used.
- `make-check-final-clean-rebuild.log`: successful final canonical gate.
- The first focused macro attempt without explicit DENO_DIR/TMPDIR received `I/O error: Operation not permitted`; retry with a copy of the seeded cache under `/private/tmp/lykn-s08-native-owner/deno` passed. No code changes were needed for that environment failure.
