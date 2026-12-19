# CC assignment — portable explicit macro exports and aliases

Operator: Duncan. Autonomous Mode. Actual Luna 6 High CC, separate
Sol 6.1 High CDC. Worktree
/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs,
branch codex/named-options-fs, initial source
44630d6c93f9e0a162894435f075a72b386a495e. Root owns Git/index
mutations and planning. CC owns source edits/builds in this task
worktree and its S01 artifacts only until handoff. No source edits
in release/planning/Book, no Python, new dependencies, Node/npm
research logic, or new handwritten JS helpers. Source compiler work
in Rust or canonical JS and needed mirrored tests is permitted.

## Read and inspect before editing

Read the project plan, arc plan, slice plan, ledger, feasibility.md;
complete source AGENTS.md, repo skills/lykn/SKILL.md and applicable
guide09 (first among Lykn guides), guide00 Macros/Modules, guide14
runtime boundary, guide15 macro source/check/build; installed
rust-guidelines SKILL.md and relevant ownership/error/testing guidance.
For actual JS compiler changes load javascript-deno-guidelines and
applicable source repo conventions; tests can use existing language
harnesses. Record actual source/reference extents and contract readback;
do not treat a list of supplied references as actual reading.

Inspect native crates/lykn-lang/src/expander/{pass0.rs,pass1.rs,pass2.rs,
mod.rs,cache.rs,deno.rs,env.rs}, public packages/lang/{macro-imports-deno.js,
macro-import-form.js,expander-core.js}, actual macro fixture/CLI
test callers, packages/testing/mod.lykn and its delivery, and the
existing source and package path tests. In particular native
validate_import_form/extract_binding_names currently retains only the
alias, and process_single_import passes wrappers to compile_local_macros
which only accepts macro heads. Public loader unwraps explicit macro
exports, retains local/private helpers, maps imported→local names.
Confirm exact baseline diagnostics; inspect scope of native bare-only
macro imports and test uses rather than deleting accepted behavior.
Do not infer package semantics from metadata alone.

## Contract and concrete implementation shape

1. Introduce/ reuse a role-aware private macro binding representation
   carrying imported exact name, local exact name, and diagnostic
   location. Admit a bare name or exactly (as original alias);
   reject malformed/unknown/duplicate local bindings as the actual
   public contract requires. Lookup original in the imported module,
   bind local in the caller. Cache hit and fresh module use the same
   lookup/binding validation. Retain exact spellings; no camelCase
   change to a macro name, and no new namespace/import syntax.
2. Collect explicit (export (macro ...)) into local compilation input
   with explicit export membership. Bare/private and imported helper
   names must not become implicitly exported in an explicit module.
   Existing surface-macros registered entries retain explicit public
   availability and original implementation identity. Preserve
   current native legacy bare-only module imports (including existing
   encoded file-URL witness) as a documented compatibility lane if
   actual callers rely on it; the portable authored package contract
   uses explicit exports. Do not silently make existing public private
   macro imports legal. Document the remaining legacy distinction.
   Review the compatibility census before deprecating or migrating
   anything. Do not infer unrelated macro reexport semantics.
3. Keep original CompiledMacro implementation identity under aliases.
   For surface-macro marker dispatch, inspect original registered name
   rather than evaluating the alias as the original function. Preserve
   existing runtime-import ordering, cache lifecycle, module scoping
   and diagnostic behavior. If same-named surface registrations expose
   a distinct module-instance/evaluator gap, preserve exact witness and
   route it at Arc01/S02 instead of an ad hoc broad runtime redesign.
4. Repair only actual affected production paths, native tests and
   discriminating public parity test consumers, and immediate guide
   clarification. Keep mirror delivery in sync if JS source changes.
   No new global runtime, dependency, reader/grammar change, general
   named arguments, await context repair, or library implementation.

## Prospective witnesses

Freeze exact test inputs/oracles before changing logic. Native/public
actual Source paths: explicit direct echo returns 41; explicit alias
fs:echo returns 41 with no runtime import or fs variable; two ordinary
macro modules with exported same-spelled echo functions aliased
differently compute distinguishable values in one caller; exact names
and preservation of ordinary member calls; mixed private+export module
rejects its private name and imported internal helper name; unknown
original, invalid binding pattern, duplicate local alias rejects rather
than overriding. Test same import on warm module cache via actual
existing cache semantics, failure/recovery and currently supported
transitive local modules, relative/file-URL examples. Preserve bare-only
legacy native existing witness and documented public disposition.
Use existing surface-macro testing package with a renamed operation
or bounded surface registration fixture; alias reaches original
implementation. Reproduce fixed-name native legacy fs macro vs
exported+aliased portable fs positive. No application FS package yet;
fixture only. Record every unsupported route and any substantive
evidence gap, including exact source/errors. Browser remains
filesystem-import unsupported per existing policy; verify retained
boundary rather than pretending in-browser Deno I/O.

Run targeted Rust/JS/native CLI gates, actual Source compilation and
execution (native checked/stripped + public where applicable), cold
materialized delivery and macro/package receipts as applicable. Use
the repository's make check, applicable source/doc/cited-path gates,
actual current DD-37 cap and package staging checks. No skipped
canonical gates or changed assertions. Keep all research/harness
logic Lykn; shell for direct CLI and files. Use owned absolute
scratch/Deno/XDG paths and cached inputs, no new dependency resolution.
Record all command exits and actual denominators separately.

Return exact source diff path inventory, pin/hash evidence, raw failed
and successful attempts, proposed-done EX row walk and concise
closing-report.md (or artifact handoff if held); root owns commits.
Store durable artifacts below this slice's artifacts/; compact large
raw observations into checked archive. Independent CDC will inspect
and reproduce actual evidence, then root decides whether a further
slice is needed. No automatic release integration or JSR publishing.
