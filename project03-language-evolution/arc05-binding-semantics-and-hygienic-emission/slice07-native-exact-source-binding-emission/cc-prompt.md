# S07 initial assignment — build the private native binding plan

Luna 6 High CC. The active slice is exact native source-binding identity.
This assignment develops its first implementation checkpoint. Root owns
product design and planning Git. Sol 6.2 High CDC independently reviews
committed source and proof. Source branch `codex/qualified-adt-core`, worktree
`/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`, starts at clean `a170be580888198ec7da1a99c4731a1d177157a1`.
The canonical planning worktree is `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`.

## Reading and intake

Read this prompt, slice-plan.md, ledger.md, artifacts/root/baseline.md and the
task source AGENTS.md in full. Read the Arc05 S07 row and verification section.
Read installed Rust guidelines entrypoint and anti-pattern chapter, testing
discipline/validation guidance and the collaboration framework Autonomous
Mode and engineering-methods CC intake sections. Read the private boundary,
writer scope table and allocation parts of the historical runtime-name draft
linked in the plan as design background. The current prompt owns this
checkpoint. Inspect the live emit.rs dispatcher and the writer functions for
every role below, emitter/mod.rs emit/finalization, ast/sexpr.rs atom and tag
definitions, codegen/names.rs physical mapping, and applicable structural
role helpers. Read through the relevant scoped extents, recover truncation,
and retain the concise extent/contract readback in
`artifacts/cc/core.md`. Follow the project requirement to use Lykn for all
helper, script, orchestration, validator, evidence, JSON and command construction
logic. Use native shell/Git for direct commands and simple filesystem lifecycle.
There is no Python parity exception. No Python, Ruby, Fennel, handwritten JS,
Node or awk helper. Rust product code and tests are part of this assignment.

## Implementation checkpoint

Implement the private owned kernel name-plan core and unit tests. Production
activation belongs to a subsequent assignment within S07 after the rest of
the writer roles, protected-root placement and transport have a complete recipe.
Expose the private module only in test builds until integration so production
builds have no unused code. Exact source paths for this checkpoint are
`crates/lykn-lang/src/emitter/mod.rs` (test module declaration),
`crates/lykn-lang/src/emitter/runtime_names.rs` (new private planner and
tests), and `crates/lykn-lang/src/ast/sexpr.rs` (only if a test-only private
atom rename accessor is needed). Local helper names are discretionary.

Use a private per-unit scope arena with parent links and distinguishable
scope/binding IDs. Record occurrence path (form index and child indexes), not
source span or raw text as identity. Each exact spelling in one runtime scope
has its own binding identity. Multiple `var` sites in one var environment
share an identity and retain their sites. Walk the immutable input once to
construct scopes, declarations and occurrence roles, and resolve uses only
after all declarations in each region are known. Record bound versus foreign
for ordinary values and callee operands. Preserve the kernel writer's
resolution-aware dispatch before inspecting operands. A tagged ordinary call
head stays a call. Do not turn an existing selected operator into a callable
reference using the hoisted environment.

Use a test-private `plan(&[SExpr])` then `rewrite(Vec<SExpr>)` or equivalent
that builds one plan while borrowing stable input and applies it after those
borrows end. A rewrite changes only resolved variable occurrences, preserving
atoms' spans and tags. Do not turn literal `this`, `super`, `undefined`,
`true`, `false` or `null` into new lexical bindings. Binding projection,
selected expression slots and lowering stay private. Implement this core for
module/block sequences, scalar const/let/var, named function & generator in
statement or expression position, arrow, kernel lambda, async wrapper, if
arms/ternary, return/throw, normal operators and ordinary calls. Use the
actual writer's parameter slots, including scalar default pairs. An owning
statement sequence predeclares its lexical names. Var is hoisted to nearest
callable or module. A function expression's self name is visible inward only.
Use a separate parameter environment for defaults and never let body-only
names leak into default expressions. In body, same-spelling var redeclaration
retains emitted parameter coupling, including the writer's implicit copy from
the defaulted parameter environment. Arrow and method bodies are not another
implicit block scope just because they use braces. A block-valued branch owns
one block when the writer consumes it. Scope mechanics for patterns,
loop/switch/catch/class/module syntax and nontrivial member text remain open.
The core must fail explicitly on unimplemented structural roles and avoid
rewriting ignored operands. Avoid treating unknown callable heads as
structural forms. Build exhaustive writer-backed role coverage in the next
assignment before calling the planner from the shipping path.

Allocation is deterministic in occurrence order. Collect actual foreign
physical targets first. Keep preferred ordinary spellings where safe.
Conservatively coallocate by exact spelling across scopes for this core while
retaining distinct binding IDs and only rewriting resolved occurrences.
Use the existing emitted physical identifier key for collisions, so source
escape spelling is exact during lookup and compared as its actual JavaScript
name during allocation. Reserve all other known preferred physical names
from fallback selection. Try a checked deterministic suffix and verify the
candidate maps to the intended physical name. Do not introduce a runtime
library, global namespace or serialized binding-plan metadata. Reject
unsupported role paths internally during this checkpoint. The broader
transport and protected-root policies are separate open rows, not defaults
to fill in within this initial code.

## Observable proof and handback

Use the real Rust reader and writer on kernel fixtures, then execute selected
generated modules with Deno as an integration proof. Include these opposing
inputs. Preserve the real baseline Source fixtures for final integration.

- Outer `(const some-name 1)` and inner `(function pick (someName)
  (return some-name))` return 1 from a call with argument 2. Same exact spelling
  shadow control returns 2. An escaped inner spelling `\u0061lpha` has the
  same physical preference as outer `alpha` and remains a distinct binding.
- A free `someName` with runtime value 41 beside a local `some-name=1`
  continues to return the foreign value. Do not use a top-level generated
  ordinary atom binder as the foreign fixture. Use an explicit global
  property write or unambiguous cross-module initializer.
- `entry` calling later `helper` returns 41. A same-exact lexical
  self-initializer throws ReferenceError, and a distinct exact spelling can
  still read the enclosing binding. Use actual executed outputs and error
  class. Forward declarations must participate before allocation.
- Defaults see parameters/outer bindings and exclude body-only lexical/var
  declarations. Same-spelling parameter and body var exchange the expected
  initial value. Preserve the existing writer's parameter/default syntax.
- Use explicit actual consumed-slot oracles. A selected builtin form with
  a spelling also used as a hoisted value stays a form, and an explicitly
  tagged bound call stays a call even with a colliding normalized spelling.
  Empty/ignored slots do not add bindings or reserve a free target. Check
  deterministic plan/rewrite from repeated fresh inputs.

Keep the readback, actual commands/results and findings in artifacts/cc/core.md.
Run focused real tests, format and diff checks. A full repository run is a final
slice gate after activation. Report exact executed populations, failure
boundaries and subsequent role gaps. Commit exactly the code paths above
with `git commit --only -F` and adjacent Codex/Billo AI trailers per AGENTS.
Return exact commit/tree, clean source and ended sessions. Do not edit planning
Git, ledgers, release, public JS or later slices. This checkpoint keeps all
seven final S07 rows open.
