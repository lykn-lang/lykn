# S02c · CC assignment

Read [plan](slice-plan.md), [ledger](ledger.md) and [reproduction](../artifacts/embedded-compiler-freshness.md).
Report readback and results to CDC. Work exclusively in
/Users/oubiwann/lab/lykn/lang/.worktrees/p21-compiler-freshness
on codex/p21-compiler-freshness at c69dbae3, plus this slice's
artifacts/cc-execution.md on planning. Read AGENTS.md, rust-guidelines
and testing. All new research tooling in Lykn. Use Rust for product
build logic and tests. No Python, Ruby, Fennel, Node/npm, shell helper
or hand-written JS tooling. No Git mutation, release, external action,
other slice, Book or compiler semantics change.

Test first. Reproduce the missing guarantee with a focused regression.
Keep initial red evidence. Use direct Cargo tests, the relevant macro
dependency, embedded and abrupt-tail suites, and clean disposable XDG
roots with normal DENO_DIR. Use separate target/p21-fresh-cc scratch.
Coordinate any bin/lykn replacement with CDC. Lead owns full make check,
the two-build test, package check and commits. Do not run make clean.

Allowed source scope is Makefile, Cargo.lock, crates/lykn-lang/Cargo.toml,
crates/lykn-lang/build.rs, crates/lykn-lang/src/expander/embedded.rs,
crates/lykn-cli/tests/macro_dependencies.rs, test/forms/abrupt-tail_test.lykn
and directly necessary Rust test/support files in lykn-lang. Prefer Make
help for developer guidance. Ask CDC about other paths.

- Verify complete parity of packages/lang and the crate copy on workspace
  builds, including direct cargo, before embedding. Do not silently repair
  tracked files during a build. Name the offending relative file and a
  working explicit refresh command. Make the normal edit and refresh
  loop easy. Avoid recursive deletion or writes through symlinks. Cargo
  package must remain self-contained with no outside source requirement.
- Key the materialized compiler directory by version plus a stable digest
  of sorted relative paths and bytes, with unambiguous framing. Prefer
  build-time computation with the existing locked sha2 0.10.9 as build
  dependency. Track changes, additions and removals. Preserve macro
  semantics, lock, sentinel and sibling files. Repair missing or damaged
  JS on warm use. No new network dependency or version bump.
- Update the two consumers of hardcoded cache paths. Keep cold, warm,
  metadata, standalone, concurrent and real behavior assertions meaningful.
  Never pick an arbitrary sibling. Include omitted payload files in parity
  checks. Avoid giant byte dumps on mismatches.
- Record named paths, test counts, failed attempts, gaps and proposed
  ledger dispositions. Five correction passes maximum. Stop at proposed
  done or a real design blocker. CDC independently verifies.
