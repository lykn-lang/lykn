# Optional Option and Result APIs

**Design proposal for review, 2026-12-14.** Option represents expected absence
when the caller needs no failure reason. Result carries a value or an expected
failure with its reason. A decoder can return a Result whose success contains
an Option if missing data, explicit null and decode failure are distinct
outcomes. Keep these types opt-in. The historical automatic prelude is a
documentation discrepancy, and the adopted exhaustiveness rules govern any
future consumer-side constructor patterns. [Current-support audit](../arc01-adt-capability-audit/slice01-current-support/artifacts/current-support.md) · [Exhaustiveness contract](exhaustiveness-contract.md)

Proposed package homes are `lang/lib/option` and `lang/lib/result`, with
independent `@lykn/option` and `@lykn/result` roots. Each family has one owner
and one runtime representation. Use named, value-first functions that fit
Lykn's `->` threading form. The constructor spellings below describe the
intended qualified surface. This layout follows the approved opt-in stdlib
direction. Package names and the public API remain proposals. [Project07 package direction](../../project07-core-library-research/project-plan.md)

## Recommended first surface

**Sequencing decision, 2026-12-27.** [Drop `and-then-with`](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md).
Adapt the next stage with `map-error` and use ordinary two-argument
`and-then`. Keep the lexical `>>=` and derived `>=>` examples alongside it.

**Arc06 walkthrough decision.** Duncan selected both `unwrap-or` and
`unwrap-or-else` for the initial Option API. The names follow the Rust
convention. The [Book outline](../arc06-option-result-and-propagation/slice01-local-result-design/artifacts/option-walkthrough.md)
contrasts a value with a zero-argument fallback function. The Result
callback shape remains a separate review question.

Read function shapes below as API notation. The examples specify calls and
semantics without selecting future generic syntax.

| Operation | Option | Result |
| --- | --- | --- |
| Construct | `(Option:Some value)` and bare `Option:None` | `(Result:Ok value)` and `(Result:Err error)` |
| Transform | `map(option, f)` transforms the Some payload. | `map(result, f)` transforms Ok. `map-error(result, f)` transforms Err. |
| Sequence | `and-then(option, f)` calls an Option-returning function on Some. | `and-then(result, f)` calls a Result-returning function on Ok. |
| Eliminate | `fold(option, on-some, on-none)` calls one handler. The absence handler takes zero arguments. | `fold(result, on-ok, on-err)` calls one handler with its payload. |
| Default | `unwrap-or(option, fallback)` selects the Some payload or the supplied value. | `unwrap-or(result, fallback)` selects the Ok payload or the supplied value. Use fold to recover with error context. |
| Lazy default | `unwrap-or-else(option, fallback)` calls the zero-argument function once on None and skips it on Some. | Open for review. |
| Adapt JS input | `from-nullish(value)` maps JS null and undefined to None. Every other input becomes Some. | Let the caller choose which expected failure to wrap in Err. |

The functions are synchronous. `map`, `map-error` and `and-then` call the
selected callback once. An unselected branch preserves its case and payload
and skips the callback. `and-then` expects a value of the same container
family and returns that container directly. Mapping wraps the callback result
back into the selected case, including a nullish result. `fold` returns the
selected callback's result directly. `unwrap-or` evaluates the fallback
argument eagerly. For Option, `unwrap-or-else` takes a function returning
the payload type. Only its invocation is deferred. Callback exceptions propagate. The
optional packages leave promise chaining and exception conversion explicit.
For the proposed public nominal API, a supplied value that violates the
container contract, including an invalid `and-then` callback result, is
programmer misuse and should raise a TypeError. Err represents an expected
application outcome. The operations promise case and payload behavior.
Object reference identity is unspecified apart from the declared None
constant.

`Some(null)` and `Some(undefined)` remain present when constructed
explicitly. The nullish adapter alone collapses those inputs. It preserves
`false`, `0` and the empty string. A decoder that distinguishes a missing
property from an explicit null checks property presence before choosing the
constructor. Keep domain errors, including field paths, intact through Result
sequencing. If successive operations have different error types, `map-error`
can translate them into the caller's shared error type.

**Arc06 walkthrough decision.** Duncan endorsed small, composable error
ADTs. Keep the validator's error type local to its domain. At the caller
boundary, use `map-error` to put the original error inside a case of the
caller's error type. Preserve its structured fields until the caller
chooses how to report it. See the [retry example and current compiler limits](../arc06-option-result-and-propagation/slice01-local-result-design/artifacts/option-walkthrough.md#9-who-owns-a-retry-error).

The design borrows the small module-function style from Gleam, the total
elimination pattern from OCaml, and the familiar Rust naming for sequencing
and fallback. [Gleam Option](https://gleam-stdlib.hexdocs.pm/gleam/option.html) · [Gleam Result](https://gleam-stdlib.hexdocs.pm/gleam/result.html) · [OCaml Option](https://ocaml.org/manual/5.3/api/Option.html) · [Rust Result](https://doc.rust-lang.org/std/result/index.html)

Keep the two roots independent. An Option-to-Result conversion can be written
at a call site as a fold with an error-producing absence handler. Add cross-
family converters only once repeated use justifies their public shape and
dependency direction. Leave throwing unwrap, collection traversal, async
helpers, predicates, generic codecs and deriving outside the first API. The
existing `some->` nullish semantics remain a separate language feature.

## Compiler dependencies

| Capability | Dependency and resulting guarantee |
| --- | --- |
| Private runtime experiment with construction, folding, mapping, sequencing and defaults | Current local `type` declarations, owner-local `match` and ordinary function calls can express this with `:any` payloads. Include explicit invalid-input behavior in any structural experiment and describe its tag-based boundary. No qualified ADTs, typed imports or generics are required to evaluate those operations. |
| Canonical nominal values and qualified constructor names | The proposed library relies on Project03 Arc04 for qualified construction, owner identity, case layout and runtime dispatch. A consumer calling ordinary functions can use a runtime API without static knowledge of the ADT. Test normal package delivery and the constructor/value surface before claiming that runtime API is usable. |
| Imported constructor patterns and closed subjects in Lykn callers | Project03 Arc06 must provide trusted module interfaces, alias/re-export identity and the matching runtime ABI. The Project11 exhaustiveness contract also requires coverage parity across compiler routes. The approved owner/case interface gives facts about exported ADTs. Proving that a helper's return is closed requires trusted function result evidence too. A JS import or a generated declaration alone provides no Lykn coverage proof. |
| Payload relationships through a pipeline | Parametric ADTs, generic functions and typed callbacks must express `map(Option<T>, T -> U) -> Option<U>` and `map-error(Result<T,E>, E -> F) -> Result<T,F>`. Sequential Result operations preserve E in `and-then(Result<T,E>, T -> Result<U,E>) -> Result<U,E>`. A typed fold needs one result type shared by both handlers. No concrete generic syntax or inference strategy is selected here. |

Evaluate the function shape privately whenever
appropriate. Wait for qualified owner identity and typed consumer imports
before promising a public Lykn ADT library with exhaustive consumer matching.
Generics are a separate milestone. A future release could expose canonical
closed families with dynamic payloads if the docs and declaration consumers
can state that limit clearly. If the primary shipped use case is a
statically typed transformation pipeline, wait for the parametric contracts.
Never make a temporary structural encoding the stable package ABI by
accident. [Qualified ADT design](../../project03-language-evolution/arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md) · [Module interfaces and delivery](../../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md)

## Future design acceptance

The owning implementation plan includes the
[Lykn Book delivery requirement](../project-plan.md#lykn-book-delivery). Use a
worked import and decoder or lookup example once the actual package is
available, with absence, null and failure visible in the outcomes.

- Exercise an actual JSON/YAML decoder with absent fields, explicit null and
  an invalid value carrying a path. Check which operations callers repeat.
  Preserve the external format and existing Project07 ownership.
- Exercise one real JavaScript callback or lookup boundary with false, zero,
  empty string, null and undefined. Leave existing host object shapes at that
  boundary. Use plain function calls for the runtime-only consumer and
  imported patterns for the typed consumer once supported.
- Test selected callback counts, skipped callbacks, eager fallback, lazy
  fold, normal exception propagation and wrong-family return handling. Use
  branch/payload equality for identity and composition checks on pure
  callbacks.
- For Option, verify that an eager fallback expression runs once on both
  branches. Verify that the lazy callback runs once on None and never on
  Some, including Some(0), Some(false) and Some(""). A throwing callback
  must escape unchanged on None and remain uncalled on Some.
- For a public candidate, verify native and public compiler behavior through
  real build/dist, fresh independent consumers, imported aliases and a
  re-export. Show that Option-only use keeps Result outside the resolved
  application graph, and vice versa. Include declarations in actual
  consumers if the package intends to make a typed API claim.

Operator review owns the API and sequencing decision. Implementation,
prototype execution and publication remain on hold.

## Version history

- 2026-12-14 v0.1 — Propose the small API, explicit JS boundary semantics
  and staged compiler dependencies for Project11 review.
