# S10 delivery 26, bounded iterator projection in a selected clause

Continue TB-02 from release `67f0e90d2786e5e11a3dda74db5191329407ae7d`
on `codex/adt-typed-boundaries-19` in
`.worktrees/contract-predicate-lowering`. Duncan authorized this increment in
Autonomous Mode. Luna 6 High CC implements the native and public paths.
Sol 6.1 High CDC independently validates the exact combined commit.
Root owns remote operations. Reuse [D01 selected clause projection](cdc-verification.md#delivery-01--selected-clause-body-object-projection)
and the shared [D24 mechanism](artifacts/generator-iterator-projection-delivery.md)
and [D25 geometry](artifacts/ordinary-iterator-projection-delivery.md).

## Scope and behavior

Admit the same single bounded iterator crossing in an individual selected
clause of an existing multi-clause `func`. One array formal contains one
object element whose single static, non-`:any` typed selector selects a
nonempty flat object of named leaves. Fixed named scalar elements, bare
elisions and ordinary named scalar sibling formals are allowed. Use the
existing selected clause body block. Defaults, rest, typed discards,
computed keys, duplicate emitted binding keys, body overlaps and wider
iterator geometry retain their prior paths. Keep the ordinary and generator
routes and existing direct object clause projection working.

Clause order, arity tests, dispatch type checks, no-match errors and
invocation shape stay as they are. An array formal still dispatches by
`Array.isArray`. The passing witness uses an actual array with its own
synchronous iterator. Other iterable objects still follow the existing
dispatch outcome. An alternate clause and an invocation with no match
must not even look up the unchosen array's iterator.

Within the winning clause, preserve exact iterator advancement, elisions,
getter order, exhaustion, close and exception identity. The selected
getter runs once. Its value is used for leaf setup while the iterator is
active and for the selected-parent guard after setup. All clause parameter
setup finishes before guards. A failing guard precedes precondition,
body and postcondition. Any failure after selection propagates from
that clause. Preserve original source binding immutability, names,
property keys and visibility. Private writable storage used by the setter
must stay private. In native stripped output, keep the original destructuring
and dispatch, omitting guard and contract instrumentation.

## Implementation

Native and public both have a selected-clause preparation step that emits
initializers and separate checks. Reuse their bounded iterator recognizer
and assignment-setter implementation in this region, with writable
generated temporaries and the original immutable clause bindings.
Keep the exact selector origin through guard generation. Public can
use its expanded selector mark to associate the produced value with
only that guard. Reuse existing binding names and writer projection
logic when checking roles and collisions. Avoid copying the iterator,
manually driving it, rereading the selected getter or introducing a
new source-observable invocation or iterator.

Native owns Rust emitter, any needed name-plan sharing and native
contract checks. Public owns the canonical JS helpers, classifier if
needed, exact embedded mirrors, public tests and the shared text fixture.
Use `test/fixtures/multi-clause-iterator-projection.lykn` for the shared
source. Coordinate fixture outcomes before adding tests to the same paths.

## Verification

The exact baseline probe is in
`target/s10-multi-iterator-baseline/multi-probe.lykn`. At `67f0e90d`, the
checked native compilation reaches the body and postcondition for a
primitive that should fail the parent guard. Public and browser reject
the valid parent after a correct iteration trace because their guard
reads an unrelated outer value. Native stripped gives the original
iteration and return behavior. The isolated immutability probe also
shows a body assignment to a selected leaf throws.

Keep the baseline trace for a correct selected input, including close
before precondition, body and postcondition, receiver and arguments.
Exercise a wrong parent, descendant-before-parent guards, throwing
getter, throwing close, both throwing, exhaustion and elision. Check
alternate same-arity and no-match clauses, array versus generic iterable
dispatch, and a held wider signature. Use a direct native stripped
comparator and a write to an originally immutable leaf. Run actual
native checked and stripped, public and browser Source, native KJSON
through the public writer, and cold embedded compilation. Preserve the
prior object, generator and ordinary iterator tests. Record exact
canonical `make check`, six M6 populations, 20 parity comparisons, cold
transport counts and DD-37 in independent evidence.

Read AGENTS.md, `skills/lykn/SKILL.md` and relevant compiler guidance.
Use Lykn for helper, orchestration and evidence processing. Shell is for
direct invocations and file lifecycle. Save original failures, exact
commands and receipts under ignored `target/`. Return build and source
leases before independent validation.
