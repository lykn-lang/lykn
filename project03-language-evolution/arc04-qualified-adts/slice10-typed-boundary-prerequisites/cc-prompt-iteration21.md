# S10 delivery 21, generator rest parameters

Continue TB-02 from the published release
`c04a4660ccdf5e906ecc0884c2e096b47074105c`. Work on
`codex/adt-typed-boundaries-14` in
`.worktrees/contract-predicate-lowering`. Luna 6 High implements in
disjoint native and public compiler paths. Sol 6.1 High independently
reviews the combined exact candidate. Duncan selected Autonomous Mode.
Root commits and publishes the accepted task branch.

The [D19 live binding route](artifacts/generator-live-defaults-delivery.md)
and [D20 default lowering](artifacts/native-default-value-lowering.md)
are the baseline. Admit ordinary named trailing Source rest in staged
sync and async generators. Use the original rest path for generators
that need no typed object projection. Preserve the rest collection
and its binding when a nested array pattern can be kept intact within
the existing projection boundary. Keep typed selection across an
iterator, discard staging, body redeclarations, opaque/direct eval
and unproved target roles under their existing holds.

## Top-level rest mechanism

The original rest array is initialized from the internal call argument
list. Source earlier defaults can edit the separate exposed
`arguments` object without changing the values in that internal list.
Before any source initializer or getter, collect the original extra
values from the generator's own, unmapped `arguments` object. At that
point only compiler-owned raw formals and the effect-free default
placeholder have run. Use own `length` and dense own indices from the
source rest position. Make the fresh array with the existing private
`Object.defineProperties` reference, a null-prototype descriptor
table, and null-prototype data descriptors for writable, enumerable,
configurable own numeric indices. This avoids collection through
inherited accessors, iteration, species and a second forwarded call.
Establish that the generated reference uses the generator's implicit
`arguments` object. Preserve any ambiguous or invalid original
binding with a bounded hold.
[ECMAScript function declaration instantiation](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation)
[ECMAScript binding initialization](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-destructuring-binding-patterns-runtime-semantics-iteratorbindinginitialization)
[ECMAScript own-property definition](https://tc39.es/ecma262/multipage/fundamental-objects.html#sec-objectdefineproperties)

Run source initializers in order, and initialize the live Source rest
`let` last from the saved private array. The rest binding remains in
its TDZ while earlier defaults run, even if a closure escapes before
an abrupt initializer. Give the rest binding the same exact occurrence
and accessor treatment as other D19 live formals. Preserve bare-call
receiver, original generator and async generator prototype/arity,
and original `this` and `arguments`. The original typed rest element
guard still runs on the source binding at first resume, before the body
and precondition in their established order. Keep the own-length
compiler trigger and the fixed raw formals; the trailing Source rest
does not consume another raw positional slot.

The exact runtime mechanism witness
`target/s10-generator-rest-mechanism/rest-snapshot.lyk` compares native
and staged generators. An earlier default overwrites
`arguments[2]` with 90 and `arguments.length` with 0. Both generators
still expose the original rest values 5 and 6, show the edited
`arguments` in the body, observe a live rest rebinding after resume,
and report `ReferenceError` through an escaped binding after abrupt
setup. Attempts and outputs are retained in the same directory.

## Implementation and review scope

Native owns the generator emitter and narrowly required name-plan
changes, plus native transport tests. Public owns generator staging
and exact embedded mirrors, public/browser tests and shared Source
fixtures. Coordinate the shared fixture names and exact expected
outputs before editing. Retain the existing stripped, fallback and
D20 default controls. Test no extras, explicit undefined, several
extras, earlier source writes to `arguments`, escaped immediate
TDZ, fresh arrays per call, rebinding in both directions, first-resume
typed errors, return before resume, named and anonymous async
generators, prototype/arity and genuine nested iteration. Include
valid interaction with prototype accessors and an iterator trap
during snapshot to distinguish collection from ambient lookup.
The independent gate covers actual native JS and native kernel JSON
through the isolated writer, public/browser Source, fragment where
applicable, cold M6, canonical `make check` and DD-37 for the changed
public compiler.

Use repository AGENTS.md, Lykn source guidance, Rust and
JavaScript/Deno guidance and the testing component. Use Lykn for
authoring evidence and replay logic. Shell handles direct program
invocation and filesystem lifecycle. Preserve raw outputs and
failures under ignored `target/`. Contributors return their leases
before the root source commit. No contributor remote actions.
