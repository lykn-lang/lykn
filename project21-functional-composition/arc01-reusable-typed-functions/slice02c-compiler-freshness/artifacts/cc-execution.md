# CC execution · S02c

Proposed done for CDC review. Source home is
`lang/.worktrees/p21-compiler-freshness`, branch
`codex/p21-compiler-freshness`, base `c69dbae3`. No Git mutations.
Lead owns full gates, two-build comparison, package verification and commits.

## Changes

- `crates/lykn-lang/build.rs`, `build_support.rs`, `build_refresh.rs`,
  `Cargo.toml`, `Cargo.lock`, `Makefile` compare complete source trees,
  compute the framed SHA-256 payload identity, and provide explicit
  `make refresh-embedded-compiler`. Build scripts never update sources.
- `crates/lykn-lang/src/expander/embedded.rs` retains the lock and
  completion sentinel, uses the content-keyed directory, and repairs only
  missing or damaged payload files. It refuses symlinks in Lykn-owned paths.
- `crates/lykn-cli/tests/macro_dependencies.rs` checks the full file set
  and bytes. `test/forms/abrupt-tail_test.lykn` finds the single cache
  identity in its isolated root.

## Evidence

All Cargo commands used `CARGO_TARGET_DIR=target/p21-fresh-cc` and
`--offline`. Macro and abrupt runs used normal
`DENO_DIR=$HOME/Library/Caches/deno` and separate absolute disposable
`XDG_CACHE_HOME` roots under `/private/tmp`.

| Check | Result |
| --- | --- |
| `cargo test -p lykn-lang matching_metadata_cannot_hide_missing_or_damaged_compiler` | Initial red, exit 101, 0/1. Missing compiler accepted. |
| `cargo test -p lykn-lang expander::embedded::tests` | 5/5 passed after implementation. |
| Direct `cargo check -p lykn-lang` with changed, added, removed canonical files | Three exit 101 results respectively naming `different deno.json`, `missing p21-parity-probe.txt`, `extra deno.json`. Each named the refresh command. Originals restored. |
| `make refresh-embedded-compiler` then `cargo check -p lykn-lang` | Both exit 0. |
| `cargo test -p lykn-cli --test macro_dependencies` | Initial 12/14. M4 included a deliberate legacy sibling and the fresh checkout lacked built artifacts for M6. Fixed helper and ran `bin/lykn build`; replay 14/14. |
| `bin/lykn test test/forms/abrupt-tail_test.lykn` | Initial stale-binary guard, then 5/8 due to property-access syntax in the test helper. Rebuilt the local bin and corrected access; replay 8/8. |
| `cargo clippy --all-features --workspace --all-targets --offline -- -D warnings` | Two successive collapsible-if failures in build and runtime guards. Corrected both; replay exit 0. |
| `cargo fmt --all -- --check`, `git diff --check` | Exit 0. |

Local debug `bin/lykn` used for the focused suite had SHA-256
`c97f09c5dafe808564d3ef7912d21acded206f6f5b9f9e92e89f6b0ed70fe53e`.
The final guard-only Clippy changes followed that run. Lead must rebuild
before the full gate. Three correction passes were used.

## Proposed dispositions

CF-01 and CF-03 have focused evidence above. CF-02 cross-build and
concurrent comparisons, CF-04 packaged-crate verification, and CF-05 full
gate and exact commit scope await lead evidence and CDC disposition.
No independent acceptance or release claim is made here.
