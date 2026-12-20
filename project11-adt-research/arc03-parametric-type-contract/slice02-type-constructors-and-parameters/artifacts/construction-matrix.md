# Construction and inference matrix

**Proposed contract, not current compiler output.** Each row uses one case
constructor and compares six independent evidence contexts. A “type
application” here means a complete type in an annotation, written
`(:Result :number :string)`. It is not a type-argument suffix on a runtime
constructor call. The explicit-ascription column uses the agreed typed-bind
shape:

```lykn
(bind (:Result :number :string) outcome (Result:Ok 42))
```

## Four cases × six contexts

| Constructor | Return annotation | Parameter position | Branch join | Explicit full application | No context | Conflicting context |
| --- | --- | --- | --- | --- | --- | --- |
| `(Option:Some 42)` | Proposed `:returns (:Option :number)` solves `T=number`. | Argument to a parameter of `(:Option :number)` solves T and checks the payload. | `if` with `Option:None` joins to `(:Option :number)` from Some's payload. | `(bind (:Option :number) x (Option:Some 42))` solves T. | Solves `T=number` from payload; no missing argument. | Expected `(:Option :string)` conflicts with payload `42`; point at payload and report `Option.T: number ≠ string`. |
| `Option:None` | Proposed `:returns (:Option :number)` supplies otherwise absent T. | Argument to a parameter of `(:Option :number)` supplies T. | Join with `(Option:Some 42)` yields `(:Option :number)`; None contributes no payload constraint. | `(bind (:Option :number) x Option:None)` supplies T. | Error: `Option.T` unresolved; suggest a complete typed bind or enclosing return/parameter type. | Join with `(Option:Some 42)` under expected `(:Option :string)` conflicts at Some's payload. |
| `(Result:Ok 42)` | Proposed `:returns (:Result :number :string)` solves T from payload and E from expected result. | Argument to a parameter of `(:Result :number :string)` solves T and supplies E. | Join with `(Result:Err "missing")` yields `(:Result :number :string)`, with each case constraining its own parameter. | `(bind (:Result :number :string) x (Result:Ok 42))` supplies E and checks T. | Error: `Result.E` unresolved; T is number. Do not default E to `:any`. | Join with `(Result:Err "missing")` under expected `(:Result :number :boolean)` conflicts at the Err payload (`string` vs `boolean`). |
| `(Result:Err "missing")` | Proposed `:returns (:Result :number :string)` supplies T and checks E from payload. | Argument to a parameter of `(:Result :number :string)` supplies T and checks E. | Join with `(Result:Ok 42)` yields `(:Result :number :string)`. | `(bind (:Result :number :string) x (Result:Err "missing"))` supplies T and checks E. | Error: `Result.T` unresolved; E is string. Do not default T to `:any`. | Join with `(Result:Ok 42)` under expected `(:Result :string :string)` conflicts at the Ok payload (`number` vs `string`). |

`Option:None` is a nullary singleton; `Result:Err` takes one payload.
The expected type at a return or parameter boundary is ordinary inference
context. The explicit full application column is an explicit annotation, not
an explicit constructor type-argument syntax. The compiler must not invent
an implicit dynamic argument in any column.

## What closes an expression

Pool the constraints of normal alternatives before diagnosing holes.
Check known contradictions first, then report unsolved arguments in
declaration order at the initializer boundary.

* `(bind (:Option :any) x (Option:Some 42))` deliberately constructs
  a fresh dynamic instance. An existing `Option<number>` cannot be
  assigned there. An unknown input cannot force an inferred `:any`.
* `(bind x (if found Option:None Option:None))` leaves T unresolved.
  `(bind x (if found (Result:Ok 42) (throw err)))` leaves E unresolved.
* For `(Option:Some (Result:Ok 42))`, the inner E needs context.
  Give the outer binding `(:Option (:Result :number :string))`.
  A completed binding instead requires invariant instance comparison.

## Deterministic solving rules

1. Resolve the owner declaration and its parameter identities before
   gathering constraints. Same-spelled owners or shadowed parameters do not
   unify by name.
2. Collect constraints from the constructor payload and from a complete
   expected type. Compare complete owner applications invariantly. Do not
   accept `Option<number>` where `Option<any>` is required by widening a
   mutable generic value.
3. For a branch join, gather evidence from normally returning branches in
   source order. A throwing branch contributes no result constraint. A
   branch that returns only a zero-field singleton can inherit an argument
   only from the other branch or an enclosing expected type. A mismatch is
   diagnosed at the later branch's expression, with the earlier constraint
   shown as a note.
4. A fielded constructor contributes constraints from declared payload
   positions; an absent field contributes none. Nested fields recursively
   contribute constraints, for example `(:List :T)` against
   `(:List :number)` constrains that exact T to number.
5. A complete explicit type annotation supplies every parameter, then each
   constructor field and normal branch result is checked against its
   substituted type. An explicit `:any` is an authored dynamic argument and
   stops the corresponding static relationship. An unsolved parameter or
   contradiction is an error, never a reason to insert `:any`.

These rules are monotone: adding a consistent independent constraint may
solve an absent parameter; it cannot silently replace a previous concrete
solution. A later contradiction retains both source origins for diagnostics.
No global inference is needed to explain these four cases.

## Current release evidence (separate from the proposal)

At the S01 release pin, local `type` declarations and qualified
constructors exist, but generic arguments do not. The actual source controls
show local qualified `Option:Some` / `Option:None` use and runtime constructor
validation; they do not execute any cell above as a generic type inference
test. Prelude analysis metadata is not a runtime import. A bare prelude
constructor fails at runtime in the isolated control. The release can accept
some function return mismatches during compilation and catch them only at a
checked call. Writable payloads can change type. These observations are
documented in S01's [current-types report](../../slice01-current-types-and-consumer-witnesses/artifacts/current-types.md),
[selected-case controls](../../slice01-current-types-and-consumer-witnesses/artifacts/selected-case-control.md),
and Arc10's [promotion receipt](../../../../project03-language-evolution/arc10-adt-subject-evidence/artifacts/promotion-receipt.md).

The rows above are proposed acceptance criteria. Do not cite a proposed
outcome as something the pinned CLI or Public compiler currently accepts.
