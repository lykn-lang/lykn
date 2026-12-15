# S10 delivery 05, async callable projection

Continue TB-02 in Autonomous Mode from the independently accepted
ordinary checkpoint `d0249127c5c83b794d5ce09dd6eaa6fed8c55ca6`
on `codex/adt-typed-boundaries-06` in
`.worktrees/contract-predicate-lowering`. GitHub release
`5387896383597c1d09c71476051cf80d8473235b` is already an
ancestor. Luna 6 High contexts own the disjoint native and public
implementation paths. Sol 6.1 High independently reviews the
combined candidate.

Read this prompt, the [plan](slice-plan.md), [ledger](ledger.md),
[ordinary delivery](artifacts/ordinary-callable-delivery.md),
[ordinary design](artifacts/ordinary-formal-lowering-design.md)
and source `AGENTS.md` in full. Use the installed Rust,
JavaScript/Deno and testing guidance for the touched paths. Trace
the actual native async operand routes in `emitter/forms.rs` and
public async operand traversal in `surface-helpers.js`, including
the existing exact declaration/parameter roles. Reuse the working
ordinary stage rather than introducing another parameter algorithm.

## Production boundary

Enable directly async single-clause `func` and `fn` with at least
one supported nested object selection and with no own hoisted
body `var` or function declaration. Use the exact expanded callable
regions to detect that hold. A `var` inside an outer-body block
belongs to the callable, whereas a `var` inside a nested callable
does not. Keep existing public lexical duplicate behavior. Keep the
original async path for a held callable, and keep generator, async
generator and iterator-crossing paths outside this increment.

Capture raw formals, initialize the original mutable parameter
bindings once and in order, and check the selected object. Place
the original guards, contracts and body in a lexical block inside
the original async callable. The body block isolates its lexical
declarations from parameter defaults. The original async callable
still owns every await and the final returned promise or thenable.
Avoid an additional async callable, promise adoption or await.
Keep original signatures, rest, receiver and arguments. Reuse the
existing native stripped formal path. Nested synchronous callables
continue to use the accepted synchronous lowering.

Prove the boundary through actual Lykn Source in the native
checked/stripped compiler and public, browser and applicable
fragment routes. Trace getter/default effects at the call,
execution before and after the first await, and the relative
settlement order across user-queued microtasks. Test adoption of
a returned thenable, initialization exception identity and guard
rejection without a synchronous throw, live scope across defaults
and body lexical bindings, arity/rest and the held body-var case.
Use an explicit extra-async-wrapper negative control if needed to
discriminate return adoption. Keep earlier ordinary/cold
materialization populations. Synchronize embedded mirrors and
verify the actual new population from cold materialization.

Native scope starts in `emitter/forms.rs`,
`emitter/runtime_names.rs` and the existing CLI regression tests.
Public scope starts in `surface-helpers.js` and its embedded
mirror, with named routing changes only if required. The public
context owns the shared Lykn fixture and focused JS test. Use the
regular gates including exact-candidate `make check` and the
browser bundle gate. Root alone commits after the parallel scopes
are reconciled. Preserve raw failures and do not publish during
the contributor leases.

Author evidence helpers, command construction, validators and
orchestration in Lykn. Shell is for direct invocation and basic
filesystem lifecycle. There is no Python exception. Do not use
Ruby, Fennel or handwritten JavaScript as evidence tooling.
