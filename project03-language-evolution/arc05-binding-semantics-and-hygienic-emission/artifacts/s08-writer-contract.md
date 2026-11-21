# S08 public writer roles and binding implementation

2026-11-20. This design accompanies the [S08 consumer baseline](s08-readiness.md).
Recheck changed call sites at the accepted S11 pin before assignment. The
comparison below used public package bytes from the cold materialization of
`698a6ecea1319e94df70a8cf22434384bf113992` and the matching native CLI.
The [role probes](s08-writer-probes.tar.gz) retain Source, public results and
native command statuses.
The independent [writer probes](s08-writer-cdc-probes.tar.gz) retain five
additional raw controls and the emitted module for each.

## Additional observed boundaries

| Probe | Public at the opening pin | Native at the opening pin |
| --- | --- | --- |
| Free `someName` and parameter `some-name` | `[1,1]` | `[41,1]` |
| Free `alpha` and parameter `\u0061lpha` | `[1,1]` | `[41,1]` |
| Protected `Reflect:apply` write beside local `Reflect!` | Compiles | Protected-slot diagnostic |
| Write and read through exact local `Reflect!` | `7` | `7` |
| `toString` as a real foreign call | astring generator error | `41` |
| Distinct nested labels with the same normalized name | JS duplicate-label syntax error | `done` |
| An outer exact read before a differently spelled inner declaration | JS TDZ error | `1` |
| Same-spelling control for that TDZ | JS TDZ error | JS TDZ error |
| Object shorthand and explicit key with free normalized value | `{"someName":1,"actual":1}` | `{"someName":1,"actual":41}` |
| Exported local and free normalized value | `1`, exports `someName` | `41`, exports `someName` |
| Parameter default reads outer exact spelling | `1` | `41` |
| Source parameter `undefined` and a compiler-generated empty result | `7`, `7` | `7`, `undefined` |

The protected-root probe defines `attempt` and leaves it uncalled. This
distinguishes compilation policy without touching a host property at runtime.
The label probe must exit both enclosing labels and bypass both intervening
logs. For the export, verify the exported name and live value by importing the
actual emitted module as well as checking its local stdout.

The dispatch failure comes from the ordinary object's inherited `toString`
in the public macro table. The internal writer dispatch predicate must select
only registered writer heads. A foreign prototype-named atom must take the
same call route as an ordinary foreign atom. Keep the existing escaped
dispatch behavior and check raw and Source callers. This concerns the very
dispatch boundary the planner needs to share. Early catch form selection
remains the separately recorded native and public behavior under S11.

## One lowering boundary

Use the existing Source expansion entrances in `expander-core.js`.
`expandWithMacroImports` first resolves form versus call, protects strict
top-level admission and finalizes compiler-private completion groups.
`expandExpr` owns its distinct fragment and receives only the existing
external expansion environment. Build a per-unit plan over the resulting
owned syntax. Apply it before `materializeExpandedHostCalls` and
`lowerHostReferences`, which must see final physical names for their host
support selection. Keep source binding tags as early role information.
An occurrence path and its owner define a runtime site even when several
positions share an atom object. Use a per-call plan with no module-global
resolver state. Preserve existing identity-bearing host/list objects and
their requests when rewriting descendants. Keep an ignored or unconsumed
writer slot out of the plan.

The fragment currently finalizes and lowers host references without calling
the whole-module invocation materializer. Preserve that boundary until actual
fragment requests prove a need to change it. The whole materializer's current
physical check only runs when there is a private invocation request. Run the
Source exact check for both activation paths even when there is no request.

Raw `compile` and raw `compileExpr` continue to consume the supplied kernel
spellings. The shared entry may correct a concrete writer bug such as
prototype lookup. The Source plan must serialize to ordinary kernel syntax
and plain compile must execute it after private data is dropped. An existing
binding-role field can continue to work in memory. Program correctness must
survive its removal. A JSON round trip preserves existing enumerable
`binding` fields, so also remove those fields in the plain-kernel control.
Named external bindings supplied to `expandExpr` give
exact expansion context and occupy fixed physical names. They carry no
cross-unit binding identity. Plan fragment-owned declarations against fixed
externals and report ambiguous opaque access under the same policy. The
supplied environment does not exempt a later raw compile from its own
physical host validation.

## Public writer inventory

Use `packages/lang/compiler.js` and its actual emitted nodes as the
authority. The early `bindingScopePlan` in `binding.js` continues serving
expansion. A shared writer-head selection predicate and local helpers
for position-sensitive subgrammars are preferred where they remove
duplication. Keep a tested, enumerated role inventory with deliberate
fallback for actual value calls. No generic traversal of every child
in a recognized special form.

| Writer family | Regions and executable roles |
| --- | --- |
| `makeVarDecl`, module sequences, `block` | Read one binding pattern and at most one initializer. Predeclare lexical declarations throughout their actual statement region. Collect nested `var` into the owning callable or module, with parameter and catch coupling where JS uses the same slot. |
| `function`, `function*`, `lambda`, `=>`, `async` and methods | Register the named declaration in the writer's enclosing region. Defaults can see parameters, the applicable self binding and enclosing names. Body-only lexical/var bindings do not leak into defaults. Track any parameter/body pair that JS requires to keep one physical name. Follow the actual async child and the generator's named/anonymous slots. A one-form arrow uses its expression writer path. The body and parameters use distinct lookup regions as required. |
| `if`, `do`, `compileIfBranch`, `buildIfIIFE` | Statement blocks preserve direct transfers and var ownership, including when an existing `BlockStatement` is reused. Expression `do` and an expression `if` with a statement arm can introduce an IIFE and change var ownership. The latter puts its test inside that function as well as the arms. Pure expression arms form a ternary. Follow the writer's actual position at each call site, including map callbacks that use the default statement behavior today. |
| `for`, `for-in`, `for-of`, `for-await-of`, `while`, `do-while`, `switch` | Treat C-style initializer/test/update as the actual writer operands. A lexical for-in/of binder has a TDZ in the iterable and distinct per-iteration semantics. Body braces can introduce further bindings. Switch cases share one lexical scope and the discriminant is evaluated outside it. Preserve binder wrapper validation. |
| `try`, catches and finally | A try, catch and finally each have the writer's brace body. Catch adds its parameter scope. Use accepted S11 roles for legacy arrays, pair values, object and spread branches, then genuine ordinary rest/default subtrees. Default initializers and computed keys are uses. Keep legacy/raw underscore behavior separate from Source discard lowering. |
| `compilePattern`, `compileParam`, `compileObjectPattern`, `compileArrayPattern` | Interpret ordinary patterns where the caller invokes them, keeping parameter scalars, holes, aliases, nested defaults and structural rest slots distinct. Assignment-pattern writes resolve existing identities. Object shorthand and default shorthands combine a data key and a local position. A changed local expands to an explicit alias. The object-literal prototype key needs a computed string when an alias would make it a setter. |
| Class declaration/expression, fields and methods | A named declaration keeps its outer and internal spelling coupled. The public `class-expr` writer is anonymous. Extend only the writer-consumed base. Public and private names and accessor keys are data. Field initializers and callable bodies/defaults are executable. |
| `label`, `break`, `continue` | Use a separate exact label namespace with callable boundaries and explicit control targets. Resolve equal-looking nested labels by spelling. A value with the same name follows value lookup independently. |
| `import`, `export`, `buildImportSpecifier`, `buildExportNames` | Handle default/local/named aliases through the consumed slots. Remote and exported names retain their normalized public spellings. Convert renamed shorthand to an explicit live alias. For inline exported declarations, separate declaration and live alias at the same sequence position if necessary. Named default declarations continue introducing a local. Re-exports retain remote and public roles. |
| `get`, `.`, atom roots, writes, calls and operators | Roots and computed keys/indices are uses where the writer emits them. Static dot/colon parts and literal keys are data. Dot accepts atom and string methods, with the string spelling already fixed. Real callees are value uses, including those whose untagged spelling resembles a special form. Follow actually emitted operands and ignored suffixes. Capture-free generated values stay distinct from Source references. |
| `template`, `tag`, regex, quote/cons and literals | Follow the writer's executable substitutions and tag receiver. Public `tag` validates the raw `template` marker and then invokes the ordinary writer on its operand. Preserve that selection and the marker. Preserve ICU keyword keys, text, flags and literals. Use the public writer's actual admission or error for a surviving Cons. |
| Private host calls and references | A private request is recognized by its existing identity. Its arguments are executable siblings even if the placeholder has no ordinary callee. Generated host or completion references never gain authority from text or a serialized property. |

Specifically verify the public `do` and empty results using their actual
entry points. A `return (do)` beside a binding named `undefined` produces
a compiler-owned value through the public writer, independent of an explicit
Source reference to that binding. Choose an ordinary serializable
`(void 0)` when necessary or a writer-generated equivalent. An empty
`do` inside a raw array element has separate position behavior in the
opening writer. The executed return fixture isolates the name defect.
The two independent async controls additionally isolate a boxed
fallthrough and a boxed empty return. Both can currently read a local
`undefined` parameter. They are separate from the ordinary empty do path.

## Resolution, allocation and rewrite

1. Enumerate actual regions and declaration occurrences before resolving
   uses. Record fixed-spelling foreign occurrences and exact labels.
   Keep declarations, data and control roles distinct even when they share
   a source node. The planner reports an unsupported admitted role with a
   minimal repro if it cannot establish the writer interpretation.
2. Resolve value uses by exact spelling along the runtime region chain.
   Use the writer's physical identifier key for interference, including
   static Unicode decoding. Coupled bindings that JS implements through a
   shared emitted spelling remain coupled. Build constraints when different
   declarations share a physical region or an intervening binding would
   capture a resolved or foreign use. Reserve supplied externals. Keep
   preferred spellings when safe, including unrelated disjoint regions.
   Choose a deterministic suffix against existing and selected physical
   keys and preserve candidate exact-name/dispatch invariants.
3. Make canonical host-root validation depend on exact lexical lookup and
   normalize root/member text only after that lookup. Preserve the finite
   protected-slot policy, including quoted key bytes and the distinction
   between write grammar and protected path grammar. A writer-physical
   validation pass still checks finalized ordinary kernel and raw callers.
   Host support selection uses finalized physical module names. Test
   actual module-level host helper and alias selection in each candidate.
4. For admitted raw member atom syntax, use only grammar the actual
   public writer can describe faithfully. Preserve fixed method/property
   segments, resolve simple identifiable bracket components when supported
   and diagnose an opaque observation of a changed visible binding.
   Direct eval has the analogous visibility rule. Suggest structural
   `get` or explicit Lykn references. The public reader has no serialized
   spans. Keep provenance private if needed for a useful location on
   original Source. Report honest contextual detail for macro-created or
   caller-supplied nodes without a known source location.
5. Rewrite local declaration, read and write occurrences together, then
   rewrite shorthand and export sequence shapes. For a selected plain
   kernel call whose tag is lost, use a raw alias preserving the emitted
   physical spelling where feasible and a safe local alternative otherwise.
   Check all defined heads, inherited property names, reserved literal
   names and operator overrides against the actual dispatcher. Materialization
   must see each request and retain its identity through the rewrite. Confirm
   the caller's ordinary AST, labels and data remain correct across
   repeated, failed and reentrant compilation.

## Review checkpoints

S08 should review its writer projection and scope/allocation core through
internal tests before activating it. The first implementation checkpoint
covers region owners, exact local and foreign uses, labels, coupled slots
and deterministic allocation. It must account for every writer family above
or document a named transport/activation dependency. The second checkpoint
covers serializable rewrite, protected roots, ambiguous interop and private
host/completion behavior. The normal Source entrances activate only after
both are independently source-ready. They share the existing browser and
materialized consumers. The cross-compiler controls hold separately from the
full artifact, repository, embedded and size gates. BS-08 acceptance waits
for the complete final candidate.
