# Type constructors and parameters

The [operator decision](syntax-decision.md) accepts Option A and typed
bind. The reviewed proposal below preserves its original scope.

**Design proposal for Arc03 S02 · 2026-12-20.** This records a contract
for later implementation slices. It is not a claim about the release
compiler. The release has local nominal ADTs and narrow subject proofs, but
no generic payload relationships; see S01 [current evidence](../../slice01-current-types-and-consumer-witnesses/artifacts/current-types.md)
and the [paired coverage controls](../../slice01-current-types-and-consumer-witnesses/artifacts/selected-case-control.md).

## Recommendation

Bind the parameters in declaration order. Each stands for one complete type.

```lykn
(type (Result T E)
  (Ok :T value)
  (Err :E error))
```

`T` and `E` are binders, not runtime names. `:T` and `:E` refer to those
binders in constructor field positions. The ordinary nominal owner remains
`Result`; the declaration resolves each reference to that owner's parameter
identity. An application is written only where a type is expected:

```lykn
(:Result :number :string)
```

Use qualified case names in examples and contracts. Do not infer ownership
from an unqualified case spelling. A typed binding gives an expression an
explicit expected instance and is the recommended way to resolve an
underconstrained constructor:

```lykn
(bind (:Result :number :string) outcome (Result:Ok 42))
```

This extends the existing typed-bind shape `(bind :number age 42)` without
introducing a new ascription form or an optional argument suffix on a
constructor call. Generic applications in type positions are syntax for
static types, not runtime calls. Constructor expressions use the existing
qualified call form, for example `(Result:Ok 42)`.

## The binding rule

Read the [syntax comparison](precedents.md) alongside these rules.
The proposed extension leaves monomorphic declarations unchanged.

```text
owner-head  ::= Owner | "(" Owner Parameter+ ")"
field-type  ::= leaf | "(" owner-keyword field-type+ ")"
leaf        ::= primitive-keyword | monomorphic-owner-keyword | parameter-keyword
```

Use unqualified Lykn type names for parameters. Introduce them together
by exact source spelling before JS name conversion. Give each the
identity `(declaration, slot)`. Reject an empty parameter list, keywords,
qualified names, wildcards, built-in type names, the declaring owner's
name and duplicates. Use `(type Color Red Blue)` for zero parameters.
A parameter absent from all fields needs context at every construction.

Binders scope over every field type including nested arguments. They
introduce no value, case, export or name in a sibling declaration.
Given `(type T Token)`, the `:T` in `(type (Box T) (Wrap :T value))`
denotes Box's parameter. To refer to the visible owner instead, name
the parameter A and keep the field spelling `:T`. A new generic
declaration rejects unresolved names and implicit captures of another
declaration's type parameters. Pass such dependencies explicitly.
Preserve legacy unknown-name behavior separately.

Declare the owner and arity before checking fields. Recursive references
carry the owner and argument identities without unfolding the definition.
Admit regular self-reference through a case field. Defer mutually
recursive declarations and recursive aliases. The new generic head
selects qualified owner semantics even with annotation-only use.

## Type identity and construction rules

1. **Owner identity is lexical and nominal.** A type declaration creates one
   owner identity. Two declarations named `Result` in different scopes or
   modules are distinct owners. A constructor reference resolves to that
   identity, not to its printed spelling. Import/export identity is a later
   module-contract concern; matching tags alone do not establish it.
2. **Parameters are owner-local identities.** Each parameter is bound once
   in the declaration head, in order. A reference in a case field must
   resolve to that binder. Same-spelled binders in a nested type, function,
   or shadowing scope are different identities. Shadowing is lexical: the
   nearest binder wins only in its body, while an outer reference remains
   attached to its original binder. A nested application such as
   `(:Option :T)` refers to the enclosing `T` only if that exact binder is in
   scope. A nested declaration that binds another `T` uses its own identity.
3. **Kind and arity are exact.** S02 supports only proper types as arguments.
   `Result` takes exactly two. `(:Result :number)` and
   `(:Result :number :string :boolean)` are errors at the application span.
   `(:number :string)` is invalid because `:number` is a primitive, not a
   parameterized owner. Recognize applications only in type slots.
   A parameter binder has proper-type kind,
   so `(:T :number)` is invalid. Higher-kinded arguments and partial
   application are excluded.
4. **Substitution is simultaneous and capture-free.** Applying
   `Result<A,E>` substitutes both formal identities in one step. For example,
   mapping `Result<A,E>` to `Result<B,E>` changes only the first argument;
   the replacement `E` cannot be recaptured by a nearer same-spelled binder.
   For a concrete swap, applying `Result<T,E>` with `{T ↦ E, E ↦ T}` yields
   `Result<E,T>` in one step. It must not replace T with E and then rewrite
   that inserted E back to T. The algorithm walks nested type structure, not
   source text. Do not perform sequential textual replacement.
5. **Recursion is regular and owner-preserving.** A recursive field may
   name `(:List :T)` from within `List<T>`. Nested instances are substituted
   recursively: `(:List (:Option :T))` carries the complete nested argument.
   This is regular recursion: recursive occurrences preserve the same owner
   parameters in the same order. Reject changing recursion such as
   `(:Bush (:List :T))` inside `Bush<T>` and swapped recursion such as
   `(:Swap :E :T)` inside `Swap<T,E>`. Per-case result refinements are also
   excluded.
6. **Constructors constrain instances; tags do not.** A `Result:Ok` value
   contributes the first argument from its payload and leaves E absent until
   context supplies it. `Result:Err` does the converse. The shared runtime
   token continues to identify the nominal owner, not a type argument.
   Ordinary JavaScript representation remains erased in this proposal.
7. **Missing evidence stays missing.** Solving must report an unresolved
   parameter by name and offer a typed-bind / enclosing annotation correction.
   It must not silently select `:any`, `unknown`, or a default type. Explicit
   `:any` is a dynamic choice: it opts that position out and ends the static
   relationship there. It is not the recovery strategy for failed inference.

## Recursive, shadowing, and field examples

```lykn
(type (List T)
  (Nil)
  (Cons :T head (:List :T) tail))

(type (Envelope T)
  (Value :T item)
  (Nested (:Option :T) optional-item))
```

The nested `List` and `Option` applications carry their complete argument;
`Cons` substitutes the exact `List` declaration's `T`. If a nested scope
declares its own `T`, it cannot rewrite the outer `Envelope<T>` field.

`Envelope.T` and `List.T` are unrelated. Applying Envelope to
`(:List :number)` makes Nested's field `(:Option (:List :number))`.
Renaming Envelope's binder and its occurrences together leaves that
result unchanged.

Inference is local to the expression and its enclosing annotation. An
underconstrained binding is an error when its initializer is analyzed; a
later use does not retroactively solve it:

```lykn
(bind pending (Result:Ok 42)) ;; error now: Result.E has no evidence
(consume-result pending)     ;; later use cannot repair the binding
```

State the expected instance at the binding instead:

```lykn
(bind (:Result :number :string) pending (Result:Ok 42))
```

Constructor fields have the declared instantiated types. Reading a field
from a checked `Result<number,string>` yields `number` in the `Ok` case and
`string` in the `Err` case. Constructor calls check payloads against the
inferred or expected instance. Generic mutable containers must be invariant:
`Box<number>` cannot be widened to `Box<any>` or `Box<number|string>` and
then used to write a string through an alias. Reassigning an exposed payload,
passing it to an untyped/foreign mutator, or otherwise losing validation must
invalidate the affected payload fact; owner membership and current payload
validity remain separate facts. The exact effect and revalidation policy is
assigned to TC-04 / later Project11 and Project03 work.

A zero-field case has one runtime singleton per evaluated owner declaration,
not one object per type argument. Its *static* type still needs a complete
instance. With no contextual evidence, `Option:None` has an unresolved
parameter; a typed binding supplies the missing type:

```lykn
(bind (:Option :string) absent Option:None)
```

The erased singleton may be used at distinct static applications only where
the surrounding type system permits the value to be shared without exposing
mutable parameterized state. This equality/erasure rule must be explicit in
the implementation and module declaration tests; a runtime tag cannot encode
which static instance was chosen.

## Diagnostic contract

Diagnostics should point to the smallest useful source span and include the
owner and parameter name:

| Condition | Primary location | Message content and correction |
| --- | --- | --- |
| Wrong application arity | Application head and supplied argument list | Expected two type arguments for `Result`; show actual count. |
| Wrong application head or kind | Head of the type expression | `:number` is a proper type, not a constructor accepting arguments; suggest a declared parameterized owner. For `(:T :number)`, explain that T has proper-type kind and cannot be applied. |
| Bare generic owner or empty application | Owner or list | Supply every argument. Remove parentheses for a monomorphic type. |
| Duplicate binder or owner collision | Second name | Cite the first declaration and suggest a distinct parameter. |
| Nonregular recursion | Recursive application | Identify the first changed slot and show the original parameter order. |
| Unbound parameter in a field | `:T` field annotation | `T` is not bound by this owner; list the declaration's binders. |
| Unsolved constructor argument | Constructor expression or enclosing typed boundary | Identify `Result.E` (or `Option.T`) and show a fully applied typed bind / return annotation. |
| Conflicting evidence | The later conflicting expression, with the originating constraint as a note | Name the parameter, expected instance, actual instance, and the call/branch that introduced each. |
| Wrong constructor payload | Payload expression, with the instantiated field type | Show the expected `Result<number,string>.Ok` payload type `number`. |
| Wrong owner, same spelling | Constructor or type application | Name the resolved owner context; suggest importing or qualifying the intended declaration. |

Do not place an inference error only at the declaration if an expression
introduced the conflict. Do not report an unreachable branch as a conflict.
If a branch cannot return normally (for example, it throws), it contributes
no result type. If all normal branches agree, the join is that instance; if
they disagree, report the first deterministic conflicting branch and its
origin. Error wording and exact line/column behavior require real compiler
probes in the receiving implementation slice.

## Scope and explicit exclusions

This slice proposes declaration grammar, parameter identity, kind/arity,
substitution, recursion, constructor inference, and a four-case evidence
matrix. It does not settle universal function signatures, callback variance,
general expression ascription, arbitrary inference, imported typed
interfaces, GADTs, traits, higher kinds/ranks, type classes, or propagation.
Project11 S03 owns callable relationships and inference boundaries; S04 owns
interface/version decisions. Project03 owns compiler and module delivery.
Book and Guide 05 changes belong to their paired receiving slices.

## Minimal dynamic-boundary handoff

The smallest coherent dynamic policy for S03/S04 is:

- A programmer-written `:any` argument explicitly makes that instance
  dynamic at that position. Keep the nominal owner when known, but do not
  claim a concrete payload relationship through that parameter.
- A value arriving from an untyped JavaScript/import boundary is unknown; a
  matching tag is not enough to recover owner identity or an argument. An
  explicit validation or trusted interface must establish the fact.
- Passing a typed generic value to an untyped/foreign mutator, exposing a
  writable payload, or otherwise allowing an untracked write invalidates the
  affected payload fact. Revalidation may restore a fact for the value it
  checked; it does not retroactively fix aliases.
- Failure to infer is a diagnostic, not a dynamic boundary. Never insert
  `:any` automatically. Type arguments remain erased at runtime unless a
  separately justified reification decision says otherwise.

S03 must refine which operations invalidate facts and how validation is
expressed. S04 must define trusted declarations and imported identity. These
four bullets are the minimal handoff, not a full gradual-typing design.

## Evidence boundary

The release accepts local `type` declarations and checks qualified
constructor arity and runtime field predicates. It does not bind generic
parameters or propagate payload type arguments through function bodies. A
list-shaped annotation in a type slot is not evidence of generic return
checking: the release routes disagree about it, as recorded in the separate
release controls. S01 also proves that writable payloads can change type and
that a runtime owner token alone says nothing about a parameter. Every rule
above is a proposal, not current compiler behavior. Keep live probes and
primary-language comparisons separate; do not represent any proposed row as
implemented behavior. Existing `the` is not proposed as a general
expression-ascription operator.
