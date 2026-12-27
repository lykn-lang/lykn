# Source reviews 2 and 3 · Constructors as functions and values

On 2026-12-27 Duncan adopted this general Lykn design principle.

> Every constructor with fields is a first-class function whose signature
> is derived from its ADT declaration.

The field types in declaration order determine the argument types. The
result is the declaring owner with its applicable type arguments. Use
that evidence for checked callbacks, stored references and direct calls.
For example, the application's InvalidRetries takes one RetryError and
returns ConfigError. MissingField takes a string instead. InvalidType
takes two strings. Only InvalidRetries fits the retry adapter.

The rule applies independently of spelling or the presence of runtime
assertions. An incompatible checked argument should fail before emission.
This is a design decision. [D-2612-TCRF and the related proof work](compiler-intake.md)
remain open. The rule does not decide how to infer an ambiguous generic
instance.

## Zero-field constructors · Option A adopted

On 2026-12-27 Duncan adopted the complementary language principle.

> A constructor without fields denotes a first-class, immutable singleton
> value of its declared type.

Each evaluated declaration supplies one value per zero-field case.
Write `Option:None` in expressions and patterns. Reject `(Option:None)`
at compile time. A caller who wants a deferred computation can write
`(fn () Option:None)` with the appropriate type context. Sharing a value
at runtime does not make distinct applications interchangeable statically.

The [probe packet](constructor-values.tar.gz) records the current
behaviour on the compiler at release/0.6.x 87359a59, using the matching
binary from lang/.worktrees/p21-a02-composition on codex/p21-a02-composition
at 2ee2cd78. The [adapter review](../../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/adapter-review.md)
identifies the previous decision. Use the existing
[observer protocol](../../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/typed-boundaries.md)
with the zero-review group.

Native checked and stripped, Public and browser each ran three programs
and refused the fourth during compilation. Option:Some 0 retains zero.
Two references to Option:None typed at number and string share identity
within the evaluated declaration. Calling the singleton is invalid.
An explicit typed function of no arguments can return it. The concrete
Label control observes a function for Text and an object for Missing.

This records the existing behaviour as a principle. No compiler change.
Packet SHA-256
`5d1751649a64e0cfe84c17375ceb0c38d76b690392abdf42e76537d1e4d85de0`.

## Next review · Local return inference

The [lookup trial](lookup-inference.tar.gz) uses the same observer and
compiler with group inference-review01. All four routes accept the
fully annotated lookup used with `>>=` and reject a wrong input to
the annotated function. Removing the outer function signature leaves
the parameter annotation intact. All four reject the resulting bind
pipeline. The native routes lack owner evidence at bind and the JS
routes cannot infer Option.T. The named func control is also refused.

For direct calls without bind, the shorter form runs natively but
the JS compilers still refuse it. A deliberately wrong argument there
fails at runtime with native checks and slips through when stripped.
Retain the controls for the [compiler intake](compiler-intake.md).
Whether a concrete Some branch should determine the type of a None
branch in a local function remains a separate design question.
Packet SHA-256
`76466f742f4303a15f062df534f68b7af5e6d3f9caf2656c8e333f2a64a6f805`.
