# S10 delivery 25, bounded iterator projection in ordinary callables

Continue TB-02 from accepted release
`42149063bcab0c6bddfc4a9c965106cf40f5a088` on
`codex/adt-typed-boundaries-18` in `.worktrees/contract-predicate-lowering`.
Duncan authorized this bounded increment in Autonomous Mode.
Luna 6 High implements the native and public paths. Sol 6.1 High
independently reviews the exact combined commit. Root owns remote
operations. Reuse the [accepted D24 setter and geometry](artifacts/generator-iterator-projection-delivery.md)
and the [ordinary callable staging](artifacts/ordinary-callable-delivery.md).

## Scope and observable behavior

Cover single-clause named `func` and anonymous `fn`, including their
existing async forms, within the same exact D24 geometry. One array
formal crosses a single iterator and has one nested object element
with one non-`:any` typed property selecting a nonempty flat
ordinary named-leaf object. Fixed named scalar elements, bare array
elisions and ordinary named scalar sibling formals are allowed.
Keep default/rest, typed discards, computed keys, direct positional
aliases, extra nested projections or arrays, and overlapping
formal/body declarations on their existing paths for this new lane.
Keep strict directives, opaque/eval and unproved roles, and duplicate
emitted parameter keys under the existing bounded safety rules.
Preserve ordinary multi-clause dispatch and the accepted generator
route. Async in this brief means an ordinary async callable
destructuring a synchronous iterable, with original promise behavior.

Use the exact producing getter value for the later guard. The engine
advances and closes the real iterator. The setter reads the selected
leaves before the sibling advance. Keep getter failures, close
failures and their original identities; a getter error remains the
throw when closing also throws. For synchronous calls the wrong
selected-parent guard throws after iterator setup/close and before
precondition and body effects. For async calls both synchronous
setup failure and the typed guard become rejections through the
original async callable. Preserve valid async return/await ordering,
receiver, arguments, arity, constructibility and constructor behavior
where applicable. The native stripped comparator uses its original
formal pattern and only strips boundary instrumentation.

[ECMAScript array assignment](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-destructuring-assignment)
and [async body evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-functions-and-classes.html#sec-async-functions-abstract-operations)
explain the engine mechanisms reused here. The exact published
baseline and actual Source probes are under
`target/s10-ordinary-iterator-projection-baseline/`. A correct
selected parent produces named result `[7,6,"receiver",1]` with
close, then precondition, then body. A wrong parent currently reaches
the native body. Public/browser guard an unrelated outer binding and
therefore reject the valid case. The probe catches each mode so the
getter/close identities, constructor and both async callable kinds
remain observable. Native stripped preserves behavior and omits
the checked precondition effect.

## Implementation route

Factor the existing bounded iterator recognizer and setup into shared
callable projection logic. Native should invoke that same preparation
from the existing `stage_ordinary_callable` for the admitted array,
using the existing raw arity, body wrapper/block, guard and contract
routes. Keep `ordinary_projection_eligible` as the object-only gate
used by its existing callers. At `emit_func_single` and
`emit_fn_expr`, route to this same ordinary stage with either the
old eligibility or the new shape. Retain the existing mode and
assertion-strip gates. Keep a generated private capture declaration
and original receiver, arguments and lexical body semantics. Reuse
the actual binding planner to hold same-name body overlaps, emitted
collisions, opaque scopes and strict directives. Avoid a change to
ordinary async hoist semantics or native multi-clause preparation.

Public should call the exact same expanded-node iterator recognizer
and setter-builder from generator and ordinary staging. Preserve
the original selector key node and its selector-guard identity.
Apply the already proven overlap/opaque and emitted-parameter-key
gate to the ordinary new lane, keeping existing ordinary object
projection eligibility and staging intact. The existing ordinary
setup already assigns within the original function or arrow and
the existing body block or lexical arrow consumes the guards
and contracts. The generator-only computed-rest trigger and frame
belong to the existing generator route. Keep the canonical and
embedded helper bytes identical. Use original array destructuring
assignment and copied selected value with no second iterator,
manual driving, extra async wrapper, or getter reread.

## Verification and ownership

Exercise the shared instrumented fixture in named, anonymous,
constructor and async cases. Compare the exact setup sequence and
pre/body or promise effects for valid input, wrong selected parent,
exhaustion, elision, throwing getter, throwing close and simultaneous
throws. Include a nearby held ordinary signature with a default
or other unadmitted shape. Test the ordinary fragment entry and
preserve the generator matrix. Reuse existing contract transport
and public test gates and keep their exact materialized test-count
expectations truthful if they change. Run actual checked/stripped
native, public/browser, native-kernel/public writer, genuinely
empty-cache transport, canonical `make check`, six M6 populations
and 20 parity comparisons, and DD-37.

Native owns Rust emitter, any required name-plan sharing, and native
contract checks. Public owns JS helper, exact mirror, existing
public tests and the shared Source fixture(s). Coordinate fixture
names and exact expected outputs. Root stages the combined commit
and supplies it to independent CDC.

Read AGENTS.md, `skills/lykn/SKILL.md` and the relevant compiler
and callable guidance. Apply Rust, JavaScript/Deno and testing
guidance to changed paths. Use Lykn for all helper, script,
orchestration, validator, JSON, command-construction and
evidence-processing logic. Do not use Python, Ruby, Fennel,
handwritten JavaScript/Node or a substitute scripting language.
Shell handles direct invocations and file lifecycle. No Python
execution is authorized. Preserve original failures and precise
receipts under ignored `target/` and return source/runtime leases.
