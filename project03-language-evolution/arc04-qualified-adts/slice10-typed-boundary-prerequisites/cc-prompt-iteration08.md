# S10 delivery 08, catch-name overlaps and duplicate body functions

Continue TB-02 in Autonomous Mode on `codex/adt-typed-boundaries-10`
in `.worktrees/contract-predicate-lowering` from release pin
`308a161ee6da19bbed00327af93c7df581c63aff` (tree
`69dec7d16be21800b17307639395c2535b1045b0`). The operator selected
Luna 6 High for implementation and Sol 6.1 High for independent
verification. Native and public paths have disjoint leases and
use the same Source observations.

## Required reading

1. Read this prompt, the [slice plan](slice-plan.md), [ledger](ledger.md),
   [delivery 06](artifacts/async-body-hoist-delivery.md),
   [delivery 07](artifacts/async-destructured-loop-vars-delivery.md)
   and pinned source `AGENTS.md` in full.
2. Load the Rust, JavaScript/Deno, and testing skills for the
   paths affected. Consult the Lykn language guidance and the
   async and anti-pattern guides for the source witnesses.
3. Inspect native `async_callable_body_hoists`,
   `predeclare_functions`, catch pattern scopes and
   `stage_ordinary_callable`. For public Source inspect
   `ownBodyHoistPlan`, the writer declaration regions and
   `collectCatchVarWrites`. Include the existing native, public,
   browser, fragment and M6 runners. Return a concise readback
   naming the declaration owner, caught write target and exact
   duplicate site path before editing.

## Catch-name overlaps

Enable a var declaration whose binding overlaps a simple catch
parameter. Seed the body var in the existing hoist block, including
its separate parameter copy if needed. Keep the initializer as an
assignment at the original lexical site, where resolution targets
the nearest matching catch binding. An initializer-less var has no
write. For a destructured declaration or C-style loop initializer,
keep the complete original assignment so each target resolves in
that same scope. A catch name that overlaps a body var and other
targets in one pattern must write each to its own binding.

The pinned Source witness proves this for scalar, destructured and
loop-header declarations, including reads after await. Preserve the
early error for a same-name overlap with a destructured
catch parameter, and preserve other body lexical conflicts. Use
actual catch parameter shape and exact ownership, including the
public writer's catch region and its initialization-write facts.
[Catch early errors](https://tc39.es/ecma262/2026/multipage/ecmascript-language-statements-and-declarations.html#sec-try-statement-static-semantics-early-errors)
[Catch var initialization semantics](https://tc39.es/ecma262/2026/multipage/additional-ecmascript-features-for-web-browsers.html#sec-variablestatements-in-catch-blocks)

## Duplicate direct functions

Use the last actual direct source function declaration for each
exact body binding. It stays a declaration in the body block,
with its original kind, name and lexical closures. Catch and
parameter bindings remain distinct from that body winner. For
each earlier declaration, keep its original code in a separate
unreachable statement block at the exact site. JavaScript still
checks its syntax but no earlier function is instantiated at
runtime. Leaving the duplicates together in the body block
introduces an early error. Deleting earlier declarations would
erase an earlier body's syntax error.

Use native declaration name paths and public writer declaration
occurrences to recover each whole direct source statement. Include
the explicit async wrapper when present. Group by exact name
within the same native body owner or by public binding identity.
Never group distinct Lykn spellings by their emitted JavaScript
name. Order by original statement occurrence. Prove the statement
belongs to the current body and retain all original lexical-var
conflict checks. Keep the original route when a duplicate writer
role has no exact direct source statement. Do not treat nested
block-level functions as duplicates of direct functions or resolve
a body hoist based on a bare text match.
[Function declaration instantiation](https://tc39.es/ecma262/2026/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation)

## Evidence and format

Continue using the original async callable for formal setup, await,
return and adoption. Keep native stripped output and the prior
timing and selection guards. Exercise simple catch writes before
and after await, initializer-less catch var, destructured catch
rejection, duplicate functions with different kinds and a
same-name parameter closure, and an invalid earlier duplicate
that still produces a syntax error. Use a staging discriminator
in the valid cases and run the actual public/browser and fragment
routes as well as native checked and stripped emission. Keep
the full cold embedded population.

Source scope: `crates/lykn-lang/src/emitter/forms.rs`,
`crates/lykn-lang/src/emitter/runtime_names.rs`,
`packages/lang/surface-helpers.js` and its embedded mirror,
`crates/lykn-cli/tests/contract_predicate_lowering.rs`,
`test/forms/async-formal-boundaries.test.js` and named Lykn
fixtures under `crates/lykn-cli/tests/fixtures/`. Preserve
checked and stripped source behavior and package exports.
Discuss any needed new writer metadata with the coordinator.
The independent reviewer runs exact `make check` and
`make bundle-size-check`, cold M6 and compiler mirrors.

Use Lykn for all new evidence helpers, validators, orchestration,
JSON handling and command construction. Shell is for direct
invocation and filesystem lifecycle. No Python execution is
authorized. Do not substitute Ruby, Fennel or handwritten
JavaScript/Node for evidence tooling. Keep generated results
under ignored `target/`.
