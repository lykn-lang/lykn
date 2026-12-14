# ADT guarantees and library design references

## What the term ADT buys

A sum type offers a closed choice of constructors. Each constructor carries a
product of fields, possibly zero. Even a single constructor is useful for
grouping data. For a compiler with static types, the important questions are
which constructor family a value belongs to, what each branch learns about its
payload, whether every inhabitant is handled, and whether an earlier branch
makes a later one useless. Maranget treats coverage and usefulness as precise
pattern-analysis problems. Guards matter because a successful structural
pattern can still fail its predicate. [Maranget, Warnings for pattern matching](https://pauillac.inria.fr/~maranget/papers/warn/index.html)

Lykn already captures the sum-of-products model and can make local case-by-case
code concise. Its important limit is the strength of the type judgment. The
current compiler registers constructor shapes and the emitter checks runtime
values, but the observed checks neither establish nominal membership nor
consistently relate the scrutinee's type to a statically exhaustive match at
every use site. Structural JS objects are useful at interop boundaries. An
explicit decoder can establish the application's invariants before constructing
the domain value. A nominal representation is a separate policy choice with
consequences for aliases, reloads, worker/realm boundaries, JSON and copy
operations. Project03 already has an accepted local qualified design with
plans for these module boundaries. [Current witness](current-support.md) · [Project03 S01 contract](../../../../project03-language-evolution/arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)

A parameterized `Option<T>` can preserve the type of a value through a
default or express that mapping changes it from `T` to `U`. A dynamic
`:any` payload can run the same operation while losing that connection in
the signature. GADTs are a further feature where the constructor can refine
the parameters of the result type. They are helpful for typed syntax trees and
interpreters. Basic ADT modeling and ordinary optional/result pipelines can
be robust without them. [OCaml GADT tutorial](https://ocaml.org/manual/5.3/gadts-tutorial.html)

## Library patterns in established languages

| Language | Language/compiler surface | Developer-facing library or tooling | Relevance to Lykn |
| --- | --- | --- | --- |
| Rust | Enum constructors carry fields and `match` destructures them. | `Option<T>` and `Result<T,E>` have methods such as `map`, `and_then`, defaults, error transforms and conversions. Derive is separate and supports shared behavior such as comparison; Serde adds explicit wire encodings. | Model constructors and consumption as language features, combinators for common families as library API, and representation choices as an explicit boundary. [Match](https://doc.rust-lang.org/reference/expressions/match-expr.html) · [Option](https://doc.rust-lang.org/std/option/enum.Option.html) · [Result](https://doc.rust-lang.org/std/result/enum.Result.html) · [Derive](https://doc.rust-lang.org/reference/attributes/derive.html) · [Serde representations](https://serde.rs/enum-representations.html) |
| Gleam | Custom types and `case` expressions. | Standard-library modules provide free functions such as Option `map`, `then`, `to_result` and Result `map`, `map_error`, `try` and `all`. | A close ergonomic comparator for an opt-in, module-shaped Lykn API. It demonstrates composition without requiring a method on every user-defined case. [Custom types](https://tour.gleam.run/data-types/custom-types/) · [Option](https://gleam-stdlib.hexdocs.pm/gleam/option.html) · [Result](https://gleam-stdlib.hexdocs.pm/gleam/result.html) |
| OCaml | Constructors and patterns, including a richer optional GADT feature. | `Option` offers typed `map`, `bind`, `fold`, conversions and comparison using a caller-supplied operation for the payload. | The fold illustrates a total elimination API and comparison shows why a payload policy matters. [Option](https://ocaml.org/manual/5.3/api/Option.html) · [GADTs](https://ocaml.org/manual/5.3/gadts-tutorial.html) |
| TypeScript | Discriminated structural union, branch narrowing and an explicit `never` coverage idiom. | The handbook's object-union/switch pattern can be used with ordinary JS values. It leaves value construction and validation to the application. | A useful comparison for JS boundary representation and generated declarations. TypeScript's static narrowing, Lykn's emitted constructors and runtime validation are different capabilities. [Narrowing and exhaustiveness](https://www.typescriptlang.org/docs/handbook/2/narrowing.html#exhaustiveness-checking) |

These examples answer the API question at two levels. The universal interface
is construction and case analysis. A standard library can also name reusable
values and operations for particular sums, especially absence and expected
failure. General deriving, reflection and codecs are additional capabilities
with independent contracts. The comparisons support a small library
experiment if actual Lykn consumers would benefit.

## Candidate decision for Lykn

1. **Make the existing guarantees trustworthy.** Align current docs with
   tested routes. Audit static coverage in direct, function-body, nested
   and expression positions. Include accepted local typed identity and module
   designs in the same matrix. Pick an explicit guarantee for unknown or
   host-origin values, mixed families and imported constructors. A missing
   case and a guard rejecting a case require distinct checks.
2. **Work from small, real operations.** Consider opt-in Option and Result
   modules with constructor access and a total `fold` or equivalent, `map`,
   sequencing (`and-then` or equivalent), safe fallback and Result
   error mapping. Validate explicit nullish and Option↔Result conversions
   when a consumer needs them. Treat eager versus lazy defaults, callback
   effects and conversion of `Some(null)` as contract decisions.
3. **Test the API with two realistic producer and consumer
   pairs.** Use a JSON/YAML decoder for absence versus explicit null versus
   error with a path, and a plain JS/browser callback boundary for keeping
   JavaScript objects stable. Check skipped callbacks, evaluation order, false,
   zero and empty-string payloads, native/public parity, types through
   declarations and the real build/dist route. A typed API needs signatures
   that preserve the relevant type relationships. An early dynamic API needs
   honest `:any` and boundary documentation.
4. **Keep wire policy explicit.** Test round-trips and unknown tags with an
   explicit mapping if codecs are justified. Establish whether only owned
   constructors create nominal values and how values can be reconstructed after
   JSON or copying. A visible tag is useful for debugging and wire formats.
   Arbitrary equality, ordering, serialization and derives can remain
   separate design questions until a consumer needs them.

Scope is deliberately optional-library research, with ordinary application
output independent of a mandatory Lykn runtime. Package name, prelude policy,
concrete syntax, release scope, and generic/nominal integration remain design
decisions. Implementation work remains with the explicitly assigned owners.
