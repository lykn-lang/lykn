# Slice 13 iteration 01 — native application output isolation

2026-12-18. The operator approved `--with-stable-intrinsics`, the
[native-first application build plan](artifacts/stable-host-build-proposal.md)
and its initial output-isolation increment. Sol 6.1 High coordinates and
independently verifies. Luna 6 High implements. Strictly no Python
execution or authoring. Use Rust and real Lykn/Deno verification. No Node
or simulated CLI/harness. Promotion and all pushes are held.

Compiler base `89b1ad72f16d4d7a0e18a15e3bc55c9924ff862b` on private
`codex/s13-trusted-initialization-purity`. This is gate 1 of the
approved plan. Own native CLI/workspace handling in
`crates/lykn-cli/src/main.rs` and `crates/lykn-cli/src/dist.rs`
plus targeted true CLI integration tests in
`crates/lykn-cli/tests/source_module_imports.rs`. Keep compiler
emission and Book files at their prior state. All existing TI rows
stay open at this checkpoint.

## Required reading and applicable guidance

Read repository AGENTS and the local Lykn CLI guide. Consult the
Rust guidelines on boolean parameters, actionable I/O errors, and
the CLI argument and testing guidance. Use Clap conflicts at the
argument boundary. Share the existing workspace build logic via an
explicit destination rather than duplicate it. Preserve `DistError`
with actual paths. Use the existing `tempfile` dependency and no
dependency or lock changes. Verify against the real release wrappers
and the mixed language and publication routes already in the repository.

## Application build path

1. Add `--with-stable-intrinsics` to the existing `build` subcommand.
   Use help text “Assume standard host intrinsics remain intact
   throughout application evaluation.” Reject combination with
   `--browser`, `--dist`, or `--npm` at parse time before any build
   output. Standard `build`, `run`, macros, tests, `dist` and
   publication retain their default builders and output directories.
2. Extract the existing workspace compile/copy/validate loop into a
   private destination-taking operation used by the existing public
   `build_project` and a narrow application build entry. Preserve
   source ownership, plugin validation, generated declarations and
   relative Source import resolution. The opted path still emits
   conservative JavaScript in this first increment. Its completion
   receipt must say this. It must not enable compiler hints, an
   environment switch, or an optimization option on another command.
3. Build in a fresh staging generation under the mode root
   `target/lykn/app-build/stable-host-v1/`. Reject an opted output
   ancestor redirected by a symlink before traversing it. Reuse the
   existing relative output-path validation where practical. Use
   an owned tempfile staging directory and finalize a child tree
   with a same-filesystem directory rename into a fresh completed
   generation. Keep the staging owner alive until the rename is
   finished, so dropping it cannot remove another concurrent build's
   files. Final paths never point at an in-progress tree. Reject a
   name collision without overwriting it. Use `<generation>/packages/<member>/`
   to separate package outputs from the build receipt. Record mode,
   compiler version and conservative emission in that completed
   generation. Report the actual generation path only on success.
   Pre-existing complete generations remain readable independently.
   A late error may leave owned incomplete temporaries eligible for
   their normal cleanup, never an advertised generation or changes
   to the ordinary build. Avoid mutable latest pointers.
4. Preserve ordinary `target/lykn/build` and `target/lykn/dist`
   automatically. No import-map rewrite in this increment. A real
   application with existing relative source imports must execute from
   the completed opted tree. Existing ordinary bare import mappings
   retain their meaning.

## Required checks

Use the actual `CARGO_BIN_EXE_lykn` with disposable projects. Compare
the opted producer and consumer against ordinary emitted JS and
declarations and run the opted ESM with the real toolchain. Cover
success with an existing ordinary build, another successful generation,
late failure after some generation work and retry, no stale owned
source copied into the next generation, and the conflict switches.
Demonstrate ordinary `dist` still uses the ordinary build tree.
Check the symlink guard through the real CLI on Unix where applicable.
Retain these controls proportionately in the existing test substrate.
Use focused checks first and the canonical `make check` before
accepting the composition. Independent Sol review verifies the exact
candidate and runs a separate real build exercise. Report exact
source, test outcomes and remaining gates.
