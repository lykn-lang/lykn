# S10 delivery 04, ordinary callable projection

Implement TB-02 for synchronous single-clause `func` and `fn` with
typed nested selections reached by object properties. Use the
`.worktrees/contract-predicate-lowering` checkout on
`codex/adt-typed-boundaries-06`, initially
`e4d431b7612c785ee624df5e69434d41926de7db`. Luna 6 High has the
implementation lease and Sol 6.1 High independently verifies.
The operator authorized this delivery after promoting the accepted
native binding prerequisite to the same release commit.

## Intake

Read this prompt, [plan](slice-plan.md), [ledger](ledger.md),
[formal proof](artifacts/formal-parameter-proof.md),
[ordinary design](artifacts/ordinary-formal-lowering-design.md),
[binding prerequisite](artifacts/nested-default-binding-prerequisite.md)
and source `AGENTS.md` in full. Use Rust, JavaScript/Deno,
testing and Lykn source guidance for the changed paths. Locate both
ordinary native emitters and both public classifier paths. Trace
the expanded writer, source binding transport, private name allocator,
native name plan and browser/embedded mirrors before editing.

## Implementation

1. Reuse the ordered one-property capture used by the accepted
   multi-clause implementation. In affected ordinary functions,
   keep the outer callable and capture incoming values in private
   formals. Preserve its arity cutoff, native rest and non-simple
   arguments behavior. Use compiler-owned undefined for a placeholder.
2. Recreate the original left-to-right binding operations in a shared
   mutable parameter environment. Preserve native binding defaults,
   including inference of a default function's name. A later default
   sees an earlier nested leaf. A forward reference retains TDZ.
   After successful initialization, the guard uses the actual
   selected value, with no duplicate getter. Descendant checks,
   preconditions, postconditions and implicit or explicit returns
   retain their normal order. Native stripping may retain the
   original pattern route if actual initializer effects still agree.
3. Keep a separate body environment. Reuse the exact post-expansion
   declaration and parameter relationships from the native name plan
   and public writer projection. Pass an initialized binding into an
   isolated body only where an original body declaration needs the
   JavaScript copy. A default closure and a non-redeclared binding
   mutated by the body must stay live. Preserve lookup through
   existing macro decisions and the original early-error and
   opaque-interoperability behavior. Keep the original receiver,
   arguments, new.target and constructability.
4. Apply the same route in whole and fragment public Source and the
   browser compiler. Sync tracked embedded mirrors. Existing
   generator, async, multi-clause and class shapes use their existing
   route. A path reaching a typed selector through a native array
   iterator stays open under TB-02. An adjacent iterator subtree
   remains a native pattern. Report any additional genuine binding
   or writer evidence gap before changing the scope or inventing a
   new language rule.

## Acceptance and scope

Use real Lykn Source end-to-end tests for ordinary named and
anonymous callables. Include a wrong same-named outer selector and
same-valued control, repeated observable selector, before/after
default reads, throwing getter identity, descendant and parent guard
order, invariant stripped initialization, and unaffected code
paths. Demonstrate rest and arity, receiver and constructor
behavior, a body var redeclaration, and mutation of a non-redeclared
parameter observed by a default closure. Prefer a shared fixture
through native checked and stripped, built public/browser, and cold
materialized routes. Use actual accepted module/fragment paths.
Run focused tests and `make check` on the exact candidate and
preserve receipt statuses. Sol replays independently.

Source scope starts at native `emitter/forms.rs` and its private
name-plan integration, public `classifier.js`, `surface-helpers.js`,
`expander-core.js` and their private binding metadata or transport
helpers, corresponding embedded mirrors, the two existing native
gate test files, and a shared Source fixture plus a focused public
test. If another file is required for routing, identify its exact
integration purpose. Commit only named changed paths with Codex
and Billo AI trailers in the dedicated branch. The operator
authorized release integration of the preceding prerequisite.

Author evidence helpers, orchestration, validators, JSON handling
and command construction in Lykn. Shell is for direct invocation
and filesystem operations. Repository JS test entry points may drive
the shared Lykn fixture. There is no Python execution exception.
Do not use Ruby, Fennel or handwritten JavaScript as evidence tooling.
