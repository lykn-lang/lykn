# S10 nested typed selector design intake

TB-02 remains open. The reviewed baseline is published release
`7a5db687`. The [baseline replay](nested-projection-baseline.tar.gz)
includes the source, compiled JavaScript, command receipts, effects
and independent ordering witness. Its SHA-256 is
`89e3aee659edff955732d58a4069d801a3e339d42cc3daf17ae220229fe6e20c`.

## What the current emitters do

An object parameter's `(alias :object contact (object :any name))`
selects property `contact`. It introduces `name` as a binding. The
selector spelling `contact` is data. An outer binding of that spelling
does not name the selected value. S08 and S09 retain annotation and
binding facts, but neither supplies a runtime local for this selection.

Native `crates/lykn-lang/src/emitter/forms.rs::prepare_param` emits the
nested binding pattern plus child checks and omits the parent check.
Public `packages/lang/surface-helpers.js::prepareTypedParam` emits the
nested binding pattern, then checks the selector spelling as a value.
The emitted JavaScript has a property selection and nested leaf bindings
without a capture of the parent. Merely adding a type guard to the
native branch would reproduce the same public error.

In actual Source, a getter returns a valid child while an outer variable
with the selector spelling is numeric. Native prints `Ada` and logs one
getter and the body. Public reads the same getter once and raises
`TypeError` before the body because it checks the outer number. A
second input supplies a string child to a `:number` selector while
that same outer variable is numeric. Both backends reach the body
instead of rejecting the selected string.

The paired native and public traces confirm that a later parameter
default reads the already initialized nested leaf, and generator
destructuring and defaults run during the call before first `next()`.
The independent native array witness records `next:1`, `next:2`,
`iterator-close`, then `array-body`. A direct positional `alias` in
an array pattern is admitted by the frontend, but the native writer
emits invalid JavaScript and the public writer rejects it. That
position has no established executable behavior in the tested routes.
An object selector nested inside a bare array pattern is a separate
supported shape and inherits the array iterator boundary.

## Required lowering boundary

Make the projected value available privately at the initialization
occurrence that also feeds the nested binding. Keep the selector key,
the projected value, the child binding pattern and any later guard
disposition distinct. Reuse existing compiler-private name allocation
and exact source binding roles. S10 only needs to supply the projected
value to the existing guard vocabulary. S11 owns nominal owner/case
semantics and activation.

Keep parameter initialization and guard execution as distinct phases.
Parameter initialization preserves left-to-right getter, default and
iterator behavior and propagation of the actual thrown value. Guards
run at the callable's checked boundary, with the original relative
order of unaffected leaf guards and user effects. Stripped compilation
retains the necessary parameter work, so stripping a guard never
removes or repeats a getter, default or iterator operation. Keep actual
body effects at the existing callable entry. The proof must distinguish
generator call from first resume, and parameter defaults' lexical
environment from local declarations in a function body.

The current `PreparedParam` representation in native and its public
counterpart return a plain binding pattern and a list of checks. That
pair has no way to expose a nested parent value and descend through
its original parameter initialization in the same step. Duplicating
a selector in the pattern adds a getter read. Moving the nested
pattern into the body delays getter and default effects, changes
access to earlier leaves, and fails the generator timing witness.
Reconstructing a parent from leaves or treating array patterns as
numeric property reads loses identity or iterator semantics. A
body-prologue patch is therefore held.

## First contained implementation

Native `emit_func_multi` and public `buildMultiClauseFunc` already
destructure the chosen clause's arguments in ordered declarations in
the clause body. A new paired witness confirms these exact routes:
the native result is three occurrences of `early` with one read of
each selected property, both defaults, and the user body. Public runs
the same initializers, then checks unrelated outer `c` and fails.
There is no change of phase needed in this callable family.

Start with an object parameter whose paths to the annotated nested
selectors are all object patterns. After dispatch, evaluate its
argument once. Bind properties in their existing lexical order
using the existing one-property kernel object patterns. Capture a
selected nested value in a fresh private binding with the actual key
as data. Reuse the normal nested pattern on that captured value, or
continue ordered object projection where another typed selector
requires capture. Reuse existing default/binding and guard helpers
for leaves and preserve the unmodified parameter lowering for
unaffected shapes. An array subtree with no typed selector inside
can use its existing intact pattern. Leave any path that needs to
capture a typed selector across an array iterator boundary on its
existing path for the later assignment.

Keep one selected property read, earlier leaves visible to later
defaults, the same scope and abrupt completions, and the original
post-initialization guard phase. Native stripping removes assertions
and still runs all original initialization exactly once. Check a
wrong selected value, an outer name equal to the selector, thrown
getters, and the exact effect trace. Preserve clause choice, no-match
and the other ordinary clauses.

## Remaining callable initialization

Single-clause functions, anonymous callables, generators, and typed
selectors reached through array iteration need a parameter
initialization design that works within their actual evaluation
phase. Require a replayable lowering proof for an ordinary callable
whose later formal default uses an earlier nested leaf, a generator
with call-time effects before first resume, and a custom iterable
that closes on normal partial consumption and nested abrupt
completion. Record the disposition of any observable signature or
reflection effect before choosing a lowering that changes it.

TB-02 covers both the contained implementation and the retained
callable and array cases. It stays open until the remaining behavior
is implemented and independently verified. Original LC-04/05
obligations carry forward, as do the distinct TB-03 and S11
assignments and the existing direct array-alias admission boundary.
