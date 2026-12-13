# Deliver #11 source-module imports

Read the sibling slice plan and SI ledger, repository AGENTS, the Lykn project
structure and surface module references, and relevant Rust error/testing
guidance. Start from the managed task worktree on
`codex/lykn-11-source-module-imports`, base
`641618012a3fe7b9f3d097431be9963ff621d2e6`. Check status and report intake.
Source checkout ownership is this issue's compiler routing, regressions and
docs. Preserve other project work. CDC owns planning and integration.
Use the official pinned Rust 1.97.0 toolchain and Deno 2.9.6 at
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno` as referenced
in PATH. Use a dedicated DENO_DIR. `/private/tmp/lykn-11-target` already has
the pinned baseline cargo build.

## Behavior and implementation route

1. Workspace `run`, `build`, `dist` and `build --dist` must resolve explicit
   relative `.lykn` and `.lyk` imports and supported static re-exports to
   the corresponding relative `.js` output. Cover side-effect imports too.
   Prefer one package-aware resolver in the existing
   `dist::compile_lykn_sources` path, which workspace run and runtime/tooling
   staging already use. Work on structured module operands at/after lowering
   (`emit_import` and `emit_export` show the shapes), never global JS string
   replacement. Keep compiler-only output unchanged where there is no
   package graph. Preserve aliases, order, original source and exact external
   and already-JS specifiers. Keep compile-time macro imports separate.
2. Resolve against the actual source files the member builds. Reject missing
   local Lykn targets, escapes/cross-member targets, symlink escapes and
   genuinely ambiguous emitted output such as same-stem .lykn/.lyk or
   handwritten .js colliding with a managed module. The corresponding
   emitted graph preserves ordinary ESM cycles. Include importer/specifier or
   colliding paths in diagnostics. Protect warm builds and dist from stale
   outputs when a source target disappears or collides. Prefer the existing
   source inventory/path handling and preserve supported incremental behavior
   where correctness permits. Make the selected dynamic-import behavior
   explicit. Prefer rewriting a literal local dynamic import if it can share
   the structured resolver cleanly, otherwise reject that form explicitly in
   managed output. Computed dynamic imports keep runtime semantics and must
   refer to a runtime-resolvable path.
3. For standalone `run`, use an actionable unsupported-source-import
   diagnostic for relative Lykn module targets, retaining the working
   single-file path. Document exact supported paths and why plain compile
   preserves specifier spelling. Keep the documented .js convention working.
   If existing public paths have no package routing, say so and verify the
   preserved contract. Avoid unrelated compiler, package/name or Project 09
   changes. Correct the broad relative-import claim in the guide or add a
   narrow historical note on the relevant proof boundary.
4. Add real discriminating regressions using the existing CLI integration
   patterns and real Deno. Test the original two-file fixture, named/static
   re-export, nested plus .lyk, side effects, an ESM-safe cycle, .js and
   external specifier preservation, failure on missing/escaping/colliding
   inputs and the warmed target-removal case. Run from a fresh staged
   consumer and cover build --dist. Use the targeted tests first, then the
   full required `make check` gate and Git diff check. State any gate
   limitation. Check existing CI and accepted Project 03 paths on the same pin.

Do not introduce fake services, toolchains or harnesses. Use surface Lykn for
research helper, script, orchestration, validation, evidence-processing,
JSON and command-construction logic. Native shell/CLI is for direct invocation
and simple filesystem lifecycle. No Python execution. Keep generated outputs
ignored and use existing crate tests or native Lykn/CLI fixtures. Preserve
unrelated user work. Commit the exact source paths locally with repo trailers,
without changing Git identity, and report the commit, tree, files, gate
results, and SI-01 through SI-04 dispositions. No push, release merge or issue
closure is part of this assignment.
