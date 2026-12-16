# S10 delivery 23, generator body redeclarations

Continue TB-02 from the independently reviewed discard checkpoint
`94d40c3b56e3e709efbc984a2408fb4149203307`, tree
`0727e1c1558e2f089a5e562e57881e32d2ee4df4`.
Source work goes on `codex/adt-typed-boundaries-16` in
`.worktrees/contract-predicate-lowering` after release promotion.
Duncan authorized this increment in Autonomous Mode. Luna 6 High
implements the disjoint compiler paths, and Sol 6.1 High independently
reviews the combined commit. Root owns publication and release operations.

## Language and mechanism

Admit the checked generator path for an exact scalar body var that
redeclares a projected formal, and a unique direct body function
that owns that name. Named and anonymous sync/async generators keep
their original call/resume machinery. Parameter defaults still run
at call time. When a formal expression creates a separate parameter
environment, a default closure can outlive it and mutate the binding
before first resume. The new body var must start with the value at
the end of parameter setup. Body writes then target the original
hoisted body binding. A direct function that wins the body binding
needs no formal copy. Preserve its declaration and its initialized
function value before guards and body statements.

[ECMAScript FunctionDeclarationInstantiation](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation)
and the [existing ordinary async hoist delivery](artifacts/async-body-hoist-delivery.md)
explain the ownership and precedence. Generators can keep original
body var/function declarations in place. The existing generated
parameter setup can carry a one-time copy to the body without moving
the declarations. No wrapper, delegation through another generator,
or extra promise is required.

The baseline and a mechanical kernel witness are saved under
`target/s10-generator-body-hoist-baseline/`. Both the original
generator and the mechanically staged generator yield
`[7,13,"receiver",1]` on first resume and `[19,17]` on second
resume after the escaped closure changes its captured parameter.
Their arity and generator prototype also match. A getter of the live
parameter at first resume would wrongly replace the initial body
value 7 with 13. The published native held route also accepts a wrong
selected parent; public and browser reject the valid parent by
reading an absent selected value. The repaired checked path must
validate the actual captured parent on first resume, before entering
user body effects. Stripped native preserves the original signature
and traces from the comparator.

## Recommended implementation

Use the already resolved callable ownership and actual declaration roles.
Change only eligibility for proven same-identity body overlaps.
A scalar body var with no initializer still receives its initial copy;
an initializer continues to execute at its original source position.
A sibling or nested lexical, catch, or nested callable binding is a
different owner. Keep direct body lexical clashes, emitted-spelling
collisions without exact identity, opaque/eval paths and unsupported
overlap sites on the established route. Apply earlier typed iterator
and controlled-formal exclusions. This increment only admits those
scalar statement vars and unique direct body functions. Destructured,
header, duplicate, catch and other unresolved overlapping declaration
patterns can follow when proven. Unrelated body declarations should
continue through their existing routes.

For live setup, preserve parameter declarations and their default
closure semantics. After all earlier initializers and live rest
initialization, capture each covered body's seed once into private
storage, and expose that immutable value through an own frame slot.
At first entry assign the seed to the actual body var before existing
checks and source statements. Leave JavaScript to instantiate the
original var and direct function declarations. Body reads and writes
that belong to an admitted body name must stay on that body name
rather than be replaced by live-accessor expressions. Account for the
original shared parameter/var identity when the original formals have
no parameter expressions, including rest-only promoted to the live
route. Other parameter references keep exact live rewriting.
For non-live setup, the existing value frame already freezes the
value at call time. Restore a copied binding by assignment to the
hoisted body var, leave direct function winners unseeded, and keep
other restores as declarations. Guards that read a body-bound formal
must see the original body variable or winning function as on the
strip/baseline route. Selected-parent guards must see the selected
value even when the leaf is redeclared.

Native's NamePlan already records callable regions, parameter/body
copies, var positions and direct function declaration sites. Reuse its
facts and safety gates without borrowing the ordinary async body
declaration rewrite wholesale. Public should use its actual writer
projection, `isDeclarationPosition`, exact IDs, ownership regions
and emitted key collision checks. If reusing a helper would require
loosening the ordinary async plan, keep the new use local. Check that
live edits for a legacy shared binding exclude that ID's body uses
but keep any true non-overlap use. Preserve early-error syntax by
leaving original declaration nodes in the original generator body.

## Verification and ownership

Use the captured baseline to test a call-time copy after a default,
external mutation before and between advances, original var initializer
timing, a no-default same-name var, a var without initializer, a direct
body-function winner, and checked selected-parent rejection. Cover an
async generator and an early return/throw before first resume.
Include a previously held shadow/collision/iterator controls as
applicable and preserve the existing discard, rest, and default suite.
Verify shape and observable behavior through checked/stripped native,
public Source, browser, applicable fragment and actual cold
native-kernel/public-writer transport. Use the repository canonical
`make check`, M6 populations and delivered byte parity, and DD-37 gate.

Native owns Rust emitter/runtime name planning and its contract harness.
Public owns the public Source staging helper, byte-identical embedded
mirror, the public/browser/fragment harness, and the shared Source
fixtures. Coordinate exact fixture names and expected traces. Root
makes the integrated source commit on the task branch. Review is
independent and uses the exact clean commit.

Read AGENTS.md, source `skills/lykn/SKILL.md`, and
`docs/guides/06-functions-closures.md` under the assigned source
checkout. Apply installed Rust, JavaScript/Deno and testing guidance
on the changed paths and behavior. Use Lykn for all helper, script,
orchestration, validator, JSON, command-construction and evidence logic.
Do not use Python, Ruby, Fennel, handwritten JavaScript/Node, or another
replacement language for that work. Shell is for direct invocation
and filesystem lifecycle. No Python execution is permitted in this
assignment. Preserve all original attempts and failures under ignored
`target/`; use only the existing case gates and scoped receipts.
