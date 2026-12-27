# Source review 4 · Explicit type evidence

On 2026-12-27 Duncan adopted this general Lykn language principle.

> A type is explicit when the written code determines it uniquely.
> Derive it from that evidence. Never guess.

Keep required annotations at boundaries. Within a checked expression the
author may omit redundant annotations. In programming language terminology
this is a restricted form of type inference. A default type, a runtime
observation or an arbitrary choice among alternatives cannot supply a
missing fact.

```clojure
(bind lookup-limit
  (fn (:string key)
    (if (= key "fast") (Option:Some 0) Option:None)))
```

The parameter supplies `:string`. The payload of `Some` fixes `T` to
`:number`. Both branches must agree, so the same type applies to `None`.
The local signature is `(:function (:string) (:Option :number))`.
A subsequent checked use can rely on it. The [lookup trial](constructor-values.md)
records the current compiler gaps. This is a design decision, with
[implementation and verification](compiler-intake.md) outstanding.

## Diagnostic requirement

For the optional CLI operation that writes proven return types, see
[return assistance](return-assistance.md). An omitted optional annotation
can remain absent when the tool cannot prove it.

When a required type cannot be determined uniquely, stop before emission.
Identify the relevant expression and unresolved parameter, show missing
or conflicting evidence and point to the smallest place the author can
supply or correct it. Distinguish conflicting types from absent evidence.
Stripping runtime checks must leave the static decision unchanged.

## Source review 5 · The definition boundary

Duncan adopted this scope rule on 2026-12-27.

> Type evidence may flow in both directions within an expression.
> A binding's type must be determined at its definition. Later uses
> may check that type but cannot supply missing evidence for it.

The definition can use signatures already in scope. Removing a use
must never leave an earlier definition without enough type information.

Given `describe-limit` with signature `(:function (:number) (:Option :string))`,
the call `(>>= Option:None describe-limit)` determines `Option.T` uniquely.
The callback accepts a number, so the first operand has type
`(:Option :number)`. This holds even though `None` skips the callback.

## Source review 8 · Polymorphic values

On 2026-12-27 Duncan revised the bare binding example from review 5
and retained the definition boundary.

> Immutable zero-field constructors of parametric ADTs are polymorphic
> values. Immutable bindings preserve their declared polymorphism unless
> explicitly specialised.

The [singleton](constructor-values.md) has the complete type scheme
`∀ T. Option T` at its declaration. An immutable alias inherits that
scheme even if the program never uses the alias.

```clojure
(bind missing Option:None)
(bind (:Option :number) retries missing)
(bind (:Option :string) username missing)
(>>= missing describe-limit)
```

Each use instantiates the scheme independently. Removing or reordering
uses cannot change the definition. All uses share the immutable singleton
from the same evaluated declaration. Calling `(Option:None)` remains invalid.

An annotation can deliberately specialise the binding. In this separate
example the second line must fail, even through another immutable alias.

```clojure
(bind (:Option :number) missing Option:None)
(bind (:Option :string) username missing)
```

The earlier requirement to reject an unannotated `missing` is superseded.
This rule preserves existing quantifiers. It grants no generalisation
of arbitrary unresolved types or mutable storage. See the related
[partial application principle](../../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/partial-polymorphism.md).

## Observed behaviour before implementation

The [five controls](lookup-context.tar.gz) use group `inference-review02`
and the same observer as the [constructor trial](constructor-values.md)
at release `87359a59`. Checked native, stripped native, public and browser
each yield the following results.

| Input | Observation |
| --- | --- |
| `typed.lykn` | An explicit `(:Option :number)` binding executes and returns `None`. |
| `conflict.lykn` | An explicit `(:Option :string)` binding conflicts with the callback input. |
| `isolated.lykn` | The compiler reports unresolved `Option.T` at the unannotated binding. |
| `bare.lykn` | A later call using that binding leaves the same error. |
| `inline.lykn` | `(>>= Option:None describe-limit)` is rejected. Native reports a directly checked bind restriction. Public and browser report a forbidden write despite no such write in the source. |

Packet SHA-256
`a5326ea42b51583bf8fbcba55198cca2bf5cfe7a1141ce13e7750efeebbe35c1`.
