# S10 delivery 06, async body hoists

Continue TB-02 on `codex/adt-typed-boundaries-08` in
`.worktrees/contract-predicate-lowering`, starting at released
`5edc13c3881c450c042dca991ccb4bf920b7386a` (tree
`35eb3a5546634f1669d6e5041107987a30b5b429`). The operator
authorized this delivery in Autonomous Mode with Luna 6 High
implementing and Sol 6.1 High independently reviewing. This delivery
targets the held own-var and direct-function cases of the async
object projection already present in both compilers.

## Required reading

1. Read this prompt, [slice plan](slice-plan.md), [ledger](ledger.md),
   [delivery 05 report](artifacts/async-callable-delivery.md) and
   source `AGENTS.md` in full. The release and task pins identify the
   authoritative source. Older prompts are provenance.
2. Load the installed Rust, JavaScript/Deno and testing skills for
   compiler code. Read Lykn `skills/lykn/SKILL.md`, the async guide's
   first six rules and the anti-pattern guide for the intentional test
   shadowing and kernel-var witness.
3. Inspect the complete lowering around native
   `stage_ordinary_callable` and public `stageCallable`, native
   `NamePlan` callable scope and var/function predeclarations, and
   public writer-binding callable and declaration roles. Include the
   existing guarded, stripped, fragment and cold M6 paths. Record
   a short source-cited readback before edits covering how each route
   finds an exact own declaration and where it places checks/body.

## Lowering

Keep all await, return, promise adoption and control flow in the
original async callable. Reuse its existing ordered formal stage.
Represent the body hoist environment at entry to the existing
lexical body block. A body-owned var starts as undefined unless its
exact source binding matches a parameter, in which case it starts
with the value after parameter initialization. Read that parameter
into a compiler-owned temporary before entering the block. Read and
write the var through the lexical binding in the block. A scalar
declaration without an initializer has no effect at its original
site. An initializer is an assignment at its original site, under
the same branch and in the same order. Keep existing nested callable
and block lexical declarations in their own scopes.

A unique direct function declaration can remain a function
declaration in the body block. It is callable before its source
statement, retains its observable name, and takes precedence over a
parameter copy and an uninitialized var of the same exact name. An
initialized var of that name still assigns at its original site.
An original precondition runs with the body bindings available, as
before. Guard captures for typed selections continue to reference
the actual selected value. Preserve existing formal await rejection,
effective strict-directive rejection, public same-name lexical
early errors and native stripped emission.

Use native NamePlan's exact var owner and direct function role and
public projection declaration syntax and owner facts, including
merged parameter/var cases, to select original declaration sites.
Reuse the normal kernel assignment and lexical declaration writer
paths. Keep original user binding spellings in their own scopes,
using the existing generated-name allocators for copy temporaries.
Do not base ownership on text search, reuse findings from nested
functions as own declarations, or add an async wrapper.

First deliver scalar vars at supported original statement sites
including nested body blocks, and unique direct body functions.
Destructuring/loop-header vars can enter only once their existing
kernel assignment path and early-error parity are demonstrated.
Duplicate direct-function declarations and unproven var/lexical
intersections retain their existing behavior. Identify specific
held shapes with controls. Keep async generators, generators and
iterator-crossing projections outside this delivery.

## Proof and scope

Use actual Lykn Source to observe undefined before a body-only var
initializer, the copied parameter before its initializer, a default
closure seeing the original lexical bindings after body mutation
across await, function declaration availability before its source
statement, and a function sharing a parameter name. Include a
same-name var/function assignment observation, a nested callable
var control, a bad selected parent that becomes a promise rejection,
and the prior thenable/microtask discriminator. Explicitly verify
any additional syntax admitted by the implementation against a
held negative or original-output comparison. Use the existing
intentional compiler fixture path for shadowing cases.

Named source scope: `crates/lykn-lang/src/emitter/forms.rs`,
`crates/lykn-lang/src/emitter/runtime_names.rs`,
`packages/lang/surface-helpers.js` and its embedded mirror.
Tests belong in the existing async-formal JS and Rust integration
files and the shared async compiler fixture, or a named sibling
hoist fixture there. Raise any needed writer/projection change
with the coordinator before expanding this scope. Keep M6's
existing async population running and update its count only if
the source test count changes. Test native checked/stripped,
public/browser/fragment and cold materialization. Root coordinates
the exact independent `make check` and browser bundle gates and
publishes only within operator authorization.

Keep generated outputs and raw receipts under ignored `target/`.
Author any evidence helpers, validators, orchestration, command
construction and JSON processing in Lykn. Use shell only for
direct invocation and basic filesystem lifecycle. No Python
execution is permitted for this assignment, including wrappers
or parity exceptions. Do not substitute Ruby, Fennel or handwritten
JavaScript/Node for evidence tooling.
