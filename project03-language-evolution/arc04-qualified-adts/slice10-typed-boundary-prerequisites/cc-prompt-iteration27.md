# S10 delivery 27, a typed positional discard in an iterator formal

Continue TB-02 from release `d7ab04f41c6e3b52706956a65ff3a0fb457fa457`
on `codex/adt-typed-boundaries-20` in
`.worktrees/contract-predicate-lowering`. Duncan authorized the next
open TB-02 case in Autonomous Mode. Luna 6 High CC implements the
native and public paths. Sol 6.1 High CDC independently validates the
exact combined commit. Root owns remote operations.

## Scope

Extend the [D25 bounded ordinary iterator geometry](artifacts/ordinary-iterator-projection-delivery.md)
with one fixed, explicitly typed positional discard in its one array
formal. Admit this in ordinary single-clause `func` and `fn`, including
their existing async forms. The discard can appear on either side of
the one selected object element. An explicit `:any _` still reads
the value and has no boundary guard. A bare array `_` advances without
reading the entry's value. Keep the value of a typed discard private and
out of Source name lookup. The type diagnostic names the source `_`.

Reuse native and public's prepared discard identity and existing
setter. The engine reads each requested iterator result once and
closes it under its usual rules. Retain the private discard target
through projection, with its own guard on that exact value. Complete
all formal setup before any checks. Keep the established guard order,
so a bad numeric discard before the selected object fails before that
parent's guard. Retain early errors, iterator exhaustion and completion
precedence, receiver, original arguments, arity, and async rejection
behavior. Stripped native output keeps the original array pattern,
including the typed discard's read, and omits assertion effects.

Keep ordinary object-only projection and D24/D26 behavior. Generator
and multi-clause projection with a positional discard remain held in
this increment. So do defaults, rest, a second typed discard, typed
object-property discards and wider iterator geometry. Keep existing
strict/opaque/unproved and overlapping scope eligibility. Make the
eligibility change explicit at the ordinary call sites, leaving all
other callers of the reusable mechanism on their current admission
rules.

## Evidence and implementation

The pinned baseline is in `target/s10-typed-iterator-discard-baseline/`.
The instrumented ordinary Source has a typed discard followed by a
bare elision, a selected object and a scalar tail. At `d7ab04f4`,
native checks the discard but reaches the body with a wrongly typed
selected parent. Public and browser reject a valid selected parent by
guarding an unrelated outer value. A bad discard with a bad parent
reports the existing discard guard after close. The typed discard
reads value1, and the bare elision skips value2. A throw from the
iterator result's value getter at the first position propagates without
calling its return method. Stripped native preserves the reads.

Reuse the same assignment target and private identity machinery for
the generated positional discard as for existing guarded ordinary
formals. Do not convert the typed occurrence to an elision, look up
the selected property again, or move a guard into the setter.
Avoid changes to grammar, binding resolution rules or public APIs.
Keep canonical and embedded helper bytes identical. Use the expanded
occurrence's private discard marker to distinguish it from an elision
and ordinary named bindings.

Cover actual ordinary named and anonymous checked/stripped compilers,
public and browser, actual native KJSON through public writer, cold
embedded Source, and the ordinary async path with its original
promise/rejection behavior. Check valid input, wrong parent,
wrong discard and parent, elision vs typed read, first-value getter
error, close error and exhaustion. Include a typed discard after the
selected object, and a nearby held signature. Retain a canonical
`make check`, six M6 populations, 20 parity comparisons, genuinely
cold actual transport and DD-37. Update denominators only for added
populations as observed.

Native owns Rust emitter and contract checks. Public owns canonical
and mirrored JS helpers, the shared text fixture
`test/fixtures/ordinary-typed-iterator-discard.lykn`, and focused
public tests. Coordinate fixture observations and expected outputs
before modifying Rust transport assertions. Root stages the combined
commit. Follow AGENTS.md, Lykn and language-specific coding guidance.
Use Lykn for helper, orchestration and evidence processing. Shell
handles direct calls and file lifecycle. Preserve exact original
failures and receipts under ignored `target/`.
