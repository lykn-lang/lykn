# Native function header and nested owner lookup

The lexical field patch is rebased from `792bd5c5` to `72c7e3e5` over
release `9e67f980`. This delivery applies the settled
[B2b annotation-scope rules](../../slice03-local-qualified-nominal-core/artifacts/b2b-owner-unit-preparation.md#settled-static-ownerquery-rules)
to native function headers. The first visible consumer is existing named
and inline-exported `func` TypeScript declarations. Nested owner facts
establish a private prepared lookup for later case and guard consumers.

## Observed baseline

Native preparation expands once, calls `resolver::resolve`, classifies
the top-level forms and gives the result to `analysis::analyze`. A
`TypeAnnotation` carries a raw keyword name and span. A `FuncClause` retains
typed parameter shapes, a return annotation, and raw executable body forms.
Nested statements are classified at `emitter::forms::classify_statement_surface`.
Expressions have a separate `emit_expr_inner` entry. The compatibility
emitter delegates user-defined runtime guard checks to the existing tagged
object path.

The [baseline](native-header-owner-baseline.tar.gz) records the accepted
`792bd5c5` binary and exact raw inputs. SHA-256
`412712789add8b5761b5d5582075c58a673e1026aeb2583793990935108a1dea`.
The CLI compiles parameter, return, rest and defaulted destructuring
slots using `packetType` in their declarations. Deno's TypeScript checker
reports unresolved type names. The ordinary nested function executes and
prints 42. Replay the specimens against `72c7e3e5` for the formal before state.

## Binding contract

- A function header uses its incoming exact-spelling lexical frontier,
  including the ordinary recursive name of a named function. Every
  annotation in that header uses that frontier before introducing its
  own parameters. Returns and yields have the same lookup rule. Existing
  builtins take precedence and unresolved annotations keep their raw
  spelling in the current DTS consumer.
- Each function clause's executable scope gains its own real parameter
  leaves. A discard and a destructuring property alias key do not add
  ordinary bindings. Use the existing binding projections for raw
  headers and the classified typed leaves for already classified headers.
  Parameter defaults and preconditions see the parameter scope.
  Direct body declarations advance only the following siblings, and each
  grouped bind initializer sees only its preceding pairs. A callable child's
  own body and a match clause's bindings are confined to their regions.
- Only direct immutable plain-identifier aliases can carry an owner. An
  ordinary binding stops forward fallback. Absent names may use the
  top-level type owner table. Existing owner units, namespaces, exported
  names, call and pattern behavior, initialization and runtime diagnostics
  remain under their existing contracts.
- No nested type admission, nominal runtime behavior, public compiler
  change, import graph, final TypeRef policy or new public Rust API is
  part of this increment.

## Implementation direction

Keep the existing owned analysis unit and exact owner table. A private
function-header record can hold only exact annotation spellings that
resolved to actual unit-local OwnerRefs. Because a header's annotations
share one frontier, a compact map per header can cover all clauses without
serializing a copy of the lexical environment or matching spans. Use an
empty root path for direct/inline-exported roots that project a header.
For supported nested syntax, key facts with a structured path from its
owned classified top-level form, including the real clause/argument/body
slot and indexes in the actual retained raw syntax. The path locates one
occurrence within the unit. It does not stand for the owner identity.

Share the existing field alias and ordinary binding projections. Reuse
the structural classifier, `lexical_regions`, and selected match-clause
projection where supported. For the first nested scope coverage, follow a
function's ordered body, direct scalar/grouped bind initializers, and
genuine `do` and match-clause sequences. Match binds are ordinary only
within their clause. Allow named nested `func` and directly encountered
typed function expressions where these routes supply the correct scope.
Limit the walker to classified executable roles. Avoid arbitrary structural
descent and speculative scope for unsupported paths. Emitters can later
carry the private original locator at the point where runtime case or
guard semantics need it. In this increment, prove the actual original raw
form can be reclassified with the exact frozen header facts. The normal
kernel emitter continues to use its existing guard policy.

Route supported module function DTS through one private type-rendering
callback. Preserve the low-level public helper's existing fallback, the
argument layout, parameter/default/rest and destructuring rendering,
overload order, contract comments and missing-return warnings. Use
ordinary runtime controls to check lexical behavior on unchanged paths.
The declaration output and private snapshot proofs distinguish this
increment from a change to how Lykn runtime owners initialize.
