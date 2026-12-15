# CC report — S08 native typed owner and case identities

## Candidate and lease

- Repository worktree: `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`
- Branch: `codex/adt-native-owner-unit`
- Base: `ead939c33ea62130b8904e9223c8b297a69b937b`
- Commit: `b44b52effcdcffa55751f286337b031efa2cad2c`
- Final source tree was clean. Source/build lease returned to root at this pin; no build or test process remains.
- Commit contains only `crates/lykn-lang/src/analysis/local_types.rs`, `crates/lykn-lang/src/analysis/mod.rs`, `crates/lykn-lang/src/emitter/dts.rs`, and `crates/lykn-cli/tests/native_semantic_preparation.rs`; required contiguous co-author trailers are present.

## Delivered

- Added private `DeclarationId`, `CaseKey`, `OwnerRef` and `CaseRef` identities backed by an anonymous `Arc<()>` unit token. Owner IDs use normalized declaration names; case equality depends on owner plus normalized case key, while source ordinal and constructor index remain private AST locators.
- Registered direct bare Type and inline Export(Type) declarations in source order. Duplicate normalized owner keys and per-owner case keys report at the later name span with rename suggestions. Invalid declarations do not enter the local table. The flat registry remains the production projection and preserves its duplicate short constructor rejection.
- Added one shared borrowed declaration view for analysis and DTS. DTS reads declared types from the owning `AnalyzedUnit`, preserving source order, inline exports, bare aliases, and explicitly named bare constructor exports.
- Updated the Rustdoc privacy witness to construct a genuine `AnalyzedUnit` and require E0451 for struct update.
- Added direct identity/domain, fresh-after-failure, no-prelude-handle, owner/case namespace, normalized collision, combined diagnostic order, equal short case/flat registry, and actual CLI repeated-owner checks.

## Focused and committed-tree evidence

All final focused receipts use scratch TMP/XDG/npm roots under this directory. The task DENO_DIR was seeded from the existing Deno cache; pinned `astring@1.9.0` was fetched via the narrow network escalation for the existing macro test.

- `cargo clippy --all-features --workspace --all-targets -- -D warnings`: exit 0 on committed tree; `clippy-committed.log`.
- `cargo test -p lykn-lang analysis::local_types::`: exit 0, 4/4 new local identity tests; `focused-local-types-final.log`.
- `cargo test -p lykn-lang emitter::dts::`: exit 0, 32/32; `focused-dts-final.log`.
- `cargo test -p lykn-cli --test native_semantic_preparation`: exit 0, 5/5; includes CLI exact repeated-owner diagnostics and existing macro/native controls; `focused-cli-final.log`.
- `cargo test -p lykn-lang --doc`: exit 0, 4/4 doctests, including explicit E0451; `focused-rustdoc.log`.
- `make check-cited-paths`: exit 0 on committed HEAD; 64 documents and 601 historical citation entries; `check-cited-paths-final.log`.
- `git diff --check`: exit 0 before commit. Final `git status --short --branch` shows only branch heading and no changes.

## Canonical gate attempts

- `make-check-attempt01.log` / `.status`: exit 2 in Clippy on a collapsible nested `if` in the initial test helper. Fixed using Clippy's suggested let-chain.
- `make-check-attempt02.log` / `.status`: exit 2 in Clippy for two redundant local test bindings after switching to real `AnalyzedUnit` values. Removed.
- `make-check-attempt03.log` / `.status`: canonical `make check` exit 0. Dependency freshness, citation checks, release build, Clippy/format/JS lint, Lykn source lint, Rust tests, JS/Lykn test suite and docs all passed. This run predates the final small owner-before-case diagnostic ordering correction and its combined-collision test witness. It is therefore retained as pre-final evidence; independent Sol is running the fresh canonical gate on `b44b52ef`.
- `clippy-attempt03.log` and `clippy-final.log` are additional successful pre-final Clippy receipts. `clippy-committed.log` is exact-tree evidence.

## Scope and boundaries

No lexical or alias resolution, nominal activation, Maranget migration, public API, release, planning, or remote changes were made. The recorded fielded macro transport limitation and later NO-03/04/05 proofs remain open. No Python was used.
