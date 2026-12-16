# S10 delivery 24, typed generator projection through one iterator

Continue TB-02 from accepted release
`b131ac88647178a1eb3dbc6f34e44771d984dbd0` on
`codex/adt-typed-boundaries-17` in `.worktrees/contract-predicate-lowering`.
Duncan authorized this bounded increment in Autonomous Mode. Luna 6
High implements the disjoint native and public paths. Sol 6.1 High
independently reviews the exact combined commit. Root owns remote
operations. The [D16 native iterator primitive](artifacts/evidence-phase-checkpoint.md)
and [nested projection contract](artifacts/nested-projection-design.md)
establish the boundary. The D24 mechanism and actual baseline Sources
and outputs are under `target/s10-iterator-projection-baseline/`.

## Admission and binding contract

Admit a checked Source generator signature with one top-level array
parameter crossing a single iterator. The array has exactly one
nested object element, with one non-`:any` annotated object-property
alias selecting a flat object pattern. That pattern contains ordinary
named typed leaves. The array can also have fixed named scalar elements
and bare `_` elisions. Any other formal in this bounded signature is
an ordinary named scalar. The new route covers no defaults, rest,
typed discards, executable keys, direct positional array aliases,
extra nested projections, or formal/body redeclarations. Existing
eligible paths continue handling their established signatures. Keep
the existing source validity, emitted-key collisions, strict/opaque,
default control and body-ownership holds. Accept other generator
forms on the same code path only with a concrete composed witness.
No ordinary or async-function projection widening in this delivery.
Native assertion stripping uses the original unmodified binding pattern.

Actual engine destructuring must keep the original iterator, real
advance and value-read order, elisions, normal partial close, exhausted
completion, and close on nested getter/destructuring failure. Keep
the original error identity when both nested selection and close throw.
Leaf and selected-parent guards stay at first resume, in the
existing relative guard order, before user body work. Calling a generator
with the wrong parent still returns its iterator if setup succeeds.
Returning that generator before its first advance bypasses guards and
body while retaining call-time iterator effects. Preserve arity,
receiver, arguments and actual generator/iterator prototype.

## Proven mechanism and implementation

The native baseline leaf getter runs between `next:2` and `next:3`
and the wrong parent can reach the body. The public and browser
baselines have the same setup but their guard reads an unrelated outer
binding with the selector spelling. A valid selected object therefore
fails their guard. These must converge on the collected selected object.

Use the established no-default generator setup that runs in a computed
`length` key of the synthetic rest pattern. Inside that setup, declare
locals for the scalar/leaf values and private selected-parent capture.
Use a compiler-owned object/class setter as the assignment target of
the actual original property in the original object element of an
array destructuring assignment. A static setter of a fresh class
expression is proven by D24. The setter saves its incoming selected
value and destructures the original flat leaf pattern into setup
locals immediately. The value that flows to the leaves is the same
object later read by the parent guard. Keep the already prepared
selector property key (including identifier encoding) as data and
preserve the original placement of scalars and elisions. Keep the
array assignment itself in setup. Return the original scalar and
leaf locals with the private capture through the existing no-default
value frame so the original generator body restores them before guards.

No user parameter defaults are admitted on this path. Setup locals
are inaccessible to user callbacks during iteration; no source
closure can observe an artificially early binding initialization.
Use the existing complete-unit name allocator and exact binding roles
for compiler temporaries. The setter's written target is an owned
member expression, not an identifier spelled with an interop suffix.
Leave iterator advancement and closing to the engine, including the
original abrupt-completion precedence. Avoid another iterable layer,
manual stepping, multiple source getter reads, or moving leaf work to
first resume. Avoid a new intrinsic, API, or dependency.

Native can recognize this subset from `ParamShape`, use existing
`prepare_param` for flat leaves and ordinary scalars, and use
`emit_type_check_value` for the captured parent. Reuse existing
no-default staging and frame/restore construction; leave ordinary
`ordinary_projection_eligible` behavior unchanged. Ensure the frame
includes setup-declared leaf/scalar locals and the private capture.
Public recognizes the same subset from the prepared Source kernel
pattern including existing `ordinarySelectorMark` identity, replaces
guard operands via the existing capture map, and uses the exact
mirror. Preserve binder roles in generated patterns and mark
compiler-owned declarations/assignment as required by the existing
public Source path. Test actual native kernel JSON through the
public writer as well as both Source compilers.

The [ECMAScript array assignment rules](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-destructuring-assignment)
and [IteratorClose](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-iteratorclose)
describe the native behavior reused by the setter. Actual paired
mechanical native and kernel-writer executions match the stripped
setup and abrupt controls, with the intended wrong-parent first-resume
TypeError.

## Verification, ownership, and tool constraints

Exercise a custom iterator whose elided result's value getter would
throw if read, an object and leaf getter, remaining scalar element,
partial close and exhaustion, and first-resume guard and cancellation.
Check selected/leaf access before sibling advance, one read/close,
throwing nested getter versus throwing close separately and together,
original error identities, and a no-guard stripped comparator.
Keep an actual nearby unsupported iterator signature on the legacy
route and existing earlier generator suites intact. The old
`throughIterator` fixture is within this increment; update its
staged expectation, keeping a genuine held control with a default,
second nested projection or another out-of-scope shape. Maintain
canonical count checks when reusing the existing public tests.
Use native checked and stripped Source, public/browser, applicable
fragment, actual native kernel JSON/public writer, genuinely cold
cache, current canonical make check with six M6 populations and 20
comparisons, and the DD-37 browser size gate.

Native owns `crates/lykn-lang/src/emitter/forms.rs` and native
contract tests. Public owns `packages/lang/surface-helpers.js`,
the exact embedded mirror, the existing public/browser/fragment
test, and shared iterator Source fixtures. Coordinate fixture names
and outcomes before testing. Root stages the combined commit.

Read AGENTS.md, repository `skills/lykn/SKILL.md`, and the generator
sections in `docs/guides/06-functions-closures.md`. Apply installed
Rust, JavaScript/Deno and testing guidance to changed paths. Use
Lykn for all helper, script, orchestration, validator, JSON,
command-construction and evidence-processing logic. Do not use
Python, Ruby, Fennel, handwritten JavaScript/Node, or a substitute
scripting language for that work. Shell handles direct commands and
filesystem operations. No Python execution is authorized. Preserve
original failures and precise receipts under ignored `target/`;
return source and runtime leases before publication.
