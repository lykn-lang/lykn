# S08 writer-origin projection revision

The independently held projection at `9797e177` tracks roles by separately
walking the input. Its 95-head census and focused suite pass, but actual
writer comparisons expose multiple distinct ownership and role errors.
The existing commit and both positive and negative evidence are retained.

## Use the writer's constructed tree for role evidence

The public compiler already builds ESTree before writing JavaScript. A
private projection can use the actual tree to observe what was consumed,
which runtime regions the writer created, and whether a slot is a binding,
value, property key or label. For example, the writer creates distinct
branches in one synthetic expression-if callable, keeps object operands in
their real expression positions, and removes unused operand tails. A
second walk of Lykn heads has been guessing those facts.

The projection still needs exact Lykn spelling and input occurrence paths.
Capture them when the writer produces the relevant leaves. Distinguish
emitted names and decoded physical keys from exact Source spelling.
Preserve two paths when the same input atom object occupies two occurrences.
An object shorthand can emit a key and a value from one input, and the
role follows the emitted slot. A compiler-generated identifier has no
ordinary Source binding authority. Keep it distinguishable from a supplied
ordinary leaf such as a real parameter reference named `undefined`.

Use private, per-call annotation or origin storage. Preserve existing
binding tags on owned input occurrences and the writer's actual normal
entry behavior. A separate opt-in projection must produce unchanged raw
AST and output once private origin evidence is omitted. The package manifest
publishes the `./compiler.js` subpath. Keep all inspection entrypoints in a
private module and verify the published namespace against S11. Public and
plain kernel data carry no new authority. Runtime output starts only after the
subsequent S08 gates.

The writer can rebuild its own AST while preserving behavior. In particular,
`boxCurrentScopeReturns` uses `Object.entries` and constructs fresh objects
around asynchronous result paths. A private origin record must survive
these transformations for actual Source leaves, including leaves in the
synthetic async test/body and the `do` tail. Prove that directly.
Special host/completion provenance remains distinct and will need its own
activation checks. Do not run or consume outstanding private invocation
requests during a projection trial.

## Region resolution and allocation after projection

The [writer owner controls](artifacts/root/writer-owner-controls.tar.gz)
exercise actual raw modules at `5d3f0de1`. The writer produces a named
function expression and a named class expression through return slots,
even though the source handlers construct declaration-family ESTree nodes.
Both programs execute with their local self identity and print `true`.
The emitted parent slot determines their scope. The controlled parameter
default closure separately prints `[41,7]` after a body-var assignment.

Use the constructed regions to identify three facts independently. The
writer emits a declaration at a syntax site, JS resolves it in a runtime
owner, and JS grammar can impose a duplicate-name constraint with
declarations in other runtime owners. Examples include a block lexical
declaration with a var at that site and a parameter with a direct
function-body lexical declaration. Keep exact duplicate behavior. Split
the interacting physical spellings of distinct Lykn names.

Model default and body var environments separately. Same-exact parameter
and var names can need a common physical spelling while a closure in the
default still captures a different runtime binding than the body variable.
A simple catch binding has the specific var initializer behavior
reproduced in the independent replay. A catch body's lexical declarations
stay outside parameter default lookup. A class has an outer declaration
and an immutable internal self, including a closure created in its
heritage expression. Resolve each use in its actual environment before
coupling the emitted name across roles.

After resolving, allocate by the complete constraint set for each
physical group. Keep separate value and label spaces. A nested callable's
labels do not inherit an enclosing callable's label scope. Check candidate
names against the decoded keys of other selected names, preferred names,
and actual visible foreign occurrences. Avoid unnecessary new renames
when an already selected spelling removes the interference. Generate
a valid raw spelling whose projection stays the chosen safe name.

## Revised checkpoints

1. Prove the private writer origin and constructed region projection across
   the previously mismatched scope families. Preserve ordinary writer
   output and provide source-position atoms for both binding and use
   occurrences, including deliberate data pairs and ignored operands.
   Start with the shortest actual before/after differential.
2. Consume those facts for the complete exact scope, coupling and
   allocation core. Apply all independent hold cases. Retire redundant
   syntax inference as its accepted replacement lands. Revalidate the
   S11 catch writer and all prior S08 direct controls.
3. Complete serializable rewrite, protected and opaque-role handling,
   private host/completion integration and public activation under the
   existing S08 ledger. Measure the final compiled and browser behavior.

The first correction addresses the feasibility of the origin projection.
An experimental pass does not accept the held resolver. Keep all final
PI rows open through the replacement and complete delivery.
