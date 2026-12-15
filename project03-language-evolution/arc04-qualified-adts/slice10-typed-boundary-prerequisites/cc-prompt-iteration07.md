# S10 delivery 07, async destructured and loop-header vars

Continue TB-02 in Autonomous Mode with Luna 6 High implementing and
Sol 6.1 High reviewing. Use `codex/adt-typed-boundaries-09` in
`.worktrees/contract-predicate-lowering`, based on the independently
promoted `14ead3cda3248eda28a55c5006c225785b9f99c3` (tree
`1b1c0c19eb8e43a6859a1dd75d5087cef4102ca1`). The operator
authorized destructured and loop-header vars after this release
promotion. Keep the existing single async callable and lexical
hoist block from delivery 06.

## Required reading

1. Read this prompt, the [slice plan](slice-plan.md), [ledger](ledger.md),
   [delivery 06 evidence](artifacts/async-body-hoist-delivery.md) and
   pinned source `AGENTS.md` in full.
2. Read the installed Rust, JavaScript/Deno and testing skills for the
   affected languages and tests. Consult source `skills/lykn/SKILL.md`,
   `docs/guides/09-anti-patterns.md` and the async guide's opening rules.
3. Inspect the current native `async_callable_body_hoists`,
   `collect_var_defs`, `stage_ordinary_callable` and the for initializer
   writer. Inspect the public `ownBodyHoistPlan`, projection declaration
   and callable facts, `isDeclarationPosition`, and the existing
   `ForStatement.init` and kernel assignment writer. Read the targeted
   async fixtures in both integration runners and the M6 population
   in `macro_dependencies.rs`. Provide a short readback naming the
   declaration site, leaf authority, and expression-slot boundary.

## Lowering

One original var declarator can declare several exact bindings. Seed
the distinct hoisted body bindings once using the established
parameter copy and direct-function precedence. Keep one rewrite per
original declaration site, using its complete original array or
object pattern and original initializer. Convert it to the existing
kernel destructuring assignment at that site, preserving key and
value evaluation, defaults, array elisions and rest. Losing the
initializer or replacing individual leaves changes effects and scope.

Use native NamePlan's recorded var declaration site and exact
definition paths under its pattern to derive body names. Filter by
the recorded var and parameter scopes so names from nested
callables or expression scopes cannot seed the body. For public
Source, group role-cited declaration leaves by the writer's
`declaratorAstPath`. Verify that those leaves came through binding
slot 1 of one actual source var form. Preserve its source pattern
when making the assignment. Do not count an object key, pattern
default expression or rest wrapper as a separately declared name.

Admit a scalar or initialized pattern only in an existing writer
statement position or the immediate initializer of a C-style
`for`. Use the `ForStatement.init` relation in the public writer
and the corresponding native parent form and child slot. Keep the
expression-slot rejection from delivery 06, including vars in a
loop test or update. A loop-header scalar with no initializer is
inert after hoisting, so use an omitted or side-effect-free initial
expression. Do not clear the existing variable or rerun a default.
Keep the same body var across iterations, including closures
created in the loop and reads after it. A destructuring declaration
without an initializer retains its original syntax error. Fail
closed on ambiguous roles or unsupported malformed patterns.

Preserve the existing exact-name ancestry checks for early errors.
Keep same-name catch intersections and duplicate direct functions
on their old route. `for-of`, `for-in` and `for-await-of` already
bind with const and retain their existing rejection of declaration
wrappers. This delivery does not change generator callables, formal
iterator-crossing projection, or the native stripped path.

The native writer currently emits a bare membership expression in
a C-style initializer, which Deno attempts to parse as a for-in
header. Public Source's writer emits the needed parentheses.
Delivery 07 includes the narrow native codegen correction for this
slot so checked, stripped and unstaged native loops can represent
the same source. Parenthesize the membership expression or containing
initializer where the C-style grammar requires it. Preserve ordinary
header spelling and use the normal assignment writer thereafter.
The test includes an actual Source membership initializer and
checks the generated program in both routes.
[ECMAScript ForStatement grammar](https://tc39.es/ecma262/2026/multipage/ecmascript-language-statements-and-declarations.html#sec-for-statement)


## Runtime proof and source scope

Use actual Lykn Source in native checked/stripped, public, browser,
fragment and cold embedded paths. Cover a source object with more
than one pattern binding, alias/key distinction, a default and
array rest, a same-name parameter captured by a default closure,
and once-only initializer effects. Verify that a for header
initializer runs once, callbacks created at different iterations
see the same final var, and a bare header does not reset a body
var. Retain expression-var and initializer-less-destructuring
syntax errors. Include a selected parent that discriminates
successful staging from the old formal path. Retain the original
await/thenable and receiver controls.

Source starts in `crates/lykn-lang/src/emitter/forms.rs`,
`crates/lykn-lang/src/emitter/runtime_names.rs`,
`packages/lang/surface-helpers.js` and its embedded mirror.
The reproduced membership case also authorizes
`crates/lykn-lang/src/codegen/emit.rs` for the C-style writer's
initializer handling. Use the existing `contract_predicate_lowering.rs` and
`async-formal-boundaries.test.js` witness families and named Lykn
fixtures in `crates/lykn-cli/tests/fixtures/`. Consult the
coordinator if new writer or public binding-projection metadata
becomes necessary. Plan one native and one public Luna context
only where the source leases are disjoint. Sol will independently
replay exact source, canonical `make check`, cold embedded
materialization and the browser bundle gate.

Use Lykn for new evidence helpers, orchestration, validators,
JSON handling and command construction. Shell is for direct
invocation and filesystem lifecycle. No Python is authorized,
including parity or wrapper exceptions. Do not substitute Ruby,
Fennel or handwritten JavaScript/Node for evidence tooling. Keep
raw output and generated evidence under ignored `target/`.
