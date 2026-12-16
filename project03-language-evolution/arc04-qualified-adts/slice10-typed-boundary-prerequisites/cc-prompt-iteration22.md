# S10 delivery 22, generator discard staging

Continue TB-02 from published release
`3243dd68cc74b948f7c1da0a285377236ad87116` on
`codex/adt-typed-boundaries-15` in
`.worktrees/contract-predicate-lowering`. Duncan selected Autonomous
Mode with Luna 6 High implementation and Sol 6.1 High independent
review. The implementation lanes share Source fixtures and one
combined validation pin. The next release promotion requires its own
authorization.

Use the [live default delivery](artifacts/generator-live-defaults-delivery.md)
and the [generator rest delivery](artifacts/generator-rest-delivery.md)
as the baseline. This delivery admits discard roles in otherwise
eligible checked generator signatures. Retain call-time setup, original
generator identity, and first-resume guards. A Source `_` binding
introduces no visible name. A scalar or object discard still evaluates
its default or object property in source order. A bare array skip uses
an iterator elision. A typed array discard consumes the element value
for its guard. A discarded typed rest guards the original collected
values using the same first-resume mechanism as named rest.

## Observations and implementation contract

In the D21 checked native baseline, the discard-default and typed rest
guards run, yet a string used where the selected parent is annotated
`:object` reaches the body. The original call trace is scalar default,
property getter, property default, then selected-parent getter.
Retain setup effects and reject the selected-parent mismatch on first
resume. Give private discarded values used by guards distinct storage,
including when several `_` slots occur in one form. Earlier default
closures and the body must resolve an outer `_` or distinct `_value`
exactly as before. Generated slots are based on compiler identities
and occurrences. Private value carriers have no source binding.
Public and browser Source reproduce the complementary failure. Their
held signature checks an absent property value for all three staged
cases, including the valid object and valid tail. The accepted
checked paths must distinguish valid input, wrong selected parent,
and wrong discarded rest element using the actual initialized values.

The published native baseline also emits a nameless declaration for a
no-default object projection that contains `(array _ :number _ :any item)`.
The checked module fails to parse at `let  = raw_arg__gensym1[1]`.
The stripped module proves the iterator oracle. It advances at all
three positions, reads `value` at positions 2 and 3, and closes the
iterator once at call time. The checked repair should produce that
same setup trace, yield for a valid second value and throw a TypeError
on first resume for an invalid second value. The baseline Sources
and exact results are under `target/s10-generator-discard-baseline/`.

Native's `prepare_typed_param` allocates distinct completion IDs for
discard storage and references. Reuse the prepared declaration when
preparing its guard, including simple defaults and the trailing rest.
Project object fields through `prepare_multi_clause_param` and
`project_object_fields`. Admit discard-containing patterns into the
existing live setup; keep normal parameters in the lexical write/read
plan. At the stage boundary, identify private bindings in initializer
patterns by their existing completion IDs and keep only the ones a
generated guard reads. The same identity can be captured using the
existing read-only selector mechanism and restored on entry to the
original generator body. Binding occurrence walks can distinguish the
target from property keys, default expressions, loop-local elements
and array elisions. Preserve the existing private name finalizer and
argument snapshot. Continue applying the duplicate named-binding and
ordinary generator safety gates.

Public `prepareTypedParam` marks each discard using
`ordinaryDiscardMarks`, and the unit/fragment expander finalizes the
private atoms before invoking `stageOrdinaryFormals`. Keep using the
prepared AST and the writer's actual binding IDs. Admit eligible
discard patterns to the live generator path. Use the finalized
declaration's compiler mark/identity alongside its exact writer
occurrences to carry a private value into a generated guard, with
read-only access and no capture for unused discard storage. An object
key written as `_` is data; an array elision is an iterator role.
Retain the embedded mirror exactly. Keep ownership probes, opaque
interop and type-check host captures on their established paths.
Report any simpler mechanism if its observed contract is equivalent.

Keep typed selector traversal through an iterator, own body
redeclarations, direct eval, opaque roles, and other existing
eligibility holds. Stripped native output must take the original
signature path. No API, dependency, workflow or Book change is needed
for this increment.

## Discriminating tests and ownership

Exercise ordinary and defaulted scalar discards, repeated object
discards and getter/default order, typed rest discard (including
earlier mutation of exposed `arguments`), intact array elision beside
typed array discard with an observable iterator, and an abrupt setup
or return-before-resume control. Compare checked single-read guards and
stripped behavior. Include anonymous async or named async rejection
through the async resume path, plus an existing fragment route. Verify
the wrong selected parent fails on resume even when every selected
leaf is discarded. Existing `emptySlots` and `heldDiscardRest` tests
are prior held cases to retarget to staging. Preserve genuine holds
and tests for other accepted generator signatures.

Native owns `crates/lykn-lang/src/emitter/forms.rs` and the native
contract transport harness. Public owns the source/mirror
`packages/lang/surface-helpers.js`, the existing public/browser test
and shared `generator-discard-*.lykn` fixtures under the CLI test
fixtures. Coordinate fixture names and outcomes before checks.
Independent validation covers both compilers, public/browser and
fragment, checked and stripped native, actual isolated kernel-writer
transport, cold M6, canonical `make check`, and DD-37 size.

Use source worktree AGENTS.md, `skills/lykn/SKILL.md` and the generator
and formal conventions in `docs/guides/06-functions-closures.md`.
Rust and JavaScript/Deno guidance govern the compiler changes.
Use the existing test entry points for behavior-focused regressions.
Lykn is the language for evidence helpers and replay logic. Preserve
raw failures and exact results under ignored `target/`. Contributors
return their leases for the combined source commit. Root owns remote
operations.
