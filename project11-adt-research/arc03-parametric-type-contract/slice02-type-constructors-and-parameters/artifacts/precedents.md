# Choosing syntax a Lykn reader can recognize

A success carries a value but says nothing about its possible error.
Give that missing type a home where Lykn already asks for a type.

```lisp
;; Proposed syntax, for design review only
(type (Result T E)
  (Ok :T value)
  (Err :E error))

(bind (:Result :number :string) answer (Result:Ok 42))
```

Read the binding from the outside in. The annotation gives the success and
error types in declaration order. The initializer checks the first one.
Changing only 42 to a string must point to the payload. A typed binding
cannot turn that string into a number.

## Three precedents and their limits

| Source | Useful idea | Lykn decision |
| --- | --- | --- |
| [Typed Racket guide §§4.5 and 4.9](https://docs.racket-lang.org/ts-guide/types.html) | Parenthesized applications make a type constructor and its operands visible. It diagnoses using a constructor as a complete type and using a complete type as a constructor. Recursion has an explicit well-formedness test. | Keep the list structure, use Lykn's existing keyword leaves, and limit the first recursive shapes to regular self-reference. General recursive aliases would need a separate termination rule. |
| [Rust generic parameters](https://doc.rust-lang.org/reference/items/generics.html), [scope](https://doc.rust-lang.org/reference/names/scopes.html#generic-parameter-scopes), [enum identity](https://doc.rust-lang.org/reference/types/enum.html) and [variance](https://doc.rust-lang.org/reference/subtyping.html#variance) | A declaration binds distinct names, nominal enums have declaration identity and mutable access limits safe substitution. [Expression paths](https://doc.rust-lang.org/reference/paths.html#paths-in-expressions) also show the parsing cost of call-site angle brackets. | Resolve lexical identities first. Use invariant applications for this first contract. Lykn needs neither a new punctuation grammar nor Rust's lifetime and trait machinery. |
| [Gleam generic custom types](https://tour.gleam.run/data-types/generic-custom-types/) | A single optional family describes both a payload case and an empty case. | Keep one declaration with ordinary case names. Lykn must additionally account for mutable JavaScript fields and an erased, shared singleton. |

These are comparisons. The recommended surface and conservative inference
limits are Lykn design decisions. The [release controls](release-controls.md)
show why reader acceptance, static judgment and runtime checking must be
tested independently.

## Where a list means a type

* Only the first operand of a type declaration introduces the new binder
  list. `(type Result (Ok :number value) Err)` is still monomorphic.
  Placing a binder list **after** Result could consume a case declaration.
* In the existing typed field, parameter, return and bind slots, recognize
  an application by a list whose first element is a type keyword. Recurse
  on its arguments. Keep the existing leaf grammar. For example,
  `:args ((:Result :number :string) input)` has one argument and
  `:returns (:Option (:Result :number :string))` has one result.
  Diagnose additional return operands rather than dropping them.
* A grouped bind consumes the whole annotation, name and initializer
  before its next binding. In `(bind (:Option :number) a Option:None
  :number b 2)`, the second keyword begins a new binding. The named
  forms `object`, `array`, `default` and `rest` retain their grammatical
  roles. In an existing typed subslot, such as the type inside a default
  parameter, apply the same rule. A rest element must still satisfy its
  existing restrictions. No new pattern, typed let or destructuring form
  is implied.
* Only established annotation slots admit this interpretation. Keep
  expressions, data, macro templates before expansion and pattern heads
  separate. Validate the expanded form in its actual context. Keep the
  original occurrence for diagnostics. A return-only `:void` is never a
  type argument. A bare generic owner is incomplete. A new type parameter
  cannot turn a previously valid zero-argument named type into a variable
  through a capitalization heuristic.
* `(Result:Ok 42 :string)` changes value arity. `:Result<number,string>`
  invites a second parser inside a token. A new expression form named
  `the` would compete with [existing calls](probes/user-the.lykn).
  Prefer typed bind for explicit applications. For an otherwise
  underconstrained inline expression, introduce a local typed name in
  the enclosing body. Revisit a separate inline form only with a concrete
  case where the binding or surrounding annotation is inadequate.

For implementation review, start with the native [type declaration](https://github.com/lykn-lang/lykn/blob/c2fdff160fb5e300373de03630dc3b5181bb5b9a/crates/lykn-lang/src/classifier/forms.rs#L2607),
[bind](https://github.com/lykn-lang/lykn/blob/c2fdff160fb5e300373de03630dc3b5181bb5b9a/crates/lykn-lang/src/classifier/forms.rs#L1811)
and [parameter forms](https://github.com/lykn-lang/lykn/blob/c2fdff160fb5e300373de03630dc3b5181bb5b9a/crates/lykn-lang/src/classifier/forms.rs#L3598),
then the Public [classifier](https://github.com/lykn-lang/lykn/blob/c2fdff160fb5e300373de03630dc3b5181bb5b9a/packages/lang/classifier.js#L443)
and [parameter helper](https://github.com/lykn-lang/lykn/blob/c2fdff160fb5e300373de03630dc3b5181bb5b9a/packages/lang/surface-helpers.js#L2088).
A structured type with resolved identity and source spans must survive
classification, expansion, checking and declaration emission.
