# Native binding-plan activation design

Working design for the next S07 assignment. The initial core remains inside
test builds until the writer roles, protected-root rules and native delivery
paths below are ready together. Independent Sol source inspection at a170
found these dependencies before activation.

## Phase ownership

Resolve ordinary lexical occurrences against exact spelling during native
runtime planning. Preserve the expansion/classification choice of which
heads are forms. Use physical JavaScript name identity for allocation and
the eventual raw kernel writer. Neither source spans nor text equality
between occurrences defines a binding.

The complete canonical emitter owns the plan. After ordinary emitter
lowering and completion-marker finalization, apply the plan to the owned
kernel before host invocation/reference materialization. Keep private
atom metadata and source spans through renames. Module aliases or property
shorthand expansion can shift nodes after name collection. Perform that
rewrite before collecting host request addresses. Host machinery must
select its strategy using the actual rewritten physical module names.
Known generated helper bindings may reuse the same allocation logic after
early native occupancy has kept their names distinct. Preserve marker
authority exactly through normal lowering.

The classifier's existing pre-strip protected-host inspection covers
contracts that later disappear and callers that classify without emitting.
Make native canonical local-root lookup exact on raw binding names, and
normalize/decode a root only after local lookup fails. Maintain actual typed
and raw role projections, checked/discard policy and old dynamic/unknown
boundaries. Separate scope-name identity from finite path classification
and from module support selection. Validate the finalized emitted kernel
using physical roots as an independent check. For direct kernel codegen,
retain the literal entry and its physical validation. Account for parsed
`.lyk` at the native classifier and complete-unit writer rather than inferring
its behavior from the raw Rust codegen API. The classifier's actual effect
on `lykn check` and on the JS-backed test compilation path must be checked.

Use two independently selected concepts in the validation walker. The
syntactic dialect controls whether `=` is a write or equality and whether a
kernel-only operator is active. The root-name mode controls how scopes and
written paths identify variables. Both native source extensions need exact
lookup in classified input. The raw and completed kernel validators need
the same physical comparison as the actual JS writer. Extending structural
recognition to `kernel:function`, escaped loop forms and wrappers must not
propagate an operator escape to unrelated children. Retain the existing
`kernel_escape_changes_only_its_own_operator_dialect` test. The JS-backed
`lykn test` command's classifier preflight and runtime are distinct consumers.
Keep that command on the matching public policy until S08 if needed to avoid
a mixed-policy rejection. Diagnose real Source writes before stripping
assertions. Fixed string keys use their actual bytes.

Native CLI `classifier_options_for` uses strictness to distinguish
`.lykn` and `.lyk`, and sets `kernel_only: false` for both.
The JS-backed `lykn test` preflight separately selects strict or kernel-only
classification, then calls the JS compiler. If preserving compatibility
requires separating its preflight from native exact host checking, use
the existing per-expression strict/kernel-only admission functions and
keep the JS compiler's unit host policy in charge of the subsequent
output. Verify the actual test command's malformed-form and protected-write
diagnostics before selecting that route. Keep syntax admission and the
visible compile/check errors consistent within each consumed backend.

## Writer roles

The live `codegen/emit.rs` determines cardinality and dispatch. This
supplements the historical draft's writer table.

- `const`, `let` and `var` consume the binding and at most one initializer.
  Collect lexical declarations for their whole region. Hoist var to the
  enclosing callable/module. Coupled parameter/var and catch/var spellings
  must retain the JavaScript writer's initialization and shadowing behavior.
- Pattern context comes from the consumer. Object and array binding roles
  visit raw structural alias/default/rest/spread markers, object shorthand
  and actual default expressions. An array-pattern underscore is a hole.
  An object pattern and legacy catch-expression path require their actual
  admitted roles. An assignment pattern resolves existing uses and does
  not introduce declarations. A renamed shorthand keeps its original
  normalized key. In an object expression, emit an own computed string key
  for a renamed shorthand that would otherwise become a prototype setter.
- The loop writer consumes three positional header clauses for `for`,
  inspecting bare declarations as structural syntax, then one body block.
  For-in/of/await-of introduces a const binding visible in the iterable
  with TDZ and separate per-iteration runtime instances. Preserve the
  wrapped-binder error. Switch has one shared case scope. Try uses the last
  catch and finally only. The catcher has its own parameter scope and
  actual brace body. Preserve body var hoisting and existing allowed forms.
- Named functions in declarations use their enclosing binding. Expressions
  can have a private self binding. Async consumes its selected first
  callable payload with raw structural dispatch. Class declaration and
  self name keep coupled emitted spelling. Class extends consumes the first
  base only. Member names are data. Visit method/getter/setter/constructor
  parameters and bodies, static/async wrapper payloads and field values.
- Label positions form a separate namespace. Resolve break/continue against
  exact enclosing labels and end visibility at callable boundaries.
  Allocated names must preserve a differing normalized label in a nested
  label region. Value uses of the same spelling follow value lookup.
- Import remote and default data stay fixed. Turn renamed named-import
  shorthand into an explicit import alias. Export target locals follow
  lookup, public names stay on their existing normalized ABI, and reexports
  keep remote/API roles. Direct named-default declaration remains a module
  declaration, including supported async/generator wrappers. If a renamed
  inline export needs separation, emit the declaration at its original
  evaluation position and add a live export alias. In-place sequence edits
  occur after the planner's path reads. DTS consumes original declarations
  and must keep matching stable exported names.
- A real value callee is a use. Forms, operator tokens, ignored trailing
  operands, static data keys, regex text/flags, template literals and ICU
  keyword keys never add value declarations. ICU value operands remain
  expressions. A Cons emits a comment and contributes no lookup scope.
  Leaf literals such as `this` and `super` retain writer behavior.

## Spelling and transport

Use the writer's actual normalization then static escape decoding for
physical collisions. Preserve exact raw lookup for escaped and unescaped
Source spellings. Keep existing DD-49 analysis diagnostics and exact
duplicate checks. Preserve preferred local spelling where safe against
other lexical groups and actual foreign references. Treat noncolliding
preferred names and already selected results as reserved while searching
for the fallback suffix. Keep source property and API spelling out of this
allocation even where it shares a token with the local.

All lexical definitions and bound references in a complete emitted unit
must use the same safe plain-kernel spelling if a resolved call head would
otherwise redispatch when JSON drops its tag. Choose and test a mapped
alias such as `array!` where it emits the same physical name, or a normal
fresh suffix where a same-physical alias is unsafe. Reserve positional
literal names as well. A foreign expression call whose emitted head would
redispatch still needs a plain-kernel transport spelling that preserves its
actual foreign target. Keep private metadata out of public JSON.

The reader's `undefined` atom can denote a valid lexical binding or a
free identifier. Native lowering also explicitly constructs semantic
undefined values in `emitter/forms.rs` for completion, null/async
fallthrough, missing argument defaults and other compiler paths. Keep
those compiler-owned values out of exact Source lookup. A private marker
or an existing literal representation can carry that distinction until
the planner can choose a capture-free serialized expression such as
`(void 0)`. Retain ordinary `undefined` spelling when it has no physical
shadowing if feasible. A positive fixture should give a Source parameter
the exact name and exercise the compiler's own undefined fallback in
the same scope. Scope the source-construction census to generated
semantic values and preserve explicit user-supplied nodes.

For ordinary member chains, visit the object root and preserve property
suffixes. For structured `get`, dot receiver/arguments and computed keys,
use the existing explicit value operand slots. A raw atom can carry an
embedded computed reference, including a reconstructed keyword method
such as `:child[someName]`. Such a dot method does not have a value root
but its bracket reference is executable. Handle simple identifier and
member-chain bracket syntax as borrowed slices of the actual writer
spelling, retaining raw identifier spelling until lookup. A normalization
collision in these operands is required proof. Free raw operands retain
their contextual JavaScript emission. For example, an embedded `flag!`
can emit `flagBANG` while the standalone form emits `flag`. The colon-chain
and dot-method writers also normalize different segments. Use the correct
writer route when comparing or replacing substrings.

## Opaque JavaScript policy

The operator selected the focused ambiguity diagnostic on 2026-11-19.
Retain admitted opaque interop text and the physical bindings observable
through it where compatible with exact Source identity. If an exact-binding
repair has to change such a binding and the compiler cannot prove the effect
on the text, report a source-located compile diagnostic. Suggest structural
`get` and ordinary Lykn forms for executable member expressions. For
direct eval, suggest an explicit Lykn reference or removal of the
normalization collision. Keep the public raw kernel writer contract and the
existing nonconflicting live-eval fallback fixture.

Analyze each opaque occurrence in its actual region. Protect existing
physical visibility where possible before choosing optional suffixes.
Direct eval may observe any physically visible local. For atom fragments
whose references cannot be established, compare potential physical names
using the actual emitted spelling. Treat a recognized quoted bracket key
as data. A conservative potential match can motivate a diagnostic but
cannot authorize rewriting a substring. Report one precise conflict at
the affected expression before returning a completed kernel or writing
artifacts. The actual `box[someName|0]` witness can keep the parameter's
preferred name by renaming its outer binding. A required rename of
an observed name must yield the diagnostic. Preserve dynamic eval behavior
outside renaming conflicts, including the documented raw fallback.

Allocating a name to a spelling also used in a disjoint region need not force
a rename. Build interference for equal physical preferred names from the
scope chain of real bound/free reads. Same-region declarations interfere.
For an outer-bound occurrence, preserving its preferred name requires that
intervening, distinct bindings with the same preference move. A free read
forbids that physical candidate for any binding visible at that use. Pin
old physically visible names read by opaque occurrences before assigning
ordinary preferences. A pin that conflicts with a required constraint
gets the source diagnostic. Use globally reserved fresh suffixes for actual
moves, including all otherwise available preferred names. The core's
conservative whole-unit spelling groups are a checkpoint, and their
allocation policy must expand to account for this before activation.

An opaque-rename discriminator uses `(bind box (array 41 7))` and a
string-keyed global `someName`. In a callable with parameter `some-name`,
read a free `someName` and `box[someName|0]`. The free lexical occurrence
needs the original foreign name. The old physical bracket scope reads the
parameter, so keeping that parameter name would capture the ordinary free
reference. This requires a diagnostic pointing at the opaque reference.
The corresponding explicit `get` using the exact parameter should compile.
Also run a quoted bracket key using the same text and a direct eval
without a physical name conflict. Both must retain behavior.

## Discriminating product coverage

Besides the four baseline files, exercise actual TDZ, same-exact default
references, split callable environments, nested differently spelled labels,
next-iteration capture, shared switch case scope, selected catch/finally,
destructured shorthand and own `__proto__`, export aliases and their live
updates, and package/DTS correspondence. Use a real kernel JSON consumer
and test a form-spelled bound callable without relying on compiler tags
surviving serialization. Use S10 keyword bare/call when proving computed
member roles and preserve argument/receiver order.

For protected hosts, match the existing `Reflect!` parameter local-write
fixture that yields 9. Test the same parameter with a different raw `Reflect`
root, which is a global protected write. Mirror it with a `Reflect` binder
and a `Reflect!` free occurrence. Include an escaped root and actual compiler
generated host reads next to a genuinely bound protected-root spelling.
Test both visible body and pre/post checks after applying strip mode. Prove
the actual failure class and no emitted artifact on a blocked compile.

Use these additional distinctions in the implementation tests.

| Role | A case that separates the intended behavior |
| --- | --- |
| Existing collision diagnostics | Two ordinary sibling Surface bindings with colliding normalization still get the DD-49 diagnostic. Exact duplicate syntax keeps its existing diagnostic where already rejected. Distinct escaped and unescaped raw parameter/outer names use exact lookup. |
| Callable defaults and var | A default resolves a parameter or enclosing value before the body var exists. A body var with the same exact spelling as a parameter retains parameter initialization in the actual JS body. A differently spelled var whose physical preferred name matches the parameter is a distinct binding. |
| Loops and switch | A for-of iterable referencing the exact loop binder sees TDZ, whereas a differently spelled exact outer reference remains usable. A case test can see the shared case lexical scope while the switch discriminant retains its outer scope. |
| Catch and class | A same-spelled catch parameter shadows within the selected handler. An exact outer reference with colliding normalization survives. A var beneath a method does not bind at module level. Class extends sees the actual self binding and consumes only the writer's first base. |
| Object key behavior | A shorthand uses the exact local but keeps its original JS key. If the key is `__proto__`, retain own-property semantics instead of selecting prototype setter syntax. A computed key evaluates its bound expression exactly once. |
| Stable interfaces | An imported remote name and its renamed local keep their separate spellings. An exported live variable retains its API name and observes subsequent writes. Inline declaration order matters. The generated TypeScript declarations and imported namespace agree. |
| Private boundaries | Keep raw writer's existing exact node/address protocols. Re-evaluate physical host shadowing after canonical rename. Run a protected runtime call with a live exact local named Reflect and the existing raw direct-eval fallback. |
| Dispatch and JSON | A native Source binding named like a kernel form stays callable in output consumed by the public kernel compiler. Include a real form of the same name in a scope where expansion selected that form. Both output routes must execute. |
| Escaped policy | An escaped callable/var introducer cannot make a nested name hide a module global write. A same-exact escaped local write stays legal. For write targets expressed with structured literal getters, compare actual static keys and retain the dynamic-key unknown disposition. |
