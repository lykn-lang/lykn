# S10 delivery 09, checked generator object formals

Continue TB-02 in Autonomous Mode on `codex/adt-typed-boundaries-11`
in `.worktrees/contract-predicate-lowering` from release pin
`a9fe9cf0c8f229fdce1db6c828aa5428ad27a8e6` (tree
`b1ed8e32dd303f82313605198b033f1ad7e21a6b`). The operator chose
Luna 6 High for CC and Sol 6.1 High for independent CDC. Two Luna
contexts have disjoint native and public compiler leases and share
Source fixtures. The coordinator commits the integrated exact pin.
Release promotion of this delivery is a separate action.

Read [slice plan](slice-plan.md), [ledger](ledger.md),
[parameter proof](artifacts/formal-parameter-proof.md),
[delivery 08](artifacts/async-catch-function-delivery.md), pinned
`AGENTS.md`, Rust or JavaScript/Deno guidance as applicable, testing,
and the Lykn callable and generator guidance. Confirm the writer
binding roles before edits. The design trial and retained alternatives
are under the task's ignored `target/s10-generator-formal-proof/`.

## Original generator and call-time setup

Preserve the actual native generator object and callable, with no
wrapper generator or delegate iterator. Apply the ordered object
formal projection to supported checked named `genfunc` and anonymous
`genfn`, including their original async wrappers. Keep source body,
precondition, yield transformations, receive/return/throw behavior,
and suspension in the one original callable. Host destructuring
effects and exceptions remain synchronous at call for both generator
kinds. Language parameter guards and preconditions run at first
resume, after initialization. An unopened return or throw skips
the guard/body. Preserve receiver, arguments, length, name, and
generator/iterator kind and prototype.
[ECMAScript generator execution](https://tc39.es/ecma262/multipage/ecmascript-language-functions-and-classes.html#sec-generator-function-definitions-runtime-semantics-evaluatebody)
[ECMAScript function declaration instantiation](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation)

Use one private raw positional formal per original parameter and a
computed object pattern in a synthetic rest formal. Evaluate the
ordered existing projection initializers in a synchronous lexical
arrow in the computed key. Store a private frame in the first raw
formal after all original raw values are consumed, then return the
constant key `"length"`. The rest array has its own length. Reading
it introduces no inherited-property lookup. Use an array literal for
the private frame and direct numeric indexing into its own entries.
At first body entry restore actual source bindings and guard-selected
values before checks. Keep only the bindings the body/guards need
in the frame. Generated names must use the existing allocator.
No added runtime library, globals, prototype mutation or promises.
A proof with a fresh Symbol key was rejected because an inherited
Proxy can observe the missing-property lookup. Work through own
properties only, including frame reads. The source inputs continue
to use native destructuring, including any ordinary array subtree.

This checkpoint covers parameters without source defaults (including
nested defaults), source rest, or typed selection through an iterator.
Hold an effective or preserved use-strict directive and exact formal
collisions with owned body vars, direct functions or lexical
declarations. Also preserve other invalid or opaque roles where
the compiler cannot prove equivalent lexical behavior. A default
closure can retain a live parameter binding and therefore needs a
separate solution before admission. Same-name body-hold and
unsupported parameter forms retain the original route. Native
stripped emission retains original formal shape and absence of
type checks. Existing untyped/raw kernel signatures are unaffected
by selection staging.

## Computed binding key prerequisite

Use the existing kernel `(computed expression)` key shape in the
key slot of an object-pattern alias. Both writers must emit a
computed property and walk the key as a use/effect in the
surrounding scope, including parameter TDZ, protected host checks,
and exact binding transport. The alias target remains the binding.
Retain the analogous literal and ordinary object-expression paths.
Preserve valid checked native kernel JSON through the actual public
kernel writer and respect checked/stripped differences. Avoid a
new public Source form or runtime dependency. Share one direct
writer witness whose key reads or writes a real lexical binding.

Native lease: `crates/lykn-lang/src/emitter/{forms,runtime_names}.rs`,
`crates/lykn-lang/src/codegen/emit.rs`, the native pattern/protected
role paths justified during readback, and native CLI targeted tests.
Public lease: `packages/lang/{classifier,surface-helpers,compiler}.js`,
necessary public writer/role paths and exact tracked mirrors, public
targeted tests, and named shared Source fixtures under
`crates/lykn-cli/tests/fixtures/`. Coordinate fixture names and
expected outputs first. Keep source changes on the task branch.
Coordinate any extra material scope with the coordinator.

## Verification

Use actual Source compilation and execution for named, anonymous,
sync and async generators. Cover a single nested read, selected parent
rejection with conflicting ambient identifier, call-time accessor
throw identity, parent-type versus call-phase destructuring errors,
unopened cancellation, resumptions and async ordering, receiver and
arity, promise/iterator brand, body/pre/yield behavior, interleaved
invocations and retained default/rest/hoist controls. Add structural
evidence that projection is actually active in admitted cases and
original formals survive holds. Verify own-property behavior with an
instrumented prototype. Exercise native checked and stripped,
native kernel JSON to public writer, public/browser, fragment and
cold embedded M6. The independent gate runs exact `make check`,
five compiler mirrors and `make bundle-size-check`. Report exact
test populations rather than reusing earlier assertions.

Use Lykn for all new evidence helpers, validators, orchestration,
JSON handling and command construction. Shell is for direct
invocation and filesystem lifecycle. No Python execution is
authorized. Do not substitute Ruby, Fennel, handwritten
JavaScript/Node or another scripting language for evidence logic.
Keep generated results under ignored `target/`.
