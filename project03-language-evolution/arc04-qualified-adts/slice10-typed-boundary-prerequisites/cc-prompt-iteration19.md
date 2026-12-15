# S10 delivery 19, generator defaults and live parameters

Continue TB-02 on `codex/adt-typed-boundaries-12` in
`.worktrees/contract-predicate-lowering` from published release
`a1145d8146f3a79a5ba0bbfbfc4eb5bea55329c4` (tree
`6d19e681a89de2e0aa55812c98be70b533bbc528`). Duncan authorized
Autonomous Mode with Luna 6 High CC and independent Sol 6.1 High CDC.
Two Luna contexts have disjoint native/public compiler leases and
share Source fixtures. The coordinator commits the integrated checkpoint.
Release promotion of this delivery remains separately scoped.

Read the [plan](slice-plan.md), [ledger](ledger.md), [bounded generator
delivery](artifacts/generator-formal-delivery.md), [representative
inventory](artifacts/formal-inventory-acceptance.md), [evidence
checkpoint](artifacts/evidence-phase-checkpoint.md), pinned workspace
`AGENTS.md`, the applicable Rust or JavaScript/Deno and testing
guidance, and the Lykn generator guides. The mechanism trace in task
`target/s10-live-generator-proof/` compares the original generator
with own static class accessors under the own-length rest
binding. The original callable shape, direct-call receiver, name
inference, call-time getter and live writes in both directions agree.
The experiment does not by itself prove the source binding rewrite.

## Call-time lexical bindings and resume-time uses

Keep the original generator callable and its own-length rest trigger.
Use one raw positional formal per original non-rest parameter. Place
a compiler undefined default on the first raw slot that represents an
original top-level default. This preserves the arity cutoff. Keep source
defaults in native binding syntax inside the synchronous initialization
arrow. Use one lexical `let` scope for all original parameter names:
ordered selectors and defaults initialize the binding exactly once, earlier
initializers see a later binding in its TDZ, and escaped closures retain
that binding, including if initialization later fails. Preserve native
named evaluation for simple defaults through the existing one-property
carrier pattern. Preserve a nested object's original default on the
property or binding where it originally takes effect.

Return a private class object with fixed generated own static accessors.
Reuse the kernel class expression and accessor writers. Accessors close
over the actual source parameter bindings in the setup arrow. The slot
names are fixed compiler keys which avoid intrinsic class properties.
Source never receives the class object, and these own-slot reads and
writes require no ambient prototype lookup. Add setters only for proven
body writes. Compiler-owned
selector captures can remain immutable. The original generator body
executes directly with its usual await, yield, guards and preconditions.
It reads and writes the live slots where exact binding identity requires
it. No delegation, extra async job, global helper, or new runtime
dependency is needed.
[ECMAScript function declaration instantiation](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation)
[ECMAScript call reference semantics](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-evaluatecall)

Use original resolved parameter binding IDs and writer-valid occurrence
paths. Include nested closures referring to the actual parameter and
leave shadowing bindings and declaration/property/label roles untouched.
For bare calls, a live getter must produce the underlying function value
without changing its receiver to the private frame. Apply this rule to
any admitted call forms with an implicit receiver. Use direct member
targets for proven writes, preserving evaluation order and the result.
Static member spelling may be transformed through the existing structural
writer role if both backends can prove its path and preserve its receiver.
Reject ambiguous projections before mutation. A compound or update role
may use the same direct target where the writer proof is exact. If simple
assignment would change the name of an anonymous function, keep the
original route until that naming case has its own proof.

Deliver supported checked named and anonymous sync/async generators
with source top-level or nested defaults and live reads plus writes
between defaults and the body. Keep stripped native and the existing
D09 no-default path. Keep original lowering for source rest, exact
parameter/body binding conflicts, typed selector crossing an iterator,
ambiguous opaque JS/direct eval, computed source patterns with unproved
behavior, directives/early-error cases, and any unproved target or
reference role. Do not silently omit a write or turn a live binding into
a copied value. Eligibility decisions need exact structural ownership,
not just source spelling. Hold any generator/async parameter control
effect whose rejection would move or disappear.

## Implementation and validation

Native owns the generator emitter/name-plan paths, tightly justified
writer roles, and native integration or focused Rust tests. Public owns
the public generator projection, writer facts/transport as required,
its exact embedded mirrors, focused public tests and the shared Source
fixtures under `crates/lykn-cli/tests/fixtures/`. Coordinate fixture
source/names early. Keep the expected public test and cold M6 counts
visible. No CC remote action or source commit. Notify the coordinator
before taking paths owned by the other context.

Use real Source fixtures for bidirectional writes, nested shadowing,
read-write order, member versus bare call receiver, getter error at call
versus selected-value rejection on resume, TDZ including an escaped
closure after unsuccessful setup, later/nested default ordering,
function-name inference and length/receiver/arguments/prototype.
Exercise both generator kinds, unopened return, interleaved iterators,
existing held rest/hoist/iterator cases, body/pre/yield and stripped
controls. Actual native JS, native kernel JSON through the public
writer, live public/browser Source, fragment and cold materialized M6
are required. Retain any failed mechanism or authoring receipts and
keep existing public exports stable. The independent verification
runs full `make check`, cold M6 with a precreated receipt directory,
the compiler mirrors, and DD-37 at the exact accepted candidate.

Use Lykn for all new evidence helpers, validators, orchestration,
JSON handling and command construction. Shell is for direct
invocation and filesystem lifecycle. No Python execution is
authorized. Do not substitute Ruby, Fennel, handwritten
JavaScript/Node or another scripting language for evidence logic.
Keep generated results under ignored `target/`.
